/**
 * Shared macOS WKWebView & cross-platform Chinese/IPA IME guard (`Step 2`, `C14`, `C15`).
 *
 * In macOS Tauri (WKWebView / WebKit), pressing Enter to confirm a Pinyin/IME candidate
 * fires `compositionend` (setting `isComposing = false`) immediately BEFORE dispatching
 * the confirming `keydown(Enter)`. Checking only `e.isComposing` therefore fails on macOS.
 * This guard blocks:
 *   1) `e.isComposing === true`
 *   2) legacy `e.keyCode === 229`
 *   3) active composition state between `compositionstart` and `compositionend`
 *   4) a single trailing `keydown(Enter)` fired within `graceMs` after `compositionend`
 */
export interface ImeKeyEventLike {
  key: string;
  isComposing?: boolean;
  keyCode?: number;
}

export interface ImeGuard {
  onCompositionStart: () => void;
  onCompositionEnd: () => void;
  isComposing: () => boolean;
  shouldIgnoreEnter: (event: ImeKeyEventLike) => boolean;
  shouldIgnoreEscape: (event: ImeKeyEventLike) => boolean;
  reset: () => void;
}

export function createImeGuard(
  nowFn: () => number = () => (typeof performance !== 'undefined' ? performance.now() : Date.now()),
  graceMs = 50,
): ImeGuard {
  let composing = false;
  let suppressTrailingConfirm = false;
  let lastCompositionEndAt = -Infinity;

  function shouldIgnoreTrailingKey(event: ImeKeyEventLike, targetKey: 'Enter' | 'Escape'): boolean {
    if (event.isComposing || event.keyCode === 229 || composing) {
      return true;
    }
    if (event.key !== targetKey) {
      suppressTrailingConfirm = false;
      return false;
    }
    if (suppressTrailingConfirm && nowFn() - lastCompositionEndAt <= graceMs) {
      // Consume the single WKWebView trailing Enter/Escape so the NEXT deliberate keypress works.
      suppressTrailingConfirm = false;
      return true;
    }
    suppressTrailingConfirm = false;
    return false;
  }

  return {
    onCompositionStart() {
      composing = true;
      suppressTrailingConfirm = false;
    },
    onCompositionEnd() {
      composing = false;
      suppressTrailingConfirm = true;
      lastCompositionEndAt = nowFn();
    },
    isComposing() {
      return composing;
    },
    shouldIgnoreEnter(event: ImeKeyEventLike): boolean {
      return shouldIgnoreTrailingKey(event, 'Enter');
    },
    shouldIgnoreEscape(event: ImeKeyEventLike): boolean {
      return shouldIgnoreTrailingKey(event, 'Escape');
    },
    reset() {
      composing = false;
      suppressTrailingConfirm = false;
      lastCompositionEndAt = -Infinity;
    },
  };
}
