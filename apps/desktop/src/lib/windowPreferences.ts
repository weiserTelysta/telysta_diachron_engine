export const UI_ZOOM_TIERS = [95, 100, 110] as const;
export type UiZoomTier = (typeof UI_ZOOM_TIERS)[number];

export const UI_ZOOM_STORAGE_KEY = 'telysta:uiZoom';

export interface StorageLike {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

export function isUiZoomTier(val: number): val is UiZoomTier {
  return val === 95 || val === 100 || val === 110;
}

export function loadUiZoom(storage?: StorageLike | null): UiZoomTier {
  const store = storage ?? (typeof localStorage !== 'undefined' ? localStorage : null);
  if (!store) return 100;
  try {
    const raw = store.getItem(UI_ZOOM_STORAGE_KEY);
    if (!raw) return 100;
    const parsed = Number.parseInt(raw, 10);
    return isUiZoomTier(parsed) ? parsed : 100;
  } catch {
    return 100;
  }
}

export function saveUiZoom(tier: UiZoomTier, storage?: StorageLike | null): void {
  const store = storage ?? (typeof localStorage !== 'undefined' ? localStorage : null);
  if (!store) return;
  try {
    store.setItem(UI_ZOOM_STORAGE_KEY, String(tier));
  } catch {
    // Ignore storage quota or sandbox errors
  }
}

export function stepUiZoom(
  current: UiZoomTier,
  direction: 'in' | 'out' | 'reset',
): UiZoomTier {
  if (direction === 'reset') return 100;
  const idx = UI_ZOOM_TIERS.indexOf(current);
  const safeIdx = idx >= 0 ? idx : 1;
  if (direction === 'in') {
    return UI_ZOOM_TIERS[Math.min(UI_ZOOM_TIERS.length - 1, safeIdx + 1)];
  }
  return UI_ZOOM_TIERS[Math.max(0, safeIdx - 1)];
}

export function cycleUiZoom(current: UiZoomTier): UiZoomTier {
  const idx = UI_ZOOM_TIERS.indexOf(current);
  return UI_ZOOM_TIERS[(idx + 1) % UI_ZOOM_TIERS.length];
}

export interface ZoomKeyEventLike {
  key: string;
  metaKey?: boolean;
  ctrlKey?: boolean;
  altKey?: boolean;
  isComposing?: boolean;
  keyCode?: number;
}

/**
 * Matches `Cmd/Ctrl +` (or `=`), `Cmd/Ctrl -`, and `Cmd/Ctrl 0` for discrete UI zoom.
 * Strictly ignores plain typing without Cmd/Ctrl, Alt-modified keys, and active IME composition.
 */
export function matchZoomShortcut(event: ZoomKeyEventLike): 'in' | 'out' | 'reset' | null {
  if (event.isComposing || event.keyCode === 229) return null;
  if (!(event.metaKey || event.ctrlKey) || event.altKey) return null;
  if (event.key === '+' || event.key === '=') return 'in';
  if (event.key === '-' || event.key === '_') return 'out';
  if (event.key === '0') return 'reset';
  return null;
}
