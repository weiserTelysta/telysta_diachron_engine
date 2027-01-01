import { findAllCharSpans, type SurfaceSpanMatch } from './inlineSpans';
import type { BlockKind, Lexeme, ReferentKind } from './ipc';

/**
 * Provenance tracker for Lexicon IPA auto-guessing (`U04`).
 *
 * Invariants:
 * 1. Auto-guessed IPA is strictly tagged with `(sourceSpelling, phonologyRev, projectKey, requestSeq)`.
 * 2. Manual edits or IPA chip clicks transfer ownership (`userOwned = true`); late async guess
 *    responses NEVER overwrite manually edited IPA.
 * 3. Changing spelling invalidates unowned auto-suggestions immediately (`aki -> mora` NEVER
 *    submits `mora /a k i/`); manual IPA is preserved with an explicit review warning.
 * 4. Out-of-order / cross-project / stale-revision guess responses are discarded cleanly.
 */
export interface IpaGuessContext {
  seq: number;
  spelling: string;
  phonologyRev: string;
  projectKey: string;
}

export interface IpaGuessSnapshot {
  suggestedIpa: string | null;
  sourceSpelling: string | null;
  phonologyRev: string | null;
  projectKey: string | null;
  userOwned: boolean;
  staleManualWarning: boolean;
}

export function createIpaGuessTracker() {
  let latestSeq = 0;
  let suggestedIpa: string | null = null;
  let sourceSpelling: string | null = null;
  let phonologyRev: string | null = null;
  let projectKey: string | null = null;
  let userOwned = false;
  let staleManualWarning = false;

  function snapshot(): IpaGuessSnapshot {
    return {
      suggestedIpa,
      sourceSpelling,
      phonologyRev,
      projectKey,
      userOwned,
      staleManualWarning,
    };
  }

  return {
    getState: snapshot,

    beginGuess(spelling: string, rev: string, projKey: string): IpaGuessContext {
      latestSeq += 1;
      return {
        seq: latestSeq,
        spelling: spelling.trim(),
        phonologyRev: rev,
        projectKey: projKey,
      };
    },

    applyGuessResult(
      ctx: IpaGuessContext,
      currentSpelling: string,
      currentPhonologyRev: string,
      currentProjectKey: string,
      guessedIpa: string,
    ): { accepted: boolean; ipa?: string } {
      if (ctx.seq !== latestSeq) return { accepted: false };
      if (userOwned) return { accepted: false };
      if (
        ctx.spelling !== currentSpelling.trim() ||
        ctx.phonologyRev !== currentPhonologyRev ||
        ctx.projectKey !== currentProjectKey
      ) {
        return { accepted: false };
      }
      const clean = guessedIpa.trim();
      if (!clean) return { accepted: false };
      suggestedIpa = clean;
      sourceSpelling = ctx.spelling;
      phonologyRev = ctx.phonologyRev;
      projectKey = ctx.projectKey;
      staleManualWarning = false;
      return { accepted: true, ipa: clean };
    },

    onUserEditedIpa(currentSpelling: string, currentIpa: string) {
      latestSeq += 1; // cancel any in-flight guess so a 440ms delayed reply cannot overwrite
      const cleanIpa = currentIpa.trim();
      if (cleanIpa.length > 0) {
        userOwned = true;
        suggestedIpa = null;
        sourceSpelling = currentSpelling.trim() || null;
        staleManualWarning = false;
      } else {
        userOwned = false;
        suggestedIpa = null;
        sourceSpelling = null;
        staleManualWarning = false;
      }
    },

    onSpellingChanged(
      nextSpelling: string,
      currentIpa: string,
    ): { clearIpa: boolean; staleManualWarning: boolean } {
      latestSeq += 1; // invalidate any in-flight guess for previous spelling
      const trimmed = nextSpelling.trim();
      if (!userOwned && suggestedIpa !== null && sourceSpelling !== trimmed) {
        suggestedIpa = null;
        sourceSpelling = null;
        phonologyRev = null;
        staleManualWarning = false;
        return { clearIpa: true, staleManualWarning: false };
      }
      if (userOwned && currentIpa.trim() && sourceSpelling && sourceSpelling !== trimmed) {
        staleManualWarning = true;
        return { clearIpa: false, staleManualWarning: true };
      }
      if (userOwned && sourceSpelling === trimmed) {
        staleManualWarning = false;
      }
      return { clearIpa: false, staleManualWarning };
    },

    validateBeforeSubmit(
      currentSpelling: string,
      currentIpa: string,
      currentPhonologyRev: string,
      currentProjectKey: string,
    ): { ok: true } | { ok: false; reason: 'stale_auto_guess' } {
      if (!userOwned && suggestedIpa !== null && currentIpa.trim() === suggestedIpa) {
        if (
          sourceSpelling !== currentSpelling.trim() ||
          phonologyRev !== currentPhonologyRev ||
          projectKey !== currentProjectKey
        ) {
          return { ok: false, reason: 'stale_auto_guess' };
        }
      }
      return { ok: true };
    },

    reset() {
      latestSeq += 1;
      suggestedIpa = null;
      sourceSpelling = null;
      phonologyRev = null;
      projectKey = null;
      userOwned = false;
      staleManualWarning = false;
    },
  };
}

export type SurfaceReferentMode = 'none' | 'existing' | 'new';

export interface NewBlockDraft {
  kind: BlockKind;
  rawText: string;
  /** Content language tag strictly decoupled from UI `locale` (`U05`). */
  langTag: string;
  surface: string;
  selectedMatchIndex: number | null;
  referentMode: SurfaceReferentMode;
  existingReferentId: string;
  newReferentKind: ReferentKind;
}

export function resolveDefaultBlockLang(
  documents: { defaultLang: string }[],
  projectDefaultLang: string,
): string {
  return documents[0]?.defaultLang?.trim() || projectDefaultLang.trim() || 'und';
}

export type SurfaceBindingPlan =
  | { status: 'no_surface' }
  | { status: 'not_found' }
  | { status: 'needs_selection'; matches: SurfaceSpanMatch[] }
  | {
      status: 'ready';
      match: SurfaceSpanMatch;
      matches: SurfaceSpanMatch[];
      referentMode: SurfaceReferentMode;
      existingReferentId: string | null;
      newReferentKind: ReferentKind | null;
    };

/**
 * Resolve exact occurrence binding for a new prose block (`U05`).
 *
 * - Never fabricates a confirmed occurrence or hardcoded `place` referent when `surface` is absent.
 * - Never guesses the 1st occurrence when `surface` appears multiple times without explicit selection.
 * - Defaults to spelling-only (`referentMode: 'none'`) unless the author explicitly attaches/creates one.
 */
export function resolveSurfaceBindingPlan(draft: NewBlockDraft): SurfaceBindingPlan {
  const surface = draft.surface.trim();
  if (!surface) {
    return { status: 'no_surface' };
  }
  const matches = findAllCharSpans(draft.rawText, surface);
  if (matches.length === 0) {
    return { status: 'not_found' };
  }
  if (matches.length > 1) {
    if (
      draft.selectedMatchIndex === null ||
      draft.selectedMatchIndex < 0 ||
      draft.selectedMatchIndex >= matches.length
    ) {
      return { status: 'needs_selection', matches };
    }
    return {
      status: 'ready',
      match: matches[draft.selectedMatchIndex],
      matches,
      referentMode: draft.referentMode,
      existingReferentId:
        draft.referentMode === 'existing' && draft.existingReferentId.trim()
          ? draft.existingReferentId.trim()
          : null,
      newReferentKind: draft.referentMode === 'new' ? draft.newReferentKind : null,
    };
  }
  return {
    status: 'ready',
    match: matches[0],
    matches,
    referentMode: draft.referentMode,
    existingReferentId:
      draft.referentMode === 'existing' && draft.existingReferentId.trim()
        ? draft.existingReferentId.trim()
        : null,
    newReferentKind: draft.referentMode === 'new' ? draft.newReferentKind : null,
  };
}

/**
 * When `gloss_contains` yields 0 matches in the lexicon (`U08`), check whether active lexemes
 * match the exact spelling so the UI can offer a 1-click mode switch instead of a dead end.
 */
export function computeSpellingFallbackCount(lexemes: Lexeme[], query: string): number {
  const q = query.trim().toLowerCase();
  if (!q) return 0;
  let count = 0;
  for (const lex of lexemes) {
    if (lex.retired) continue;
    if (lex.citationSpelling.trim().toLowerCase() === q) {
      count += 1;
    }
  }
  return count;
}
