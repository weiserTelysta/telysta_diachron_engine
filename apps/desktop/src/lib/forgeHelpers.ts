import type {
  CoreConcept,
  GeneratedRootCandidate,
  PhonologyProfile,
  RootGenerationStatus,
  ScratchpadInputMode,
  ScratchpadPreviewReport,
  SegmentationMode,
  Sense,
  WeightedTemplate,
  WeightedUnit,
  WordShapeRecipeV2,
} from './ipc';

export interface ForgeCandidateItem {
  id: string;
  candidate: GeneratedRootCandidate;
}

export interface ForgeReportMeta {
  status: RootGenerationStatus;
  requested: number;
  attemptsUsed: number;
  /** Semantic phonology digest used to produce this candidate batch (`U06`). */
  phonologyDigest?: string;
  lexiconRev?: string;
  seed?: number;
  minSyllables?: number;
  maxSyllables?: number;
  recipeVersion?: number;
  lengthDistribution?: Record<string, number>;
  rejectionSummary?: Record<string, number>;
}

/** Validate 1..=6 syllable bounds on the frontend matching Rust `validate_root_generation_request` (`W1`). */
export function validateSyllableRange(
  minSyl: number,
  maxSyl: number,
): 'invalid_min_syllables' | 'invalid_max_syllables' | 'reversed_syllable_range' | null {
  if (!Number.isInteger(minSyl) || minSyl < 1 || minSyl > 6) return 'invalid_min_syllables';
  if (!Number.isInteger(maxSyl) || maxSyl < 1 || maxSyl > 6) return 'invalid_max_syllables';
  if (minSyl > maxSyl) return 'reversed_syllable_range';
  return null;
}

// Keep malformed weights distinct from weight 1 while editing. Zero blocks
// save and never becomes a literal IPA segment.
function weightedParts(raw: string) {
  if (!raw.trim()) return [];
  return raw.split(',').map((part) => {
    const [value, rawWeight = '1', ...extra] = part.split(':');
    const w = Number(rawWeight);
    const valid = !extra.length && /^\d+$/.test(rawWeight.trim()) && w >= 1 && w <= 0xffffffff;
    return { value: value.trim(), weight: valid ? w : 0 };
  });
}

export function parseWeightedUnits(raw: string): WeightedUnit[] {
  return weightedParts(raw).map(({ value, weight }) => ({
    segments: value.split(/\s+/).filter(Boolean), weight,
  }));
}

export function formatWeightedUnits(units: WeightedUnit[]): string {
  return units.map((u) => (u.weight !== 1 ? `${u.segments.join(' ')}:${u.weight}` : u.segments.join(' '))).join(', ');
}

export function parseWeightedTemplates(raw: string): WeightedTemplate[] {
  return weightedParts(raw).map(({ value, weight }) => ({ pattern: value, weight }));
}

export function formatWeightedTemplates(tmpls: WeightedTemplate[]): string {
  return tmpls.map((t) => (t.weight !== 1 ? `${t.pattern}:${t.weight}` : t.pattern)).join(', ');
}

export function parseForbiddenSegmentSequences(raw: string): string[][] {
  return raw
    .split(',')
    .map((p) => p.trim().split(/\s+/).filter(Boolean))
    .filter((seq) => seq.length > 0);
}

export function formatForbiddenSegmentSequences(seqs: string[][]): string {
  return seqs.map((s) => s.join(' ')).join(', ');
}

export function buildAstraSampleRecipeV2(): WordShapeRecipeV2 {
  return {
    enabled: true,
    recipeVersion: 2,
    label: 'as·tra (VC.CCV)',
    onsets: [
      { segments: ['t', 'r'], weight: 3 },
      { segments: ['d', 'r'], weight: 2 },
      { segments: ['k', 'l'], weight: 2 },
      { segments: ['p'], weight: 2 },
      { segments: ['t'], weight: 2 },
      { segments: ['k'], weight: 2 },
    ],
    nuclei: [
      { segments: ['a'], weight: 3 },
      { segments: ['e'], weight: 2 },
      { segments: ['i'], weight: 2 },
      { segments: ['o'], weight: 2 },
      { segments: ['u'], weight: 1 },
    ],
    codas: [
      { segments: ['s'], weight: 3 },
      { segments: ['n'], weight: 2 },
      { segments: ['r'], weight: 2 },
    ],
    fixedSyllableSequence: ['VC', 'CCV'],
    templates: [
      { pattern: 'CV', weight: 3 },
      { pattern: 'CVC', weight: 2 },
      { pattern: 'VC', weight: 2 },
      { pattern: 'CCV', weight: 2 },
    ],
    lengthWeights: {},
    forbiddenSegmentSequences: [['n', 'l']],
    forbiddenSpellingSubstrings: [],
  };
}

/**
 * Project-session editable phonology draft (`U06`, `W2`).
 * Strictly decoupled from global `snapshot.currentRevision` so adding a lexeme or prose block
 * NEVER overwrites unsaved phonology edits, and presets populate the draft without silently
 * committing a formal revision.
 */
export interface PhonologyDraftState {
  consonants: string[];
  vowels: string[];
  templates: string[];
  forbiddenRaw: string;
  forbidIdentical: boolean;
  segMode: SegmentationMode;
  orthMap: Record<string, string>;
  v2Enabled: boolean;
  v2Saved: boolean;
  v2LengthWeights: Record<string, number>;
  v2RecipeVersion: number;
  v2Label: string;
  v2OnsetsRaw: string;
  v2NucleiRaw: string;
  v2CodasRaw: string;
  v2FixedSeqRaw: string;
  v2TemplatesRaw: string;
  v2ForbiddenSegsRaw: string;
  v2ForbiddenSpellRaw: string;
  baseSavedDigest: string;
  externalConflict: boolean;
}

export function normalizeForbiddenList(raw: string): string[] {
  return raw
    .split(',')
    .map((s) => s.trim())
    .filter(Boolean);
}

export function buildWordShapeV2FromDraft(draft: PhonologyDraftState): WordShapeRecipeV2 | null {
  if (!draft.v2Enabled && !draft.v2Saved) return null;
  const raw = draft.v2FixedSeqRaw.trim();
  const fixedSyllableSequence = raw ? raw.split(/\s*[.,]\s*|\s+/) : [];
  const templates = parseWeightedTemplates(draft.v2TemplatesRaw);
  return {
    enabled: draft.v2Enabled,
    recipeVersion: draft.v2RecipeVersion,
    label: draft.v2Label,
    onsets: parseWeightedUnits(draft.v2OnsetsRaw),
    nuclei: parseWeightedUnits(draft.v2NucleiRaw),
    codas: parseWeightedUnits(draft.v2CodasRaw),
    fixedSyllableSequence,
    templates,
    lengthWeights: { ...draft.v2LengthWeights },
    forbiddenSegmentSequences: parseForbiddenSegmentSequences(draft.v2ForbiddenSegsRaw),
    forbiddenSpellingSubstrings: normalizeForbiddenList(draft.v2ForbiddenSpellRaw),
  };
}

export function recipeIssue(r: WordShapeRecipeV2 | null): string | null {
  if (!r) return null;
  if (r.recipeVersion !== 2 || r.fixedSyllableSequence.length > 6) return 'invalid_fixed_sequence';
  if (r.enabled && !r.fixedSyllableSequence.length && !r.templates.length) return 'empty_syllable_templates';
  if ([...r.onsets, ...r.nuclei, ...r.codas].some((u) => !u.weight || !u.segments.length)
    || r.templates.some((t) => !t.weight)
    || Object.entries(r.lengthWeights).some(([k, v]) => !/^[1-6]$/.test(k) || !v)) {
    return 'invalid_recipe_weight';
  }
  if ([...r.fixedSyllableSequence, ...r.templates.map((t) => t.pattern)].some((p) => !/^[CVONK]+$/.test(p))) {
    return 'invalid_recipe_pattern';
  }
  return null;
}

export function computePhonologyDigest(profile: PhonologyProfile): string {
  const sortedOrth = Object.keys(profile.orthographyMap)
    .sort()
    .map((k) => [k, profile.orthographyMap[k]]);
  return JSON.stringify({
    c: profile.consonants,
    v: profile.vowels,
    t: profile.syllableTemplates,
    f: profile.forbiddenSequences,
    d: profile.forbidIdenticalAdjacent,
    m: profile.segmentationMode,
    o: sortedOrth,
    v2: profile.wordShapeV2 ?? null,
  });
}

export function createPhonologyDraft(saved: PhonologyProfile): PhonologyDraftState {
  const v2 = saved.wordShapeV2 ?? null;
  return {
    consonants: [...saved.consonants],
    vowels: [...saved.vowels],
    templates: [...saved.syllableTemplates],
    forbiddenRaw: saved.forbiddenSequences.join(', '),
    forbidIdentical: saved.forbidIdenticalAdjacent,
    segMode: saved.segmentationMode,
    orthMap: { ...saved.orthographyMap },
    v2Enabled: Boolean(v2?.enabled),
    v2Saved: Boolean(v2),
    v2LengthWeights: { ...v2?.lengthWeights },
    v2RecipeVersion: v2?.recipeVersion ?? 2,
    v2Label: v2?.label ?? 'v2',
    v2OnsetsRaw: v2 ? formatWeightedUnits(v2.onsets) : 't r:3, d r:2, k l:2, p:2, t:2, k:2',
    v2NucleiRaw: v2 ? formatWeightedUnits(v2.nuclei) : 'a:3, e:2, i:2, o:2, u:1',
    v2CodasRaw: v2 ? formatWeightedUnits(v2.codas) : 's:3, n:2, r:2',
    v2FixedSeqRaw: v2 ? v2.fixedSyllableSequence.join('.') : '',
    v2TemplatesRaw: v2 ? formatWeightedTemplates(v2.templates) : 'CV:3, CVC:2, VC:2, CCV:2',
    v2ForbiddenSegsRaw: v2 ? formatForbiddenSegmentSequences(v2.forbiddenSegmentSequences) : 'n l',
    v2ForbiddenSpellRaw: v2 ? v2.forbiddenSpellingSubstrings.join(', ') : '',
    baseSavedDigest: computePhonologyDigest(saved),
    externalConflict: false,
  };
}

/**
 * Build a `PhonologyProfile` from the editable draft (`U06`, `W2`).
 * Returns `null` when `templates` is empty (and v2 has neither fixed sequence nor templates)
 * — NEVER silently substitutes `['CV']`!
 */
export function buildProfileFromDraft(draft: PhonologyDraftState): PhonologyProfile | null {
  const wordShapeV2 = buildWordShapeV2FromDraft(draft);
  if (recipeIssue(wordShapeV2)) return null;
  if (!wordShapeV2?.enabled && draft.templates.length === 0) return null;
  return {
    consonants: [...draft.consonants],
    vowels: [...draft.vowels],
    syllableTemplates: [...draft.templates],
    forbiddenSequences: normalizeForbiddenList(draft.forbiddenRaw),
    forbidIdenticalAdjacent: draft.forbidIdentical,
    orthographyMap: { ...draft.orthMap },
    segmentationMode: draft.segMode,
    wordShapeV2,
  };
}

export function computeDraftPhonologyDigest(draft: PhonologyDraftState): string {
  const sortedOrth = Object.keys(draft.orthMap)
    .sort()
    .map((k) => [k, draft.orthMap[k]]);
  return JSON.stringify({
    c: draft.consonants,
    v: draft.vowels,
    t: draft.templates,
    f: normalizeForbiddenList(draft.forbiddenRaw),
    d: draft.forbidIdentical,
    m: draft.segMode,
    o: sortedOrth,
    v2: buildWordShapeV2FromDraft(draft),
  });
}

export function isPhonologyDraftDirty(
  draft: PhonologyDraftState,
  saved: PhonologyProfile,
): boolean {
  return computeDraftPhonologyDigest(draft) !== computePhonologyDigest(saved);
}

/**
 * Reconcile a new snapshot's phonology against the session's phonology draft (`U06`).
 * - Unrelated commits (adding words/blocks) keep `draft` 100% untouched.
 * - External phonology updates replace a clean draft automatically, OR preserve a dirty draft
 *   while flagging `externalConflict = true`.
 */
export function reconcileExternalPhonology(
  draft: PhonologyDraftState | null,
  nextSaved: PhonologyProfile,
): PhonologyDraftState {
  if (!draft) {
    return createPhonologyDraft(nextSaved);
  }
  const nextDigest = computePhonologyDigest(nextSaved);
  if (nextDigest === draft.baseSavedDigest) {
    return draft;
  }
  const draftWasDirty = computeDraftPhonologyDigest(draft) !== draft.baseSavedDigest;
  if (!draftWasDirty) {
    return createPhonologyDraft(nextSaved);
  }
  return {
    ...draft,
    baseSavedDigest: nextDigest,
    externalConflict: true,
  };
}

export type CandidateBatchStaleReason = 'saved_changed' | 'draft_unsaved' | null;

export function isCandidateBatchStale(
  meta: ForgeReportMeta | null,
  savedDigest: string,
  draftDigest: string,
): CandidateBatchStaleReason {
  if (!meta) return null;
  if (meta.phonologyDigest && meta.phonologyDigest !== savedDigest) {
    return 'saved_changed';
  }
  if (draftDigest !== savedDigest) {
    return 'draft_unsaved';
  }
  return null;
}

// Compare Unicode scalar values as Rust BTreeMap<String, _> does, independent of UI locale.
function precedes(left: string, right: string): boolean {
  let offset = 0;
  for (const ch of left) {
    const a = ch.codePointAt(0)!;
    const b = right.codePointAt(offset);
    if (b === undefined) return false;
    if (a !== b) return a < b;
    offset += ch.length;
  }
  return offset < right.length;
}

/** Render a default orthography spelling from IPA segments using the project's orthographyMap. */
export function renderSpellingFromSegments(
  segments: string[],
  orthographyMap: Record<string, string> = {},
): string {
  const reverse = new Map<string, string>();
  for (const [grapheme, phoneme] of Object.entries(orthographyMap)) {
    const previous = reverse.get(phoneme);
    if (previous === undefined || precedes(grapheme, previous)) {
      reverse.set(phoneme, grapheme);
    }
  }
  return segments.map((s) => reverse.get(s) ?? s).join('');
}

/**
 * Tag each generated root candidate with a stable unique ID so homographic
 * candidates can be selected, tracked across dropped receipts, and consumed
 * strictly by ID rather than by spelling (`3BR05`, `R06`).
 */
export function tagGeneratedCandidates(
  candidates: GeneratedRootCandidate[],
  batchId: number,
): ForgeCandidateItem[] {
  return candidates.map((candidate, idx) => ({
    id: `cand_${batchId}_${idx}`,
    candidate,
  }));
}

/** Remove strictly the single confirmed candidate by unique `id` without touching homographs. */
export function consumeCandidateById(
  items: ForgeCandidateItem[],
  targetId: string,
): ForgeCandidateItem[] {
  return items.filter((item) => item.id !== targetId);
}

/** Pick the next selected candidate ID after consuming `targetId`. */
export function nextSelectedCandidateId(
  remaining: ForgeCandidateItem[],
  currentSelectedId: string | null,
): string | null {
  if (currentSelectedId && remaining.some((item) => item.id === currentSelectedId)) {
    return currentSelectedId;
  }
  return remaining[0]?.id ?? null;
}

/**
 * Parse non-negative integer seed without clobbering `0` via JS `|| fallback`.
 */
export function parseSeedInput(raw: string, fallback = 42): number {
  const trimmed = raw.trim();
  if (!trimmed) return fallback;
  const parsed = Number.parseInt(trimmed, 10);
  if (!Number.isFinite(parsed) || parsed < 0) return fallback;
  return parsed;
}

/**
 * Verify that a scratchpad preview report matches the exact input, mode, and phonology revision
 * currently displayed in the UI. Rejects stale responses from earlier inputs (e.g. `mora` vs `aki`).
 */
export function isScratchpadReportCurrent(
  report: ScratchpadPreviewReport | null,
  expectedRaw: string,
  expectedMode: ScratchpadInputMode,
  expectedRev: string,
): report is ScratchpadPreviewReport {
  if (!report) return false;
  return (
    report.inputRaw === expectedRaw.trim() &&
    report.inputMode === expectedMode &&
    report.phonologyRev === expectedRev
  );
}

/**
 * Check whether a Swadesh core concept is already covered by any active (non-retired) sense
 * in either English (`en`) or Chinese (`zh-CN`).
 */
export function isConceptCovered(concept: CoreConcept, senses: Sense[]): boolean {
  const enTarget = concept.en.trim().toLowerCase();
  const zhTarget = concept.zh.trim();
  for (const sense of senses) {
    if (sense.retired) continue;
    const enGloss = (sense.glosses.en ?? '').trim().toLowerCase();
    const zhGloss = (sense.glosses['zh-CN'] ?? '').trim();
    if ((enTarget && enGloss === enTarget) || (zhTarget && zhGloss === zhTarget)) {
      return true;
    }
  }
  return false;
}

export interface ScratchpadAdoptionPayload {
  spelling: string;
  ipa: string | null;
}

/**
 * Build the exact lexeme adoption payload from the Scratchpad.
 *
 * Invariants (`3B05`, `U11`):
 * - In `spelling` mode, internal spaces are PRESERVED (`"Aki Mora"` stays `"Aki Mora"`,
 *   NEVER silently collapsed to `"AkiMora"`!).
 * - When `spellingOnly === true`, `ipa` is ALWAYS `null` (never substitutes raw spelling for IPA).
 * - In `ipa` mode, uses author's `explicitSpelling` if provided, otherwise renders orthography via
 *   `orthographyMap` (rather than blindly concatenating raw spaced IPA without review).
 * - When `spellingOnly === false`, returns `null` (blocked) unless `report` is fresh for
 *   `(inputRaw, mode, phonologyRev)` and produced non-empty `inputSegments`.
 */
export function buildScratchpadAdoptionPayload(
  inputRaw: string,
  mode: ScratchpadInputMode,
  phonologyRev: string,
  report: ScratchpadPreviewReport | null,
  spellingOnly: boolean,
  options?: { explicitSpelling?: string; orthographyMap?: Record<string, string> },
): ScratchpadAdoptionPayload | null {
  const trimmed = inputRaw.trim();
  if (!trimmed) return null;
  const normalizedMultiWord = trimmed.replace(/\s+/g, ' ');

  if (spellingOnly) {
    const explicit = options?.explicitSpelling?.trim().replace(/\s+/g, ' ');
    const spelling = mode === 'spelling' ? normalizedMultiWord : explicit || normalizedMultiWord;
    if (!spelling) return null;
    return { spelling, ipa: null };
  }
  if (!isScratchpadReportCurrent(report, trimmed, mode, phonologyRev)) {
    return null;
  }
  if (report.inputSegments.length === 0) {
    return null;
  }
  const explicit = options?.explicitSpelling?.trim().replace(/\s+/g, ' ');
  const spelling =
    explicit ||
    (mode === 'spelling'
      ? normalizedMultiWord
      : renderSpellingFromSegments(report.inputSegments, options?.orthographyMap));
  if (!spelling) return null;
  return {
    spelling,
    ipa: report.inputSegments.join(' '),
  };
}
