<script lang="ts">
  import { tick } from 'svelte';
  import PhonologyPresetPicker from '../components/PhonologyPresetPicker.svelte';
  import Button from '../components/Button.svelte';
  import ChipToggle from '../components/ChipToggle.svelte';
  import Icons from '../components/Icons.svelte';
  import SegmentedControl from '../components/SegmentedControl.svelte';
  import StatusBadge from '../components/StatusBadge.svelte';
  import TextInput from '../components/TextInput.svelte';
  import {
    buildAstraSampleRecipeV2,
    buildWordShapeV2FromDraft,
    recipeIssue,
    buildProfileFromDraft,
    buildScratchpadAdoptionPayload,
    computeDraftPhonologyDigest,
    computePhonologyDigest,
    createPhonologyDraft,
    formatForbiddenSegmentSequences,
    formatWeightedTemplates,
    formatWeightedUnits,
    isCandidateBatchStale,
    isConceptCovered,
    isPhonologyDraftDirty,
    isScratchpadReportCurrent,
    parseSeedInput,
    renderSpellingFromSegments,
    tagGeneratedCandidates,
    validateSyllableRange,
    type ForgeCandidateItem,
    type ForgeReportMeta,
    type PhonologyDraftState,
    type ScratchpadAdoptionPayload,
  } from '../lib/forgeHelpers';
  import { formatRuleDetail, interpolate, t, type UiLocale } from '../lib/i18n';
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
    minSyl: number;
    maxSyl: number;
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
    onAutoSeedCore: (seed: number, count: number, minSyl: number, maxSyl: number) => Promise<void>;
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
    minSyl = $bindable(),
    maxSyl = $bindable(),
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
  let showV2Recipe = $state(false);
  let forgeRangeError = $state<string | null>(null);

  const savedPhonologyDigest = $derived(computePhonologyDigest(snapshot.phonology));
  const draftPhonologyDigest = $derived(computeDraftPhonologyDigest(phonologyDraft));
  const phonologyDirty = $derived(isPhonologyDraftDirty(phonologyDraft, snapshot.phonology));
  const batchStaleReason = $derived(
    isCandidateBatchStale(forgeReportMeta, savedPhonologyDigest, draftPhonologyDigest),
  );
  const draftRecipe = $derived(buildWordShapeV2FromDraft(phonologyDraft));
  const fixedLength = $derived(draftRecipe?.enabled ? draftRecipe.fixedSyllableSequence.length : 0);
  const sylRangeValidationKey = $derived(
    fixedLength > 6 ? 'invalid_fixed_sequence' : fixedLength ? null : validateSyllableRange(minSyl, maxSyl),
  );
  let filling = $state(false);
  let generating = $state(false);
  let resultsHeading = $state<HTMLHeadingElement>();
  let generationSeq = 0;
  $effect(() => () => { generationSeq += 1; });

  // Six fixed lengths and every legal interval. The draft retains its own
  // bounds while a fixed template temporarily controls generation.
  const lengths = [1, 2, 3, 4, 5, 6];
  const intervals = lengths.flatMap(min => lengths.filter(max => max > min).map(max => ({ min, max })));

  function chooseRange(value: string) {
    const [min, max] = value.split('-').map(Number);
    if (fixedLength || !lengths.includes(min) || !lengths.includes(max) || min > max) return;
    minSyl = min;
    maxSyl = max;
    forgeRangeError = null;
  }

  function loadAstraRecipeIntoDraft() {
    const sample = buildAstraSampleRecipeV2();
    phonologyDraft.v2Enabled = true;
    phonologyDraft.v2Label = sample.label;
    phonologyDraft.v2RecipeVersion = sample.recipeVersion;
    phonologyDraft.v2LengthWeights = { ...sample.lengthWeights };
    phonologyDraft.v2OnsetsRaw = formatWeightedUnits(sample.onsets);
    phonologyDraft.v2NucleiRaw = formatWeightedUnits(sample.nuclei);
    phonologyDraft.v2CodasRaw = formatWeightedUnits(sample.codas);
    phonologyDraft.v2FixedSeqRaw = sample.fixedSyllableSequence.join('.');
    phonologyDraft.v2TemplatesRaw = formatWeightedTemplates(sample.templates);
    phonologyDraft.v2ForbiddenSegsRaw = formatForbiddenSegmentSequences(
      sample.forbiddenSegmentSequences,
    );
    phonologyDraft.v2ForbiddenSpellRaw = sample.forbiddenSpellingSubstrings.join(', ');
    showV2Recipe = true;
    minSyl = 2;
    maxSyl = 2;
  }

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

  const uncoveredConcepts = $derived.by(() =>
    catalog.swadesh100.filter((c) => !isConceptCovered(c, snapshot.senses)),
  );

  $effect(() => {
    if (!forgeRootOutcomeUncertain && !forgeRootSubmitting && uncoveredConcepts.length > 0 && !uncoveredConcepts.some((c) => c.id === selectedConceptId)) {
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
      phonologyValidationError = formatRuleDetail(locale, recipeIssue(draftRecipe)) ?? copy.phonEmptyTemplatesError;
      return false;
    }
    phonologyValidationError = null;
    const ok = await onSavePhonology(built);
    if (ok) {
      presetDraftNotice = false;
    }
    return ok;
  }

  function generationInputs(useDraft: boolean, bulk: boolean) {
    const recipe = useDraft ? draftRecipe : snapshot.phonology.wordShapeV2 ?? null;
    const fixed = recipe?.enabled ? recipe.fixedSyllableSequence.length : 0;
    const minSyllables = fixed || minSyl;
    const maxSyllables = fixed || maxSyl;
    const count = Number(genCountStr);
    const issue = recipeIssue(recipe) ?? validateSyllableRange(minSyllables, maxSyllables);
    forgeRangeError = formatRuleDetail(locale, issue);
    if (issue) return null;
    if (!/^\d+$/.test(genCountStr.trim()) || count < 1 || count > (bulk ? 100 : 500)) {
      forgeRangeError = bulk ? copy.forgeBulkRange : formatRuleDetail(locale, 'invalid_root_count');
      return null;
    }
    return { seed: parseSeedInput(seedStr, 42), count, minSyllables, maxSyllables };
  }

  async function runGenerateRoots(saveFirst = false) {
    if (generating || filling || forgeRootLockedRev || forgeRootSubmitting || forgeRootOutcomeUncertain) return;
    const input = generationInputs(saveFirst, false);
    if (!input) return;
    const seq = ++generationSeq;
    generating = true;
    try {
      if (saveFirst && !(await saveCurrentPhonology())) return;
      if (seq !== generationSeq) return;
      const usedDigest = computePhonologyDigest(snapshot.phonology);
      const lexiconRev = snapshot.currentRevision;
      const rep = await ipc.generateRootCandidates({ ...input, maxAttempts: input.count * 60 });
      if (seq !== generationSeq || lexiconRev !== snapshot.currentRevision) return;
      localBatchSeq += 1;
      const tagged = tagGeneratedCandidates(rep.candidates, Date.now() + localBatchSeq);
      onGenerateCandidatesDone(
        {
          ...input,
          status: rep.status,
          requested: rep.requested,
          attemptsUsed: rep.attemptsUsed,
          phonologyDigest: usedDigest,
          lexiconRev,
          recipeVersion: rep.recipeVersion,
          lengthDistribution: rep.lengthDistribution,
          rejectionSummary: rep.rejectionSummary,
        },
        tagged,
      );
      await tick();
      if (seq === generationSeq && resultsHeading) {
        const top = resultsHeading.getBoundingClientRect().top;
        if (top < 48 || top > window.innerHeight - 140) {
          resultsHeading.scrollIntoView({ block: 'center' });
        }
      }
    } catch {
      if (seq === generationSeq) forgeRangeError = copy.forgeGenerateFailed;
    } finally {
      if (seq === generationSeq) generating = false;
    }
  }

  async function runAutoSeed() {
    if (generating || filling || phonologyDirty || forgeRootLockedRev || forgeRootSubmitting || forgeRootOutcomeUncertain) return;
    const input = generationInputs(false, true);
    if (!input) return;
    generationSeq += 1;
    filling = true;
    try {
      await onAutoSeedCore(input.seed, input.count, input.minSyllables, input.maxSyllables);
    } finally {
      filling = false;
    }
  }

  async function adoptSelectedRoot() {
    if (generating || filling || !selectedCandidateItem || forgeRootSubmitting || forgeRootLockedRev) return;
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
  <button class="jump-to-phonology" type="button" onclick={() => {
    document.getElementById('phonology-settings')?.focus();
  }}>{locale === 'zh-CN' ? '调整音系' : 'Edit phonology'} ↓</button>
</header>

<div class="forge-layout">
  <!-- Left Column: Open Phonology Studio (B01) -->
  <section id="phonology-settings" tabindex="-1" class="studio-card">
    <div class="preset-dropdown-row">
      <div class="block-label">{copy.phonPresetSelectLabel}</div>
      <div class="preset-controls">
        <PhonologyPresetPicker
          presets={catalog.stylePresets}
          label={copy.phonPresetSelectLabel}
          {locale}
          bind:value={selectedPresetId}
        />
        <Button
          variant="tinted"
          size="md"
          disabled={!selectedPreset}
          onclick={() => selectedPreset && applyStylePreset(selectedPreset)}
        >
          {copy.phonPresetApplyBtn}
        </Button>
      </div>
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

    <details class="inventory" open={!!phonologyValidationError}>
      <summary>{locale === 'zh-CN' ? '音库与音节模板' : 'Inventory and syllable templates'} · {phonologyDraft.consonants.length} C / {phonologyDraft.vowels.length} V</summary>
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

    </details>

    <div class="v2-recipe-box">
      <button type="button" class="recipe-toggle" aria-expanded={showV2Recipe}
        onclick={() => showV2Recipe = !showV2Recipe}>
        {showV2Recipe ? '▾' : '▸'} {copy.forgeV2Toggle}
        {#if phonologyDraft.v2Enabled} · {locale === 'zh-CN' ? '已启用' : 'Enabled'}{/if}
      </button>
      {#if showV2Recipe}
        <div class="lock-banner-actions">
          <label class="forge-check">
            <input type="checkbox" bind:checked={phonologyDraft.v2Enabled} />
            {copy.forgeV2EnableLabel}
          </label>
          <Button size="sm" onclick={loadAstraRecipeIntoDraft}>{copy.forgeV2LoadAstraBtn}</Button>
        </div>
      {/if}
      {#if phonologyDraft.v2Enabled || phonologyDraft.v2Saved}
        <div class="recipe-advice">{copy.forgeOldWriter}</div>
      {/if}
      {#if showV2Recipe}
        <div class="v2-recipe-grid">
          <TextInput id="v2-onsets" label={copy.forgeV2OnsetsLabel} bind:value={phonologyDraft.v2OnsetsRaw} mono />
          <TextInput id="v2-nuclei" label={copy.forgeV2NucleiLabel} bind:value={phonologyDraft.v2NucleiRaw} mono />
          <TextInput id="v2-codas" label={copy.forgeV2CodasLabel} bind:value={phonologyDraft.v2CodasRaw} mono />
          <TextInput id="v2-fixed" label={copy.forgeV2FixedSeqLabel} bind:value={phonologyDraft.v2FixedSeqRaw} mono placeholder="VC.CCV" />
          <TextInput id="v2-tmpls" label={copy.forgeV2TemplatesLabel} bind:value={phonologyDraft.v2TemplatesRaw} mono />
          <TextInput id="v2-ban-seg" label={copy.forgeV2ForbiddenSegsLabel} bind:value={phonologyDraft.v2ForbiddenSegsRaw} mono />
          <TextInput id="v2-ban-sp" label={copy.forgeV2ForbiddenSpellLabel} bind:value={phonologyDraft.v2ForbiddenSpellRaw} mono />
        </div>
      {/if}
    </div>

    {#if phonologyValidationError}
      <div class="forge-lock-banner" role="alert">
        <span>{phonologyValidationError}</span>
      </div>
    {/if}

    <div class="footer-row">
      <label class="forge-check">
        <input type="checkbox" bind:checked={phonologyDraft.forbidIdentical} />
        {copy.phonForbidDoubles}
      </label>
      <div class="lock-banner-actions">
        {#if phonologyDirty}
          <StatusBadge tone="warn" label={copy.phonUnsavedBadge} />
        {/if}
        <Button size="md" disabled={generating || filling} onclick={() => void saveCurrentPhonology()}>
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
        <span class="coverage">
          {locale === 'zh-CN' ? '核心概念' : 'Core concepts'}
          {catalog.swadesh100.length - uncoveredConcepts.length} / {catalog.swadesh100.length}
        </span>
      </div>

      <div class="forge-controls">
        <TextInput id="forge-seed" label={copy.forgeSeedLabel} bind:value={seedStr} mono />
        <TextInput id="forge-count" label={copy.forgeCountLabel} bind:value={genCountStr} mono />
        <div class="field-block">
          <label class="block-label" for="syllable-range">{copy.forgeSylLabel}</label>
          <select id="syllable-range" class="assign-select"
            disabled={fixedLength > 0}
            value={fixedLength > 6 ? '' : `${fixedLength || minSyl}-${fixedLength || maxSyl}`}
            onchange={event => chooseRange(event.currentTarget.value)}>
            {#if sylRangeValidationKey}<option value="">—</option>{/if}
            <optgroup label={locale === 'zh-CN' ? '固定音节数' : 'Fixed length'}>
              {#each lengths as n}<option value={`${n}-${n}`}>{n}</option>{/each}
            </optgroup>
            <optgroup label={locale === 'zh-CN' ? '音节数范围' : 'Length range'}>
              {#each intervals as range}
                <option value={`${range.min}-${range.max}`}>{range.min}–{range.max}</option>
              {/each}
            </optgroup>
          </select>
          {#if fixedLength}
            <div class="recipe-advice">{copy.forgeFixedHint}</div>
          {/if}
        </div>
      </div>

      {#if sylRangeValidationKey || forgeRangeError}
        <div class="forge-lock-banner" role="alert">
          <span>{forgeRangeError ?? formatRuleDetail(locale, sylRangeValidationKey)}</span>
        </div>
      {/if}

      {#if phonologyDirty}
        <div class="forge-lock-banner" role="status">
          <span>{copy.forgeDirtyNotice}</span>
        </div>
      {/if}

      <div class="forge-actions">
        {#if phonologyDirty}
          <Button variant="primary" size="md" disabled={generating || filling || forgeRootSubmitting || !!forgeRootLockedRev || forgeRootOutcomeUncertain} onclick={() => void runGenerateRoots(true)}>
            <Icons name="sliders" size={14} />
            <span>{copy.forgeSaveAndGenerateBtn}</span>
          </Button>
          <Button variant="tinted" size="md" disabled={generating || filling || forgeRootSubmitting || !!forgeRootLockedRev || forgeRootOutcomeUncertain} onclick={() => void runGenerateRoots(false)}>
            <span>{copy.forgeGenerateWithSavedBtn}</span>
          </Button>
        {:else}
          <Button variant="primary" size="md" disabled={generating || filling || forgeRootSubmitting || !!forgeRootLockedRev || forgeRootOutcomeUncertain} onclick={() => void runGenerateRoots(false)}>
            <Icons name="sliders" size={14} />
            <span>{copy.forgeGenerateBtn}</span>
          </Button>
        {/if}
        <Button variant="secondary" size="md" disabled={generating || filling || phonologyDirty || forgeRootSubmitting || Boolean(forgeRootLockedRev) || forgeRootOutcomeUncertain} onclick={runAutoSeed}>
          <Icons name="plus" size={14} />
          <span>{copy.forgeAutoSeedBtn}</span>
        </Button>
      </div>

      {#if generating}
        <p role="status">{locale === 'zh-CN' ? '正在生成候选词根…' : 'Generating root candidates…'}</p>
      {/if}
      {#if forgeReportMeta}
        <h3 bind:this={resultsHeading} class="results-heading" aria-live="polite">{locale === 'zh-CN' ? '候选词根' : 'Root candidates'} · {forgeCandidates.length}</h3>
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
            {#if forgeReportMeta.recipeVersion === 2} · v2{/if}
          </span>
        </div>

        <div class="candidate-grid">
          {#each forgeCandidates as item (item.id)}
            <button
              type="button"
              aria-pressed={selectedCandidateId === item.id}
              class={['cand-pill', selectedCandidateId === item.id && 'selected']}
              disabled={generating || Boolean(forgeRootLockedRev) || forgeRootOutcomeUncertain}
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
              <span class="ipa-text">
                /{item.candidate.templateBoundaries && item.candidate.templateBoundaries.length > 1
                  ? item.candidate.templateBoundaries.map((s) => s.join('')).join('·')
                  : item.candidate.ipaSegments.join('')}/
              </span>
            </button>
          {/each}
        </div>

        {#if forgeReportMeta.lengthDistribution && Object.keys(forgeReportMeta.lengthDistribution).length > 0}
          <details open={forgeReportMeta.status !== 'completed'}>
            <summary>{copy.forgeLengthDistLabel}</summary>
          <div class="meta-dist-line">
            {#each Object.entries(forgeReportMeta.lengthDistribution) as [len, cnt]}
              <span class="dist-chip">{len}σ: {cnt}</span>
            {/each}
            {#if forgeReportMeta.status !== 'completed' && forgeReportMeta.rejectionSummary && Object.keys(forgeReportMeta.rejectionSummary).length > 0}
              <span>· {copy.forgeRejectSummaryLabel}:</span>
              {#each Object.entries(forgeReportMeta.rejectionSummary) as [reason, cnt]}
                <span class="dist-chip">{reason}={cnt}</span>
              {/each}
            {/if}
          </div>
          </details>
        {/if}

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
                disabled={generating || Boolean(forgeRootLockedRev) || forgeRootOutcomeUncertain}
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
              disabled={generating || filling || forgeRootOutcomeUncertain || forgeRootSubmitting || Boolean(forgeRootLockedRev) || Boolean(batchStaleReason)}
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
  .jump-to-phonology {
    display: none; cursor: pointer; border: 0; font: inherit; padding: 5px;
    background: transparent; color: var(--brand-ink);
  }
  .page-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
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
    grid-template-columns: minmax(310px, 0.85fr) minmax(0, 1.25fr);
    gap: 18px;
    align-items: start;
  }

  @container canvas (min-width: 700px) {
    .forge-layout > .studio-card {
      border-right: 1px solid var(--hairline-subtle);
      border-bottom: 0;
      padding-right: 18px;
    }
  }

  .results-heading { margin: 4px 0 0; font: 600 17px var(--font-serif); }
  .inventory > div { margin-top: 14px; }
  summary { font-size: 13px; color: var(--ink-secondary); cursor: pointer; }
  .right-stack {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  .studio-card {
    min-width: 0;
    padding: 4px 0 16px;
    border-bottom: 1px solid var(--hairline-subtle);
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

  .preset-controls {
    display: flex;
    align-items: center;
    gap: 9px;
  }

  .preset-brief {
    margin: 2px 0 0;
    text-wrap: pretty;
    font-size: 12px;
    color: var(--ink-muted);
    line-height: 1.5;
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
    align-items: start;
  }

  .attempts-txt {
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: var(--ink-muted);
  }

  .candidate-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 215px), 1fr));
    max-height: 300px;
    overflow: auto;
    border-block: 1px solid var(--hairline-strong);
  }

  .cand-pill {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    text-align: left;
    min-width: 0;
    overflow-wrap: anywhere;
    gap: 12px;
    padding: 9px 10px;
    border: 0;
    border-left: 2px solid transparent;
    border-bottom: 1px solid var(--hairline-subtle);
    background: transparent;
    color: var(--ink-primary);
    font: 14px var(--font-ui);
    cursor: pointer;
  }
  .cand-pill span { font-size: 16px; color: var(--ink-secondary); }
  .cand-pill:focus-visible { outline-offset: -2px; }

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
    width: 100%;
    height: var(--h-control-md);
    min-width: 0;
    max-width: 100%;
    appearance: none;
    cursor: pointer;
    padding: 0 29px 0 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--hairline-strong);
    background:
      linear-gradient(45deg, transparent 44%, var(--ink-secondary) 45% 65%, transparent 66%) right 15px center / 5px 5px no-repeat,
      linear-gradient(-45deg, transparent 44%, var(--ink-secondary) 45% 65%, transparent 66%) right 11px center / 5px 5px no-repeat,
      var(--surface-elevated);
    color: var(--ink-primary);
    font-family: var(--font-ui);
    font-size: 13px;
  }

  .assign-select:disabled { cursor: default; background: var(--surface-subtle); }
  .assign-select:hover:enabled { border-color: var(--brand-ink); }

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

  .recipe-advice {
    font-size: 12px;
    line-height: 1.45;
    color: var(--ink-secondary);
  }

  .mini-sample {
    min-height: 24px;
    min-width: 24px;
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

  .v2-recipe-box { display: flex; flex-direction: column; gap: 10px; }
  .recipe-toggle {
    color: var(--ink-secondary); font: inherit; text-align: start;
    background: transparent; padding: 0; border: 0; cursor: pointer;
  }
  .forge-check { display: inline-flex; align-items: center; gap: 6px; font-size: 13px; }
  .forge-check input { accent-color: var(--brand-fill); margin: 0; }
  .coverage { font-size: 12px; color: var(--ink-secondary); font-variant-numeric: tabular-nums; }
  #syllable-range { width: 100%; min-width: 0; }

  .v2-recipe-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
    align-items: end;
  }

  .meta-dist-line {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
    font-size: 11.5px;
    color: var(--ink-muted);
  }

  .dist-chip {
    display: inline-flex;
    align-items: center;
    padding: 1px 7px;
    border-radius: var(--radius-pill);
    background: var(--surface-mat);
    border: 1px solid var(--hairline-subtle);
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--ink-secondary);
  }

  @container canvas (min-width: 700px) and (max-width: 940px) {
    .studio-card { gap: 12px; }
    .forge-layout { gap: 12px; }
    .forge-controls { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .forge-controls > .field-block { grid-column: 1 / -1; }
    .two-col-controls, .v2-recipe-grid { grid-template-columns: minmax(0, 1fr); }
    .footer-row, .sample-pills, .lock-banner-actions { flex-wrap: wrap; }
  }

  @container canvas (max-width: 699px) {
    .right-stack { grid-row: 1; }
    .jump-to-phonology { display: block; }
    .forge-controls { grid-template-columns: repeat(3, minmax(0, 1fr)); }
    .forge-layout,
    .two-col-controls,
    .v2-recipe-grid {
      grid-template-columns: 1fr;
    }
  }
  @container canvas (max-width: 450px) {
    .forge-controls { grid-template-columns: 1fr; }
  }
</style>
