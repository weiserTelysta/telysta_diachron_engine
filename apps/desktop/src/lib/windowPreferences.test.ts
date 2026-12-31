import { describe, expect, it } from 'vitest';
import {
  cycleUiZoom,
  loadUiZoom,
  matchZoomShortcut,
  saveUiZoom,
  stepUiZoom,
  UI_ZOOM_STORAGE_KEY,
  type StorageLike,
} from './windowPreferences';

function createMemoryStorage(initial: Record<string, string> = {}): StorageLike {
  const map = new Map<string, string>(Object.entries(initial));
  return {
    getItem: (k) => map.get(k) ?? null,
    setItem: (k, v) => {
      map.set(k, v);
    },
  };
}

describe('Window preferences & 3-tier UI zoom (95% / 100% / 110%)', () => {
  it('steps and clamps cleanly across 95 / 100 / 110 and resets to 100', () => {
    expect(stepUiZoom(100, 'in')).toBe(110);
    expect(stepUiZoom(110, 'in')).toBe(110);
    expect(stepUiZoom(100, 'out')).toBe(95);
    expect(stepUiZoom(95, 'out')).toBe(95);
    expect(stepUiZoom(110, 'reset')).toBe(100);
    expect(stepUiZoom(95, 'reset')).toBe(100);
    expect(cycleUiZoom(95)).toBe(100);
    expect(cycleUiZoom(100)).toBe(110);
    expect(cycleUiZoom(110)).toBe(95);
  });

  it('persists valid tiers and safely falls back to 100 on missing or corrupted storage', () => {
    const store = createMemoryStorage();
    expect(loadUiZoom(store)).toBe(100);

    saveUiZoom(110, store);
    expect(loadUiZoom(store)).toBe(110);

    const corrupt = createMemoryStorage({ [UI_ZOOM_STORAGE_KEY]: '175' });
    expect(loadUiZoom(corrupt)).toBe(100);

    const garbage = createMemoryStorage({ [UI_ZOOM_STORAGE_KEY]: 'NaN' });
    expect(loadUiZoom(garbage)).toBe(100);
  });

  it('matches Cmd/Ctrl +/-/0 shortcuts while ignoring plain typing and active IME composition', () => {
    expect(matchZoomShortcut({ key: '=', metaKey: true })).toBe('in');
    expect(matchZoomShortcut({ key: '+', ctrlKey: true })).toBe('in');
    expect(matchZoomShortcut({ key: '-', metaKey: true })).toBe('out');
    expect(matchZoomShortcut({ key: '0', ctrlKey: true })).toBe('reset');

    // Plain typing or AltGr or active IME MUST NOT trigger zoom!
    expect(matchZoomShortcut({ key: '+' })).toBeNull();
    expect(matchZoomShortcut({ key: '-' })).toBeNull();
    expect(matchZoomShortcut({ key: '0' })).toBeNull();
    expect(matchZoomShortcut({ key: '=', metaKey: true, altKey: true })).toBeNull();
    expect(matchZoomShortcut({ key: '=', metaKey: true, isComposing: true })).toBeNull();
    expect(matchZoomShortcut({ key: '0', ctrlKey: true, keyCode: 229 })).toBeNull();
  });
});
