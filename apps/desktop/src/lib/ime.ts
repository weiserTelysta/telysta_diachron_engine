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
  shouldIgnoreEnter: (event: ImeKeyEventLike) => boolean;
  reset: () => void;
}

export function createImeGuard(
  nowFn: () => number = () => (typeof performance !== 'undefined' ? performance.now() : Date.now()),
  graceMs = 50,
): ImeGuard {
  let composing = false;
  let suppressTrailingEnter = false;
  let lastCompositionEndAt = -Infinity;

  return {
    onCompositionStart() {
      composing = true;
      suppressTrailingEnter = false;
    },
    onCompositionEnd() {
      composing = false;
      suppressTrailingEnter = true;
      lastCompositionEndAt = nowFn();
    },
    shouldIgnoreEnter(event: ImeKeyEventLike): boolean {
      if (event.isComposing || event.keyCode === 229 || composing) {
        return true;
      }
      if (event.key !== 'Enter') {
        suppressTrailingEnter = false;
        return false;
      }
      if (suppressTrailingEnter && nowFn() - lastCompositionEndAt <= graceMs) {
        // Consume the single WKWebView trailing Enter so the NEXT deliberate Enter submits.
        suppressTrailingEnter = false;
        return true;
      }
      suppressTrailingEnter = false;
      return false;
    },
    reset() {
      composing = false;
      suppressTrailingEnter = false;
      lastCompositionEndAt = -Infinity;
    },
  };
}
