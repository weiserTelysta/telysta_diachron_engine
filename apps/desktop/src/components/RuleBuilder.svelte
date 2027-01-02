<script lang="ts">
  import { untrack } from 'svelte';
  import Button from './Button.svelte';
  import ChipToggle from './ChipToggle.svelte';
  import EvolutionDiffTable from './EvolutionDiffTable.svelte';
  import IpaReferencePicker from './IpaReferencePicker.svelte';
  import RulePicker from './RulePicker.svelte';
  import RuleProbability from './RuleProbability.svelte';
  import { extraPrimaries } from '../lib/linked';
  import { NATURAL_CLASS_RULES } from '../lib/naturalClassRules';
  import { summarizeAttribution } from '../lib/evolutionAttribution';
  import SegmentedControl from './SegmentedControl.svelte';
  import StatusBadge from './StatusBadge.svelte';
  import TextInput from './TextInput.svelte';
  import type { DraftControllerStatus } from '../lib/draftController';
  import {
    formatDiagnostic,
    formatRuleDetail,
    interpolate,
    t,
    type UiLocale,
  } from '../lib/i18n';
  import { createImeGuard } from '../lib/ime';
  import {
    ipc,
    isDiagnostic,
    type ApaSandboxReport,
    type IpaReferenceEntry,
    type PersistedTempCandidate,
    type PhonologyProfile,
    type ProjectEvolutionReport,
    type StepResult,
  } from '../lib/ipc';
  import {
    buildDslFromVisual,
    collectRequiredCanonAckIds,
    COMMON_CONSONANTS,
    COMMON_VOWELS,
    createDebouncedEvalScheduler,
    describeRulePlain,
    evaluateAdoptEligibility,
    insertSegmentAtSelection,
    isDraftAlignedWithCandidate,
    parseVisualFromDsl,
    RULE_PRESETS,
    validateVisualConfig,
    type CanonAckBinding,
    type ContextKind,
    type RuleAction,
    type RulePreset,
    type VisualRuleConfig,
  } from '../lib/ruleBuilder';

  type EvolutionStep = 'configure' | 'results' | 'review';
  type ConfigureTool = 'conditions' | 'trial' | 'text';

  interface Props {
    locale: UiLocale;
    projectId: string;
    currentRevision: string;
    projectPhonology?: PhonologyProfile | null;
    ipaCatalog?: IpaReferenceEntry[];
    ruleDsl: string;
    ruleVowels: string[];
    rulePaused: boolean;
    draftStatus: DraftControllerStatus;
    hasRecoverableDraft?: boolean;
    tempCandidate: PersistedTempCandidate | null;
    adoptedRefreshLockRev?: string | null;
    evoFilter?: 'all' | 'changed' | 'missing_ipa' | 'needs_anchor_review';
    evoExpandedLexemeId?: string | null;
    evoPage?: number;
    evoPageSize?: number;
    onDraftChange: (next: { ruleSource: string; vowels: string[]; paused: boolean }) => void;
    onSaveDraftNow: () => void;
    onRetryDraftSave: () => void;
    onRevertToStagedB: () => void;
    onRecoverPreRevertDraft: () => void;
    onStartTempB: (label: string, ruleSource: string, vowels: string[], paused: boolean) => void;
    onDiscardTempB: () => void;
    onAdoptTempB: (
      expectedCandidateId: string,
      expectedCandidateDigest: string,
      reviewedReportId: string | null,
      acknowledgedCanonIds?: string[],
    ) => void;
    onRetryAdoptRefresh?: () => void;
    onJumpToLexeme?: (lexemeId: string) => void;
    onGoToForge?: () => void;
    onGoToLexicon?: () => void;
  }

  let {
    locale,
    projectId,
    currentRevision,
    projectPhonology = null,
    ipaCatalog = [],
    ruleDsl,
    ruleVowels,
    rulePaused,
    draftStatus,
    hasRecoverableDraft = false,
    tempCandidate,
    adoptedRefreshLockRev = null,
    evoFilter = $bindable<'all' | 'changed' | 'missing_ipa' | 'needs_anchor_review'>('all'),
    evoExpandedLexemeId = $bindable<string | null>(null),
    evoPage = $bindable(1),
    evoPageSize = $bindable(25),
    onDraftChange,
    onSaveDraftNow,
    onRetryDraftSave,
    onRevertToStagedB,
    onRecoverPreRevertDraft,
    onStartTempB,
    onDiscardTempB,
    onAdoptTempB,
    onRetryAdoptRefresh,
    onJumpToLexeme,
    onGoToForge,
    onGoToLexicon,
  }: Props = $props();

  const copy = $derived(t(locale));

  // Non-blocking 3-step process state (`UX04`)
  let activeStep = $state<EvolutionStep>(
    untrack(() => (adoptedRefreshLockRev ? 'review' : 'configure')),
  );
  let configTool = $state<ConfigureTool>('conditions');
  let showIpaDrawer = $state(false);

  // Visual state synchronized losslessly from session-lived `ruleDsl` + `ruleVowels` (`3B02`).
  let config = $state<VisualRuleConfig>({
    ...RULE_PRESETS[0].config,
    vowels: [...RULE_PRESETS[0].config.vowels],
  });
  let activePresetId = $state<RulePreset['id'] | null>(null);
  let rawDslInput = $state('');
  let visualModeLocked = $state(false);
  let pendingSwitchToVisual = $state(false);

  const matchedNaturalClass = $derived(
    NATURAL_CLASS_RULES.find(
      (nc) => nc.rule.trim().replace(/\s+/g, ' ') === ruleDsl.trim().replace(/\s+/g, ' '),
    ) ?? null,
  );
  const matchedLiterature = $derived(
    extraPrimaries.find(
      (p) => p.rule.trim().replace(/\s+/g, ' ') === ruleDsl.trim().replace(/\s+/g, ' '),
    ) ?? null,
  );
  const selectedRule = $derived(
    matchedNaturalClass?.id ?? activePresetId ?? matchedLiterature?.id,
  );

  // Project-synced segment chips & vowel class options
  const projectVowelChoices = $derived.by(() => {
    const seen = new Set<string>();
    const out: string[] = [];
    for (const v of [
      ...(projectPhonology?.vowels ?? []),
      ...ruleVowels,
      ...COMMON_VOWELS,
    ]) {
      if (v && !seen.has(v)) {
        seen.add(v);
        out.push(v);
      }
    }
    return out;
  });

  const projectSegmentChips = $derived.by(() => {
    const seen = new Set<string>();
    const out: string[] = [];
    for (const s of [
      ...(projectPhonology?.consonants ?? []),
      ...(projectPhonology?.vowels ?? []),
      ...COMMON_CONSONANTS,
    ]) {
      if (s && !seen.has(s)) {
        seen.add(s);
        out.push(s);
      }
    }
    return out;
  });

  let showTechDetails = $state(false);
  let activeField = $state<'target' | 'replacement'>('target');
  let targetSelection = { start: null as number | null, end: null as number | null };
  let replacementSelection = { start: null as number | null, end: null as number | null };
  const imeGuard = createImeGuard();
  const evalScheduler = createDebouncedEvalScheduler(150);

  let extraPronCanon = $state(false);
  let showApaTutorial = $state(false);

  const showingTrial = $derived(
    activeStep === 'configure' && configTool === 'trial' && !adoptedRefreshLockRev,
  );

  let projectReport = $state<ProjectEvolutionReport | null>(null);
  let evalLoading = $state(false);
  let apaReport = $state<ApaSandboxReport | null>(null);
  let ruleError = $state<string | null>(null);
  let showCanonDetails = $state(false);
  let canonAckBinding = $state<CanonAckBinding | null>(null);

  const attributionSummary = $derived(summarizeAttribution(projectReport?.rows ?? []));

  // Strictly reset Canon acknowledgment whenever `projectReport.reportId` changes (`3BR07`)!
  $effect(() => {
    const activeReportId = projectReport?.reportId ?? null;
    const curBinding = untrack(() => canonAckBinding);
    if (!activeReportId || curBinding?.reportId !== activeReportId) {
      canonAckBinding = null;
    }
  });

  // If adopt refresh lock appears, ensure user sees Step 3 immediately
  $effect(() => {
    if (adoptedRefreshLockRev) {
      activeStep = 'review';
    }
  });

  const flaggedCanonDetails = $derived(
    (projectReport?.canonDetails ?? []).filter(
      (d) => d.status === 'deviation' || d.status === 'unknown',
    ),
  );
  const requiredCanonAckIds = $derived(collectRequiredCanonAckIds(projectReport));
  const canonAckCheckedForCurrentReport = $derived(
    Boolean(
      projectReport?.reportId &&
        canonAckBinding &&
        canonAckBinding.reportId === projectReport.reportId &&
        requiredCanonAckIds.length > 0 &&
        requiredCanonAckIds.every((id) => canonAckBinding!.acknowledgedIds.includes(id)),
    ),
  );

  function toggleCanonAckForCurrentReport(checked: boolean) {
    const repId = projectReport?.reportId ?? null;
    if (!checked || !repId || requiredCanonAckIds.length === 0) {
      canonAckBinding = null;
      return;
    }
    canonAckBinding = {
      reportId: repId,
      acknowledgedIds: [...requiredCanonAckIds],
    };
  }

  // Sync visual controls whenever session rule draft changes (including tab re-entry!).
  $effect(() => {
    const dsl = ruleDsl;
    const vowels = [...ruleVowels];
    rawDslInput = dsl;
    const parsed = parseVisualFromDsl(dsl, vowels);
    visualModeLocked = parsed.visualModeLocked;
    activePresetId = parsed.matchedPresetId;
    if (!parsed.visualModeLocked) {
      pendingSwitchToVisual = false;
      const prevConfig = untrack(() => config);
      const keepLeftLit =
        prevConfig.leftKind === 'literal' &&
        parsed.config.leftKind === 'any' &&
        !prevConfig.leftLiteral.trim();
      const keepRightLit =
        prevConfig.rightKind === 'literal' &&
        parsed.config.rightKind === 'any' &&
        !prevConfig.rightLiteral.trim();
      config = {
        ...parsed.config,
        leftKind: keepLeftLit ? 'literal' : parsed.config.leftKind,
        leftLiteral: keepLeftLit ? '' : parsed.config.leftLiteral,
        rightKind: keepRightLit ? 'literal' : parsed.config.rightKind,
        rightLiteral: keepRightLit ? '' : parsed.config.rightLiteral,
        vowels,
      };
    } else {
      untrack(() => {
        config.vowels = vowels;
      });
    }
  });

  const visualFieldErrors = $derived(visualModeLocked ? [] : validateVisualConfig(config));
  const effectiveRuleError = $derived(
    visualFieldErrors.length > 0
      ? formatRuleDetail(locale, visualFieldErrors[0])
      : formatRuleDetail(locale, ruleError),
  );

  const candidateAligned = $derived(
    isDraftAlignedWithCandidate(
      { ruleSource: ruleDsl, vowels: ruleVowels, paused: rulePaused },
      tempCandidate,
    ),
  );
  const candidateDiverged = $derived(Boolean(tempCandidate && !candidateAligned));
  const plainRuleSummary = $derived(
    matchedNaturalClass
      ? `${locale === 'zh-CN' ? matchedNaturalClass.nameZh : matchedNaturalClass.nameEn} (${matchedNaturalClass.example})`
      : describeRulePlain(locale, ruleDsl, ruleVowels, rulePaused),
  );
  const adoptCheck = $derived(
    evaluateAdoptEligibility({
      currentRevision,
      draft: { ruleSource: ruleDsl, vowels: ruleVowels, paused: rulePaused },
      tempCandidate,
      evalLoading,
      ruleError: effectiveRuleError,
      canonAck: canonAckBinding,
      report: projectReport,
    }),
  );
  const canAdoptReviewedCandidate = $derived(adoptCheck.allowed);

  const actionOptions = $derived([
    { value: 'replace', label: copy.actions.replace },
    { value: 'delete', label: copy.actions.delete },
    { value: 'insert', label: copy.actions.insert },
    { value: 'coalesce', label: copy.actions.coalesce },
    { value: 'duplicate', label: copy.actions.duplicate },
  ]);

  const leftContextOptions = $derived([
    { value: 'any', label: copy.contexts.any },
    { value: 'word_start', label: copy.contexts.word_start },
    { value: 'vowel', label: copy.contexts.vowel },
    { value: 'literal', label: copy.contexts.literal },
  ]);

  const rightContextOptions = $derived([
    { value: 'any', label: copy.contexts.any },
    { value: 'word_end', label: copy.contexts.word_end },
    { value: 'vowel', label: copy.contexts.vowel },
    { value: 'literal', label: copy.contexts.literal },
  ]);

  function emitDraft(nextDsl: string, nextVowels: string[], nextPaused: boolean) {
    onDraftChange({
      ruleSource: nextDsl,
      vowels: [...nextVowels],
      paused: nextPaused,
    });
  }

  function preferredProjectVowels(fallback: readonly string[]): string[] {
    if (projectPhonology?.vowels && projectPhonology.vowels.length > 0) {
      return [...projectPhonology.vowels];
    }
    return fallback.length > 0 ? [...fallback] : ['a', 'e', 'i', 'o', 'u'];
  }

  function syncDslFromControls(forceUnlock = false) {
    if (visualModeLocked && !forceUnlock) return;
    pendingSwitchToVisual = false;
    const built = buildDslFromVisual(config);
    emitDraft(built, config.vowels, rulePaused);
  }

  function applyPreset(preset: RulePreset) {
    activePresetId = null;
    activePresetId = preset.id;
    const nextVowels =
      preset.config.leftKind === 'vowel' || preset.config.rightKind === 'vowel'
        ? preferredProjectVowels(preset.config.vowels)
        : [...preset.config.vowels];
    config = {
      ...preset.config,
      vowels: nextVowels,
    };
    emitDraft(buildDslFromVisual(config), nextVowels, rulePaused);
    if (configTool === 'text') configTool = 'conditions';
  }

  function setAction(next: string) {
    if (visualModeLocked) return;
    activePresetId = null;
    config.action = next as RuleAction;
    if (config.action === 'delete') {
      config.replacement = '';
    } else if (config.action === 'insert') {
      config.target = '';
    } else if (config.action === 'duplicate' && config.target.trim()) {
      config.replacement = `${config.target.trim()} ${config.target.trim()}`;
    }
    syncDslFromControls();
  }

  function toggleVowel(v: string) {
    activePresetId = null;
    let nextVowels: string[];
    if (ruleVowels.includes(v)) {
      if (ruleVowels.length <= 1) return;
      nextVowels = ruleVowels.filter((x) => x !== v);
    } else {
      nextVowels = [...ruleVowels, v];
    }
    config.vowels = nextVowels;
    emitDraft(ruleDsl, nextVowels, rulePaused);
  }

  function trackFieldSelection(field: 'target' | 'replacement', event: Event) {
    activeField = field;
    const el = event.currentTarget as HTMLInputElement | null;
    if (!el) return;
    const nextSel = { start: el.selectionStart, end: el.selectionEnd };
    if (field === 'target') {
      targetSelection = nextSel;
    } else {
      replacementSelection = nextSel;
    }
  }

  function insertSegmentChip(seg: string) {
    if (visualModeLocked || imeGuard.isComposing()) return;
    activePresetId = null;
    let targetInputId: string | null = null;
    let nextCursor = 0;

    if (activeField === 'target' && config.action !== 'insert') {
      const res = insertSegmentAtSelection(
        config.target,
        seg,
        targetSelection.start,
        targetSelection.end,
      );
      config.target = res.value;
      targetSelection = { start: res.nextCursor, end: res.nextCursor };
      targetInputId = 'rule-target';
      nextCursor = res.nextCursor;
    } else if (config.action !== 'delete') {
      const res = insertSegmentAtSelection(
        config.replacement,
        seg,
        replacementSelection.start,
        replacementSelection.end,
      );
      config.replacement = res.value;
      replacementSelection = { start: res.nextCursor, end: res.nextCursor };
      targetInputId = 'rule-result';
      nextCursor = res.nextCursor;
    }
    syncDslFromControls();
    if (targetInputId && typeof document !== 'undefined') {
      queueMicrotask(() => {
        const el = document.getElementById(targetInputId!) as HTMLInputElement | null;
        if (el) {
          el.focus();
          el.setSelectionRange(nextCursor, nextCursor);
        }
      });
    }
  }

  function stageAndOpenReview() {
    onStartTempB(ruleDsl, ruleDsl, [...ruleVowels], rulePaused);
    activeStep = 'review';
  }

  function formatIpa(segments: string[]): string {
    return `/${segments.join('')}/`;
  }

  function describeStep(step: StepResult | null): string {
    if (!step) return copy.sandboxUnchanged;
    if (step.changedInputIndices.length > 0) {
      return interpolate(copy.sandboxChangedAt, {
        indices: step.changedInputIndices.map((i) => i + 1).join(', '),
      });
    }
    if (step.correspondences.some((c) => c.kind === 'epenthetic')) {
      return copy.correspondence.epenthetic;
    }
    if (step.nonMatchReason) {
      return copy.nonMatch[step.nonMatchReason];
    }
    return copy.sandboxUnchanged;
  }

  // Live pure zero-IO project Formal A vs Candidate B evaluation with 150ms debounce (`P02`)
  let evalCounter = 0;
  let lastEvalProjectKey = '';
  $effect(() => {
    const currentDsl = ruleDsl;
    const currentVowels = [...ruleVowels];
    const currentPauseB = rulePaused;
    const currentExtraPron = extraPronCanon;
    const wantApaTutorial = showApaTutorial;
    const _rev = currentRevision;
    const _proj = projectId;
    const _candId = tempCandidate?.id ?? null;
    const _candDigest = tempCandidate?.digest ?? null;
    const projectKey = `${_proj}|${_rev}|${_candId ?? ''}|${_candDigest ?? ''}`;
    const immediate = projectKey !== lastEvalProjectKey;
    lastEvalProjectKey = projectKey;

    const seq = ++evalCounter;
    evalLoading = true;
    projectReport = null;
    ruleError = null;
    apaReport = null;

    const runEval = async () => {
      try {
        const nextProject = await ipc.evaluateProjectEvolution({
          ruleSource: currentDsl,
          vowels: currentVowels,
          paused: currentPauseB,
        });
        if (seq !== evalCounter) return;
        projectReport = nextProject;
        ruleError = nextProject.candidateBError ?? null;

        if (nextProject.isApaDemo && wantApaTutorial) {
          try {
            const sandbox = await ipc.evaluateApaSandbox(
              currentDsl,
              currentVowels,
              currentPauseB,
              currentExtraPron,
            );
            if (seq === evalCounter) {
              apaReport = sandbox;
            }
          } catch {
            if (seq === evalCounter) apaReport = null;
          }
        } else {
          apaReport = null;
        }
      } catch (err) {
        if (seq !== evalCounter) return;
        ruleError = isDiagnostic(err) ? formatDiagnostic(locale, err) : String(err);
      } finally {
        if (seq === evalCounter) {
          evalLoading = false;
        }
      }
    };

    if (immediate) {
      evalScheduler.cancel();
      void runEval();
    } else {
      evalScheduler.schedule(() => {
        void runEval();
      });
    }

    return () => {
      evalScheduler.cancel();
    };
  });
</script>

<div class="rules-page">
  <header class="page-header">
    <h1 class="serif-title">{copy.navRules}</h1>
    <nav class="process-stepper" aria-label={copy.navRules}>
      <button
        type="button"
        class={['step-tab', activeStep === 'configure' && 'active']}
        aria-current={activeStep === 'configure' ? 'step' : undefined}
        onclick={() => (activeStep = 'configure')}
      >
        <span class="step-num">1</span>
        <span>{locale === 'zh-CN' ? '选定与配置' : 'Configure Rule'}</span>
        {#if effectiveRuleError}
          <span class="step-dot danger" aria-label={copy.candidateBlockedError}></span>
        {/if}
      </button>
      <span class="step-arrow" aria-hidden="true">→</span>
      <button
        type="button"
        class={['step-tab', activeStep === 'results' && 'active']}
        aria-current={activeStep === 'results' ? 'step' : undefined}
        onclick={() => (activeStep = 'results')}
      >
        <span class="step-num">2</span>
        <span>{locale === 'zh-CN' ? '词库演化对照' : 'Compare Lexicon'}</span>
        {#if projectReport && !effectiveRuleError && !evalLoading}
          <span class="step-count">{projectReport.changedAVsB}</span>
        {/if}
      </button>
      <span class="step-arrow" aria-hidden="true">→</span>
      <button
        type="button"
        class={['step-tab', activeStep === 'review' && 'active']}
        aria-current={activeStep === 'review' ? 'step' : undefined}
        onclick={() => (activeStep = 'review')}
      >
        <span class="step-num">3</span>
        <span>{locale === 'zh-CN' ? '核对与采纳' : 'Review & Adopt'}</span>
        {#if candidateDiverged || (projectReport?.canonDeviationCount ?? 0) > 0}
          <span class="step-dot warn"></span>
        {:else if tempCandidate}
          <span class="step-dot ok"></span>
        {/if}
      </button>
    </nav>
  </header>

  {#if activeStep === 'configure'}
    <section class="step-shell configure-step">
      <div class="rule-toolbar">
        <div class="rule-picker-wrap">
          <span class="toolbar-label">{copy.presetsLabel}</span>
          <RulePicker
            {locale}
            selectedId={selectedRule}
            disabled={false}
            onpick={(choice) => {
              if (choice.preset) {
                applyPreset(choice.preset);
              } else {
                const nextVowels = choice.usesVowelClass
                  ? preferredProjectVowels(ruleVowels)
                  : ruleVowels;
                emitDraft(choice.rule, nextVowels, rulePaused);
                if (choice.tier === 'natural_class') {
                  configTool = 'conditions';
                }
              }
            }}
          />
        </div>

        <div class="dsl-actions">
          <label class="pause-toggle-row">
            <input
              type="checkbox"
              checked={rulePaused}
              onchange={() => emitDraft(ruleDsl, ruleVowels, !rulePaused)}
            />
            {copy.sandboxTempBToggle}
          </label>
          {#if draftStatus.state === 'error'}
            <Button variant="danger" size="sm" onclick={onRetryDraftSave}>
              {copy.autosaveRetryBtn}
            </Button>
          {/if}
          {#if hasRecoverableDraft}
            <Button variant="ghost" size="sm" onclick={onRecoverPreRevertDraft}>
              {copy.candidateRecoverDraftBtn}
            </Button>
          {/if}
          <span
            class={[
              'autosave-hint',
              draftStatus.state === 'error' && 'autosave-error',
              draftStatus.state === 'saving' && 'autosave-saving',
            ]}
          >
            {#if draftStatus.state === 'saving'}
              {copy.autosaveSaving}
            {:else if draftStatus.state === 'dirty'}
              {copy.autosaveDirty}
            {:else if draftStatus.state === 'error'}
              {copy.autosaveError}
            {:else}
              {copy.autosaveIdle}
            {/if}
          </span>
          <Button variant="ghost" size="sm" onclick={onSaveDraftNow}>
            {copy.wizardSaveDraftBtn}
          </Button>
        </div>
      </div>

      <div class="tool-strip">
        <div class="editor-tools" role="tablist" aria-label={copy.presetsLabel}>
          <button
            type="button"
            role="tab"
            aria-selected={configTool === 'conditions'}
            onclick={() => (configTool = 'conditions')}
          >
            {copy.refinePreset}
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={configTool === 'trial'}
            disabled={Boolean(adoptedRefreshLockRev)}
            onclick={() => (configTool = 'trial')}
          >
            {copy.probabilityOptions}
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={configTool === 'text'}
            onclick={() => (configTool = 'text')}
          >
            {copy.wizardAdvancedToggle}
          </button>
        </div>
      </div>

      <div class="step-scroll-body">
        {#if configTool === 'conditions'}
          {#if visualModeLocked}
            <div class="natural-class-card">
              <div class="nc-head">
                <div>
                  <h2 class="nc-title">
                    {matchedNaturalClass
                      ? locale === 'zh-CN'
                        ? matchedNaturalClass.nameZh
                        : matchedNaturalClass.nameEn
                      : locale === 'zh-CN'
                        ? '自然类 / 平行系列规则'
                        : 'Natural-class / Parallel series rule'}
                  </h2>
                  <code class="nc-dsl ipa-text">{ruleDsl}</code>
                </div>
                <Button variant="secondary" size="sm" onclick={() => (configTool = 'text')}>
                  {locale === 'zh-CN' ? '编辑规则文本' : 'Edit DSL text'}
                </Button>
              </div>
              {#if matchedNaturalClass}
                <p class="nc-note">
                  {locale === 'zh-CN' ? matchedNaturalClass.noteZh : matchedNaturalClass.noteEn}
                </p>
              {:else if matchedLiterature}
                <p class="nc-note">
                  {locale === 'zh-CN'
                    ? `${matchedLiterature.source} · ${matchedLiterature.noteZh}`
                    : `${matchedLiterature.source} · ${matchedLiterature.noteEn}`}
                </p>
              {:else}
                <p class="nc-note">{copy.draftAdvancedOnlyNote}</p>
              {/if}

              <div class="step-block">
                <div class="step-label">
                  {locale === 'zh-CN'
                    ? '元音类 V 成员（自动包含当前项目元音库）'
                    : 'Vowel class V members (synced with project inventory)'}
                </div>
                <div class="vowel-chips">
                  {#each projectVowelChoices as v}
                    <ChipToggle
                      label={v}
                      ipa
                      checked={ruleVowels.includes(v)}
                      onclick={() => toggleVowel(v)}
                    />
                  {/each}
                </div>
              </div>
            </div>
          {:else}
            {#if matchedLiterature}
              <div class="lit-info-banner">
                <span>
                  {locale === 'zh-CN'
                    ? `文献案例（${matchedLiterature.source}）：${matchedLiterature.noteZh}`
                    : `Literature case (${matchedLiterature.source}): ${matchedLiterature.noteEn}`}
                </span>
                <Button variant="tinted" size="sm" onclick={() => (configTool = 'trial')}>
                  {locale === 'zh-CN' ? '打开概率与伴随试演' : 'Open companion trial'}
                </Button>
              </div>
            {/if}

            <div class="conditions-grid">
              <div class="cond-col">
                <div class="step-block">
                  <div class="step-label">{copy.wizardStepAction}</div>
                  <SegmentedControl
                    options={actionOptions}
                    value={config.action}
                    ariaLabel={copy.wizardStepAction}
                    onchange={setAction}
                  />
                </div>

                <div class="step-block">
                  <div class="step-label">{copy.wizardStepEnv}</div>
                  <div class="env-grid">
                    <div class="env-col">
                      <span class="mini-label">{copy.wizardLeftEnv}</span>
                      <div class="env-select-row">
                        <select
                          class="select-control"
                          value={config.leftKind}
                          onchange={(e) => {
                            activePresetId = null;
                            config.leftKind = (e.currentTarget as HTMLSelectElement).value as ContextKind;
                            syncDslFromControls();
                          }}
                        >
                          {#each leftContextOptions as opt}
                            <option value={opt.value}>{opt.label}</option>
                          {/each}
                        </select>
                        {#if config.leftKind === 'literal'}
                          <input
                            type="text"
                            class="literal-input ipa-text"
                            bind:value={config.leftLiteral}
                            placeholder={copy.wizardLiteralPlaceholder}
                            oninput={() => {
                              activePresetId = null;
                              syncDslFromControls();
                            }}
                          />
                        {/if}
                      </div>
                    </div>

                    <div class="env-slot" aria-hidden="true">_</div>

                    <div class="env-col">
                      <span class="mini-label">{copy.wizardRightEnv}</span>
                      <div class="env-select-row">
                        <select
                          class="select-control"
                          value={config.rightKind}
                          onchange={(e) => {
                            activePresetId = null;
                            config.rightKind = (e.currentTarget as HTMLSelectElement).value as ContextKind;
                            syncDslFromControls();
                          }}
                        >
                          {#each rightContextOptions as opt}
                            <option value={opt.value}>{opt.label}</option>
                          {/each}
                        </select>
                        {#if config.rightKind === 'literal'}
                          <input
                            type="text"
                            class="literal-input ipa-text"
                            bind:value={config.rightLiteral}
                            placeholder={copy.wizardLiteralPlaceholder}
                            oninput={() => {
                              activePresetId = null;
                              syncDslFromControls();
                            }}
                          />
                        {/if}
                      </div>
                    </div>
                  </div>
                </div>
              </div>

              <div class="cond-col">
                <div class="step-block">
                  <div class="step-label-row">
                    <span class="step-label">{copy.wizardStepSegments}</span>
                    {#if ipaCatalog.length > 0 && projectPhonology}
                      <button
                        type="button"
                        class="inline-picker-toggle"
                        onclick={() => (showIpaDrawer = !showIpaDrawer)}
                      >
                        {showIpaDrawer
                          ? locale === 'zh-CN'
                            ? '收起完整 IPA 盘'
                            : 'Hide full IPA picker'
                          : locale === 'zh-CN'
                            ? '展开完整 IPA 盘'
                            : 'Full IPA picker'}
                      </button>
                    {/if}
                  </div>
                  <div class="seg-inputs">
                    {#if config.action !== 'insert'}
                      <div class="seg-field">
                        <TextInput
                          id="rule-target"
                          label={copy.wizardTargetLabel}
                          bind:value={config.target}
                          ipa
                          onfocus={(e) => trackFieldSelection('target', e)}
                          onselect={(e) => trackFieldSelection('target', e)}
                          onkeyup={(e) => trackFieldSelection('target', e)}
                          onclick={(e) => trackFieldSelection('target', e)}
                          oncompositionstart={imeGuard.onCompositionStart}
                          oncompositionend={imeGuard.onCompositionEnd}
                          oninput={() => {
                            activePresetId = null;
                            syncDslFromControls();
                          }}
                        />
                      </div>
                    {/if}
                    <div class="arrow-glyph" aria-hidden="true">→</div>
                    {#if config.action !== 'delete'}
                      <div class="seg-field">
                        <TextInput
                          id="rule-result"
                          label={copy.wizardResultLabel}
                          bind:value={config.replacement}
                          ipa
                          onfocus={(e) => trackFieldSelection('replacement', e)}
                          onselect={(e) => trackFieldSelection('replacement', e)}
                          onkeyup={(e) => trackFieldSelection('replacement', e)}
                          onclick={(e) => trackFieldSelection('replacement', e)}
                          oncompositionstart={imeGuard.onCompositionStart}
                          oncompositionend={imeGuard.onCompositionEnd}
                          oninput={() => {
                            activePresetId = null;
                            syncDslFromControls();
                          }}
                        />
                      </div>
                    {:else}
                      <div class="zero-pill ipa-text">∅ (0)</div>
                    {/if}
                  </div>

                  <div class="ipa-palette" aria-label="IPA segment picker">
                    {#each projectSegmentChips as seg}
                      <button
                        type="button"
                        class="ipa-chip ipa-text"
                        onclick={() => insertSegmentChip(seg)}
                      >
                        {seg}
                      </button>
                    {/each}
                  </div>
                </div>

                <div class="step-block">
                  <div class="step-label">
                    {locale === 'zh-CN'
                      ? '元音类 V 成员（含项目音系）'
                      : 'Vowel class V members (project synced)'}
                  </div>
                  <div class="vowel-chips">
                    {#each projectVowelChoices as v}
                      <ChipToggle
                        label={v}
                        ipa
                        checked={ruleVowels.includes(v)}
                        onclick={() => toggleVowel(v)}
                      />
                    {/each}
                  </div>
                </div>
              </div>
            </div>

            {#if showIpaDrawer && ipaCatalog.length > 0 && projectPhonology}
              <IpaReferencePicker
                {locale}
                catalog={ipaCatalog}
                phonology={projectPhonology}
                onInsert={insertSegmentChip}
              />
            {/if}
          {/if}
        {:else if configTool === 'text'}
          <div class="advanced-box">
            <TextInput
              id="raw-dsl-input"
              label={copy.wizardRawDslLabel}
              bind:value={rawDslInput}
              mono
              oninput={() => emitDraft(rawDslInput, ruleVowels, rulePaused)}
            />
            <div class="step-block">
              <div class="step-label">
                {locale === 'zh-CN' ? '元音类 V 成员' : 'Vowel class V members'}
              </div>
              <div class="vowel-chips">
                {#each projectVowelChoices as v}
                  <ChipToggle
                    label={v}
                    ipa
                    checked={ruleVowels.includes(v)}
                    onclick={() => toggleVowel(v)}
                  />
                {/each}
              </div>
            </div>
            {#if visualModeLocked}
              <div class="advanced-actions">
                {#if !pendingSwitchToVisual}
                  <Button variant="tinted" size="sm" onclick={() => (pendingSwitchToVisual = true)}>
                    {copy.wizardSwitchToSimpleBtn}
                  </Button>
                {:else}
                  <div class="switch-confirm-box" role="alert">
                    <div class="switch-confirm-title">{copy.wizardSwitchConfirmTitle}</div>
                    <div class="switch-confirm-diff">
                      <span>{copy.wizardSwitchConfirmFrom}: <code>{ruleDsl}</code></span>
                      <span>{copy.wizardSwitchConfirmTo}: <code>{buildDslFromVisual(config)}</code></span>
                    </div>
                    <div class="switch-confirm-btns">
                      <Button variant="ghost" size="sm" onclick={() => (pendingSwitchToVisual = false)}>
                        {copy.wizardSwitchConfirmCancel}
                      </Button>
                      <Button variant="danger" size="sm" onclick={() => syncDslFromControls(true)}>
                        {copy.wizardSwitchConfirmApply}
                      </Button>
                    </div>
                  </div>
                {/if}
              </div>
            {:else}
              <div class="advanced-actions">
                <Button variant="tinted" size="sm" onclick={() => syncDslFromControls()}>
                  {copy.wizardApplyVisualBtn}
                </Button>
              </div>
            {/if}
          </div>
        {/if}

        {#if showingTrial && effectiveRuleError}
          <div class="error-strip" role="alert">
            <StatusBadge tone="danger" label={`${copy.projectResults} · ${effectiveRuleError}`} />
          </div>
        {/if}
        {#key JSON.stringify([projectId, ruleDsl, ruleVowels, rulePaused])}
          <RuleProbability
            {locale}
            expanded={showingTrial}
            currentRule={ruleDsl}
            vowels={ruleVowels}
            blocked={visualModeLocked || visualFieldErrors.length > 0 || rulePaused || config.action === 'insert'}
          />
        {/key}

        {#if effectiveRuleError && !showingTrial}
          <div class="error-strip" role="alert">
            <StatusBadge tone="danger" label={effectiveRuleError} />
          </div>
        {/if}
      </div>

      <footer class="step-footer-bar">
        <div class="footer-summary">
          <span class="plain-summary-txt">{plainRuleSummary}</span>
          {#if evalLoading}
            <StatusBadge tone="compare" label={copy.candidateComputing} />
          {:else if effectiveRuleError}
            <StatusBadge tone="danger" label={copy.candidateBlockedError} />
          {:else if projectReport}
            <StatusBadge
              tone={projectReport.changedAVsB > 0 ? 'compare' : 'muted'}
              label={
                attributionSummary.replacedRuleDiff > 0
                  ? locale === 'zh-CN'
                    ? `预计变化 ${projectReport.changedAVsB} 词（直接命中 ${attributionSummary.directHitDiff} · 替换旧规则 ${attributionSummary.replacedRuleDiff}）`
                    : `${projectReport.changedAVsB} changed (${attributionSummary.directHitDiff} direct · ${attributionSummary.replacedRuleDiff} replaced)`
                  : interpolate(copy.projectChanged, { n: projectReport.changedAVsB })
              }
            />
          {/if}
        </div>
        <Button variant="primary" size="md" onclick={() => (activeStep = 'results')}>
          {locale === 'zh-CN' ? '下一步：查看词库演化 →' : 'Next: Compare Lexicon →'}
        </Button>
      </footer>
    </section>
  {:else if activeStep === 'results'}
    <section class="step-shell results-step">
      <div class="results-top-strip">
        <div class="results-strip-left">
          <button type="button" class="inline-back-link" onclick={() => (activeStep = 'configure')}>
            ← {locale === 'zh-CN' ? '调整规则' : 'Edit rule'}
          </button>
          <span class="strip-divider">·</span>
          <span class="strip-rule-plain">{plainRuleSummary}</span>
          <code class="strip-dsl">{ruleDsl}</code>
        </div>
        <div class="results-strip-right">
          {#if projectReport?.isApaDemo}
            <Button variant="ghost" size="sm" onclick={() => (showApaTutorial = !showApaTutorial)}>
              {showApaTutorial ? copy.evoApaTutorialHide : copy.evoApaTutorialToggle}
            </Button>
          {/if}
          {#if evalLoading}
            <StatusBadge tone="compare" label={copy.candidateComputing} />
          {:else if candidateDiverged}
            <StatusBadge tone="warn" label={copy.candidateStale} />
          {:else if tempCandidate}
            <StatusBadge tone="ok" label={copy.candidateReviewTitle} />
          {/if}
        </div>
      </div>

      {#if projectReport?.isApaDemo && showApaTutorial && apaReport}
        <section class="sandbox-card">
          <div class="card-header">
            <div class="sandbox-toggles">
              <ChipToggle
                label={copy.sandboxExtraPronToggle}
                checked={extraPronCanon}
                onclick={() => (extraPronCanon = !extraPronCanon)}
              />
            </div>
          </div>
          <div class="table-wrap">
            <table class="studio-table">
              <thead>
                <tr>
                  <th>{copy.sandboxColEntry}</th>
                  <th>{copy.sandboxColUnderlying}</th>
                  <th>{copy.sandboxColFormalA}</th>
                  <th>{copy.sandboxColTempB}</th>
                  <th>{copy.sandboxColExplain}</th>
                </tr>
              </thead>
              <tbody>
                {#each apaReport.entries as entry}
                  <tr>
                    <td>
                      <strong>
                        {entry.caseId === 'apa_ancient_word'
                          ? copy.sandboxCaseAncient
                          : copy.sandboxCasePerson}
                      </strong>
                      <div class="sub-tag">⟨{entry.spelling}⟩</div>
                    </td>
                    <td class="ipa-text muted-ipa">{formatIpa(entry.underlyingIpa)}</td>
                    <td class="ipa-text">
                      <span class="seg-stream">
                        /{#each entry.formalAIpa as seg, idx}<span
                            class={['seg-unit', entry.changedIndicesA.includes(idx) && 'seg-changed']}
                            >{seg}</span
                          >{/each}/
                      </span>
                    </td>
                    <td class="ipa-text">
                      <span class={['variant-b-pill', entry.differsBetweenAAndB && 'differs']}>
                        {formatIpa(entry.tempBIpa)}
                      </span>
                    </td>
                    <td class="explain-cell">
                      {entry.anchorKind === 'after_rule'
                        ? copy.nonMatch.skipped_by_historical_anchor
                        : describeStep(entry.stepA)}
                    </td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
          <div class="sub-panel">
            <h3 class="sub-heading">{copy.sandboxCanonTitle}</h3>
            <div class="canon-grid">
              {#each apaReport.cityCanonChecks as chk}
                <div class="canon-row">
                  <div class="canon-meta">
                    <span class="canon-attr">
                      {chk.attribute === 'spelling'
                        ? copy.sandboxCanonSpelling
                        : copy.sandboxCanonPron}
                    </span>
                    <span class="ipa-text canon-val">
                      {chk.expected.kind === 'spelling'
                        ? `⟨${chk.expected.value}⟩`
                        : formatIpa(chk.expected.value)}
                    </span>
                    {#if chk.actual}
                      <span class="canon-arrow">vs</span>
                      <span class="ipa-text">
                        {chk.actual.kind === 'spelling'
                          ? `⟨${chk.actual.value}⟩`
                          : formatIpa(chk.actual.value)}
                      </span>
                    {/if}
                  </div>
                  <StatusBadge
                    tone={chk.status === 'pass'
                      ? 'ok'
                      : chk.status === 'deviation'
                        ? 'warn'
                        : 'compare'}
                    label={copy.canonStatus[chk.status]}
                  />
                </div>
              {/each}
            </div>
          </div>
        </section>
      {/if}

      <EvolutionDiffTable
        {locale}
        report={effectiveRuleError ? null : projectReport}
        loading={evalLoading}
        error={effectiveRuleError}
        bind:activeFilter={evoFilter}
        bind:expandedLexemeId={evoExpandedLexemeId}
        bind:page={evoPage}
        bind:pageSize={evoPageSize}
        {onJumpToLexeme}
        {onGoToForge}
        {onGoToLexicon}
      />

      <footer class="step-footer-bar">
        <Button variant="ghost" size="md" onclick={() => (activeStep = 'configure')}>
          ← {locale === 'zh-CN' ? '返回调整规则' : 'Back to rule'}
        </Button>
        <div class="footer-right-actions">
          {#if !tempCandidate}
            <Button
              variant="primary"
              size="md"
              disabled={evalLoading || !projectReport || Boolean(effectiveRuleError)}
              onclick={stageAndOpenReview}
            >
              {locale === 'zh-CN' ? '暂存为临时候选 B 并核对 →' : 'Stage as Candidate B & Review →'}
            </Button>
          {:else if candidateDiverged}
            <Button
              variant="primary"
              size="md"
              disabled={evalLoading || !projectReport || Boolean(effectiveRuleError)}
              onclick={stageAndOpenReview}
            >
              {copy.candidateUpdateAndReviewBtn} →
            </Button>
          {:else}
            <Button variant="primary" size="md" onclick={() => (activeStep = 'review')}>
              {locale === 'zh-CN' ? '下一步：核对与正式采纳 →' : 'Next: Review & Adopt →'}
            </Button>
          {/if}
        </div>
      </footer>
    </section>
  {:else}
    <!-- Step 3: Dedicated Review & Formal Adoption (`3BR01`, `3BR02`, `3BR07`) -->
    <section class="step-shell review-step">
      <div class="step-scroll-body">
        <section class={['review-card', candidateDiverged && 'review-diverged']} aria-label={copy.candidateReviewTitle}>
          {#if adoptedRefreshLockRev}
            <div class="candidate-bar">
              <StatusBadge
                tone="warn"
                label={interpolate(copy.adoptRefreshFailedBanner, {
                  rev: adoptedRefreshLockRev.slice(0, 12),
                })}
              />
              <Button variant="primary" size="sm" onclick={() => onRetryAdoptRefresh?.()}>
                {copy.adoptRetryRefreshBtn}
              </Button>
            </div>
          {:else}
            <div class="review-head">
              <div class="review-title-block">
                <div class="result-heading" aria-live="polite">
                  <h2>{copy.candidateReviewTitle}</h2>
                  {#if projectReport && !effectiveRuleError && !evalLoading}
                    <strong>{interpolate(copy.projectChanged, { n: projectReport.changedAVsB })}</strong>
                  {/if}
                </div>
                <div class="review-title-row">
                  <span>
                    {tempCandidate
                      ? candidateDiverged
                        ? copy.candidateStale
                        : copy.candidateReviewTitle
                      : copy.candidateDraftOnlyTitle}
                  </span>
                  {#if evalLoading}
                    <StatusBadge tone="compare" label={copy.candidateComputing} />
                  {:else if projectReport?.v3AdoptionPlan?.kind === 'single_step_trial_only'}
                    <StatusBadge tone="warn" label={copy.candidateV3TrialOnlyBadge} />
                  {:else if ruleError || projectReport?.homophonyBaselineIncomplete}
                    <StatusBadge tone="danger" label={copy.candidateBlockedError} />
                  {:else if candidateDiverged}
                    <StatusBadge tone="warn" label={copy.candidateStale} />
                  {:else if tempCandidate}
                    <StatusBadge tone="ok" label={copy.autosaveIdle} />
                  {/if}
                </div>
                <p class="review-plain-line">{plainRuleSummary}</p>
                {#if projectReport?.v3AdoptionPlan?.kind === 'single_step_trial_only'}
                  <p class="review-diverge-note" role="status">{copy.candidateV3TrialOnlyNotice}</p>
                {/if}
                {#if candidateDiverged && tempCandidate}
                  <p
                    class="review-diverge-note"
                    title={interpolate(copy.candidateDivergedBanner, {
                      rule: ruleDsl,
                      staged: tempCandidate.ruleSource,
                    })}
                  >
                    {interpolate(copy.candidateDivergedBanner, {
                      rule: ruleDsl,
                      staged: tempCandidate.ruleSource,
                    })}
                  </p>
                {/if}
                {#if projectReport && projectReport.activeTotal > 0}
                  <div class="impact-metrics-row">
                    <span class="impact-pill">
                      {interpolate(copy.evoImpactCheckedSummary, {
                        checked:
                          projectReport.homophonyEvaluatedCount ??
                          projectReport.changedAVsB + projectReport.unchangedAVsB,
                        total: projectReport.activeTotal,
                      })}
                    </span>
                    {#if attributionSummary.totalDiff > 0}
                      <span class="impact-pill">
                        {locale === 'zh-CN'
                          ? `直接命中 ${attributionSummary.directHitDiff} · 替换旧规则 ${attributionSummary.replacedRuleDiff}`
                          : `Direct hits ${attributionSummary.directHitDiff} · Replaced rule ${attributionSummary.replacedRuleDiff}`}
                      </span>
                    {/if}
                    {#if (projectReport.missingIpaAnyCount ?? projectReport.missingIpaCount) > 0}
                      <span class="impact-pill muted">
                        {interpolate(copy.evoImpactMissingIpaNote, {
                          n: projectReport.missingIpaAnyCount ?? projectReport.missingIpaCount,
                        })}
                      </span>
                    {/if}
                    {#if (projectReport.canonDeviationCount ?? 0) > 0}
                      <StatusBadge
                        tone="danger"
                        label={interpolate(copy.evoImpactCanonDeviations, {
                          n: projectReport.canonDeviationCount ?? 0,
                        })}
                      />
                    {/if}
                    {#if (projectReport.canonUnknownCount ?? 0) > 0}
                      <StatusBadge
                        tone="warn"
                        label={interpolate(copy.evoImpactCanonUnknown, {
                          n: projectReport.canonUnknownCount ?? 0,
                        })}
                      />
                    {/if}
                    {#if (projectReport.watchedAlertCount ?? 0) > 0}
                      <StatusBadge
                        tone="compare"
                        label={interpolate(copy.evoImpactWatchedAlerts, {
                          n: projectReport.watchedAlertCount ?? 0,
                        })}
                      />
                    {/if}
                    {#if (projectReport.newHomophonyPairCount ?? 0) > 0}
                      <StatusBadge
                        tone="compare"
                        label={interpolate(copy.evoImpactNewHomophony, {
                          n: projectReport.newHomophonyPairCount ?? 0,
                        })}
                      />
                    {/if}
                    {#if (projectReport.needsAnchorReviewCount ?? 0) > 0}
                      <StatusBadge
                        tone="danger"
                        label={interpolate(copy.evoImpactAnchorAlerts, {
                          n: projectReport.needsAnchorReviewCount ?? 0,
                        })}
                      />
                    {/if}
                  </div>
                {/if}
                <div class="review-tech-row">
                  <button
                    type="button"
                    class="tech-toggle-btn"
                    onclick={() => (showTechDetails = !showTechDetails)}
                  >
                    {showTechDetails ? copy.candidateTechDetailsHide : copy.candidateTechDetailsToggle}
                  </button>
                  {#if showTechDetails}
                    <div class="tech-meta">
                      <code>DSL: {ruleDsl}</code>
                      <code>V: {ruleVowels.join(', ')}</code>
                      {#if tempCandidate}
                        <code>B: {tempCandidate.id.slice(0, 12)} · {tempCandidate.digest.slice(0, 10)}</code>
                        <code>Base: {tempCandidate.baseRevision.slice(0, 12)}</code>
                      {/if}
                    </div>
                  {/if}
                </div>
              </div>

              <div class="candidate-actions">
                {#if !tempCandidate}
                  <Button
                    variant="primary"
                    size="md"
                    disabled={evalLoading || !projectReport || Boolean(effectiveRuleError)}
                    onclick={() => onStartTempB(ruleDsl, ruleDsl, [...ruleVowels], rulePaused)}
                  >
                    {copy.candidateStartBtn}
                  </Button>
                {:else if candidateDiverged}
                  <Button variant="ghost" size="md" onclick={onRevertToStagedB}>
                    {copy.candidateRevertToStagedBtn}
                  </Button>
                  <Button variant="ghost" size="md" onclick={onDiscardTempB}>
                    {copy.candidateDiscardBtn}
                  </Button>
                  <Button
                    variant="primary"
                    size="md"
                    disabled={evalLoading || !projectReport || Boolean(effectiveRuleError)}
                    onclick={() => onStartTempB(ruleDsl, ruleDsl, [...ruleVowels], rulePaused)}
                  >
                    {copy.candidateUpdateAndReviewBtn}
                  </Button>
                {:else}
                  <Button variant="ghost" size="md" onclick={onDiscardTempB}>
                    {copy.candidateDiscardBtn}
                  </Button>
                  <Button
                    variant="primary"
                    size="md"
                    disabled={!canAdoptReviewedCandidate}
                    onclick={() =>
                      tempCandidate &&
                      onAdoptTempB(
                        tempCandidate.id,
                        tempCandidate.digest,
                        projectReport?.reportId ?? null,
                        canonAckBinding?.reportId === projectReport?.reportId
                          ? canonAckBinding?.acknowledgedIds ?? []
                          : [],
                      )}
                  >
                    {copy.candidateAdoptBtn}
                  </Button>
                {/if}
              </div>
            </div>

            {#if requiredCanonAckIds.length > 0 && projectReport}
              <div class="canon-review-strip" role="region" aria-label={copy.evoImpactCanonDeviations}>
                <div class="canon-strip-top">
                  <button
                    type="button"
                    class="tech-toggle-btn canon-toggle-btn"
                    onclick={() => (showCanonDetails = !showCanonDetails)}
                  >
                    {showCanonDetails
                      ? copy.canonDetailsHide
                      : interpolate(copy.canonDetailsToggle, { n: requiredCanonAckIds.length })}
                  </button>
                  {#if tempCandidate && !candidateDiverged && projectReport.reportId}
                    <label class="canon-ack-check">
                      <input
                        type="checkbox"
                        checked={canonAckCheckedForCurrentReport}
                        onchange={(e) =>
                          toggleCanonAckForCurrentReport((e.currentTarget as HTMLInputElement).checked)}
                      />
                      <span>
                        {interpolate(copy.canonAckCheckboxLabel, { n: requiredCanonAckIds.length })}
                      </span>
                    </label>
                  {/if}
                </div>
                {#if showCanonDetails && flaggedCanonDetails.length > 0}
                  <ul class="canon-detail-list">
                    {#each flaggedCanonDetails as d (d.constraintId)}
                      <li class="canon-detail-item">
                        <strong>{d.surface || d.occurrenceId}</strong>
                        <span class="canon-meta-tag">
                          {d.attribute === 'spelling'
                            ? copy.canonAttrSpelling
                            : copy.canonAttrPronunciation}
                        </span>
                        {#if d.blockPosition !== null}
                          <span class="canon-meta-tag">
                            {interpolate(copy.canonBlockLoc, { n: d.blockPosition + 1 })}
                          </span>
                        {/if}
                        <span class="canon-expected-actual ipa-text">
                          {interpolate(copy.canonExpectedActual, {
                            expected: d.attribute === 'pronunciation' ? `/${d.expected}/` : `⟨${d.expected}⟩`,
                            actual: d.actual
                              ? d.attribute === 'pronunciation'
                                ? `/${d.actual}/`
                                : `⟨${d.actual}⟩`
                              : copy.canonActualMissing,
                          })}
                        </span>
                      </li>
                    {/each}
                  </ul>
                {/if}
              </div>
            {/if}
          {/if}
        </section>
      </div>

      <footer class="step-footer-bar">
        <div class="footer-right-actions">
          <Button variant="ghost" size="md" onclick={() => (activeStep = 'results')}>
            ← {locale === 'zh-CN' ? '返回词库对照' : 'Back to comparison'}
          </Button>
          <Button variant="ghost" size="md" onclick={() => (activeStep = 'configure')}>
            {locale === 'zh-CN' ? '返回调整规则' : 'Edit rule'}
          </Button>
        </div>
      </footer>
    </section>
  {/if}
</div>

<style>
  .rules-page {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 12px;
    width: 100%;
  }

  .page-header {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
    padding-bottom: 10px;
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .page-header h1 {
    margin: 0;
    font-size: 20px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .process-stepper {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .step-tab {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 32px;
    padding: 0 12px;
    border-radius: var(--radius-pill);
    border: 1px solid var(--hairline-strong);
    background: var(--surface-elevated);
    color: var(--ink-secondary);
    font-family: var(--font-ui);
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition: background-color var(--dur-micro) ease, border-color var(--dur-micro) ease, color var(--dur-micro) ease;
  }

  .step-tab:hover {
    border-color: var(--brand-border);
    color: var(--brand-ink);
  }

  .step-tab.active {
    background: var(--brand-wash);
    border-color: var(--brand-ink);
    color: var(--brand-ink);
    font-weight: 600;
  }

  .step-num {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    display: inline-grid;
    place-items: center;
    font-size: 11px;
    font-weight: 600;
    background: var(--surface-mat);
    color: var(--ink-secondary);
  }

  .step-tab.active .step-num {
    background: var(--brand-fill);
    color: var(--brand-fill-ink);
  }

  .step-count {
    font-family: var(--font-mono);
    font-size: 11px;
    padding: 0 6px;
    border-radius: var(--radius-pill);
    background: var(--surface-mat);
    color: var(--ink-primary);
  }

  .step-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }

  .step-dot.warn {
    background: var(--status-warn);
  }

  .step-dot.danger {
    background: var(--status-danger);
  }

  .step-dot.ok {
    background: var(--status-ok);
  }

  .step-arrow {
    color: var(--ink-muted);
    font-size: 12px;
    user-select: none;
  }

  .step-shell {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .step-scroll-body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding-right: 4px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .step-footer-bar {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
    padding-top: 10px;
    border-top: 1px solid var(--hairline-subtle);
    background: var(--surface-elevated);
  }

  .footer-summary {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
    min-width: 0;
  }

  .plain-summary-txt {
    font-size: 13px;
    color: var(--ink-secondary);
  }

  .footer-right-actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .rule-toolbar {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px 16px;
    flex-wrap: wrap;
  }

  .rule-picker-wrap {
    flex: 1;
    min-width: 280px;
    max-width: 560px;
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .toolbar-label {
    flex-shrink: 0;
    font-size: 13px;
    font-weight: 600;
    color: var(--ink-secondary);
  }

  .dsl-actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .pause-toggle-row {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 12.5px;
    color: var(--ink-secondary);
    cursor: pointer;
  }

  .pause-toggle-row input {
    accent-color: var(--brand-fill);
    margin: 0;
  }

  .autosave-hint {
    font-size: 12px;
    color: var(--ink-muted);
  }

  .autosave-saving {
    color: var(--track-compare);
  }

  .autosave-error {
    color: var(--status-danger);
    font-weight: 600;
  }

  .tool-strip {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .editor-tools {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 18px;
    align-items: center;
  }

  .editor-tools button {
    border: 0;
    border-bottom: 2px solid transparent;
    background: none;
    font: 500 13px var(--font-ui);
    color: var(--ink-secondary);
    min-height: 34px;
    cursor: pointer;
    padding: 4px 0;
  }

  .editor-tools button:disabled {
    cursor: not-allowed;
    color: var(--ink-muted);
  }

  .editor-tools button:hover:not(:disabled),
  .editor-tools button[aria-selected='true'] {
    color: var(--brand-ink);
    border-bottom-color: var(--brand-ink);
    font-weight: 600;
  }

  .natural-class-card {
    padding: 14px 16px;
    border-radius: var(--radius-md);
    border: 1px solid var(--brand-border);
    background: var(--surface-canvas);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .nc-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }

  .nc-title {
    margin: 0 0 4px;
    font-family: var(--font-serif);
    font-size: 16px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .nc-dsl {
    display: inline-block;
    padding: 2px 8px;
    border-radius: var(--radius-sm);
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    color: var(--brand-ink);
    font-size: 14px;
  }

  .nc-note {
    margin: 0;
    font-size: 13px;
    color: var(--ink-secondary);
    line-height: 1.55;
  }

  .lit-info-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
    padding: 10px 14px;
    border-radius: var(--radius-md);
    background: var(--surface-canvas);
    border: 1px solid var(--hairline-strong);
    font-size: 12.5px;
    color: var(--ink-secondary);
  }

  .conditions-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 18px 28px;
    align-items: start;
  }

  @container canvas (max-width: 820px) {
    .conditions-grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }

  .cond-col {
    display: flex;
    flex-direction: column;
    gap: 16px;
    min-width: 0;
  }

  .step-block {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .step-label-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .step-label {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--ink-secondary);
  }

  .inline-picker-toggle {
    border: 0;
    background: transparent;
    padding: 0;
    color: var(--brand-ink);
    font: 500 12px var(--font-ui);
    cursor: pointer;
  }

  .inline-picker-toggle:hover {
    text-decoration: underline;
  }

  .seg-inputs {
    display: flex;
    align-items: flex-end;
    gap: 10px;
  }

  .seg-field {
    flex: 1;
    min-width: 0;
  }

  .arrow-glyph {
    height: var(--h-control-md);
    display: grid;
    place-items: center;
    font-size: 16px;
    font-weight: 600;
    color: var(--brand-ink);
  }

  .zero-pill {
    flex: 1;
    height: var(--h-control-md);
    padding: 0 14px;
    border-radius: var(--radius-sm);
    border: 1px dashed var(--hairline-strong);
    background: var(--surface-subtle);
    color: var(--ink-muted);
    display: grid;
    place-items: center;
  }

  .ipa-palette {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }

  .ipa-chip {
    min-width: 30px;
    height: 28px;
    padding: 0 8px;
    border-radius: 5px;
    border: 1px solid var(--hairline-subtle);
    background: var(--surface-canvas);
    color: var(--ink-primary);
    font-size: 13.5px;
    cursor: pointer;
    transition: var(--control-transition);
  }

  .ipa-chip:hover {
    border-color: var(--brand-ink);
    background: var(--brand-wash);
    color: var(--brand-ink);
  }

  .env-grid {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
    gap: 10px;
    align-items: end;
  }

  .env-col {
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 0;
  }

  .mini-label {
    font-size: 11.5px;
    color: var(--ink-muted);
  }

  .env-select-row {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .select-control,
  .literal-input {
    width: 100%;
    height: var(--h-control-md);
    padding: 0 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--hairline-strong);
    background: var(--surface-elevated);
    color: var(--ink-primary);
    font-family: var(--font-ui);
    font-size: 13px;
    box-shadow: var(--shadow-xs);
  }

  .env-slot {
    height: var(--h-control-md);
    min-width: 24px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-family: var(--font-mono);
    font-size: 16px;
    font-weight: 700;
    color: var(--brand-accent);
    background: var(--brand-wash);
    border-radius: var(--radius-sm);
  }

  .vowel-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 7px;
  }

  .advanced-box {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: 680px;
  }

  .advanced-actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .switch-confirm-box {
    width: 100%;
    padding: 10px 12px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--warn-border, var(--brand-border));
    background: var(--surface-subtle);
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12px;
  }

  .switch-confirm-title {
    font-weight: 600;
    color: var(--ink-primary);
  }

  .switch-confirm-diff {
    display: flex;
    flex-direction: column;
    gap: 2px;
    color: var(--ink-secondary);
  }

  .switch-confirm-diff code {
    font-family: var(--font-mono);
    color: var(--brand-ink);
  }

  .switch-confirm-btns {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 2px;
  }

  .error-strip {
    display: flex;
    align-items: center;
  }

  .results-top-strip {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
    padding: 8px 12px;
    border-radius: var(--radius-sm);
    background: var(--surface-canvas);
    border: 1px solid var(--hairline-subtle);
    font-size: 12.5px;
  }

  .results-strip-left,
  .results-strip-right {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .inline-back-link {
    border: 0;
    background: transparent;
    padding: 0;
    color: var(--brand-ink);
    font: 500 12.5px var(--font-ui);
    cursor: pointer;
  }

  .inline-back-link:hover {
    text-decoration: underline;
  }

  .strip-divider {
    color: var(--ink-muted);
  }

  .strip-rule-plain {
    color: var(--ink-primary);
    font-weight: 500;
  }

  .strip-dsl {
    font-family: var(--font-mono);
    font-size: 12px;
    padding: 1px 6px;
    border-radius: var(--radius-sm);
    background: var(--surface-elevated);
    color: var(--brand-ink);
  }

  .review-card {
    padding: 16px 18px;
    border-radius: var(--radius-md);
    border: 1px solid var(--hairline-strong);
    background: var(--surface-canvas);
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .review-card.review-diverged {
    border-color: var(--status-warn);
    background: var(--status-warn-bg);
  }

  .review-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
    flex-wrap: wrap;
  }

  .review-title-block {
    flex: 1;
    min-width: 260px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .result-heading {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 10px;
  }

  .result-heading h2 {
    margin: 0;
    font: 600 18px/1.3 var(--font-serif);
    color: var(--ink-primary);
  }

  .result-heading strong {
    font-size: 14px;
    color: var(--brand-ink);
  }

  .review-title-row {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
    font-size: 13px;
    color: var(--ink-secondary);
  }

  .review-plain-line {
    margin: 0;
    font-size: 13.5px;
    color: var(--ink-primary);
  }

  .review-diverge-note {
    margin: 0;
    font-size: 12.5px;
    color: var(--ink-primary);
    padding: 7px 10px;
    border-radius: var(--radius-sm);
    background: color-mix(in srgb, var(--status-warn) 12%, transparent);
  }

  .impact-metrics-row {
    display: flex;
    align-items: center;
    gap: 7px;
    flex-wrap: wrap;
  }

  .impact-pill {
    font-size: 12px;
    padding: 2px 9px;
    border-radius: var(--radius-pill);
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    color: var(--ink-primary);
  }

  .impact-pill.muted {
    color: var(--ink-muted);
  }

  .review-tech-row {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .tech-toggle-btn {
    align-self: flex-start;
    border: 0;
    background: transparent;
    padding: 0;
    font: 500 12px var(--font-ui);
    color: var(--ink-secondary);
    cursor: pointer;
  }

  .tech-toggle-btn:hover {
    color: var(--brand-ink);
    text-decoration: underline;
  }

  .tech-meta {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    font-size: 11.5px;
    color: var(--ink-secondary);
  }

  .tech-meta code {
    padding: 2px 6px;
    border-radius: var(--radius-sm);
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
  }

  .candidate-actions,
  .candidate-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .canon-review-strip {
    padding-top: 10px;
    border-top: 1px solid var(--hairline-subtle);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .canon-strip-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .canon-ack-check {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 12.5px;
    color: var(--ink-primary);
    cursor: pointer;
  }

  .canon-ack-check input {
    accent-color: var(--brand-fill);
    margin: 0;
  }

  .canon-detail-list {
    margin: 0;
    padding-left: 18px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12.5px;
  }

  .canon-detail-item {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .canon-meta-tag {
    font-size: 11.5px;
    padding: 1px 6px;
    border-radius: var(--radius-pill);
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    color: var(--ink-secondary);
  }

  .sandbox-card {
    padding: 12px 14px;
    border-radius: var(--radius-md);
    border: 1px solid var(--hairline-subtle);
    background: var(--surface-canvas);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .studio-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }

  .studio-table th,
  .studio-table td {
    padding: 6px 10px;
    border-bottom: 1px solid var(--hairline-subtle);
    text-align: left;
  }

  .sub-tag,
  .muted-ipa,
  .explain-cell {
    font-size: 12px;
    color: var(--ink-muted);
  }

  .seg-changed {
    color: var(--brand-ink);
    font-weight: 600;
    border-bottom: 2px solid var(--brand-accent);
  }

  .variant-b-pill.differs {
    color: var(--track-compare);
    font-weight: 600;
  }

  .sub-heading {
    margin: 0 0 6px;
    font-size: 13px;
    font-weight: 600;
  }

  .canon-grid {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .canon-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    font-size: 12.5px;
  }

  .canon-meta {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .configure-step :global(.segmented) {
    flex-wrap: wrap;
    height: auto;
  }
</style>
