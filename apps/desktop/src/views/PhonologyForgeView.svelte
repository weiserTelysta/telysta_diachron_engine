<script lang="ts">
  import { createImeGuard } from '../lib/ime';
  import { tick, untrack } from 'svelte';
  import PhonologyPresetPicker from '../components/PhonologyPresetPicker.svelte';
  import Button from '../components/Button.svelte';
  import ChipToggle from '../components/ChipToggle.svelte';
  import Icons from '../components/Icons.svelte';
  import IpaReferencePicker from '../components/IpaReferencePicker.svelte';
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
    type IpaReferenceEntry,
    type PhonologyProfile,
    type PhonologyStylePreset,
    type ProjectSnapshot,
    type ReferenceCatalog,
    type ScratchpadInputMode,
    type ScratchpadPreviewReport,
  } from '../lib/ipc';
  import { paginateItems } from '../lib/lexiconQuery';
  import {
    attachPageKeyNav,
    captureFocusedItemIndex,
    computePageCapacity,
    createViewportCapacityObserver,
    pickVisibleResizeAnchor,
    resolvePageAfterResize,
    restoreFocusAfterPageTurn,
    shouldIgnorePageKeyNav,
  } from '../lib/viewportPagination';

  type ForgeStep = 'phonology' | 'roots' | 'scratchpad';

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
    onRetryPendingForgeRoot: () => void;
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
    onRetryPendingForgeRoot,
    onRetryForgeRootRefresh,
    onReloadCheckForgeRoot,
    onAdoptScratchpad,
    onRetryScratchRefresh,
    onReloadCheckScratch,
  }: Props = $props();

  const copy = $derived(t(locale));

  // Non-blocking 3-step workflow (`UX02`): open on Roots if candidates are already present, otherwise Phonology.
  let activeStep = $state<ForgeStep>(untrack(() => (forgeCandidates.length > 0 ? 'roots' : 'phonology')));
  let customSymbol = $state('');
  let orthGrapheme = $state('');
  let orthPhoneme = $state('');
  let showIpaPicker = $state(false);
  let phonologyValidationError = $state<string | null>(null);
  let presetDraftNotice = $state(false);
  let scratchSpellingOverride = $state('');
  let showV2Recipe = $state(false);
  let forgeRangeError = $state<string | null>(null);

  // Viewport-height pagination for candidate grid (`UX01` + `UX02`)
  let candViewportEl = $state<HTMLDivElement | null>(null);
  let candPage = $state(1);
  let candPageSize = $state(12);
  let candCols = $state(2);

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
  let generationSeq = 0;
  $effect(() => () => {
    generationSeq += 1;
  });

  const lengths = [1, 2, 3, 4, 5, 6];
  const intervals = lengths.flatMap((min) =>
    lengths.filter((max) => max > min).map((max) => ({ min, max })),
  );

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

  let localBatchSeq = 0;
  const candPageSlice = $derived(paginateItems(forgeCandidates, candPage, candPageSize));
  // Strictly bind adoption to an item VISIBLE on the current page (`N02`)
  const visibleSelectedCandidate = $derived(
    candPageSlice.items.find((item) => item.id === selectedCandidateId) ?? null,
  );
  // Explicit scratchpad handoff confirmation state (`N01`)
  let pendingScratchCandidate = $state<ForgeCandidateItem | null>(null);
  const canSendToScratchpad = $derived(
    Boolean(visibleSelectedCandidate) &&
      !generating &&
      !scratchSubmitting &&
      !scratchLockedRev &&
      !scratchOutcomeUncertain,
  );

  // Clear stale inline replace prompt if page changes or batch refreshes
  $effect(() => {
    const curVisible = visibleSelectedCandidate;
    if (pendingScratchCandidate && (!curVisible || curVisible.id !== pendingScratchCandidate.id)) {
      pendingScratchCandidate = null;
    }
  });

  function sendCandidateToScratchpad(item: ForgeCandidateItem, confirmed = false) {
    if (scratchSubmitting || scratchLockedRev || scratchOutcomeUncertain) return;
    if (!confirmed && scratchInput.trim().length > 0) {
      pendingScratchCandidate = item;
      return;
    }
    pendingScratchCandidate = null;
    scratchMode = 'ipa';
    scratchInput = item.candidate.ipaSpaced;
    onScratchEdited();
    activeStep = 'scratchpad';
  }

  // Observe candidate viewport container to compute exact non-scrolling page capacity (`UX01` / `N03`)
  $effect(() => {
    const el = candViewportEl;
    if (!el || activeStep !== 'roots') return;
    const handle = createViewportCapacityObserver(
      el,
      ({ width, height }) => {
        const cols = width >= 780 ? 3 : width >= 460 ? 2 : 1;
        candCols = cols;
        return computePageCapacity({
          availableHeight: height,
          reservedHeight: 4,
          rowHeight: 45,
          columns: cols,
          minRows: 2,
        });
      },
      (nextSize) => {
        const currentItems = untrack(() => forgeCandidates);
        const currentPage = untrack(() => candPage);
        const curSlice = paginateItems(currentItems, currentPage, untrack(() => candPageSize));
        const visibleIds = curSlice.items.map((item) => item.id);
        const anchorId = pickVisibleResizeAnchor(
          visibleIds,
          untrack(() => selectedCandidateId),
        );
        candPageSize = nextSize;
        candPage = resolvePageAfterResize({
          items: currentItems,
          getId: (item) => item.id,
          anchorId,
          fallbackId: visibleIds[0] ?? null,
          currentPage,
          newPageSize: nextSize,
        });
      },
    );
    const detachKeys = attachPageKeyNav(el, handleCandidateGridKeydown);
    return () => {
      detachKeys();
      handle.disconnect();
    };
  });

  // Clamp candidate page when items are adopted/removed
  $effect(() => {
    if (candPage > candPageSlice.totalPages) {
      candPage = candPageSlice.totalPages;
    }
  });

  function handleCandidateGridKeydown(event: KeyboardEvent) {
    if (shouldIgnorePageKeyNav(event)) return;
    if (event.key === 'PageDown' && candPage < candPageSlice.totalPages) {
      event.preventDefault();
      const idx = captureFocusedItemIndex(candViewportEl, '.cand-pill');
      candPage += 1;
      void tick().then(() => restoreFocusAfterPageTurn(candViewportEl, '.cand-pill', idx));
    } else if (event.key === 'PageUp' && candPage > 1) {
      event.preventDefault();
      const idx = captureFocusedItemIndex(candViewportEl, '.cand-pill');
      candPage -= 1;
      void tick().then(() => restoreFocusAfterPageTurn(candViewportEl, '.cand-pill', idx));
    }
  }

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
  const canAdoptVisibleCandidate = $derived(
    Boolean(visibleSelectedCandidate) &&
      uncoveredConcepts.length > 0 &&
      !generating &&
      !filling &&
      !forgeRootSubmitting &&
      !forgeRootOutcomeUncertain &&
      !forgeRootLockedRev &&
      !batchStaleReason,
  );

  $effect(() => {
    if (
      !forgeRootOutcomeUncertain &&
      !forgeRootSubmitting &&
      uncoveredConcepts.length > 0 &&
      !uncoveredConcepts.some((c) => c.id === selectedConceptId)
    ) {
      selectedConceptId = uncoveredConcepts[0].id;
    }
  });

  const draftActiveSymbols = $derived([
    ...phonologyDraft.consonants,
    ...phonologyDraft.vowels,
  ]);
  const orthEntries = $derived(
    Object.entries(phonologyDraft.orthMap).sort((a, b) => a[0].localeCompare(b[0])),
  );

  const orthIme = createImeGuard();
  const grapheme = $derived(orthGrapheme.trim().toLowerCase());
  const orthTarget = $derived(orthPhoneme.trim());
  const orthIssue = $derived(
    /\s/u.test(grapheme) || /\s/u.test(orthTarget)
      ? locale === 'zh-CN' ? '每条映射限一个连续拼写和一个音段。' : 'Use one spelling and one segment without spaces.'
      : orthTarget && !draftActiveSymbols.includes(orthTarget)
        ? locale === 'zh-CN' ? '请先把目标音段加入音库。' : 'Add the target segment to the inventory first.'
        : '',
  );

  function handleOrthKey(event: KeyboardEvent) {
    if (event.key !== 'Enter' || orthIme.shouldIgnoreEnter(event)) return;
    event.preventDefault();
    addOrthMapping();
  }

  function addOrthMapping() {
    const g = grapheme;
    const p = orthTarget;
    if (!g || !p || orthIssue || orthIme.isComposing()) return;
    phonologyDraft.orthMap = { ...phonologyDraft.orthMap, [g]: p };
    orthGrapheme = '';
    orthPhoneme = '';
  }

  function removeOrthMapping(grapheme: string) {
    const next = { ...phonologyDraft.orthMap };
    delete next[grapheme];
    phonologyDraft.orthMap = next;
  }

  function applyQuickRomanization(kind: 'classical' | 'elvish' | 'direct') {
    if (kind === 'direct') {
      phonologyDraft.orthMap = {};
      return;
    }
    const active = new Set([...phonologyDraft.consonants, ...phonologyDraft.vowels]);
    const candidates: Array<[string, string]> =
      kind === 'classical'
        ? [
            ['c', 'k'],
            ['v', 'w'],
            ['ch', 't͡ʃ'],
            ['kh', 'x'],
            ['sh', 'ʃ'],
            ['th', 'θ'],
            ['ae', 'eː'],
            ['ae', 'ɛː'],
            ['ā', 'aː'],
            ['y', 'j'],
          ]
        : [
            ['c', 'k'],
            ['th', 'θ'],
            ['dh', 'ð'],
            ['sh', 'ʃ'],
            ['ng', 'ŋ'],
            ['y', 'j'],
            ['ae', 'eː'],
            ['ae', 'ɛː'],
            ['ll', 'ʎ'],
          ];
    const next: Record<string, string> = {};
    const mappedPhonemes = new Set<string>();
    for (const [g, p] of candidates) {
      if (active.has(p) && !next[g] && !mappedPhonemes.has(p)) {
        next[g] = p;
        mappedPhonemes.add(p);
      }
    }
    phonologyDraft.orthMap = next;
  }

  function applyStylePreset(preset: PhonologyStylePreset) {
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

  function toggleCatalogPhoneme(entry: IpaReferenceEntry) {
    const isVowel = entry.category.toLowerCase() === 'vowel';
    if (isVowel) {
      phonologyDraft.vowels = toggleItem(phonologyDraft.vowels, entry.symbol);
    } else {
      phonologyDraft.consonants = toggleItem(phonologyDraft.consonants, entry.symbol);
    }
    // A catalog suggestion must never replace an author's spelling or reverse its direction.
    const inventory = isVowel ? phonologyDraft.vowels : phonologyDraft.consonants;
    const key = entry.defaultSpelling.trim().toLowerCase();
    if (inventory.includes(entry.symbol) && key && !/\s/u.test(key) &&
        !Object.hasOwn(phonologyDraft.orthMap, key) &&
        !Object.values(phonologyDraft.orthMap).includes(entry.symbol)) {
      phonologyDraft.orthMap = { ...phonologyDraft.orthMap, [key]: entry.symbol };
    }
    phonologyValidationError = null;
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
      phonologyValidationError =
        formatRuleDetail(locale, recipeIssue(draftRecipe)) ?? copy.phonEmptyTemplatesError;
      return false;
    }
    phonologyValidationError = null;
    const ok = await onSavePhonology(built);
    if (ok) {
      presetDraftNotice = false;
    }
    return ok;
  }

  async function proceedToRootsStep() {
    if (phonologyDirty) {
      const ok = await saveCurrentPhonology();
      if (!ok) return;
    }
    activeStep = 'roots';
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
    if (generating || filling || forgeRootLockedRev || forgeRootSubmitting || forgeRootOutcomeUncertain)
      return;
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
      candPage = 1;
    } catch {
      if (seq === generationSeq) forgeRangeError = copy.forgeGenerateFailed;
    } finally {
      if (seq === generationSeq) generating = false;
    }
  }

  async function runAutoSeed() {
    if (
      generating ||
      filling ||
      phonologyDirty ||
      forgeRootLockedRev ||
      forgeRootSubmitting ||
      forgeRootOutcomeUncertain
    )
      return;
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
    if (!canAdoptVisibleCandidate || !visibleSelectedCandidate) return;
    const concept = catalog.swadesh100.find((c) => c.id === selectedConceptId) ?? null;
    if (!concept || !uncoveredConcepts.some((c) => c.id === concept.id)) return;
    await onAdoptForgeRoot(visibleSelectedCandidate, concept);
  }

  async function adoptScratchpad(spellingOnly: boolean) {
    if (scratchSubmitting || scratchLockedRev) return;
    const payload = spellingOnly ? scratchPayloadSpellingOnly : scratchPayloadWithIpa;
    if (!payload) return;
    await onAdoptScratchpad(payload);
  }

  // Live Scratchpad preview via unified backend `preview_scratchpad_word` (`3B05` / `B03B`)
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

<div class="forge-page">
  <header class="page-header compact-header">
    <h1 class="serif-title">{copy.navPhonology}</h1>
    <nav class="process-stepper" aria-label={copy.navPhonology}>
      <button
        type="button"
        class={['step-tab', activeStep === 'phonology' && 'active']}
        aria-current={activeStep === 'phonology' ? 'step' : undefined}
        onclick={() => (activeStep = 'phonology')}
      >
        <span class="step-num">1</span>
        <span>{locale === 'zh-CN' ? '音系与模板' : 'Phonology & Templates'}</span>
        {#if phonologyDirty}
          <span class="step-dot warn" aria-label={copy.phonUnsavedBadge}></span>
        {/if}
      </button>
      <span class="step-arrow" aria-hidden="true">→</span>
      <button
        type="button"
        class={['step-tab', activeStep === 'roots' && 'active']}
        aria-current={activeStep === 'roots' ? 'step' : undefined}
        onclick={() => (activeStep = 'roots')}
      >
        <span class="step-num">2</span>
        <span>{locale === 'zh-CN' ? '词根生成与挑词' : 'Root Forge'}</span>
        {#if forgeCandidates.length > 0}
          <span class="step-count">{forgeCandidates.length}</span>
        {/if}
      </button>
      <span class="step-sep" aria-hidden="true">·</span>
      <button
        type="button"
        class={['step-tab', activeStep === 'scratchpad' && 'active']}
        aria-current={activeStep === 'scratchpad' ? 'step' : undefined}
        onclick={() => (activeStep = 'scratchpad')}
      >
        <span>{locale === 'zh-CN' ? '试词草稿本' : 'Scratchpad'}</span>
      </button>
    </nav>
  </header>

  {#if activeStep === 'phonology'}
    <section id="phonology-settings" class="step-shell phonology-step">
      <div class="step-scroll-body">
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

        <div class="inventory-section">
          <div class="field-block">
            <div class="block-label-row">
              <span class="block-label">
                {copy.phonConsonantsLabel} <span class="inventory-count">{phonologyDraft.consonants.length}</span>
              </span>
            </div>
            <div class="chip-wrap">
              {#each phonologyDraft.consonants as c (c)}
                <ChipToggle
                  label={c}
                  ipa
                  checked={true}
                  removable={true}
                  removeLabel={locale === 'zh-CN' ? `移除辅音 /${c}/` : `Remove consonant /${c}/`}
                  onclick={() => (phonologyDraft.consonants = toggleItem(phonologyDraft.consonants, c))}
                />
              {/each}
            </div>
          </div>

          <div class="field-block">
            <div class="block-label-row">
              <span class="block-label">
                {copy.phonVowelsLabel} <span class="inventory-count">{phonologyDraft.vowels.length}</span>
              </span>
            </div>
            <div class="chip-wrap">
              {#each phonologyDraft.vowels as v (v)}
                <ChipToggle
                  label={v}
                  ipa
                  checked={true}
                  removable={true}
                  removeLabel={locale === 'zh-CN' ? `移除元音 /${v}/` : `Remove vowel /${v}/`}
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
            <Button
              variant={showIpaPicker ? 'tinted' : 'secondary'}
              size="md"
              onclick={() => (showIpaPicker = !showIpaPicker)}
            >
              <Icons name="sliders" size={14} />
              <span>{showIpaPicker ? (locale === 'zh-CN' ? '收起音标表' : 'Hide IPA picker') : copy.ipaPickerToggle}</span>
            </Button>
          </div>

          {#if showIpaPicker}
            <div class="forge-ipa-picker">
              <IpaReferencePicker
                {locale}
                catalog={catalog.ipaCatalog}
                phonology={snapshot.phonology}
                activeSymbols={draftActiveSymbols}
                mode="inventory"
                onInsert={(sym) => (customSymbol = sym)}
                onToggleEntry={toggleCatalogPhoneme}
              />
            </div>
          {/if}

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

          <details class="orth-editor">
            <summary class="orth-toggle">
              {locale === 'zh-CN' ? '正字法映射' : 'Orthography'} · {orthEntries.length}
            </summary>
            <div class="orth-presets">
              <button type="button" class="mini-link" onclick={() => applyQuickRomanization('classical')}>
                {locale === 'zh-CN' ? '拉丁式' : 'Latinate'}
              </button>
              <button type="button" class="mini-link" onclick={() => applyQuickRomanization('elvish')}>
                {locale === 'zh-CN' ? '精灵式' : 'Elvish'}
              </button>
              {#if orthEntries.length > 0}
                <button type="button" class="mini-link" onclick={() => applyQuickRomanization('direct')}>
                  {locale === 'zh-CN' ? '清空' : 'Clear'}
                </button>
              {/if}
            </div>
            {#if orthEntries.length > 0}
              <div class="chip-wrap">
                {#each orthEntries as [g, p] (g)}
                  <ChipToggle
                    label={`${g} → /${p}/`}
                    ipa
                    checked={true}
                    removable={true}
                    removeLabel={locale === 'zh-CN' ? `移除映射 ${g}` : `Remove ${g}`}
                    onclick={() => removeOrthMapping(g)}
                  />
                {/each}
              </div>
            {/if}
            <div class="orth-add-row">
              <input
                type="text"
                class="orth-input"
                aria-label={locale === 'zh-CN' ? '拼写字母' : 'Grapheme'}
                placeholder={locale === 'zh-CN' ? '拼写 (如 c / th / ae)' : 'Spelling (c, th, ae)'}
                bind:value={orthGrapheme}
                oncompositionstart={orthIme.onCompositionStart}
                oncompositionend={orthIme.onCompositionEnd}
                onkeydown={handleOrthKey}
              />
              <span class="orth-arrow" aria-hidden="true">→</span>
              <input
                type="text"
                class="orth-input ipa-text"
                aria-label={locale === 'zh-CN' ? '对应 IPA 音段' : 'Target IPA'}
                placeholder={locale === 'zh-CN' ? 'IPA (如 k / θ / ɛː)' : 'IPA (k, θ, ɛː)'}
                bind:value={orthPhoneme}
                oncompositionstart={orthIme.onCompositionStart}
                oncompositionend={orthIme.onCompositionEnd}
                onkeydown={handleOrthKey}
              />
              <Button
                variant="secondary"
                size="sm"
                disabled={!grapheme || !orthTarget || Boolean(orthIssue)}
                onclick={addOrthMapping}
              >
                {Object.hasOwn(phonologyDraft.orthMap, grapheme)
                  ? locale === 'zh-CN' ? '替换映射' : 'Replace mapping'
                  : locale === 'zh-CN' ? '+ 映射' : '+ Map'}
              </Button>
            </div>
            {#if orthIssue}
              <span class="recipe-advice" role="status">{orthIssue}</span>
            {/if}
          </details>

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

          <div class="v2-recipe-box">
            <button
              type="button"
              class="recipe-toggle"
              aria-expanded={showV2Recipe}
              onclick={() => (showV2Recipe = !showV2Recipe)}
            >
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
        </div>

        {#if phonologyValidationError}
          <div class="forge-lock-banner" role="alert">
            <span>{phonologyValidationError}</span>
          </div>
        {/if}
      </div>

      <footer class="step-footer-bar">
        <label class="forge-check">
          <input type="checkbox" bind:checked={phonologyDraft.forbidIdentical} />
          {copy.phonForbidDoubles}
        </label>
        <div class="lock-banner-actions">
          {#if phonologyDirty}
            <StatusBadge tone="warn" label={copy.phonUnsavedBadge} />
          {/if}
          <Button
            variant="secondary"
            size="md"
            disabled={generating || filling}
            onclick={() => void saveCurrentPhonology()}
          >
            {copy.phonSaveBtn}
          </Button>
          <Button
            variant="primary"
            size="md"
            disabled={generating || filling}
            onclick={() => void proceedToRootsStep()}
          >
            {phonologyDirty
              ? locale === 'zh-CN'
                ? '保存并进入词根生成 →'
                : 'Save & Generate Roots →'
              : locale === 'zh-CN'
                ? '下一步：词根生成 →'
                : 'Next: Root Forge →'}
          </Button>
        </div>
      </footer>
    </section>
  {:else if activeStep === 'roots'}
    <section class="step-shell roots-step">
      <div class="roots-top-bar">
        <div class="roots-params">
          <div class="param-sm">
            <TextInput id="forge-seed" label={copy.forgeSeedLabel} bind:value={seedStr} mono />
          </div>
          <div class="param-sm">
            <TextInput id="forge-count" label={copy.forgeCountLabel} bind:value={genCountStr} mono />
          </div>
          <div class="param-md">
            <label class="block-label" for="syllable-range">{copy.forgeSylLabel}</label>
            <select
              id="syllable-range"
              class="assign-select"
              disabled={fixedLength > 0}
              value={fixedLength > 6 ? '' : `${fixedLength || minSyl}-${fixedLength || maxSyl}`}
              onchange={(event) => chooseRange(event.currentTarget.value)}
            >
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
          </div>
        </div>

        <div class="roots-actions">
          {#if phonologyDirty}
            <Button
              variant="primary"
              size="md"
              disabled={generating || filling || forgeRootSubmitting || !!forgeRootLockedRev || forgeRootOutcomeUncertain}
              onclick={() => void runGenerateRoots(true)}
            >
              <Icons name="sliders" size={14} />
              <span>{copy.forgeSaveAndGenerateBtn}</span>
            </Button>
            <Button
              variant="tinted"
              size="md"
              disabled={generating || filling || forgeRootSubmitting || !!forgeRootLockedRev || forgeRootOutcomeUncertain}
              onclick={() => void runGenerateRoots(false)}
            >
              <span>{copy.forgeGenerateWithSavedBtn}</span>
            </Button>
          {:else}
            <Button
              variant="primary"
              size="md"
              disabled={generating || filling || forgeRootSubmitting || !!forgeRootLockedRev || forgeRootOutcomeUncertain}
              onclick={() => void runGenerateRoots(false)}
            >
              <Icons name="sliders" size={14} />
              <span>{copy.forgeGenerateBtn}</span>
            </Button>
          {/if}
          <Button
            variant="secondary"
            size="md"
            disabled={generating || filling || phonologyDirty || forgeRootSubmitting || Boolean(forgeRootLockedRev) || forgeRootOutcomeUncertain}
            onclick={runAutoSeed}
          >
            <Icons name="plus" size={14} />
            <span>{copy.forgeAutoSeedBtn}</span>
          </Button>
        </div>
      </div>

      <div class="roots-subbar">
        <div class="roots-subbar-left">
          <button type="button" class="inline-back-link" onclick={() => (activeStep = 'phonology')}>
            ← {locale === 'zh-CN' ? '调整音系' : 'Edit phonology'} ({snapshot.phonology.consonants.length}C / {snapshot.phonology.vowels.length}V)
          </button>
          {#if fixedLength}
            <span class="recipe-advice">· {copy.forgeFixedHint}</span>
          {/if}
        </div>
        <span class="coverage">
          {locale === 'zh-CN' ? '核心概念覆盖' : 'Core concepts'}
          {catalog.swadesh100.length - uncoveredConcepts.length} / {catalog.swadesh100.length}
        </span>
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
            <Button variant="primary" size="sm" disabled={forgeRootSubmitting} onclick={onRetryPendingForgeRoot}>
              {copy.submitRetrySameBtn}
            </Button>
            <Button variant="secondary" size="sm" onclick={onReloadCheckForgeRoot}>
              {copy.submitReloadCheckBtn}
            </Button>
          </div>
        </div>
      {/if}

      {#if generating}
        <div class="roots-empty" role="status">
          {locale === 'zh-CN' ? '正在生成候选词根…' : 'Generating root candidates…'}
        </div>
      {:else if forgeReportMeta && forgeCandidates.length > 0}
        <div class="report-meta">
          <div class="lock-banner-actions">
            <h2 class="results-heading" aria-live="polite">
              {locale === 'zh-CN' ? '候选词根' : 'Root candidates'} · {forgeCandidates.length}
            </h2>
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
          </div>
          <div class="lock-banner-actions">
            <span class="attempts-txt">
              {forgeCandidates.length}/{forgeReportMeta.requested} · {forgeReportMeta.attemptsUsed} draws
              {#if forgeReportMeta.recipeVersion === 2} · v2{/if}
            </span>
            {#if forgeReportMeta.lengthDistribution && Object.keys(forgeReportMeta.lengthDistribution).length > 0}
              <details class="dist-details" open={forgeReportMeta.status !== 'completed'}>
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
          </div>
        </div>

        <!-- Viewport-measured paginated grid (`UX01` + `UX02`) -->
        <div
          class="cand-viewport"
          role="region"
          aria-label={copy.forgeTitle}
          bind:this={candViewportEl}
        >
          <div
            class="candidate-grid"
            style={`grid-template-columns: repeat(${candCols}, minmax(0, 1fr));`}
          >
            {#each candPageSlice.items as item (item.id)}
              <button
                type="button"
                aria-pressed={selectedCandidateId === item.id}
                class={['cand-pill', selectedCandidateId === item.id && 'selected']}
                disabled={generating || Boolean(forgeRootLockedRev) || forgeRootOutcomeUncertain}
                onclick={() => {
                  // Selection ONLY changes candidate ID; NEVER overwrites manual scratchpad draft (`N01`).
                  selectedCandidateId = item.id;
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
        </div>

        <footer class="roots-footer">
          <div class="cand-pager">
            <div class="cand-pager-left">
              <span>
                {locale === 'zh-CN'
                  ? `第 ${candPageSlice.startIndex + 1}–${candPageSlice.endIndex} 项，共 ${candPageSlice.totalItems} 项`
                  : `${candPageSlice.startIndex + 1}–${candPageSlice.endIndex} of ${candPageSlice.totalItems}`}
              </span>
              {#if visibleSelectedCandidate}
                <Button
                  variant="ghost"
                  size="sm"
                  disabled={!canSendToScratchpad}
                  onclick={() =>
                    visibleSelectedCandidate && sendCandidateToScratchpad(visibleSelectedCandidate)}
                >
                  {locale === 'zh-CN' ? '送到试词' : 'Send to scratchpad'}
                </Button>
              {/if}
            </div>
            {#if candPageSlice.totalPages > 1}
              <div class="pager-btns">
                <Button
                  variant="ghost"
                  size="sm"
                  disabled={candPage <= 1}
                  onclick={() => (candPage = Math.max(1, candPage - 1))}
                >
                  ‹ {copy.pagePrev}
                </Button>
                <span class="page-num">{candPageSlice.page} / {candPageSlice.totalPages}</span>
                <Button
                  variant="ghost"
                  size="sm"
                  disabled={candPage >= candPageSlice.totalPages}
                  onclick={() => (candPage = Math.min(candPageSlice.totalPages, candPage + 1))}
                >
                  {copy.pageNext} ›
                </Button>
              </div>
            {/if}
          </div>

          {#if pendingScratchCandidate}
            <div class="scratch-confirm-bar" role="status">
              <span>
                {locale === 'zh-CN'
                  ? `试词草稿已有内容，是否替换为 /${pendingScratchCandidate.candidate.ipaSegments.join('')}/？`
                  : `Scratchpad has unsaved input. Replace with /${pendingScratchCandidate.candidate.ipaSegments.join('')}/?`}
              </span>
              <div class="scratch-confirm-actions">
                <Button
                  variant="primary"
                  size="sm"
                  onclick={() => pendingScratchCandidate && sendCandidateToScratchpad(pendingScratchCandidate, true)}
                >
                  {locale === 'zh-CN' ? '确认替换' : 'Replace'}
                </Button>
                <Button variant="ghost" size="sm" onclick={() => (pendingScratchCandidate = null)}>
                  {locale === 'zh-CN' ? '保留原稿' : 'Keep draft'}
                </Button>
              </div>
            </div>
          {/if}

          {#if uncoveredConcepts.length > 0}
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
                disabled={!canAdoptVisibleCandidate}
                onclick={() => void adoptSelectedRoot()}
              >
                {visibleSelectedCandidate
                  ? `${copy.forgeAdoptRootBtn} (${visibleSelectedCandidate.candidate.spelling})`
                  : locale === 'zh-CN'
                    ? '先在本页点选词根'
                    : 'Select on this page'}
              </Button>
            </div>
          {/if}
        </footer>
      {:else}
        <div class="roots-empty">
          <p>
            {locale === 'zh-CN'
              ? '尚未生成候选词根'
              : 'No root candidates yet'}
          </p>
        </div>
      {/if}
    </section>
  {:else}
    <!-- Step 3: Instant Sound-Change Scratchpad (B03B) -->
    <section class="step-shell scratch-step">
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
  {/if}
</div>

<style>
  .forge-page {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 12px;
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
    border: 0;
    border-bottom: 2px solid transparent;
    background: transparent;
    color: var(--ink-secondary);
    font: 13px var(--font-ui);
    cursor: pointer;
  }

  .step-tab:hover { background: var(--surface-mat); }
  .step-tab.active {
    border-bottom-color: var(--brand-fill);
    color: var(--brand-ink);
    font-weight: 600;
  }

  .inventory-count, .step-num, .step-count {
    color: var(--ink-muted);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }

  .inventory-count { margin-left: 4px; }

  .step-dot.warn {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--status-warn);
  }

  .step-arrow,
  .step-sep {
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
    padding-top: 12px;
    border-top: 1px solid var(--hairline-subtle);
    background: var(--surface-elevated);
  }

  .phonology-step > .step-scroll-body {
    max-width: 1040px;
    width: 100%;
    align-self: center;
  }

  .inventory-section > .field-block:has(.block-label-row) {
    display: grid;
    grid-template-columns: 106px minmax(0, 1fr);
    align-items: start;
    gap: 8px;
  }

  .inventory-section .block-label-row { min-height: 32px; }
  .inventory-section .block-label-row + .chip-wrap { gap: 4px; }
  .inventory-section .chip-wrap :global(.chip[role="checkbox"]) {
    border-color: transparent;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--ink-primary);
  }
  .inventory-section .chip-wrap :global(.chip[role="checkbox"]:hover) {
    background: var(--surface-mat);
  }

  .inventory-section {
    display: flex;
    flex-direction: column;
    gap: 12px;
    border-top: 1px solid var(--hairline-subtle);
    padding-top: 12px;
  }

  .forge-ipa-picker {
    margin-top: -2px;
  }

  .roots-top-bar {
    flex-shrink: 0;
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }

  .roots-params {
    display: flex;
    align-items: flex-end;
    gap: 10px;
    flex-wrap: wrap;
  }

  .param-sm {
    width: 96px;
  }

  .param-md {
    width: 148px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .roots-actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .roots-subbar {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
    font-size: 12px;
    color: var(--ink-secondary);
  }

  .roots-subbar-left {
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

  .cand-viewport {
    flex: 1;
    min-height: 96px;
    overflow: hidden;
    border-block: 1px solid var(--hairline-strong);
    display: flex;
    flex-direction: column;
  }

  .candidate-grid {
    display: grid;
    align-content: start;
  }

  .cand-pill {
    display: flex;
    align-items: center;
    justify-content: space-between;
    text-align: left;
    min-width: 0;
    height: 45px;
    overflow: hidden;
    gap: 12px;
    padding: 0 12px;
    border: 0;
    border-left: 2px solid transparent;
    border-bottom: 1px solid var(--hairline-subtle);
    background: transparent;
    color: var(--ink-primary);
    font: 14px var(--font-ui);
    cursor: pointer;
  }

  .cand-pill strong {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .cand-pill span {
    font-size: 15.5px;
    color: var(--ink-secondary);
    white-space: nowrap;
  }

  .cand-pill:focus-visible {
    outline-offset: -2px;
  }

  .cand-pill:hover:not(.selected) {
    background: var(--surface-mat);
  }

  .cand-pill.selected {
    border-left-color: var(--brand-ink);
    background: var(--brand-wash);
    color: var(--brand-ink);
  }

  .roots-footer {
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
    background: var(--surface-elevated);
  }

  .cand-pager {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    min-height: 30px;
    font-size: 12.5px;
    color: var(--ink-muted);
    font-variant-numeric: tabular-nums;
  }

  .pager-btns {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }

  .page-num {
    min-width: 46px;
    text-align: center;
    color: var(--ink-secondary);
  }

  .roots-empty {
    flex: 1;
    min-height: 180px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 14px;
    text-align: center;
    padding: 24px;
    border: 1px dashed var(--hairline-strong);
    border-radius: var(--radius-md);
    color: var(--ink-secondary);
    font-size: 13.5px;
  }

  .roots-empty p {
    margin: 0;
    max-width: 46ch;
  }

  .results-heading {
    margin: 0;
    font: 600 16px var(--font-serif);
    color: var(--ink-primary);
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
    flex-wrap: wrap;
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

  .block-label-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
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
    flex-wrap: wrap;
  }

  .custom-input,
  .scratch-input {
    flex: 1;
    min-width: 180px;
  }

  .two-col-controls {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
    align-items: end;
  }

  .orth-toggle {
    cursor: pointer;
    font-size: 13px;
    color: var(--ink-secondary);
  }

  .orth-editor > :not(summary) { margin-top: 8px; }

  .orth-presets {
    display: inline-flex;
    align-items: center;
    gap: 10px;
  }

  .mini-link {
    border: 0;
    background: transparent;
    padding: 0;
    font: 500 12px var(--font-ui);
    color: var(--brand-ink);
    cursor: pointer;
  }

  .mini-link:hover {
    text-decoration: underline;
  }

  .orth-add-row {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .orth-input {
    width: 150px;
    height: var(--h-control-sm);
    padding: 0 9px;
    border: 1px solid var(--hairline-strong);
    border-radius: var(--radius-sm);
    background: var(--surface-elevated);
    color: var(--ink-primary);
    font-size: 13px;
  }

  .orth-arrow {
    color: var(--ink-muted);
    font-size: 13px;
  }

  .report-meta {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .dist-details summary {
    font-size: 12px;
    color: var(--ink-secondary);
    cursor: pointer;
  }

  .attempts-txt {
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: var(--ink-muted);
  }

  .assign-bar {
    display: flex;
    align-items: flex-end;
    gap: 10px;
    flex-wrap: wrap;
    padding-top: 8px;
    border-top: 1px solid var(--hairline-subtle);
  }

  .scratch-confirm-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
    padding: 8px 12px;
    border-radius: var(--radius-sm);
    background: var(--status-warn-bg);
    border: 1px solid color-mix(in srgb, var(--status-warn) 38%, transparent);
    font-size: 12.5px;
    color: var(--ink-primary);
  }

  .scratch-confirm-actions {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .assign-select-wrap {
    flex: 1;
    min-width: 220px;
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

  .assign-select:disabled {
    cursor: default;
    background: var(--surface-subtle);
  }

  .assign-select:hover:enabled {
    border-color: var(--brand-ink);
  }

  .scratch-step {
    overflow-y: auto;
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
    flex-shrink: 0;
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
    gap: 8px;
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

  .v2-recipe-box {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .recipe-toggle {
    color: var(--ink-secondary);
    font: inherit;
    text-align: start;
    background: transparent;
    padding: 0;
    border: 0;
    cursor: pointer;
  }

  .forge-check {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
  }

  .forge-check input {
    accent-color: var(--brand-fill);
    margin: 0;
  }

  .coverage {
    font-size: 12px;
    color: var(--ink-secondary);
    font-variant-numeric: tabular-nums;
  }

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
    margin-top: 6px;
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

  @container canvas (max-width: 699px) {
    .two-col-controls,
    .v2-recipe-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
