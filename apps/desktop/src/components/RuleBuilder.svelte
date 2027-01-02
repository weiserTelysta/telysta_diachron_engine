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

  type PanelTab = 'config' | 'review';

  interface Props {
    locale: UiLocale;
    projectId: string;
    sessionToken?: number;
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
    evoAutoFit?: boolean;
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
    sessionToken = 0,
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
    evoAutoFit = $bindable(true),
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

  // Figma / Linear workbench state: full-height main diff table + fixed-width collapsible right panel
  let panelTab = $state<PanelTab>(untrack(() => (adoptedRefreshLockRev ? 'review' : 'config')));
  let panelOpenWide = $state(true);
  let narrowDrawerOpen = $state(false);
  let isCompactCanvas = $state(false);
  let showTrial = $state(false);
  let showRawDsl = $state(false);
  let showIpaDrawer = $state(false);

  $effect(() => {
    if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') return;
    // Dock side-by-side at >= 1180px window (~960px+ canvas); use clean overlay drawer on narrower windows
    const mq = window.matchMedia('(max-width: 1179px)');
    const sync = () => {
      isCompactCanvas = mq.matches;
    };
    sync();
    mq.addEventListener('change', sync);
    return () => mq.removeEventListener('change', sync);
  });

  const panelVisible = $derived(isCompactCanvas ? narrowDrawerOpen : panelOpenWide);
  const showingTrial = $derived(showTrial && !adoptedRefreshLockRev);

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

  $effect(() => {
    if (adoptedRefreshLockRev) {
      panelTab = 'review';
      showTrial = false;
      if (isCompactCanvas) narrowDrawerOpen = true;
      else panelOpenWide = true;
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
      ? `${locale === 'zh-CN' ? matchedNaturalClass.nameZh : matchedNaturalClass.nameEn}`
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
  const trialBlocked = $derived(
    visualModeLocked || visualFieldErrors.length > 0 || rulePaused || config.action === 'insert',
  );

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

  function togglePanel() {
    if (isCompactCanvas) narrowDrawerOpen = !narrowDrawerOpen;
    else panelOpenWide = !panelOpenWide;
  }

  function openPanelTo(tab: PanelTab) {
    panelTab = tab;
    if (isCompactCanvas) narrowDrawerOpen = true;
    else panelOpenWide = true;
  }

  function stageAndReview() {
    onStartTempB(ruleDsl, ruleDsl, [...ruleVowels], rulePaused);
    openPanelTo('review');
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

<div class="evolve-workbench">
  <!-- Full-Height Main Pane: Lexicon Comparison Table (or Full-Width Probability Trial) -->
  <div class="evolve-main">
    <header class="evolve-header">
      <div class="header-left">
        <h1 class="serif-title">{copy.navRules}</h1>
        <span class="active-rule-pill" title={ruleDsl}>
          <span class="pill-name">{plainRuleSummary}</span>
          <code class="pill-dsl">{ruleDsl}</code>
        </span>
        {#if evalLoading}
          <StatusBadge tone="compare" label={copy.candidateComputing} />
        {:else if effectiveRuleError}
          <StatusBadge tone="danger" label={copy.candidateBlockedError} />
        {:else if projectReport}
          <StatusBadge
            tone={projectReport.changedAVsB > 0 ? 'compare' : 'muted'}
            label={interpolate(copy.projectChanged, { n: projectReport.changedAVsB })}
          />
        {/if}
      </div>

      <div class="header-actions">
        {#if showingTrial}
          <Button variant="tinted" size="sm" onclick={() => (showTrial = false)}>
            ← {copy.returnToProject}
          </Button>
        {:else}
          <Button
            variant="ghost"
            size="sm"
            disabled={trialBlocked || Boolean(adoptedRefreshLockRev)}
            title={trialBlocked
              ? locale === 'zh-CN'
                ? '概率试演暂仅支持非插入的单音/连续音段规则'
                : 'Companion trials currently require a non-insertion, non-parallel rule'
              : copy.probabilityOptions}
            onclick={() => (showTrial = true)}
          >
            {copy.probabilityOptions}
          </Button>
          {#if projectReport?.isApaDemo}
            <Button variant="ghost" size="sm" onclick={() => (showApaTutorial = !showApaTutorial)}>
              {showApaTutorial ? copy.evoApaTutorialHide : copy.evoApaTutorialToggle}
            </Button>
          {/if}
          <Button
            variant={panelVisible ? 'secondary' : 'tinted'}
            size="sm"
            onclick={togglePanel}
          >
            {panelVisible
              ? locale === 'zh-CN'
                ? '收起规则栏'
                : 'Hide inspector'
              : locale === 'zh-CN'
                ? '调整规则'
                : 'Edit rule'}
          </Button>
        {/if}
      </div>
    </header>

    <!-- Keep RuleProbability mounted across diff-table toggles so 1-8 rounds & samples persist (`N05`) -->
    <div class="trial-full-body" hidden={!showingTrial} inert={!showingTrial}>
      {#if showingTrial && effectiveRuleError}
        <div class="error-strip" role="alert">
          <StatusBadge tone="danger" label={`${copy.projectResults} · ${effectiveRuleError}`} />
        </div>
      {/if}
      {#key JSON.stringify([projectId, sessionToken, ruleDsl.trim(), [...ruleVowels].sort(), rulePaused])}
        <RuleProbability
          {locale}
          expanded={showingTrial}
          currentRule={ruleDsl}
          vowels={ruleVowels}
          blocked={trialBlocked}
        />
      {/key}
    </div>

    <div class="diff-canvas-wrap" hidden={showingTrial} inert={showingTrial}>
      {#if projectReport?.isApaDemo && showApaTutorial && apaReport}
        <section class="sandbox-card">
          <div class="card-header">
            <ChipToggle
              label={copy.sandboxExtraPronToggle}
              checked={extraPronCanon}
              onclick={() => (extraPronCanon = !extraPronCanon)}
            />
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
                      /{#each entry.formalAIpa as seg, idx}<span
                          class={['seg-unit', entry.changedIndicesA.includes(idx) && 'seg-changed']}
                          >{seg}</span
                        >{/each}/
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
        bind:autoFitPageSize={evoAutoFit}
        {onJumpToLexeme}
        {onGoToForge}
        {onGoToLexicon}
      />
    </div>
  </div>

  <!-- Fixed-Width Collapsible Right Rule & Review Inspector (Overlay Drawer on < 1180px) -->
  {#if panelVisible && !showingTrial}
    {#if isCompactCanvas}
      <div
        class="panel-backdrop"
        role="presentation"
        onclick={() => (narrowDrawerOpen = false)}
      ></div>
    {/if}

    <aside
      class={['rule-panel', isCompactCanvas && 'drawer-mode']}
      aria-label={copy.presetsLabel}
    >
      <div class="panel-top">
        <div class="panel-tabs" role="tablist">
          <button
            type="button"
            role="tab"
            class={['panel-tab', panelTab === 'config' && 'active']}
            aria-selected={panelTab === 'config'}
            onclick={() => (panelTab = 'config')}
          >
            {locale === 'zh-CN' ? '规则配置' : 'Rule'}
            {#if effectiveRuleError}
              <span class="tab-dot danger"></span>
            {/if}
          </button>
          <button
            type="button"
            role="tab"
            class={['panel-tab', panelTab === 'review' && 'active']}
            aria-selected={panelTab === 'review'}
            onclick={() => (panelTab = 'review')}
          >
            {locale === 'zh-CN' ? '核对采纳' : 'Review'}
            {#if candidateDiverged || (projectReport?.canonDeviationCount ?? 0) > 0}
              <span class="tab-dot warn"></span>
            {:else if tempCandidate}
              <span class="tab-dot ok"></span>
            {/if}
          </button>
        </div>
        <button
          type="button"
          class="panel-close"
          aria-label={copy.narrowHideRuleBtn}
          onclick={togglePanel}
        >
          ×
        </button>
      </div>

      {#if panelTab === 'config'}
        <div class="panel-picker-head">
          <span class="field-heading">{copy.presetsLabel}</span>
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
              }
            }}
          />
          <div class="draft-meta-row">
            <label class="pause-check">
              <input
                type="checkbox"
                checked={rulePaused}
                onchange={() => emitDraft(ruleDsl, ruleVowels, !rulePaused)}
              />
              <span>{copy.sandboxTempBToggle}</span>
            </label>
            <div class="draft-meta-right">
              {#if draftStatus.state === 'error'}
                <Button variant="danger" size="sm" onclick={onRetryDraftSave}>
                  {copy.autosaveRetryBtn}
                </Button>
              {:else}
                <span class={['autosave-hint', draftStatus.state === 'saving' && 'saving']}>
                  {draftStatus.state === 'saving'
                    ? copy.autosaveSaving
                    : draftStatus.state === 'dirty'
                      ? copy.autosaveDirty
                      : copy.autosaveIdle}
                </span>
              {/if}
              <button type="button" class="text-link-btn" onclick={onSaveDraftNow}>
                {copy.wizardSaveDraftBtn}
              </button>
            </div>
          </div>
        </div>

        <div class="panel-scroll">
          {#if hasRecoverableDraft}
            <div class="inline-notice">
              <Button variant="ghost" size="sm" onclick={onRecoverPreRevertDraft}>
                {copy.candidateRecoverDraftBtn}
              </Button>
            </div>
          {/if}

          {#if visualModeLocked}
            <div class="nc-card">
              <div class="nc-card-title">
                {matchedNaturalClass
                  ? locale === 'zh-CN'
                    ? matchedNaturalClass.nameZh
                    : matchedNaturalClass.nameEn
                  : locale === 'zh-CN'
                    ? '自然类 / 平行系列规则'
                    : 'Natural-class / Parallel rule'}
              </div>
              <code class="nc-code ipa-text">{ruleDsl}</code>
              <p class="nc-desc">
                {#if matchedNaturalClass}
                  {locale === 'zh-CN' ? matchedNaturalClass.noteZh : matchedNaturalClass.noteEn}
                {:else if matchedLiterature}
                  {locale === 'zh-CN'
                    ? `${matchedLiterature.source} · ${matchedLiterature.noteZh}`
                    : `${matchedLiterature.source} · ${matchedLiterature.noteEn}`}
                {:else}
                  {copy.draftAdvancedOnlyNote}
                {/if}
              </p>
            </div>
          {:else}
            {#if matchedLiterature}
              <div class="lit-card">
                <p class="nc-desc">
                  {locale === 'zh-CN'
                    ? `${matchedLiterature.source} · ${matchedLiterature.noteZh}`
                    : `${matchedLiterature.source} · ${matchedLiterature.noteEn}`}
                </p>
                <Button variant="tinted" size="sm" onclick={() => (showTrial = true)}>
                  {locale === 'zh-CN' ? '进入概率与伴随试演' : 'Open companion trial'}
                </Button>
              </div>
            {/if}

            <div class="prop-group">
              <div class="field-heading">{copy.wizardStepAction}</div>
              <SegmentedControl
                options={actionOptions}
                value={config.action}
                ariaLabel={copy.wizardStepAction}
                onchange={setAction}
              />
            </div>

            <div class="prop-group">
              <div class="field-heading-row">
                <span class="field-heading">
                  {locale === 'zh-CN' ? '2. 目标与变化结果' : '2. Target & output'}
                </span>
                {#if ipaCatalog.length > 0 && projectPhonology}
                  <button
                    type="button"
                    class="text-link-btn"
                    onclick={() => (showIpaDrawer = !showIpaDrawer)}
                  >
                    {showIpaDrawer
                      ? locale === 'zh-CN'
                        ? '收起 IPA 盘'
                        : 'Hide IPA'
                      : locale === 'zh-CN'
                        ? 'IPA 音标盘'
                        : 'IPA picker'}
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

              {#if showIpaDrawer && ipaCatalog.length > 0 && projectPhonology}
                <IpaReferencePicker
                  {locale}
                  catalog={ipaCatalog}
                  phonology={projectPhonology}
                  onInsert={insertSegmentChip}
                />
              {/if}
            </div>

            <!-- Strictly top-aligned environment grid: opening literal input NEVER shifts the opposite side! -->
            <div class="prop-group">
              <div class="field-heading">{copy.wizardStepEnv}</div>
              <div class="env-grid">
                <div class="env-col">
                  <span class="mini-label">{copy.wizardLeftEnv}</span>
                  <select
                    class="select-control"
                    aria-label={copy.wizardLeftEnv}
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
                      aria-label={`${copy.wizardLeftEnv} IPA`}
                      bind:value={config.leftLiteral}
                      placeholder={copy.wizardLiteralPlaceholder}
                      oninput={() => {
                        activePresetId = null;
                        syncDslFromControls();
                      }}
                    />
                  {/if}
                </div>

                <div class="env-mid" aria-hidden="true">
                  <span class="mini-label">&nbsp;</span>
                  <span class="env-slot-badge">_</span>
                </div>

                <div class="env-col">
                  <span class="mini-label">{copy.wizardRightEnv}</span>
                  <select
                    class="select-control"
                    aria-label={copy.wizardRightEnv}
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
                      aria-label={`${copy.wizardRightEnv} IPA`}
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
          {/if}

          <div class="prop-group">
            <div class="field-heading">
              {locale === 'zh-CN' ? '元音类 V 成员（含项目音系）' : 'Vowel class V (project synced)'}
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

          <!-- Collapsible Raw DSL Text Editor -->
          <div class="prop-group dsl-disclosure">
            <button
              type="button"
              class="disclosure-toggle"
              aria-expanded={showRawDsl}
              onclick={() => (showRawDsl = !showRawDsl)}
            >
              <span>{showRawDsl ? '▾' : '▸'} {copy.wizardAdvancedToggle}</span>
            </button>
            {#if showRawDsl}
              <div class="advanced-box">
                <TextInput
                  id="raw-dsl-input"
                  label={copy.wizardRawDslLabel}
                  bind:value={rawDslInput}
                  mono
                  oninput={() => emitDraft(rawDslInput, ruleVowels, rulePaused)}
                />
                {#if visualModeLocked}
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
                {/if}
              </div>
            {/if}
          </div>

          {#if effectiveRuleError}
            <div class="error-strip" role="alert">
              <StatusBadge tone="danger" label={effectiveRuleError} />
            </div>
          {/if}
        </div>

        <footer class="panel-footer">
          {#if !tempCandidate}
            <Button
              variant="primary"
              size="md"
              fullWidth
              disabled={evalLoading || !projectReport || Boolean(effectiveRuleError)}
              onclick={stageAndReview}
            >
              {copy.candidateStartBtn}
            </Button>
          {:else if candidateDiverged}
            <Button
              variant="primary"
              size="md"
              fullWidth
              disabled={evalLoading || !projectReport || Boolean(effectiveRuleError)}
              onclick={stageAndReview}
            >
              {copy.candidateUpdateAndReviewBtn}
            </Button>
          {:else}
            <Button variant="primary" size="md" fullWidth onclick={() => (panelTab = 'review')}>
              {locale === 'zh-CN' ? '前往核对与正式采纳 →' : 'Go to Review & Adopt →'}
            </Button>
          {/if}
        </footer>
      {:else}
        <!-- Right Panel Tab 2: Candidate Review & Formal Adoption (`3BR01`, `3BR02`, `3BR07`) -->
        <div class="panel-scroll">
          {#if adoptedRefreshLockRev}
            <div class="review-box warn">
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
            <div class={['review-box', candidateDiverged && 'warn']}>
              <div class="review-status-row">
                <strong>
                  {tempCandidate
                    ? candidateDiverged
                      ? copy.candidateStale
                      : copy.candidateReviewTitle
                    : copy.candidateDraftOnlyTitle}
                </strong>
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

              <p class="review-plain">{plainRuleSummary}</p>

              {#if projectReport?.v3AdoptionPlan?.kind === 'single_step_trial_only'}
                <p class="review-alert-text" role="status">{copy.candidateV3TrialOnlyNotice}</p>
              {/if}

              {#if candidateDiverged && tempCandidate}
                <p class="review-alert-text">
                  {interpolate(copy.candidateDivergedBanner, {
                    rule: ruleDsl,
                    staged: tempCandidate.ruleSource,
                  })}
                </p>
              {/if}

              {#if projectReport && projectReport.activeTotal > 0}
                <div class="impact-chips">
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
                        : `Direct ${attributionSummary.directHitDiff} · Replaced ${attributionSummary.replacedRuleDiff}`}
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

              {#if requiredCanonAckIds.length > 0 && projectReport}
                <div class="canon-review-strip" role="region" aria-label={copy.evoImpactCanonDeviations}>
                  <button
                    type="button"
                    class="text-link-btn"
                    onclick={() => (showCanonDetails = !showCanonDetails)}
                  >
                    {showCanonDetails
                      ? copy.canonDetailsHide
                      : interpolate(copy.canonDetailsToggle, { n: requiredCanonAckIds.length })}
                  </button>
                  {#if showCanonDetails && flaggedCanonDetails.length > 0}
                    <ul class="canon-detail-list">
                      {#each flaggedCanonDetails as d (d.constraintId)}
                        <li>
                          <strong>{d.surface || d.occurrenceId}</strong>
                          <span class="canon-meta">
                            {d.attribute === 'spelling'
                              ? copy.canonAttrSpelling
                              : copy.canonAttrPronunciation}
                          </span>
                          <span class="ipa-text">
                            {interpolate(copy.canonExpectedActual, {
                              expected:
                                d.attribute === 'pronunciation'
                                  ? `/${d.expected}/`
                                  : `⟨${d.expected}⟩`,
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
              {/if}

              <div class="tech-section">
                <button
                  type="button"
                  class="text-link-btn"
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
          {/if}
        </div>

        {#if !adoptedRefreshLockRev}
          <footer class="panel-footer review-footer">
            {#if !tempCandidate}
              <Button
                variant="primary"
                size="md"
                fullWidth
                disabled={evalLoading || !projectReport || Boolean(effectiveRuleError)}
                onclick={() => onStartTempB(ruleDsl, ruleDsl, [...ruleVowels], rulePaused)}
              >
                {copy.candidateStartBtn}
              </Button>
            {:else if candidateDiverged}
              <Button
                variant="primary"
                size="md"
                fullWidth
                disabled={evalLoading || !projectReport || Boolean(effectiveRuleError)}
                onclick={() => onStartTempB(ruleDsl, ruleDsl, [...ruleVowels], rulePaused)}
              >
                {copy.candidateUpdateAndReviewBtn}
              </Button>
              <div class="footer-sub-row">
                <Button variant="ghost" size="sm" onclick={onRevertToStagedB}>
                  {copy.candidateRevertToStagedBtn}
                </Button>
                <Button variant="ghost" size="sm" onclick={onDiscardTempB}>
                  {copy.candidateDiscardBtn}
                </Button>
              </div>
            {:else}
              <Button
                variant="primary"
                size="md"
                fullWidth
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
              <div class="footer-sub-row">
                <Button variant="ghost" size="sm" onclick={() => (panelTab = 'config')}>
                  ← {locale === 'zh-CN' ? '调整规则' : 'Edit rule'}
                </Button>
                <Button variant="ghost" size="sm" onclick={onDiscardTempB}>
                  {copy.candidateDiscardBtn}
                </Button>
              </div>
            {/if}
          </footer>
        {/if}
      {/if}
    </aside>
  {/if}
</div>

<style>
  .evolve-workbench {
    flex: 1;
    min-height: 0;
    min-width: 0;
    display: flex;
    gap: 18px;
    position: relative;
  }

  .evolve-main {
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .evolve-header {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
    padding-bottom: 10px;
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .header-left,
  .header-actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
    min-width: 0;
  }

  .evolve-header h1 {
    margin: 0;
    font-size: 20px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .active-rule-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    max-width: min(440px, 100%);
    padding: 3px 9px;
    border-radius: var(--radius-pill);
    background: var(--surface-canvas);
    border: 1px solid var(--hairline-subtle);
    font-size: 12.5px;
    color: var(--ink-secondary);
  }

  .pill-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .pill-dsl {
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: var(--brand-ink);
    white-space: nowrap;
  }

  .trial-full-body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .trial-full-body[hidden],
  .diff-canvas-wrap[hidden] {
    display: none;
  }

  .diff-canvas-wrap {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  /* Fixed-width Right Inspector (360px docked, clean overlay drawer on narrow windows) */
  .rule-panel {
    width: 360px;
    flex-shrink: 0;
    min-height: 0;
    border-left: 1px solid var(--hairline-subtle);
    padding-left: 16px;
    background: var(--surface-elevated);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .panel-backdrop {
    position: fixed;
    inset: var(--topbar-height) 0 0 0;
    z-index: 44;
    background: var(--surface-backdrop);
  }

  .rule-panel.drawer-mode {
    position: fixed;
    top: var(--topbar-height);
    right: 0;
    bottom: 0;
    width: min(368px, 92vw);
    z-index: 46;
    padding: 14px 16px;
    border-left: 1px solid var(--hairline-strong);
    box-shadow: var(--shadow-md);
  }

  .panel-top {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .panel-tabs {
    display: flex;
    gap: 14px;
  }

  .panel-tab {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 34px;
    padding: 0 2px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: transparent;
    color: var(--ink-secondary);
    font: 500 13px var(--font-ui);
    cursor: pointer;
  }

  .panel-tab:hover {
    color: var(--ink-primary);
  }

  .panel-tab.active {
    color: var(--brand-ink);
    border-bottom-color: var(--brand-ink);
    font-weight: 600;
  }

  .tab-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }

  .tab-dot.warn {
    background: var(--status-warn);
  }

  .tab-dot.danger {
    background: var(--status-danger);
  }

  .tab-dot.ok {
    background: var(--status-ok);
  }

  .panel-close {
    width: 28px;
    height: 28px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--ink-muted);
    font-size: 18px;
    line-height: 1;
    cursor: pointer;
    display: grid;
    place-items: center;
  }

  .panel-close:hover {
    background: var(--surface-subtle);
    color: var(--ink-primary);
  }

  .panel-picker-head {
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-bottom: 10px;
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .draft-meta-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
    font-size: 12px;
    color: var(--ink-secondary);
    margin-top: 2px;
  }

  .pause-check {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    cursor: pointer;
  }

  .pause-check input {
    accent-color: var(--brand-fill);
    margin: 0;
  }

  .draft-meta-right {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }

  .autosave-hint {
    font-size: 11.5px;
    color: var(--ink-muted);
  }

  .autosave-hint.saving {
    color: var(--track-compare);
  }

  .panel-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding-right: 4px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .panel-footer {
    flex-shrink: 0;
    padding-top: 10px;
    border-top: 1px solid var(--hairline-subtle);
    display: flex;
    flex-direction: column;
    gap: 6px;
    background: var(--surface-elevated);
  }

  .footer-sub-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .prop-group {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }

  .field-heading-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .field-heading {
    font-size: 12px;
    font-weight: 600;
    color: var(--ink-secondary);
  }

  .text-link-btn {
    border: 0;
    background: transparent;
    padding: 0;
    color: var(--brand-ink);
    font: 500 12px var(--font-ui);
    cursor: pointer;
    text-align: left;
    white-space: nowrap;
    flex-shrink: 0;
  }

  .text-link-btn:hover {
    text-decoration: underline;
  }

  .nc-card,
  .lit-card {
    padding: 12px;
    border-radius: var(--radius-md);
    border: 1px solid var(--brand-border);
    background: var(--surface-canvas);
    display: flex;
    flex-direction: column;
    gap: 7px;
  }

  .nc-card-title {
    font-weight: 600;
    font-size: 13.5px;
    color: var(--ink-primary);
  }

  .nc-code {
    align-self: flex-start;
    padding: 2px 8px;
    border-radius: var(--radius-sm);
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    color: var(--brand-ink);
    font-size: 13.5px;
  }

  .nc-desc {
    margin: 0;
    font-size: 12px;
    line-height: 1.5;
    color: var(--ink-secondary);
  }

  .seg-inputs {
    display: flex;
    align-items: flex-end;
    gap: 8px;
  }

  .seg-field {
    flex: 1;
    min-width: 0;
  }

  .arrow-glyph {
    height: var(--h-control-md);
    display: grid;
    place-items: center;
    font-size: 15px;
    font-weight: 600;
    color: var(--brand-ink);
  }

  .zero-pill {
    flex: 1;
    height: var(--h-control-md);
    padding: 0 10px;
    border-radius: var(--radius-sm);
    border: 1px dashed var(--hairline-strong);
    background: var(--surface-subtle);
    color: var(--ink-muted);
    display: grid;
    place-items: center;
    font-size: 13px;
  }

  .ipa-palette {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }

  .ipa-chip {
    min-width: 28px;
    height: 26px;
    padding: 0 6px;
    border-radius: 5px;
    border: 1px solid var(--hairline-subtle);
    background: var(--surface-canvas);
    color: var(--ink-primary);
    font-size: 13px;
    cursor: pointer;
  }

  .ipa-chip:hover {
    border-color: var(--brand-ink);
    background: var(--brand-wash);
    color: var(--brand-ink);
  }

  /* Strictly top-aligned environment grid — zero crooked shift when literal input opens! */
  .env-grid {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 26px minmax(0, 1fr);
    gap: 8px;
    align-items: start;
  }

  .env-col,
  .env-mid {
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 0;
  }

  .mini-label {
    font-size: 11.5px;
    line-height: 16px;
    color: var(--ink-muted);
  }

  .select-control,
  .literal-input {
    width: 100%;
    height: var(--h-control-md);
    min-width: 0;
    padding: 0 8px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--hairline-strong);
    background: var(--surface-elevated);
    color: var(--ink-primary);
    font-family: var(--font-ui);
    font-size: 12.5px;
  }

  .env-slot-badge {
    height: var(--h-control-md);
    display: flex;
    align-items: center;
    justify-content: center;
    font-family: var(--font-mono);
    font-size: 14px;
    font-weight: 700;
    line-height: 1;
    padding-bottom: 4px;
    color: var(--brand-accent);
    background: var(--brand-wash);
    border-radius: var(--radius-sm);
  }

  .vowel-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .dsl-disclosure {
    padding-top: 6px;
    border-top: 1px solid var(--hairline-subtle);
  }

  .disclosure-toggle {
    border: 0;
    background: transparent;
    padding: 0;
    text-align: left;
    font: 500 12.5px var(--font-ui);
    color: var(--ink-secondary);
    cursor: pointer;
  }

  .disclosure-toggle:hover {
    color: var(--brand-ink);
  }

  .advanced-box {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .switch-confirm-box {
    padding: 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--brand-border);
    background: var(--surface-subtle);
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12px;
  }

  .switch-confirm-title {
    font-weight: 600;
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
    gap: 6px;
  }

  .review-box {
    padding: 12px;
    border-radius: var(--radius-md);
    border: 1px solid var(--hairline-strong);
    background: var(--surface-canvas);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .review-box.warn {
    border-color: var(--status-warn);
    background: var(--status-warn-bg);
  }

  .review-status-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
    font-size: 13px;
  }

  .review-plain {
    margin: 0;
    font-size: 13px;
    color: var(--ink-primary);
  }

  .review-alert-text {
    margin: 0;
    font-size: 12px;
    line-height: 1.45;
    padding: 7px 9px;
    border-radius: var(--radius-sm);
    background: color-mix(in srgb, var(--status-warn) 12%, transparent);
    color: var(--ink-primary);
  }

  .impact-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .impact-pill {
    font-size: 11.5px;
    padding: 2px 8px;
    border-radius: var(--radius-pill);
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    color: var(--ink-primary);
  }

  .impact-pill.muted {
    color: var(--ink-muted);
  }

  .canon-review-strip {
    padding-top: 8px;
    border-top: 1px solid var(--hairline-subtle);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .canon-detail-list {
    margin: 0;
    padding-left: 16px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12px;
  }

  .canon-detail-list li {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: baseline;
  }

  .canon-meta {
    font-size: 11px;
    padding: 1px 6px;
    border-radius: var(--radius-pill);
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
  }

  .canon-ack-check {
    display: inline-flex;
    align-items: flex-start;
    gap: 6px;
    font-size: 12px;
    color: var(--ink-primary);
    cursor: pointer;
  }

  .canon-ack-check input {
    accent-color: var(--brand-fill);
    margin-top: 2px;
  }

  .tech-section {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .tech-meta {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 11px;
    color: var(--ink-secondary);
  }

  .tech-meta code {
    padding: 2px 6px;
    border-radius: var(--radius-sm);
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    overflow-wrap: anywhere;
  }

  .error-strip,
  .inline-notice {
    display: flex;
    align-items: center;
  }

  .sandbox-card {
    flex-shrink: 0;
    padding: 10px 12px;
    border-radius: var(--radius-md);
    border: 1px solid var(--hairline-subtle);
    background: var(--surface-canvas);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .studio-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12.5px;
  }

  .studio-table th,
  .studio-table td {
    padding: 5px 8px;
    border-bottom: 1px solid var(--hairline-subtle);
    text-align: left;
  }

  .sub-tag,
  .muted-ipa,
  .explain-cell {
    font-size: 11.5px;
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

  .rule-panel :global(.segmented) {
    flex-wrap: wrap;
    height: auto;
  }
</style>
