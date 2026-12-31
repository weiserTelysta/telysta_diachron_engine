export interface FocusOccurrenceRequest {
  occurrenceId: string;
  nonce: number;
}

export interface FocusLexemeRequest {
  lexemeId: string;
  nonce: number;
  clearFilterIfHidden?: boolean;
}

/**
 * Compute the 1-based page number containing `targetId`, or `null` if not in `items`.
 */
export function resolvePageForItem<T extends { id: string }>(
  items: readonly T[],
  targetId: string,
  pageSize: number,
): number | null {
  const idx = items.findIndex((item) => item.id === targetId);
  if (idx < 0) return null;
  const safeSize = Math.max(1, pageSize);
  return Math.floor(idx / safeSize) + 1;
}

/**
 * Guard against macOS/WebKit Chinese IME composition Escape/Enter events.
 * When composing (e.g. pinyin candidate window open), Escape cancels IME rather than closing modals.
 */
export function isImeEscapeComposing(event: {
  isComposing?: boolean;
  keyCode?: number;
}): boolean {
  return Boolean(event.isComposing || event.keyCode === 229);
}

/**
 * Compute next focus index inside a modal/drawer focus trap (`Tab` / `Shift+Tab`).
 */
export function computeTrappedFocusIndex(
  currentIndex: number,
  total: number,
  shiftKey: boolean,
): number {
  if (total <= 0) return -1;
  if (currentIndex < 0 || currentIndex >= total) {
    return shiftKey ? total - 1 : 0;
  }
  if (shiftKey) {
    return currentIndex === 0 ? total - 1 : currentIndex - 1;
  }
  return currentIndex === total - 1 ? 0 : currentIndex + 1;
}

const FOCUSABLE_SELECTOR = [
  'a[href]',
  'button:not([disabled])',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(',');

export function getFocusableElements(container: HTMLElement | null): HTMLElement[] {
  if (!container) return [];
  return Array.from(container.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR)).filter(
    (el) => el.tabIndex !== -1 && !el.hasAttribute('disabled'),
  );
}

/**
 * Monotonic coalescing guard for rapid consecutive jump requests (`3B10`).
 * Ensures only the latest requested target executes after async DOM ticks.
 */
export function createJumpNonceGuard() {
  let latestNonce = 0;
  return {
    claim(nonce: number): boolean {
      if (nonce <= latestNonce) return false;
      latestNonce = nonce;
      return true;
    },
    isCurrent(nonce: number): boolean {
      return nonce === latestNonce;
    },
    reset() {
      latestNonce = 0;
    },
  };
}
