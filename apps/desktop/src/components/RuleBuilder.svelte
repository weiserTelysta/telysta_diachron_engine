<script lang="ts">
  import Button from './Button.svelte';
  import ChipToggle from './ChipToggle.svelte';
  import EvolutionDiffTable from './EvolutionDiffTable.svelte';
  import Icons from './Icons.svelte';
  import SegmentedControl from './SegmentedControl.svelte';
  import StatusBadge from './StatusBadge.svelte';
  import TextInput from './TextInput.svelte';
  import {
    createDraftController,
    decodeRuleDraft,
    encodeRuleDraft,
    type DraftControllerStatus,
    type DraftFlushResult,
    type DraftSaveRequest,
  } from '../lib/draftController';
  import { formatDiagnostic, interpolate, t, type UiLocale } from '../lib/i18n';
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
    COMMON_CONSONANTS,
    COMMON_VOWELS,
    RULE_PRESETS,
    type ContextKind,
    type RuleAction,
    type RulePreset,
    type VisualRuleConfig,
  } from '../lib/ruleBuilder';

  interface DraftFlusherHandle {
    flush: () => Promise<DraftFlushResult>;
    isDirtyOrFailed: () => boolean;
    discardDirty: () => void;
  }

  interface Props {
    locale: UiLocale;
    projectId: string;
    sessionToken: number;
    currentRevision: string;
    initialDraft: string;
    tempCandidate: PersistedTempCandidate | null;
    adoptedRefreshLockRev?: string | null;
    onSaveDraft: (req: DraftSaveRequest, silent?: boolean) => Promise<void>;
    onRegisterDraftFlusher?: (handle: DraftFlusherHandle | null) => void;
    onStartTempB: (label: string, ruleSource: string, vowels: string[], paused: boolean) => void;
    onDiscardTempB: () => void;
    onAdoptTempB: () => void;
    onRetryAdoptRefresh?: () => void;
    onJumpToLexeme?: (lexemeId: string) => void;
    onGoToForge?: () => void;
    onGoToLexicon?: () => void;
  }

  let {
    locale,
    projectId,
    sessionToken,
    currentRevision,
    initialDraft,
    tempCandidate,
    adoptedRefreshLockRev = null,
    onSaveDraft,
    onRegisterDraftFlusher,
    onStartTempB,
    onDiscardTempB,
    onAdoptTempB,
    onRetryAdoptRefresh,
    onJumpToLexeme,
    onGoToForge,
    onGoToLexicon,
  }: Props = $props();

  const copy = $derived(t(locale));

  let config = $state<VisualRuleConfig>({
    ...RULE_PRESETS[0].config,
    vowels: [...RULE_PRESETS[0].config.vowels],
  });
  let activePresetId = $state<RulePreset['id'] | null>('intervocalic_voicing');
  let rawDsl = $state(buildDslFromVisual(RULE_PRESETS[0].config));
  let showAdvancedDsl = $state(false);
  let activeField = $state<'target' | 'replacement'>('target');

  let pauseInTempB = $state(false);
  let extraPronCanon = $state(false);
  let showApaTutorial = $state(false);

  let projectReport = $state<ProjectEvolutionReport | null>(null);
  let evalLoading = $state(false);
  let apaReport = $state<ApaSandboxReport | null>(null);
  let ruleError = $state<string | null>(null);
  let draftStatus = $state<DraftControllerStatus>({
    state: 'synced',
    lastError: null,
    pendingContent: null,
  });

  const draftController = createDraftController({
    draftKey: 'rule_draft',
    debounceMs: 2000,
    maxWaitMs: 15000,
    saveFn: (req) => onSaveDraft(req, true),
    onStatusChange: (status) => {
      draftStatus = status;
    },
  });

  function serializeCurrentDraft(): string {
    return encodeRuleDraft({
      ruleSource: rawDsl,
      vowels: config.vowels,
      paused: pauseInTempB,
      order: 0,
    });
  }

  function scheduleDraftAutosave() {
    draftController.markDirty(serializeCurrentDraft());
  }

  async function saveDraftNow() {
    draftController.markDirty(serializeCurrentDraft());
    const res = await draftController.flush();
    if (res.ok && !res.skipped) {
      // Trigger non-silent feedback via explicit save path
      await onSaveDraft(
        {
          projectId,
          sessionToken,
          clientSeq: 0,
          key: 'rule_draft',
          content: serializeCurrentDraft(),
        },
        false,
      );
    }
  }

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

  // Bind session strictly to (projectId, sessionToken) and dispose cleanly on unmount
  let boundSessionKey = '';
  $effect(() => {
    const key = `${projectId}:${sessionToken}`;
    const incoming = initialDraft;
    if (key !== boundSessionKey) {
      boundSessionKey = key;
      const decoded = decodeRuleDraft(incoming, RULE_PRESETS[0].config.vowels);
      rawDsl = decoded.ruleSource;
      config.vowels = [...decoded.vowels];
      pauseInTempB = decoded.paused;
      draftController.bindSession(projectId, sessionToken, serializeCurrentDraft());
    }
  });

  $effect(() => {
    onRegisterDraftFlusher?.({
      flush: () => draftController.flush(),
      isDirtyOrFailed: () => draftController.isDirtyOrFailed(),
      discardDirty: () => draftController.discardDirty(),
    });
    return () => {
      onRegisterDraftFlusher?.(null);
      draftController.dispose();
    };
  });

  function syncDslFromControls() {
    rawDsl = buildDslFromVisual(config);
    scheduleDraftAutosave();
  }

  function applyPreset(preset: RulePreset) {
    activePresetId = preset.id;
    config = {
      ...preset.config,
      vowels: [...preset.config.vowels],
    };
    syncDslFromControls();
  }

  function setAction(next: string) {
    activePresetId = null;
    config.action = next as RuleAction;
    if (config.action === 'delete') {
      config.replacement = '';
    } else if (config.action === 'insert') {
      config.target = '';
      if (!config.replacement) config.replacement = 'j';
    } else if (config.action === 'duplicate' && config.target) {
      config.replacement = `${config.target.trim()} ${config.target.trim()}`;
    }
    syncDslFromControls();
  }

  function toggleVowel(v: string) {
    activePresetId = null;
    if (config.vowels.includes(v)) {
      if (config.vowels.length > 1) {
        config.vowels = config.vowels.filter((x) => x !== v);
      }
    } else {
      config.vowels = [...config.vowels, v];
    }
    scheduleDraftAutosave();
  }

  function insertSegmentChip(seg: string) {
    activePresetId = null;
    if (activeField === 'target' && config.action !== 'insert') {
      config.target = config.target.trim() ? `${config.target.trim()} ${seg}` : seg;
    } else if (config.action !== 'delete') {
      config.replacement = config.replacement.trim()
        ? `${config.replacement.trim()} ${seg}`
        : seg;
    }
    syncDslFromControls();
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

  // Live pure zero-IO project Formal A vs Candidate B evaluation (Step 6: zero Apa requests on real projects!)
  let evalCounter = 0;
  $effect(() => {
    const currentDsl = rawDsl;
    const currentVowels = [...config.vowels];
    const currentPauseB = pauseInTempB;
    const currentExtraPron = extraPronCanon;
    const wantApaTutorial = showApaTutorial;
    const currentLocale = locale;
    const _rev = currentRevision;
    const _proj = projectId;
    void _rev;
    void _proj;

    const seq = ++evalCounter;
    evalLoading = true;
    void (async () => {
      try {
        const nextProject = await ipc.evaluateProjectEvolution({
          ruleSource: currentDsl,
          vowels: currentVowels,
          paused: currentPauseB,
        });
        if (seq !== evalCounter) return;
        projectReport = nextProject;
        ruleError = nextProject.candidateBError ?? null;

        // Only evaluate Apa sandbox if this project is explicitly the Apa demo AND the author opens the tutorial drawer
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
        ruleError = isDiagnostic(err) ? formatDiagnostic(currentLocale, err) : String(err);
      } finally {
        if (seq === evalCounter) {
          evalLoading = false;
        }
      }
    })();
  });
</script>

<div class="rules-layout">
  <!-- Left Column: Visual Checkbox / Chip Rule Composer -->
  <section class="composer-card">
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
          onclick={() => applyPreset(preset)}
        >
          <Icons name="sparkle" size={13} />
          <span>{copy.presets[preset.id]}</span>
        </button>
      {/each}
    </div>

    <div class="divider"></div>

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
      <div class="step-label">{copy.wizardStepSegments}</div>
      <div class="seg-inputs">
        {#if config.action !== 'insert'}
          <div class="seg-field" onclick={() => (activeField = 'target')} role="presentation">
            <TextInput
              id="rule-target"
              label={copy.wizardTargetLabel}
              bind:value={config.target}
              ipa
              oninput={() => {
                activePresetId = null;
                syncDslFromControls();
              }}
            />
          </div>
        {/if}
        <div class="arrow-glyph" aria-hidden="true">→</div>
        {#if config.action !== 'delete'}
          <div class="seg-field" onclick={() => (activeField = 'replacement')} role="presentation">
            <TextInput
              id="rule-result"
              label={copy.wizardResultLabel}
              bind:value={config.replacement}
              ipa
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
          <button type="button" class="ipa-chip ipa-text" onclick={() => insertSegmentChip(c)}>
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

    <div class="dsl-footer">
      <div class="dsl-preview-bar">
        <div class="dsl-left">
          <code class="dsl-code">{rawDsl}</code>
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
            <Button variant="danger" size="sm" onclick={() => void draftController.flush()}>
              {copy.autosaveRetryBtn}
            </Button>
          {/if}
          <Button variant="ghost" size="sm" onclick={() => (showAdvancedDsl = !showAdvancedDsl)}>
            <Icons name="code" size={14} />
            <span>{showAdvancedDsl ? copy.wizardAdvancedHide : copy.wizardAdvancedToggle}</span>
          </Button>
          <Button variant="primary" size="sm" onclick={() => void saveDraftNow()}>
            {copy.wizardSaveDraftBtn}
          </Button>
        </div>
      </div>

      <!-- Persisted Formal A vs Temp Candidate B Workflow (A06 / C04 / C12) -->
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
        <div class="candidate-bar">
          {#if tempCandidate}
            <StatusBadge
              tone="compare"
              label={interpolate(copy.candidateActiveBanner, {
                rev: tempCandidate.baseRevision.slice(0, 10),
              })}
            />
            <div class="candidate-actions">
              <Button variant="ghost" size="sm" onclick={onDiscardTempB}>
                {copy.candidateDiscardBtn}
              </Button>
              <Button variant="primary" size="sm" onclick={onAdoptTempB}>
                {copy.candidateAdoptBtn}
              </Button>
            </div>
          {:else}
            <Button
              variant="tinted"
              size="sm"
              onclick={() => onStartTempB(rawDsl, rawDsl, [...config.vowels], pauseInTempB)}
            >
              {copy.candidateStartBtn}
            </Button>
          {/if}
        </div>
      {/if}

      {#if showAdvancedDsl}
        <div class="advanced-box">
          <TextInput
            id="raw-dsl-input"
            label={copy.wizardRawDslLabel}
            bind:value={rawDsl}
            mono
            oninput={() => scheduleDraftAutosave()}
          />
          <div class="advanced-actions">
            <Button variant="tinted" size="sm" onclick={syncDslFromControls}>
              {copy.wizardApplyVisualBtn}
            </Button>
          </div>
        </div>
      {/if}

      <div class="pause-toggle-row">
        <ChipToggle
          label={copy.sandboxTempBToggle}
          checked={pauseInTempB}
          onclick={() => {
            pauseInTempB = !pauseInTempB;
            scheduleDraftAutosave();
          }}
        />
      </div>

      {#if ruleError}
        <div class="error-strip" role="alert">
          <StatusBadge tone="danger" label={ruleError} />
        </div>
      {/if}
    </div>
  </section>

  <!-- Right Column: Decoupled Project Formal A vs Candidate B Comparison (Step 6) -->
  <div class="right-diff-col">
    <EvolutionDiffTable
      {locale}
      report={projectReport}
      loading={evalLoading}
      error={ruleError}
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
</div>

<style>
  .rules-layout {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.15fr);
    gap: 18px;
    align-items: start;
    width: 100%;
  }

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
    transition: all var(--dur-micro) ease;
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

  .step-block {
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
    transition: all var(--dur-micro) ease;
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

  .dsl-left {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .dsl-code {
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
    gap: 8px;
  }

  .dsl-actions {
    display: flex;
    align-items: center;
    gap: 8px;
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

  @container canvas (max-width: 920px) {
    .rules-layout {
      grid-template-columns: 1fr;
    }
  }
</style>
