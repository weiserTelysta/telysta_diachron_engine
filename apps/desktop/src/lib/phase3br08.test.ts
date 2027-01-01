import { describe, expect, it } from 'vitest';
import { createImeGuard } from './ime';
import { sliceBlockInlineSpans } from './inlineSpans';
import type { Occurrence } from './ipc';
import {
  computeTrappedFocusIndex,
  createJumpNonceGuard,
  resolvePageForItem,
} from './navigationFocus';
import { stepUiZoom, UI_ZOOM_TIERS } from './windowPreferences';

function makeOcc(id: string, charStart: number | null, charEnd: number | null): Occurrence {
  return {
    id,
    blockId: 'blk_40',
    surface: 'aki',
    charStart,
    charEnd,
    spellingConfirmed: true,
    lexemeId: 'lex_aki',
    senseId: 'sns_aki',
    referentId: null,
    needsReview: charStart === null,
  };
}

describe('3BR08 · Long-text 2nd occurrence roundtrip, IME Enter/Escape & keyboard focus guards (R08, R18)', () => {
  it('jump_second_occurrence: distinguishes both S0 Block 40 aki occurrences, coalesces rapid jumps, handles ambiguous-edit pill fallback, and restores lexicon page', () => {
    const rawText = '第 40 段：先提 aki，再望远处 aki。';
    const occ1 = makeOcc('occ_40_first', 10, 13);
    const occ2 = makeOcc('occ_40_second', 19, 22);

    const segs = sliceBlockInlineSpans(rawText, [occ1, occ2]);
    const occSegs = segs.filter((s) => s.kind === 'occurrence');
    expect(occSegs).toHaveLength(2);
    expect(occSegs[0]).toMatchObject({ kind: 'occurrence', text: 'aki', occurrence: { id: 'occ_40_first' } });
    expect(occSegs[1]).toMatchObject({ kind: 'occurrence', text: 'aki', occurrence: { id: 'occ_40_second' } });

    // Rapid consecutive jump (1st -> 2nd) coalesces so ONLY 2nd executes after async tick!
    const jumpGuard = createJumpNonceGuard();
    expect(jumpGuard.claim(1)).toBe(true);
    expect(jumpGuard.claim(2)).toBe(true);
    expect(jumpGuard.isCurrent(1)).toBe(false);
    expect(jumpGuard.isCurrent(2)).toBe(true);

    // Ambiguous edit sets charStart/charEnd = null -> inline spans omit broken span cleanly without guessing,
    // letting WriterView fall back to `[data-occ-pill-id="occ_40_second"]`!
    const editedSegs = sliceBlockInlineSpans(rawText, [
      makeOcc('occ_40_first', null, null),
      makeOcc('occ_40_second', null, null),
    ]);
    expect(editedSegs).toEqual([{ kind: 'text', text: rawText }]);

    // Returning to 42-word lexicon with pageSize=25 restores exact page for lexeme #30 (page 2) or filtered #1 (page 1)!
    const all42 = Array.from({ length: 42 }, (_, i) => ({ id: i === 29 ? 'lex_aki' : `lex_${i}` }));
    expect(resolvePageForItem(all42, 'lex_aki', 25)).toBe(2);
    expect(resolvePageForItem([{ id: 'lex_aki' }], 'lex_aki', 25)).toBe(1);
  });

  it('keyboard_ime_guards: blocks Enter & Escape during composition and WKWebView trailing grace window, traps focus, and cycles 95/100/110% zoom tiers', () => {
    let now = 1000;
    const ime = createImeGuard(() => now, 50);

    // Active composition blocks BOTH Enter and Escape!
    ime.onCompositionStart();
    expect(ime.shouldIgnoreEnter({ key: 'Enter', isComposing: true })).toBe(true);
    expect(ime.shouldIgnoreEscape({ key: 'Escape', isComposing: true })).toBe(true);
    expect(ime.shouldIgnoreEscape({ key: 'Escape', isComposing: false, keyCode: 229 })).toBe(true);

    // WKWebView fires compositionend immediately before trailing Escape/Enter (`isComposing: false`)
    ime.onCompositionEnd();
    now += 8;
    expect(ime.shouldIgnoreEscape({ key: 'Escape', isComposing: false })).toBe(true);
    // Next deliberate Escape closes modal cleanly!
    now += 10;
    expect(ime.shouldIgnoreEscape({ key: 'Escape', isComposing: false })).toBe(false);

    // Repeat for WKWebView trailing Enter!
    ime.onCompositionStart();
    ime.onCompositionEnd();
    now += 5;
    expect(ime.shouldIgnoreEnter({ key: 'Enter', isComposing: false })).toBe(true);
    now += 10;
    expect(ime.shouldIgnoreEnter({ key: 'Enter', isComposing: false })).toBe(false);

    // Focus trap wraps forward and backward across dialog buttons
    expect(computeTrappedFocusIndex(0, 3, true)).toBe(2);
    expect(computeTrappedFocusIndex(2, 3, false)).toBe(0);

    // Three UI zoom tiers (`95% / 100% / 110%`) all reachable via keyboard shortcuts
    expect(UI_ZOOM_TIERS).toEqual([95, 100, 110]);
    expect(stepUiZoom(100, 'out')).toBe(95);
    expect(stepUiZoom(100, 'in')).toBe(110);
    expect(stepUiZoom(110, 'reset')).toBe(100);
  });
});
