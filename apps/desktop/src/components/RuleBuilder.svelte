<script lang="ts">
  import { untrack } from 'svelte';
  import Button from './Button.svelte';
  import ChipToggle from './ChipToggle.svelte';
  import EvolutionDiffTable from './EvolutionDiffTable.svelte';
  import Icons from './Icons.svelte';
  import RuleProbability from './RuleProbability.svelte';
  import { extraPrimaries } from '../lib/linked';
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
    type PersistedTempCandidate,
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

  interface Props {
    locale: UiLocale;
    projectId: string;
    currentRevision: string;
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

  // Visual state synchronized losslessly from session-lived `ruleDsl` + `ruleVowels` (`3B02`).
  let config = $state<VisualRuleConfig>({
    ...RULE_PRESETS[0].config,
    vowels: [...RULE_PRESETS[0].config.vowels],
  });
  let activePresetId = $state<RulePreset['id'] | null>(null);
  let rawDslInput = $state('');
  let visualModeLocked = $state(false);
  let refineOpen = $state(false);
  let pendingSwitchToVisual = $state(false);
  let showAdvancedDsl = $state(false);
  let showTechDetails = $state(false);
  let activeField = $state<'target' | 'replacement'>('target');
  let targetSelection = { start: null as number | null, end: null as number | null };
  let replacementSelection = { start: null as number | null, end: null as number | null };
  const imeGuard = createImeGuard();
  const evalScheduler = createDebouncedEvalScheduler(150);

  let extraPronCanon = $state(false);
  let showApaTutorial = $state(false);
  let isNarrowLayout = $state(false);
  let narrowComposerOpen = $state(false);

  $effect(() => {
    if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') return;
    const mq = window.matchMedia('(max-width: 1180px)');
    const sync = () => {
      isNarrowLayout = mq.matches;
    };
    sync();
    mq.addEventListener('change', sync);
    return () => mq.removeEventListener('change', sync);
  });

  let projectReport = $state<ProjectEvolutionReport | null>(null);
  let evalLoading = $state(false);
  let apaReport = $state<ApaSandboxReport | null>(null);
  let ruleError = $state<string | null>(null);
  let showCanonDetails = $state(false);
  let canonAckBinding = $state<CanonAckBinding | null>(null);

  // Strictly reset Canon acknowledgment whenever `projectReport.reportId` changes (`3BR07`)!
  $effect(() => {
    const activeReportId = projectReport?.reportId ?? null;
    const curBinding = untrack(() => canonAckBinding);
    if (!activeReportId || curBinding?.reportId !== activeReportId) {
      canonAckBinding = null;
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
  // Parallel/malformed syntax sets `visualModeLocked = true` and locks simple controls (`U02`).
  // Incomplete visual edits (cleared box in `U01`) preserve the empty field without locking!
  $effect(() => {
    const dsl = ruleDsl;
    const vowels = [...ruleVowels];
    rawDslInput = dsl;
    const parsed = parseVisualFromDsl(dsl, vowels);
    visualModeLocked = parsed.visualModeLocked;
    activePresetId = parsed.matchedPresetId;
    // Reveal custom or incomplete input. Recognizing a preset while typing must
    // not collapse the editor or move focus out of the active field.
    if (!parsed.matchedPresetId && !extraPrimaries.some(p => p.rule === dsl)) refineOpen = true;
    if (!parsed.visualModeLocked) {
      pendingSwitchToVisual = false;
      // Preserve explicit `literal` kind when author cleared literal input box (`U01`),
      // reading prior `config` via `untrack` to prevent Svelte 5 `$effect` self-triggering loops!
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
      showAdvancedDsl = true;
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
    describeRulePlain(locale, ruleDsl, ruleVowels, rulePaused),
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

  function syncDslFromControls(forceUnlock = false) {
    if (visualModeLocked && !forceUnlock) return;
    pendingSwitchToVisual = false;
    const built = buildDslFromVisual(config);
    emitDraft(built, config.vowels, rulePaused);
  }

  function applyPreset(preset: RulePreset) {
    if (visualModeLocked) return;
    activePresetId = null;
    activePresetId = preset.id;
    config = {
      ...preset.config,
      vowels: [...preset.config.vowels],
    };
    emitDraft(buildDslFromVisual(config), config.vowels, rulePaused);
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

  // Live pure zero-IO project Formal A vs Candidate B evaluation with 150ms debounce (`P02`):
  // - Immediately marks `evalLoading = true` to revoke stale adoption eligibility on keystroke;
  // - Collapses rapid typing bursts and cancels superseded/unmounted evaluations;
  // - Does NOT re-trigger on UI locale toggles!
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

{#snippet composerSection()}
  <section class="composer-card" hidden={isNarrowLayout && !narrowComposerOpen}>
    <div class="card-header">
      <div>
        <h2 class="serif-heading">{copy.presetsLabel}</h2>
        <p class="card-sub">{copy.rulesSubheading}</p>
      </div>
    </div>

    <div class="preset-grid">
      {#each RULE_PRESETS as preset}
        <button
          type="button"
          class={['preset-pill', activePresetId === preset.id && 'active']}
          disabled={visualModeLocked}
          aria-pressed={activePresetId === preset.id}
          title={buildDslFromVisual(preset.config)}
          onclick={() => applyPreset(preset)}
        >
          <span>{copy.presets[preset.id]}</span>
        </button>
      {/each}
    </div>

    <div class="preset-picker">
      <select aria-label={copy.morePresets} disabled={visualModeLocked}
        value={extraPrimaries.find(p => p.rule === ruleDsl)?.rule ?? ''}
        onchange={e => emitDraft(e.currentTarget.value, ruleVowels, rulePaused)}>
        <option value="" disabled>{copy.morePresets}</option>
        {#each extraPrimaries as p}
          <option value={p.rule}>{locale === 'zh-CN' ? p.zh : p.en} · {p.sample.replaceAll(' ', '')} → {p.primary.replaceAll(' ', '')}</option>
        {/each}
      </select>
    </div>

    <div class="divider"></div>

    <details class="refine" bind:open={refineOpen}>
      <summary>{copy.refinePreset}</summary>
      <div class="step-block">
        <div class="step-label">{copy.wizardStepAction}</div>
        <SegmentedControl
          options={actionOptions}
          value={config.action}
          ariaLabel={copy.wizardStepAction}
          disabled={visualModeLocked}
          onchange={setAction}
        />
      </div>

      <div class="step-block">
        <div class="step-label">{copy.wizardStepSegments}</div>
        <div class="seg-inputs">
          {#if config.action !== 'insert'}
            <div class="seg-field">
              <TextInput
                id="rule-target"
                label={copy.wizardTargetLabel}
                bind:value={config.target}
                ipa
                disabled={visualModeLocked}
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
                disabled={visualModeLocked}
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
          {#each COMMON_CONSONANTS as c}
            <button
              type="button"
              class="ipa-chip ipa-text"
              disabled={visualModeLocked}
              onclick={() => insertSegmentChip(c)}
            >
              {c}
            </button>
          {/each}
        </div>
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
                disabled={visualModeLocked}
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
                  disabled={visualModeLocked}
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
                disabled={visualModeLocked}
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
                  disabled={visualModeLocked}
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

      <div class="step-block">
        <div class="step-label">{copy.wizardStepVowels}</div>
        <div class="vowel-chips">
          {#each COMMON_VOWELS as v}
            <ChipToggle
              label={v}
              ipa
              checked={config.vowels.includes(v)}
              onclick={() => toggleVowel(v)}
            />
          {/each}
        </div>
      </div>
    </details>

    {#key JSON.stringify([projectId, ruleDsl, ruleVowels, rulePaused])}
      <RuleProbability {locale} currentRule={ruleDsl} vowels={ruleVowels}
        blocked={visualModeLocked || visualFieldErrors.length > 0 || rulePaused || config.action === 'insert'} />
    {/key}

    <div class="dsl-footer">
      <div class="dsl-preview-bar">
        <div class="dsl-left">
          <code class="dsl-code">{ruleDsl}</code>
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
        </div>
        <div class="dsl-actions">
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
          <Button variant="ghost" size="sm" onclick={() => (showAdvancedDsl = !showAdvancedDsl)}>
            <Icons name="code" size={14} />
            <span>{showAdvancedDsl ? copy.wizardAdvancedHide : copy.wizardAdvancedToggle}</span>
          </Button>
          <Button variant="primary" size="sm" onclick={onSaveDraftNow}>
            {copy.wizardSaveDraftBtn}
          </Button>
        </div>
      </div>

      {#if visualModeLocked}
        <p class="advanced-limit-note">{copy.draftAdvancedOnlyNote}</p>
      {/if}

      {#if showAdvancedDsl}
        <div class="advanced-box">
          <TextInput
            id="raw-dsl-input"
            label={copy.wizardRawDslLabel}
            bind:value={rawDslInput}
            mono
            oninput={() => emitDraft(rawDslInput, ruleVowels, rulePaused)}
          />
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

      <div class="pause-toggle-row">
        <ChipToggle
          label={copy.sandboxTempBToggle}
          checked={rulePaused}
          onclick={() => emitDraft(ruleDsl, ruleVowels, !rulePaused)}
        />
      </div>

      {#if effectiveRuleError}
        <div class="error-strip" role="alert">
          <StatusBadge tone="danger" label={effectiveRuleError} />
        </div>
      {/if}
    </div>
  </section>
{/snippet}

{#snippet reviewAndDiffColumn()}
  <div class="right-diff-col">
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
            <div class="review-title-row">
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
          </div>

          <div class="candidate-actions">
            {#if !tempCandidate}
              <Button
                variant="primary"
                size="sm"
                disabled={evalLoading || Boolean(effectiveRuleError)}
                onclick={() => onStartTempB(ruleDsl, ruleDsl, [...ruleVowels], rulePaused)}
              >
                {copy.candidateStartBtn}
              </Button>
            {:else if candidateDiverged}
              <Button variant="ghost" size="sm" onclick={onRevertToStagedB}>
                {copy.candidateRevertToStagedBtn}
              </Button>
              <Button variant="ghost" size="sm" onclick={onDiscardTempB}>
                {copy.candidateDiscardBtn}
              </Button>
              <Button
                variant="primary"
                size="sm"
                disabled={evalLoading || Boolean(effectiveRuleError)}
                onclick={() => onStartTempB(ruleDsl, ruleDsl, [...ruleVowels], rulePaused)}
              >
                {copy.candidateUpdateAndReviewBtn}
              </Button>
            {:else}
              <Button variant="ghost" size="sm" onclick={onDiscardTempB}>
                {copy.candidateDiscardBtn}
              </Button>
              <Button
                variant="primary"
                size="sm"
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
      {/if}
    </section>

    <EvolutionDiffTable
      {locale}
      report={projectReport}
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

    {#if projectReport?.isApaDemo}
      <div class="apa-tutorial-drawer">
        <Button
          variant="ghost"
          size="sm"
          onclick={() => (showApaTutorial = !showApaTutorial)}
        >
          {showApaTutorial ? copy.evoApaTutorialHide : copy.evoApaTutorialToggle}
        </Button>

        {#if showApaTutorial && apaReport}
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
      </div>
    {/if}
  </div>
{/snippet}

<!-- Preserve the same editor instance and its trial across resizes. -->
<div class={isNarrowLayout ? 'rules-narrow-stack' : 'rules-layout'}>
  {#if isNarrowLayout}
    <section class="narrow-rule-summary">
      <div class="narrow-summary-main">
        <code class="dsl-code">{ruleDsl}</code>
        {#if plainRuleSummary !== ruleDsl}
          <span class="narrow-summary-text">{plainRuleSummary}</span>
        {/if}
      </div>
      <div class="narrow-summary-actions">
        <StatusBadge
          tone={draftStatus.state === 'error'
            ? 'danger'
            : draftStatus.state === 'dirty' || draftStatus.state === 'saving'
              ? 'warn'
              : 'ok'}
          label={draftStatus.state === 'saving'
            ? copy.autosaveSaving
            : draftStatus.state === 'dirty'
              ? copy.autosaveDirty
              : draftStatus.state === 'error'
                ? copy.autosaveError
                : copy.autosaveIdle}
        />
        <Button
          variant={narrowComposerOpen ? 'secondary' : 'tinted'}
          size="sm"
          onclick={() => (narrowComposerOpen = !narrowComposerOpen)}
        >
          {narrowComposerOpen ? copy.narrowHideRuleBtn : copy.narrowEditRuleBtn}
        </Button>
      </div>
    </section>

  {/if}
  {@render composerSection()}
  {@render reviewAndDiffColumn()}
</div>

<style>
  .rules-narrow-stack {
    display: flex;
    flex-direction: column;
    gap: 12px;
    width: 100%;
  }

  .narrow-rule-summary {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
    padding: 10px 14px;
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-md);
  }

  .narrow-summary-main {
    overflow-wrap: anywhere;
    display: flex;
    align-items: baseline;
    gap: 8px;
    flex-wrap: wrap;
    min-width: 0;
    flex: 1;
  }

  .narrow-summary-text {
    font-size: 12.5px;
    color: var(--ink-secondary);
  }

  .narrow-summary-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }

  .rules-layout {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.15fr);
    gap: 18px;
    align-items: start;
    width: 100%;
  }

  .composer-card[hidden] { display: none; }

  .composer-card,
  .sandbox-card {
    min-width: 0;
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-lg);
    padding: 20px;
    box-shadow: var(--shadow-sm);
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .card-header {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .serif-heading {
    margin: 0;
    font-family: var(--font-serif);
    font-size: 17px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .card-sub {
    margin: 0;
    font-size: 12.5px;
    color: var(--ink-muted);
    line-height: 1.55;
  }

  .preset-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .preset-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 6px 11px;
    border-radius: var(--radius-pill);
    border: 1px solid var(--hairline-strong);
    background: var(--surface-canvas);
    color: var(--ink-secondary);
    font-family: var(--font-ui);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: var(--control-transition);
  }

  .preset-pill:hover {
    border-color: var(--brand-border);
    color: var(--brand-ink);
    background: var(--brand-tint);
  }

  .preset-pill.active {
    background: var(--brand-wash);
    border-color: var(--brand-ink);
    color: var(--brand-ink);
  }

  .divider {
    height: 1px;
    background: var(--hairline-subtle);
  }

  .preset-picker { position: relative; }
  .preset-picker select {
    appearance: none;
    width: 100%;
    height: var(--h-control-md);
    padding: 0 32px 0 10px;
    font: inherit;
    background: var(--surface-raised);
    border: 1px solid var(--hairline-strong);
    border-radius: var(--radius-sm);
    color: var(--ink-secondary);
    cursor: pointer;
    text-overflow: ellipsis;
  }
  .preset-picker::after {
    content: ''; position: absolute; right: 14px; top: 13px; width: 6px; height: 6px;
    border: solid var(--brand-ink); border-width: 0 1.5px 1.5px 0;
    transform: rotate(45deg); pointer-events: none;
  }

  .refine summary {
    color: var(--brand-ink);
    cursor: pointer;
    font-weight: 500;
  }

  .step-block {
    margin-top: 14px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .step-label {
    font-size: 12px;
    font-weight: 600;
    color: var(--ink-secondary);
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
    min-width: 28px;
    height: 26px;
    padding: 0 7px;
    border-radius: 5px;
    border: 1px solid var(--hairline-subtle);
    background: var(--surface-canvas);
    color: var(--ink-primary);
    font-size: 13px;
    cursor: pointer;
    transition: var(--control-transition);
  }

  .ipa-chip:disabled,
  .preset-pill:disabled {
    opacity: 0.45;
    cursor: not-allowed;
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

  .ipa-chip:hover {
    border-color: var(--brand-ink);
    background: var(--brand-wash);
    color: var(--brand-ink);
  }

  .env-grid {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    gap: 10px;
    align-items: end;
  }

  .env-col {
    display: flex;
    flex-direction: column;
    gap: 5px;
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
    display: grid;
    place-items: center;
    font-family: var(--font-mono);
    font-size: 18px;
    font-weight: 700;
    color: var(--brand-accent);
  }

  .vowel-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 7px;
  }

  .dsl-footer {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding-top: 10px;
    border-top: 1px solid var(--hairline-subtle);
  }

  .dsl-preview-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
    padding: 10px 12px;
    background: var(--surface-mat);
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-md);
  }

  .composer-card .step-block :global(.segmented) {
    flex-wrap: wrap;
    height: auto;
    overflow: visible;
  }

  .composer-card .step-block :global(.seg-item) {
    flex: 1 0 auto;
    justify-content: center;
    min-height: calc(var(--h-control-md) - 8px);
    padding-inline: 8px;
  }

  .dsl-left {
    min-width: 0;
    max-width: 100%;
    overflow-wrap: anywhere;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .dsl-code {
    max-width: 100%;
    overflow-wrap: anywhere;
    font-size: 13px;
    font-weight: 600;
    color: var(--brand-ink);
  }

  .autosave-hint {
    font-size: 11px;
    color: var(--ink-muted);
  }

  .candidate-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
    padding: 9px 12px;
    border-radius: var(--radius-md);
    border: 1px dashed var(--hairline-strong);
    background: var(--surface-canvas);
  }

  .candidate-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
    flex-shrink: 0;
  }

  .dsl-actions {
    display: flex;
    max-width: 100%;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }

  .dsl-actions :global(.btn) {
    height: auto;
    min-height: var(--h-control-sm);
    max-width: 100%;
    white-space: normal;
    overflow-wrap: anywhere;
  }

  .advanced-box {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px;
    background: var(--surface-canvas);
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-md);
  }

  .advanced-actions {
    display: flex;
    justify-content: flex-end;
  }

  .error-strip {
    display: flex;
  }

  .sandbox-toggles {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 4px;
  }

  .table-wrap {
    overflow-x: auto;
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-md);
  }

  .studio-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }

  .studio-table th {
    background: var(--surface-mat);
    color: var(--ink-secondary);
    font-weight: 600;
    font-size: 12px;
    text-align: left;
    padding: 9px 11px;
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .studio-table td {
    padding: 10px 11px;
    border-bottom: 1px solid var(--hairline-subtle);
    vertical-align: middle;
  }

  .studio-table tr:last-child td {
    border-bottom: none;
  }

  .sub-tag {
    font-size: 11.5px;
    color: var(--ink-muted);
    margin-top: 2px;
  }

  .muted-ipa {
    color: var(--ink-muted);
  }

  .seg-stream {
    font-size: 15px;
    font-weight: 600;
  }

  .seg-changed {
    color: var(--brand-accent);
    border-bottom: 2px solid var(--brand-accent);
    padding: 0 1px;
  }

  .variant-b-pill {
    display: inline-block;
    padding: 2px 8px;
    border-radius: var(--radius-sm);
    background: var(--surface-subtle);
    color: var(--ink-secondary);
    font-size: 14px;
  }

  .variant-b-pill.differs {
    background: var(--track-compare-bg);
    color: var(--track-compare);
    font-weight: 600;
  }

  .explain-cell {
    font-size: 12px;
    color: var(--ink-muted);
  }

  .sub-panel {
    padding: 14px;
    background: var(--surface-canvas);
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-md);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .sub-heading {
    margin: 0;
    font-size: 12.5px;
    font-weight: 600;
    color: var(--ink-secondary);
  }

  .canon-grid {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .canon-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 8px 11px;
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-sm);
  }

  .canon-meta {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
    font-size: 12.5px;
  }

  .canon-attr {
    font-weight: 600;
    color: var(--ink-secondary);
  }

  .canon-val {
    font-weight: 600;
    color: var(--brand-ink);
  }

  .canon-arrow {
    color: var(--ink-muted);
    font-size: 11.5px;
  }

  .right-diff-col {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .pause-toggle-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .apa-tutorial-drawer {
    display: flex;
    flex-direction: column;
    gap: 8px;
    align-items: flex-start;
  }

  .autosave-error {
    color: var(--status-danger);
    font-weight: 600;
  }

  .autosave-saving {
    color: var(--brand-ink);
  }

  .advanced-limit-note {
    margin: 0;
    font-size: 12px;
    color: var(--ink-secondary);
    padding: 6px 10px;
    border-radius: var(--radius-sm);
    background: var(--status-warn-bg);
    border: 1px solid color-mix(in srgb, var(--status-warn) 35%, transparent);
  }

  .review-card {
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-strong);
    border-radius: var(--radius-lg);
    padding: 10px 14px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    box-shadow: var(--shadow-xs);
  }

  .review-card.review-diverged {
    border-color: var(--status-warn);
    background: color-mix(in srgb, var(--status-warn-bg) 42%, var(--surface-elevated));
  }

  .review-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
  }

  .review-title-block {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: min(240px, 100%);
    flex: 1;
  }

  .review-title-row {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
    font-size: 13px;
    color: var(--ink-primary);
  }

  .review-plain-line {
    margin: 0;
    overflow-wrap: anywhere;
    font-size: 12.5px;
    color: var(--brand-ink);
    font-weight: 500;
  }

  .review-diverge-note {
    margin: 0;
    font-size: 11.5px;
    color: var(--status-warn);
    overflow-wrap: anywhere;
  }

  .impact-metrics-row {
    display: flex;
    align-items: center;
    gap: 5px;
    flex-wrap: wrap;
    margin-top: 2px;
  }

  .impact-pill {
    display: inline-flex;
    align-items: center;
    padding: 2px 8px;
    border-radius: var(--radius-pill);
    background: var(--surface-canvas);
    border: 1px solid var(--hairline-subtle);
    font-size: 11.5px;
    color: var(--ink-secondary);
  }

  .impact-pill.muted {
    color: var(--ink-muted);
  }

  .review-tech-row {
    display: flex;
    flex-direction: column;
    gap: 4px;
    border-top: 1px solid var(--hairline-subtle);
    padding-top: 5px;
  }

  .canon-review-strip {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 6px 9px;
    border-radius: var(--radius-sm);
    background: var(--status-danger-bg);
    border: 1px solid color-mix(in srgb, var(--status-danger) 30%, transparent);
    font-size: 11.5px;
  }

  .canon-strip-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .canon-toggle-btn {
    color: var(--brand-ink);
    font-weight: 600;
  }

  .canon-ack-check {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
    color: var(--ink-primary);
    font-size: 12px;
  }

  .canon-detail-list {
    margin: 0;
    padding: 4px 0 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 4px;
    border-top: 1px solid color-mix(in srgb, var(--status-danger) 20%, transparent);
  }

  .canon-detail-item {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
    font-size: 12px;
    color: var(--ink-primary);
  }

  .canon-meta-tag {
    padding: 1px 6px;
    border-radius: var(--radius-pill);
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    font-size: 11px;
    color: var(--ink-secondary);
  }

  .canon-expected-actual {
    color: var(--ink-secondary);
  }

  .tech-toggle-btn {
    align-self: flex-start;
    border: none;
    background: transparent;
    padding: 0;
    font-size: 11.5px;
    color: var(--ink-muted);
    cursor: pointer;
  }

  .tech-toggle-btn:hover {
    color: var(--brand-ink);
  }

  .tech-meta {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    font-size: 11px;
    color: var(--ink-secondary);
  }

  @container canvas (min-width: 1280px) {
    .rules-layout {
      grid-template-columns: minmax(420px, 0.9fr) minmax(0, 1.35fr);
    }
  }

  @container canvas (max-width: 920px) {
    .rules-layout {
      grid-template-columns: 1fr;
    }
  }
</style>
