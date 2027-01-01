<script lang="ts">
  import Button from '../components/Button.svelte';
  import ChipToggle from '../components/ChipToggle.svelte';
  import Icons from '../components/Icons.svelte';
  import SegmentedControl from '../components/SegmentedControl.svelte';
  import StatusBadge from '../components/StatusBadge.svelte';
  import TextInput from '../components/TextInput.svelte';
  import {
    buildProfileFromDraft,
    buildScratchpadAdoptionPayload,
    computeDraftPhonologyDigest,
    computePhonologyDigest,
    createPhonologyDraft,
    isCandidateBatchStale,
    isConceptCovered,
    isPhonologyDraftDirty,
    isScratchpadReportCurrent,
    parseSeedInput,
    renderSpellingFromSegments,
    tagGeneratedCandidates,
    type ForgeCandidateItem,
    type ForgeReportMeta,
    type PhonologyDraftState,
    type ScratchpadAdoptionPayload,
  } from '../lib/forgeHelpers';
  import { interpolate, t, type UiLocale } from '../lib/i18n';
  import {
    ipc,
    type CoreConcept,
    type PhonologyProfile,
    type PhonologyStylePreset,
    type ProjectSnapshot,
    type ReferenceCatalog,
    type ScratchpadInputMode,
    type ScratchpadPreviewReport,
  } from '../lib/ipc';

  interface Props {
    locale: UiLocale;
    snapshot: ProjectSnapshot;
    catalog: ReferenceCatalog;
    phonologyDraft: PhonologyDraftState;
    seedStr: string;
    genCountStr: string;
    sylRange: '1-2' | '1-3' | '2-3';
    forgeReportMeta: ForgeReportMeta | null;
    forgeCandidates: ForgeCandidateItem[];
    selectedCandidateId: string | null;
    selectedConceptId: number;
    forgeRootSubmitting: boolean;
    forgeRootLockedRev: string | null;
    forgeRootOutcomeUncertain: boolean;
    scratchInput: string;
    scratchMode: ScratchpadInputMode;
    scratchSubmitting: boolean;
    scratchLockedRev: string | null;
    scratchOutcomeUncertain: boolean;
    onScratchEdited: () => void;
    onGenerateCandidatesDone: (meta: ForgeReportMeta, items: ForgeCandidateItem[]) => void;
    onSavePhonology: (profile: PhonologyProfile) => Promise<boolean>;
    onAutoSeedCore: (seed: number, count: number, minSyl: number, maxSyl: number) => void;
    onAdoptForgeRoot: (item: ForgeCandidateItem, concept: CoreConcept | null) => Promise<boolean>;
    onRetryForgeRootRefresh: () => void;
    onReloadCheckForgeRoot: () => void;
    onAdoptScratchpad: (payload: ScratchpadAdoptionPayload) => Promise<boolean>;
    onRetryScratchRefresh: () => void;
    onReloadCheckScratch: () => void;
  }

  let {
    locale,
    snapshot,
    catalog,
    phonologyDraft = $bindable(),
    seedStr = $bindable(),
    genCountStr = $bindable(),
    sylRange = $bindable(),
    forgeReportMeta,
    forgeCandidates,
    selectedCandidateId = $bindable(),
    selectedConceptId = $bindable(),
    forgeRootSubmitting,
    forgeRootLockedRev,
    forgeRootOutcomeUncertain,
    scratchInput = $bindable(),
    scratchMode = $bindable(),
    scratchSubmitting,
    scratchLockedRev,
    scratchOutcomeUncertain,
    onScratchEdited,
    onGenerateCandidatesDone,
    onSavePhonology,
    onAutoSeedCore,
    onAdoptForgeRoot,
    onRetryForgeRootRefresh,
    onReloadCheckForgeRoot,
    onAdoptScratchpad,
    onRetryScratchRefresh,
    onReloadCheckScratch,
  }: Props = $props();

  const copy = $derived(t(locale));

  let customSymbol = $state('');
  let phonologyValidationError = $state<string | null>(null);
  let presetDraftNotice = $state(false);
  let scratchSpellingOverride = $state('');

  const savedPhonologyDigest = $derived(computePhonologyDigest(snapshot.phonology));
  const draftPhonologyDigest = $derived(computeDraftPhonologyDigest(phonologyDraft));
  const phonologyDirty = $derived(isPhonologyDraftDirty(phonologyDraft, snapshot.phonology));
  const batchStaleReason = $derived(
    isCandidateBatchStale(forgeReportMeta, savedPhonologyDigest, draftPhonologyDigest),
  );

  // Root Forge selection derived from session-lifted candidate list (`3BR05`)
  let localBatchSeq = 0;
  const selectedCandidateItem = $derived(
    forgeCandidates.find((item) => item.id === selectedCandidateId) ?? null,
  );

  // Selected style preset in compact dropdown (applied explicitly on click)
  let selectedPresetId = $state<string>('');
  $effect(() => {
    if (!selectedPresetId && catalog.stylePresets.length > 0) {
      selectedPresetId = catalog.stylePresets[0].id;
    }
  });
  const selectedPreset = $derived(
    catalog.stylePresets.find((p) => p.id === selectedPresetId) ?? null,
  );

  // Instant Scratchpad transient preview state (input & mode lifted to project session in `App.svelte`)
  let scratchReport = $state<ScratchpadPreviewReport | null>(null);
  let scratchLoading = $state(false);
  let scratchError = $state<string | null>(null);

  const scratchCurrentReport = $derived(
    isScratchpadReportCurrent(scratchReport, scratchInput, scratchMode, snapshot.currentRevision)
      ? scratchReport
      : null,
  );
  // Keep default derived orthography synced when IPA scratchpad report arrives
  $effect(() => {
    if (scratchMode === 'ipa' && scratchCurrentReport?.inputSegments.length) {
      scratchSpellingOverride = renderSpellingFromSegments(
        scratchCurrentReport.inputSegments,
        snapshot.phonology.orthographyMap,
      );
    } else if (scratchMode === 'spelling') {
      scratchSpellingOverride = '';
    }
  });

  const scratchPayloadWithIpa = $derived(
    buildScratchpadAdoptionPayload(
      scratchInput,
      scratchMode,
      snapshot.currentRevision,
      scratchReport,
      false,
      {
        explicitSpelling: scratchMode === 'ipa' ? scratchSpellingOverride : undefined,
        orthographyMap: snapshot.phonology.orthographyMap,
      },
    ),
  );
  const scratchPayloadSpellingOnly = $derived(
    buildScratchpadAdoptionPayload(
      scratchInput,
      scratchMode,
      snapshot.currentRevision,
      scratchReport,
      true,
      {
        explicitSpelling: scratchMode === 'ipa' ? scratchSpellingOverride : undefined,
        orthographyMap: snapshot.phonology.orthographyMap,
      },
    ),
  );
  const activeFormalRuleCount = $derived(snapshot.stageRules.filter((r) => r.active).length);

  const scratchModeOptions = $derived([
    { value: 'spelling', label: copy.scratchModeSpelling },
    { value: 'ipa', label: copy.scratchModeIpa },
  ]);

  const ALL_TEMPLATE_CHOICES = ['CV', 'CVC', 'V', 'VC', 'CCV', 'CVV'];

  const segOptions = $derived([
    { value: 'greedy_longest_first', label: copy.phonSegGreedy },
    { value: 'explicit_space_separated', label: copy.phonSegSpace },
  ]);

  const sylOptions = [
    { value: '1-2', label: '1–2' },
    { value: '1-3', label: '1–3' },
    { value: '2-3', label: '2–3' },
  ];

  const uncoveredConcepts = $derived.by(() =>
    catalog.swadesh100.filter((c) => !isConceptCovered(c, snapshot.senses)),
  );

  $effect(() => {
    if (uncoveredConcepts.length > 0 && !uncoveredConcepts.some((c) => c.id === selectedConceptId)) {
      selectedConceptId = uncoveredConcepts[0].id;
    }
  });

  function applyStylePreset(preset: PhonologyStylePreset) {
    // U06: Preset ONLY populates the editable draft — author explicitly saves to commit a formal revision!
    phonologyDraft.consonants = [...preset.consonants];
    phonologyDraft.vowels = [...preset.vowels];
    phonologyDraft.templates = [...preset.syllableTemplates];
    phonologyDraft.forbiddenRaw = preset.forbiddenSequences.join(', ');
    phonologyDraft.orthMap = { ...preset.orthographyMap };
    phonologyValidationError = null;
    presetDraftNotice = true;
  }

  function toggleItem(list: string[], sym: string): string[] {
    return list.includes(sym) ? list.filter((x) => x !== sym) : [...list, sym];
  }

  function addCustom(target: 'c' | 'v') {
    const sym = customSymbol.trim();
    if (!sym) return;
    if (target === 'c' && !phonologyDraft.consonants.includes(sym)) {
      phonologyDraft.consonants = [...phonologyDraft.consonants, sym];
    } else if (target === 'v' && !phonologyDraft.vowels.includes(sym)) {
      phonologyDraft.vowels = [...phonologyDraft.vowels, sym];
    }
    customSymbol = '';
  }

  async function saveCurrentPhonology(): Promise<boolean> {
    const built = buildProfileFromDraft(phonologyDraft);
    if (!built) {
      phonologyValidationError = copy.phonEmptyTemplatesError;
      return false;
    }
    phonologyValidationError = null;
    const ok = await onSavePhonology(built);
    if (ok) {
      presetDraftNotice = false;
    }
    return ok;
  }

  function parseSylBounds(): [number, number] {
    if (sylRange === '1-3') return [1, 3];
    if (sylRange === '2-3') return [2, 3];
    return [1, 2];
  }

  async function runGenerateRoots(saveFirst = false) {
    if (saveFirst) {
      const saved = await saveCurrentPhonology();
      if (!saved) return;
    }
    const seed = parseSeedInput(seedStr, 42);
    const count = Math.max(1, Math.min(100, Number.parseInt(genCountStr, 10) || 18));
    const [minSyllables, maxSyllables] = parseSylBounds();
    const usedDigest = computePhonologyDigest(snapshot.phonology);
    const rep = await ipc.generateRootCandidates({
      seed,
      count,
      minSyllables,
      maxSyllables,
      maxAttempts: count * 60,
    });
    localBatchSeq += 1;
    const tagged = tagGeneratedCandidates(rep.candidates, Date.now() + localBatchSeq);
    onGenerateCandidatesDone(
      {
        status: rep.status,
        requested: rep.requested,
        attemptsUsed: rep.attemptsUsed,
        phonologyDigest: usedDigest,
        lexiconRev: snapshot.currentRevision,
        seed,
        minSyllables,
        maxSyllables,
      },
      tagged,
    );
  }

  function runAutoSeed() {
    const seed = parseSeedInput(seedStr, 42);
    const count = Math.max(1, Math.min(100, Number.parseInt(genCountStr, 10) || 18));
    const [minSyl, maxSyl] = parseSylBounds();
    onAutoSeedCore(seed, count, minSyl, maxSyl);
  }

  async function adoptSelectedRoot() {
    if (!selectedCandidateItem || forgeRootSubmitting || forgeRootLockedRev) return;
    const concept = catalog.swadesh100.find((c) => c.id === selectedConceptId) ?? null;
    await onAdoptForgeRoot(selectedCandidateItem, concept);
  }

  async function adoptScratchpad(spellingOnly: boolean) {
    if (scratchSubmitting || scratchLockedRev) return;
    const payload = spellingOnly ? scratchPayloadSpellingOnly : scratchPayloadWithIpa;
    if (!payload) return;
    await onAdoptScratchpad(payload);
  }

  // Live Scratchpad preview via unified backend `preview_scratchpad_word` (`3B05` / `B03B`):
  // immediately clears previous report on ANY input, mode, or revision change so stale IPA can never be adopted.
  let scratchSeq = 0;
  $effect(() => {
    const raw = scratchInput.trim();
    const mode = scratchMode;
    const _rev = snapshot.currentRevision;
    void _rev;
    const seq = ++scratchSeq;
    scratchReport = null;
    scratchError = null;
    if (!raw) {
      scratchLoading = false;
      return;
    }
    scratchLoading = true;
    void (async () => {
      try {
        const rep = await ipc.previewScratchpadWord(raw, mode);
        if (seq === scratchSeq) {
          scratchReport = rep;
          scratchError = null;
          scratchLoading = false;
        }
      } catch {
        if (seq === scratchSeq) {
          scratchReport = null;
          scratchError = copy.scratchpadPreviewFailed;
          scratchLoading = false;
        }
      }
    })();
  });
</script>

<header class="page-header compact-header">
  <h1 class="serif-title">{copy.navPhonology}</h1>
</header>

<div class="forge-layout">
  <!-- Left Column: Open Phonology Studio (B01) -->
  <section class="studio-card">
    <div class="preset-dropdown-row">
      <label class="preset-select-wrap">
        <span class="block-label">{copy.phonPresetSelectLabel}</span>
        <div class="preset-controls">
          <select class="seg-select" bind:value={selectedPresetId}>
            {#each catalog.stylePresets as preset}
              <option value={preset.id}>
                {locale === 'zh-CN' ? preset.nameZh : preset.nameEn} ({preset.consonants.length}C · {preset.vowels.length}V)
              </option>
            {/each}
          </select>
          <Button
            variant="tinted"
            size="md"
            disabled={!selectedPreset}
            onclick={() => selectedPreset && applyStylePreset(selectedPreset)}
          >
            {copy.phonPresetApplyBtn}
          </Button>
        </div>
      </label>
      {#if selectedPreset}
        <p class="preset-brief">
          {locale === 'zh-CN' ? selectedPreset.descZh : selectedPreset.descEn}
        </p>
      {/if}
    </div>

    {#if phonologyDraft.externalConflict}
      <div class="forge-lock-banner" role="alert">
        <span>{copy.phonExternalConflictBanner}</span>
        <div class="lock-banner-actions">
          <Button
            variant="ghost"
            size="sm"
            onclick={() => (phonologyDraft.externalConflict = false)}
          >
            {copy.phonKeepDraftBtn}
          </Button>
          <Button
            variant="primary"
            size="sm"
            onclick={() => {
              phonologyDraft = createPhonologyDraft(snapshot.phonology);
              phonologyValidationError = null;
            }}
          >
            {copy.phonReloadSavedBtn}
          </Button>
        </div>
      </div>
    {/if}

    {#if presetDraftNotice && phonologyDirty}
      <p class="preset-brief">{copy.phonPresetDraftHint}</p>
    {/if}

    <div class="divider"></div>

    <div class="field-block">
      <div class="block-label">{copy.phonConsonantsLabel}</div>
      <div class="chip-wrap">
        {#each phonologyDraft.consonants as c}
          <ChipToggle
            label={c}
            ipa
            checked={true}
            onclick={() => (phonologyDraft.consonants = toggleItem(phonologyDraft.consonants, c))}
          />
        {/each}
      </div>
    </div>

    <div class="field-block">
      <div class="block-label">{copy.phonVowelsLabel}</div>
      <div class="chip-wrap">
        {#each phonologyDraft.vowels as v}
          <ChipToggle
            label={v}
            ipa
            checked={true}
            onclick={() => (phonologyDraft.vowels = toggleItem(phonologyDraft.vowels, v))}
          />
        {/each}
      </div>
    </div>

    <div class="custom-add-row">
      <div class="custom-input">
        <TextInput
          id="custom-phoneme"
          label={copy.phonAddCustomPlaceholder}
          bind:value={customSymbol}
          placeholder="kʰ / ʃ / t͡ʃ / ƛ"
          ipa
        />
      </div>
      <Button variant="secondary" size="md" onclick={() => addCustom('c')}>
        {copy.phonAddCBtn}
      </Button>
      <Button variant="secondary" size="md" onclick={() => addCustom('v')}>
        {copy.phonAddVBtn}
      </Button>
    </div>

    <div class="field-block">
      <div class="block-label">{copy.phonTemplatesLabel}</div>
      <div class="chip-wrap">
        {#each ALL_TEMPLATE_CHOICES as tmpl}
          <ChipToggle
            label={tmpl}
            checked={phonologyDraft.templates.includes(tmpl)}
            onclick={() => {
              phonologyDraft.templates = toggleItem(phonologyDraft.templates, tmpl);
              if (phonologyDraft.templates.length > 0) phonologyValidationError = null;
            }}
          />
        {/each}
      </div>
    </div>

    <div class="two-col-controls">
      <TextInput
        id="forbidden-seq"
        label={copy.phonForbiddenLabel}
        bind:value={phonologyDraft.forbiddenRaw}
        placeholder="pp, tt, kk"
        mono
      />
      <label class="field-block">
        <span class="block-label">{copy.phonSegModeLabel}</span>
        <select class="assign-select" bind:value={phonologyDraft.segMode}>
          {#each segOptions as opt}
            <option value={opt.value}>{opt.label}</option>
          {/each}
        </select>
      </label>
    </div>

    {#if phonologyValidationError}
      <div class="forge-lock-banner" role="alert">
        <span>{phonologyValidationError}</span>
      </div>
    {/if}

    <div class="footer-row">
      <ChipToggle
        label={copy.phonForbidDoubles}
        checked={phonologyDraft.forbidIdentical}
        onclick={() => (phonologyDraft.forbidIdentical = !phonologyDraft.forbidIdentical)}
      />
      <div class="lock-banner-actions">
        {#if phonologyDirty}
          <StatusBadge tone="warn" label={copy.phonUnsavedBadge} />
        {/if}
        <Button variant="primary" size="md" onclick={() => void saveCurrentPhonology()}>
          {copy.phonSaveBtn}
        </Button>
      </div>
    </div>
  </section>

  <!-- Right Column: Controlled Root Forge + 100 Core Concepts + Instant Scratchpad (B01B + B03B) -->
  <div class="right-stack">
    <section class="studio-card">
      <div class="forge-head">
        <h2 class="card-heading">{copy.forgeTitle}</h2>
        <StatusBadge
          tone="brand"
          label={`${catalog.swadesh100.length - uncoveredConcepts.length} / ${catalog.swadesh100.length}`}
        />
      </div>

      <div class="forge-controls">
        <TextInput id="forge-seed" label={copy.forgeSeedLabel} bind:value={seedStr} mono />
        <TextInput id="forge-count" label={copy.forgeCountLabel} bind:value={genCountStr} mono />
        <div class="field-block">
          <div class="block-label">{copy.forgeSylLabel}</div>
          <SegmentedControl
            options={sylOptions}
            bind:value={sylRange}
            ariaLabel={copy.forgeSylLabel}
          />
        </div>
      </div>

      {#if phonologyDirty}
        <div class="forge-lock-banner" role="status">
          <span>{copy.forgeDirtyNotice}</span>
        </div>
      {/if}

      <div class="forge-actions">
        {#if phonologyDirty}
          <Button variant="primary" size="md" onclick={() => void runGenerateRoots(true)}>
            <Icons name="sparkle" size={14} />
            <span>{copy.forgeSaveAndGenerateBtn}</span>
          </Button>
          <Button variant="tinted" size="md" onclick={() => void runGenerateRoots(false)}>
            <span>{copy.forgeGenerateWithSavedBtn}</span>
          </Button>
        {:else}
          <Button variant="tinted" size="md" onclick={() => void runGenerateRoots(false)}>
            <Icons name="sparkle" size={14} />
            <span>{copy.forgeGenerateBtn}</span>
          </Button>
        {/if}
        <Button variant="secondary" size="md" disabled={phonologyDirty} onclick={runAutoSeed}>
          <Icons name="plus" size={14} />
          <span>{copy.forgeAutoSeedBtn}</span>
        </Button>
      </div>

      {#if forgeReportMeta}
        <div class="report-meta">
          <StatusBadge
            tone={forgeReportMeta.status === 'completed'
              ? 'ok'
              : forgeReportMeta.status === 'space_exhausted'
                ? 'warn'
                : 'compare'}
            label={forgeReportMeta.status === 'completed'
              ? copy.forgeStatusCompleted
              : forgeReportMeta.status === 'space_exhausted'
                ? copy.forgeStatusSpace
                : copy.forgeStatusBudget}
          />
          {#if batchStaleReason}
            <StatusBadge tone="warn" label={copy.forgeBatchOutdatedBadge} />
          {/if}
          <span class="attempts-txt">
            {forgeCandidates.length}/{forgeReportMeta.requested} · {forgeReportMeta.attemptsUsed} draws
          </span>
        </div>

        <div class="candidate-grid">
          {#each forgeCandidates as item (item.id)}
            <button
              type="button"
              class={['cand-pill', selectedCandidateId === item.id && 'selected']}
              disabled={Boolean(forgeRootLockedRev) || forgeRootOutcomeUncertain}
              onclick={() => {
                selectedCandidateId = item.id;
                if (!scratchLockedRev && !scratchOutcomeUncertain) {
                  scratchMode = 'ipa';
                  scratchInput = item.candidate.ipaSpaced;
                  onScratchEdited();
                }
              }}
            >
              <strong>{item.candidate.spelling}</strong>
              <span class="ipa-text">/{item.candidate.ipaSegments.join('')}/</span>
            </button>
          {/each}
        </div>

        {#if forgeRootLockedRev}
          <div class="forge-lock-banner" role="alert">
            <span>{interpolate(copy.forgeRefreshFailedBanner, { rev: forgeRootLockedRev.slice(0, 12) })}</span>
            <Button variant="primary" size="sm" onclick={onRetryForgeRootRefresh}>
              {copy.lexRetryRefreshBtn}
            </Button>
          </div>
        {:else if forgeRootOutcomeUncertain}
          <div class="forge-lock-banner" role="alert">
            <span>{copy.submitUncertainBanner}</span>
            <div class="lock-banner-actions">
              <Button variant="primary" size="sm" disabled={forgeRootSubmitting} onclick={() => void adoptSelectedRoot()}>
                {copy.submitRetrySameBtn}
              </Button>
              <Button variant="secondary" size="sm" onclick={onReloadCheckForgeRoot}>
                {copy.submitReloadCheckBtn}
              </Button>
            </div>
          </div>
        {/if}

        {#if selectedCandidateItem && uncoveredConcepts.length > 0}
          <div class="assign-bar">
            <label class="assign-select-wrap">
              <span>{copy.forgeAssignConceptLabel}</span>
              <select
                class="assign-select"
                bind:value={selectedConceptId}
                disabled={Boolean(forgeRootLockedRev) || forgeRootOutcomeUncertain}
              >
                {#each uncoveredConcepts as c}
                  <option value={c.id}>
                    #{c.id} · {c.zh} / {c.en} ({c.pos})
                  </option>
                {/each}
              </select>
            </label>
            <Button
              variant="primary"
              size="md"
              disabled={forgeRootSubmitting || Boolean(forgeRootLockedRev) || Boolean(batchStaleReason)}
              onclick={() => void adoptSelectedRoot()}
            >
              {copy.forgeAdoptRootBtn} ({selectedCandidateItem.candidate.spelling})
            </Button>
          </div>
        {/if}
      {/if}
    </section>

    <!-- Instant Sound-Change Scratchpad (B03B) -->
    <section class="studio-card">
      <div class="scratch-head">
        <h2 class="card-heading">{copy.scratchpadTitle}</h2>
        <SegmentedControl
          options={scratchModeOptions}
          bind:value={scratchMode}
          ariaLabel={copy.scratchpadTitle}
        />
      </div>

      <div class="scratch-rule-bar">
        {#if activeFormalRuleCount > 1}
          <span class="rule-label">{copy.scratchpadActiveRule}:</span>
          <StatusBadge
            tone="brand"
            label={copy.scratchpadActiveChainCount.replace('{n}', String(activeFormalRuleCount))}
          />
        {:else if snapshot.stageRules[0]}
          <span class="rule-label">{copy.scratchpadActiveRule}:</span>
          <code class="rule-code">{snapshot.stageRules[0].ruleSource}</code>
          {#if !snapshot.stageRules[0].active}
            <StatusBadge tone="muted" label={copy.scratchRulePaused} />
          {/if}
        {:else}
          <span class="rule-label">{copy.scratchpadNoRule}</span>
        {/if}
        <div class="sample-pills">
          <span class="sample-lbl">{copy.scratchpadTrySample}:</span>
          <button
            type="button"
            class="mini-sample"
            onclick={() => {
              scratchMode = 'spelling';
              scratchInput = 'apa';
            }}>apa</button
          >
          <button
            type="button"
            class="mini-sample"
            onclick={() => {
              scratchMode = 'spelling';
              scratchInput = 'upu';
            }}>upu</button
          >
          <button
            type="button"
            class="mini-sample"
            onclick={() => {
              scratchMode = 'spelling';
              scratchInput = 'shapa';
            }}>shapa</button
          >
        </div>
      </div>

      <div class="scratch-row">
        <div class="scratch-input">
          <TextInput
            id="scratch-word"
            label={copy.scratchpadInputLabel}
            bind:value={scratchInput}
            placeholder={copy.scratchpadPlaceholder}
            ipa
            disabled={Boolean(scratchLockedRev) || scratchOutcomeUncertain}
            oninput={onScratchEdited}
          />
        </div>
        {#if scratchMode === 'ipa' && scratchInput.trim()}
          <div class="scratch-input">
            <TextInput
              id="scratch-orth-confirm"
              label={copy.scratchSpellingConfirmLabel}
              bind:value={scratchSpellingOverride}
              disabled={Boolean(scratchLockedRev) || scratchOutcomeUncertain}
            />
          </div>
        {/if}
      </div>

      {#if scratchLockedRev}
        <div class="forge-lock-banner" role="alert">
          <span>{interpolate(copy.scratchRefreshFailedBanner, { rev: scratchLockedRev.slice(0, 12) })}</span>
          <Button variant="primary" size="sm" onclick={onRetryScratchRefresh}>
            {copy.lexRetryRefreshBtn}
          </Button>
        </div>
      {:else if scratchOutcomeUncertain}
        <div class="forge-lock-banner" role="alert">
          <span>{copy.submitUncertainBanner}</span>
          <div class="lock-banner-actions">
            <Button
              variant="primary"
              size="sm"
              disabled={scratchSubmitting}
              onclick={() => void adoptScratchpad(!scratchPayloadWithIpa)}
            >
              {copy.submitRetrySameBtn}
            </Button>
            <Button variant="secondary" size="sm" onclick={onReloadCheckScratch}>
              {copy.submitReloadCheckBtn}
            </Button>
          </div>
        </div>
      {/if}

      <div class="scratch-actions">
        <Button
          variant="primary"
          size="md"
          disabled={scratchLoading || scratchSubmitting || Boolean(scratchLockedRev) || !scratchPayloadWithIpa}
          onclick={() => void adoptScratchpad(false)}
        >
          {copy.scratchpadAddBtn}
        </Button>
        <Button
          variant="secondary"
          size="md"
          disabled={scratchSubmitting || Boolean(scratchLockedRev) || !scratchPayloadSpellingOnly}
          onclick={() => void adoptScratchpad(true)}
        >
          {copy.scratchpadAddSpellingOnlyBtn}
        </Button>
      </div>

      {#if scratchLoading}
        <div class="scratch-status-note">{copy.scratchpadPreviewLoading}</div>
      {:else if scratchError}
        <div class="scratch-status-note" role="alert">
          <StatusBadge tone="danger" label={scratchError} />
        </div>
      {:else if scratchCurrentReport && scratchCurrentReport.inputSegments.length > 0}
        <div class="scratch-result ipa-text">
          <span class="scratch-tag">{copy.scratchpadUnderlyingLabel}</span>
          <span class="scratch-in">/{scratchCurrentReport.inputSegments.join(' ')}/</span>
          {#if scratchCurrentReport.predictedFormalSegments}
            <span class="scratch-arrow">→</span>
            <span class="scratch-tag">{copy.scratchpadFormalLabel}</span>
            <strong class="scratch-out">/{scratchCurrentReport.predictedFormalSegments.join('')}/</strong>
            {#if scratchCurrentReport.activeRuleChain.length === 1}
              <code class="scratch-rule">{scratchCurrentReport.activeRuleChain[0]}</code>
            {:else if scratchCurrentReport.activeRuleChain.length > 1}
              <code class="scratch-rule">
                {copy.scratchpadActiveChainCount.replace('{n}', String(scratchCurrentReport.activeRuleChain.length))}
              </code>
            {/if}
          {:else if scratchCurrentReport.ruleError}
            <StatusBadge tone="danger" label={scratchCurrentReport.ruleError} />
          {/if}
        </div>
        {#if scratchCurrentReport.unregisteredSegments.length > 0}
          <div class="scratch-status-note">
            <StatusBadge
              tone="warn"
              label={copy.scratchpadUnregisteredWarn.replace(
                '{segs}',
                scratchCurrentReport.unregisteredSegments.join(', '),
              )}
            />
          </div>
        {/if}
      {/if}
    </section>
  </div>
</div>

<style>
  .page-header {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding-bottom: 12px;
    border-bottom: 1px solid var(--hairline-subtle);
  }

  .page-header h1 {
    margin: 0;
    font-size: 20px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .compact-header {
    padding-bottom: 8px;
  }

  .forge-layout {
    display: grid;
    grid-template-columns: minmax(0, 1.05fr) minmax(0, 1fr);
    gap: 18px;
    align-items: start;
  }

  .right-stack {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  .studio-card {
    min-width: 0;
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    border-radius: var(--radius-lg);
    padding: 20px;
    box-shadow: var(--shadow-sm);
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .card-heading {
    margin: 0;
    font-family: var(--font-serif);
    font-size: 16.5px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .preset-dropdown-row {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .preset-select-wrap {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .preset-controls {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .preset-controls .seg-select {
    flex: 1;
    min-width: 0;
  }

  .preset-brief {
    margin: 0;
    font-size: 12px;
    color: var(--ink-muted);
    line-height: 1.5;
  }

  .divider {
    height: 1px;
    background: var(--hairline-subtle);
  }

  .field-block {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  .block-label {
    font-size: 12px;
    font-weight: 500;
    line-height: 18px;
    color: var(--ink-secondary);
  }

  .chip-wrap {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .custom-add-row,
  .scratch-row {
    display: flex;
    align-items: flex-end;
    gap: 8px;
  }

  .custom-input,
  .scratch-input {
    flex: 1;
    min-width: 0;
  }

  .two-col-controls {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
    align-items: end;
  }

  .footer-row,
  .forge-head,
  .forge-actions,
  .report-meta {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .forge-controls {
    display: grid;
    grid-template-columns: minmax(0, 0.8fr) minmax(0, 0.8fr) minmax(0, 1.2fr);
    gap: 10px;
    align-items: end;
  }

  .attempts-txt {
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: var(--ink-muted);
  }

  .candidate-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 7px;
  }

  .cand-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 11px;
    border-radius: var(--radius-pill);
    border: 1px solid var(--hairline-strong);
    background: var(--surface-canvas);
    font-family: var(--font-ui);
    font-size: 12.5px;
    cursor: pointer;
    transition: all var(--dur-micro) ease;
  }

  .cand-pill:hover,
  .cand-pill.selected {
    border-color: var(--brand-ink);
    background: var(--brand-wash);
    color: var(--brand-ink);
  }

  .assign-bar {
    display: flex;
    align-items: flex-end;
    gap: 10px;
    flex-wrap: wrap;
    padding-top: 10px;
    border-top: 1px solid var(--hairline-subtle);
  }

  .assign-select-wrap {
    flex: 1;
    min-width: 200px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
    color: var(--ink-secondary);
  }

  .assign-select {
    height: var(--h-control-md);
    padding: 0 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--hairline-strong);
    background: var(--surface-elevated);
    color: var(--ink-primary);
    font-family: var(--font-ui);
    font-size: 13px;
  }

  .scratch-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .scratch-rule-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
    padding: 8px 11px;
    border-radius: var(--radius-sm);
    background: var(--surface-canvas);
    border: 1px solid var(--hairline-subtle);
    font-size: 12px;
  }

  .rule-label,
  .sample-lbl {
    color: var(--ink-muted);
  }

  .rule-code {
    font-weight: 600;
    color: var(--brand-ink);
  }

  .sample-pills {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }

  .mini-sample {
    border: 1px solid var(--hairline-strong);
    background: var(--surface-elevated);
    color: var(--brand-ink);
    font-family: var(--font-mono);
    font-size: 11.5px;
    padding: 2px 7px;
    border-radius: var(--radius-pill);
    cursor: pointer;
  }

  .mini-sample:hover {
    background: var(--brand-wash);
    border-color: var(--brand-ink);
  }

  .scratch-actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .forge-lock-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
    padding: 9px 12px;
    border-radius: var(--radius-sm);
    background: var(--status-warn-bg);
    border: 1px solid color-mix(in srgb, var(--status-warn) 38%, transparent);
    color: var(--ink-primary);
    font-size: 12.5px;
  }

  .lock-banner-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .scratch-status-note {
    font-size: 12px;
    color: var(--ink-muted);
  }

  .scratch-tag {
    font-family: var(--font-ui);
    font-size: 11px;
    color: var(--ink-muted);
  }

  .scratch-result {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
    padding: 10px 14px;
    border-radius: var(--radius-md);
    background: var(--surface-mat);
    border: 1px solid var(--hairline-subtle);
    font-size: 16px;
  }

  .scratch-in {
    color: var(--ink-muted);
  }

  .scratch-out {
    color: var(--brand-ink);
  }

  .scratch-rule {
    margin-left: auto;
    font-size: 12px;
    color: var(--ink-secondary);
  }

  @container canvas (max-width: 900px) {
    .forge-layout,
    .two-col-controls,
    .forge-controls {
      grid-template-columns: 1fr;
    }
  }
</style>
