import type {
  CoreConcept,
  GeneratedRootCandidate,
  PhonologyProfile,
  RootGenerationStatus,
  ScratchpadInputMode,
  ScratchpadPreviewReport,
  SegmentationMode,
  Sense,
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
}

/**
 * Project-session editable phonology draft (`U06`).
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
  baseSavedDigest: string;
  externalConflict: boolean;
}

export function normalizeForbiddenList(raw: string): string[] {
  return raw
    .split(',')
    .map((s) => s.trim())
    .filter(Boolean);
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
  });
}

export function createPhonologyDraft(saved: PhonologyProfile): PhonologyDraftState {
  return {
    consonants: [...saved.consonants],
    vowels: [...saved.vowels],
    templates: [...saved.syllableTemplates],
    forbiddenRaw: saved.forbiddenSequences.join(', '),
    forbidIdentical: saved.forbidIdenticalAdjacent,
    segMode: saved.segmentationMode,
    orthMap: { ...saved.orthographyMap },
    baseSavedDigest: computePhonologyDigest(saved),
    externalConflict: false,
  };
}

/**
 * Build a `PhonologyProfile` from the editable draft (`U06`).
 * Returns `null` when `templates` is empty — NEVER silently substitutes `['CV']`!
 */
export function buildProfileFromDraft(draft: PhonologyDraftState): PhonologyProfile | null {
  if (draft.templates.length === 0) {
    return null;
  }
  return {
    consonants: [...draft.consonants],
    vowels: [...draft.vowels],
    syllableTemplates: [...draft.templates],
    forbiddenSequences: normalizeForbiddenList(draft.forbiddenRaw),
    forbidIdenticalAdjacent: draft.forbidIdentical,
    orthographyMap: { ...draft.orthMap },
    segmentationMode: draft.segMode,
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

/** Render a default orthography spelling from IPA segments using the project's orthographyMap. */
export function renderSpellingFromSegments(
  segments: string[],
  orthographyMap: Record<string, string> = {},
): string {
  const reverse = new Map<string, string>();
  for (const [grapheme, phoneme] of Object.entries(orthographyMap)) {
    const p = phoneme.trim();
    const g = grapheme.trim();
    if (p && g && !reverse.has(p)) {
      reverse.set(p, g);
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
