import { describe, expect, it } from 'vitest';
import {
  computeTrappedFocusIndex,
  createJumpNonceGuard,
  isImeEscapeComposing,
  resolvePageForItem,
} from './navigationFocus';

describe('Phase 3B10 & 3B11 jump coalescing, page calibration, IME Escape & focus trap', () => {
  it('3B10: jump nonce guard coalesces rapid consecutive jumps so only the latest target runs', () => {
    const guard = createJumpNonceGuard();
    expect(guard.claim(1)).toBe(true);
    expect(guard.isCurrent(1)).toBe(true);

    // Rapid second jump before first tick finishes supersedes nonce 1
    expect(guard.claim(2)).toBe(true);
    expect(guard.isCurrent(1)).toBe(false);
    expect(guard.isCurrent(2)).toBe(true);

    // Stale duplicate nonce is ignored
    expect(guard.claim(2)).toBe(false);
    expect(guard.claim(1)).toBe(false);
  });

  it('3B10: resolvePageForItem returns exact 1-based page for 101-word lexicon return or null when missing', () => {
    const items = Array.from({ length: 101 }, (_, i) => ({ id: `lex_${i + 1}` }));
    expect(resolvePageForItem(items, 'lex_1', 25)).toBe(1);
    expect(resolvePageForItem(items, 'lex_25', 25)).toBe(1);
    expect(resolvePageForItem(items, 'lex_26', 25)).toBe(2);
    expect(resolvePageForItem(items, 'lex_101', 25)).toBe(5);
    expect(resolvePageForItem(items, 'lex_missing', 25)).toBeNull();
  });

  it('3B11: focus trap wraps forward and backward cleanly across dialog controls', () => {
    expect(computeTrappedFocusIndex(0, 4, true)).toBe(3);
    expect(computeTrappedFocusIndex(3, 4, false)).toBe(0);
    expect(computeTrappedFocusIndex(1, 4, false)).toBe(2);
    expect(computeTrappedFocusIndex(1, 4, true)).toBe(0);
    expect(computeTrappedFocusIndex(-1, 4, false)).toBe(0);
    expect(computeTrappedFocusIndex(-1, 4, true)).toBe(3);
    expect(computeTrappedFocusIndex(0, 0, false)).toBe(-1);
  });

  it('3B11: IME Escape guard ignores Escape while composition is active (isComposing or keyCode 229)', () => {
    expect(isImeEscapeComposing({ isComposing: true, keyCode: 27 })).toBe(true);
    expect(isImeEscapeComposing({ isComposing: false, keyCode: 229 })).toBe(true);
    expect(isImeEscapeComposing({ isComposing: false, keyCode: 27 })).toBe(false);
  });
});
