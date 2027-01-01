import { describe, expect, it } from 'vitest';
import {
  computeSpellingFallbackCount,
  createIpaGuessTracker,
  resolveDefaultBlockLang,
  resolveSurfaceBindingPlan,
  type NewBlockDraft,
} from './formProvenance';
import { findAllCharSpans } from './inlineSpans';

describe('3BR12 · U04 IPA guess provenance, U05 honest prose binding, U08 spelling fallback', () => {
  it('U04: changing spelling clears stale auto-guess, and delayed out-of-order response NEVER overwrites manual IPA', () => {
    const tracker = createIpaGuessTracker();

    // 1. Guess for `aki`, apply result
    const ctxAki = tracker.beginGuess('aki', 'rev_1', 'prj_1:1');
    expect(tracker.applyGuessResult(ctxAki, 'aki', 'rev_1', 'prj_1:1', 'a k i')).toEqual({
      accepted: true,
      ipa: 'a k i',
    });

    // 2. Rename spelling to `mora` -> MUST clear unowned auto-suggestion immediately!
    const changed = tracker.onSpellingChanged('mora', 'a k i');
    expect(changed).toEqual({ clearIpa: true, staleManualWarning: false });

    // 3. Delayed 440ms guess for `mora` arrives AFTER user hand-types `/m o r a/` -> MUST be discarded!
    const ctxMora = tracker.beginGuess('mora', 'rev_1', 'prj_1:1');
    tracker.onUserEditedIpa('mora', 'm o r a');
    expect(tracker.applyGuessResult(ctxMora, 'mora', 'rev_1', 'prj_1:1', 'm o l a')).toEqual({
      accepted: false,
    });

    // 4. Changing spelling when IPA is manually owned preserves manual IPA with a review hint
    const manualHint = tracker.onSpellingChanged('moran', 'm o r a');
    expect(manualHint).toEqual({ clearIpa: false, staleManualWarning: true });

    // 5. Submit guard catches mismatched project/revision on unowned suggestion
    tracker.reset();
    const ctx2 = tracker.beginGuess('aki', 'rev_1', 'prj_1:1');
    expect(tracker.applyGuessResult(ctx2, 'aki', 'rev_1', 'prj_1:1', 'a k i').accepted).toBe(true);
    expect(tracker.validateBeforeSubmit('mora', 'a k i', 'rev_1', 'prj_1:1')).toEqual({
      ok: false,
      reason: 'stale_auto_guess',
    });
    expect(tracker.validateBeforeSubmit('aki', 'a k i', 'rev_1', 'prj_2:2')).toEqual({
      ok: false,
      reason: 'stale_auto_guess',
    });
  });

  it('U05: missing surface creates no occurrence/place, duplicate surface requires explicit selection, and content lang ignores UI locale', () => {
    const base: NewBlockDraft = {
      kind: 'paragraph',
      rawText: '这里没有这个名字。',
      langTag: 'zh-CN',
      surface: 'mora',
      selectedMatchIndex: null,
      referentMode: 'none',
      existingReferentId: '',
      newReferentKind: 'person',
    };
    // Absent surface -> `not_found` (never fabricates confirmed occurrence or place)
    expect(resolveSurfaceBindingPlan(base)).toEqual({ status: 'not_found' });

    // Duplicate `aki` -> `needs_selection` with exact Unicode scalar spans (including non-BMP prefix!)
    const dupText = '🌊 aki 是岬角，船长也叫 aki。';
    const matches = findAllCharSpans(dupText, 'aki');
    expect(matches.map((m) => [m.start, m.end])).toEqual([
      [2, 5],
      [15, 18],
    ]);
    for (const m of matches) {
      expect(Array.from(dupText).slice(m.start, m.end).join('')).toBe('aki');
    }

    const dupDraft: NewBlockDraft = {
      ...base,
      rawText: dupText,
      surface: 'aki',
    };
    const needSel = resolveSurfaceBindingPlan(dupDraft);
    expect(needSel.status).toBe('needs_selection');

    // Selecting 2nd occurrence resolves ONLY `[15, 18)` and defaults to `referentMode: 'none'` (NOT 'place'!)
    const chosen = resolveSurfaceBindingPlan({ ...dupDraft, selectedMatchIndex: 1 });
    expect(chosen.status).toBe('ready');
    if (chosen.status === 'ready') {
      expect([chosen.match.start, chosen.match.end]).toEqual([15, 18]);
      expect(chosen.referentMode).toBe('none');
      expect(chosen.newReferentKind).toBeNull();
    }

    // Content default language follows document/project defaultLang, NEVER UI locale
    expect(resolveDefaultBlockLang([{ defaultLang: 'zh-CN' }], 'en')).toBe('zh-CN');
    expect(resolveDefaultBlockLang([], 'zh-CN')).toBe('zh-CN');
  });

  it('U08: computes active spelling fallback count when gloss search misses', () => {
    const lexemes = [
      {
        id: 'lex_1',
        citationSpelling: 'aki',
        underlyingIpa: 'a k i',
        pos: 'noun',
        retired: false,
        privateNote: null,
      },
      {
        id: 'lex_2',
        citationSpelling: 'aki',
        underlyingIpa: 'a k i',
        pos: 'noun',
        retired: true,
        privateNote: null,
      },
    ];
    expect(computeSpellingFallbackCount(lexemes, 'aki')).toBe(1);
    expect(computeSpellingFallbackCount(lexemes, 'mora')).toBe(0);
  });
});
