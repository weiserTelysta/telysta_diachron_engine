/**
 * Zero-IO viewport-height pagination capacity & resize-stable page recovery (`UX01`).
 *
 * Guarantees:
 * - Capacity is derived strictly from outer container geometry (NEVER from rendered content height),
 *   eliminating resize feedback loops.
 * - Resize / zoom / inspector toggles preserve the active entity ID (falling back to first visible ID)
 *   via `floor(zeroBasedIndex / newPageSize) + 1`.
 * - Deleting the last item on the final page lands cleanly on the nearest valid page.
 */

export interface PageCapacityInput {
  availableHeight: number;
  reservedHeight?: number;
  rowHeight: number;
  columns?: number;
  minRows?: number;
  maxRows?: number;
}

export function computePageCapacity({
  availableHeight,
  reservedHeight = 0,
  rowHeight,
  columns = 1,
  minRows = 1,
  maxRows,
}: PageCapacityInput): number {
  const safeRowHeight = Math.max(1, Number.isFinite(rowHeight) ? rowHeight : 1);
  const safeCols = Math.max(1, Math.floor(Number.isFinite(columns) ? columns : 1));
  const safeMinRows = Math.max(1, Math.floor(Number.isFinite(minRows) ? minRows : 1));
  const rawUsable = Number.isFinite(availableHeight)
    ? availableHeight - (Number.isFinite(reservedHeight) ? reservedHeight : 0)
    : 0;
  const usable = Math.max(0, Math.floor(rawUsable));
  let rows = Math.max(safeMinRows, Math.floor(usable / safeRowHeight));
  if (maxRows !== undefined && Number.isFinite(maxRows)) {
    rows = Math.min(rows, Math.max(safeMinRows, Math.floor(maxRows)));
  }
  return rows * safeCols;
}

export interface ResizePageInput<T> {
  items: readonly T[];
  getId: (item: T) => string;
  anchorId?: string | null;
  fallbackId?: string | null;
  currentPage: number;
  newPageSize: number;
}

export function resolvePageAfterResize<T>({
  items,
  getId,
  anchorId,
  fallbackId,
  currentPage,
  newPageSize,
}: ResizePageInput<T>): number {
  const safeSize = Math.max(1, Math.floor(Number.isFinite(newPageSize) ? newPageSize : 1));
  if (items.length === 0) return 1;
  const totalPages = Math.max(1, Math.ceil(items.length / safeSize));

  if (anchorId) {
    const idx = items.findIndex((item) => getId(item) === anchorId);
    if (idx >= 0) {
      return Math.floor(idx / safeSize) + 1;
    }
  }
  if (fallbackId) {
    const idx = items.findIndex((item) => getId(item) === fallbackId);
    if (idx >= 0) {
      return Math.floor(idx / safeSize) + 1;
    }
  }
  const safeCurrent = Number.isFinite(currentPage) ? Math.floor(currentPage) : 1;
  return Math.min(Math.max(1, safeCurrent), totalPages);
}

export interface ViewportCapacityHandle {
  remeasure: () => void;
  disconnect: () => void;
}

/**
 * Observes an outer container element and coalesces capacity updates onto the next animation frame,
 * emitting ONLY when the computed integer capacity actually changes.
 */
export function createViewportCapacityObserver(
  el: HTMLElement,
  measure: (rect: { width: number; height: number }) => number,
  onCapacityChange: (nextCapacity: number) => void,
): ViewportCapacityHandle {
  let lastCapacity: number | null = null;
  let rafId: number | null = null;
  let disposed = false;

  const flush = () => {
    rafId = null;
    if (disposed) return;
    const rect = el.getBoundingClientRect();
    if (rect.height <= 0 && rect.width <= 0) return;
    const next = Math.max(1, Math.floor(measure({ width: rect.width, height: rect.height })));
    if (next !== lastCapacity) {
      lastCapacity = next;
      onCapacityChange(next);
    }
  };

  const schedule = () => {
    if (disposed) return;
    if (typeof requestAnimationFrame === 'function') {
      if (rafId !== null) return;
      rafId = requestAnimationFrame(flush);
    } else {
      flush();
    }
  };

  let ro: ResizeObserver | null = null;
  if (typeof ResizeObserver === 'function') {
    ro = new ResizeObserver(() => {
      schedule();
    });
    ro.observe(el);
  }
  // Initial measurement on mount
  schedule();

  return {
    remeasure: schedule,
    disconnect() {
      disposed = true;
      if (rafId !== null && typeof cancelAnimationFrame === 'function') {
        cancelAnimationFrame(rafId);
        rafId = null;
      }
      ro?.disconnect();
      ro = null;
    },
  };
}

/**
 * Picks the resize anchor strictly from items currently visible on screen (`N03`).
 * If the historically selected entity is visible on the current page, keep it;
 * otherwise anchor to the first visible item of the current page so manual page
 * turns are never snapped back to an off-page selection.
 */
export function pickVisibleResizeAnchor(
  visibleIds: readonly string[],
  selectedId?: string | null,
): string | null {
  if (selectedId && visibleIds.includes(selectedId)) {
    return selectedId;
  }
  return visibleIds[0] ?? null;
}

/**
 * Guard preventing PageUp/PageDown pagination from hijacking text inputs,
 * selects, IME composition, or modified browser/OS shortcuts (`N03`).
 */
export function shouldIgnorePageKeyNav(event: KeyboardEvent): boolean {
  if (
    event.defaultPrevented ||
    event.isComposing ||
    event.altKey ||
    event.ctrlKey ||
    event.metaKey ||
    event.shiftKey
  ) {
    return true;
  }
  const target = event.target as HTMLElement | null;
  if (!target) return false;
  const tag = target.tagName;
  if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return true;
  if (target.isContentEditable) return true;
  return false;
}

/**
 * Captures the focused item slot index within `container` prior to a keyboard
 * page turn so focus can be restored cleanly onto the new page after render (`N03`).
 */
export function captureFocusedItemIndex(
  container: HTMLElement | null | undefined,
  selector: string,
): number {
  if (!container || typeof document === 'undefined') return 0;
  const active = document.activeElement as HTMLElement | null;
  if (!active || !container.contains(active)) return 0;
  const items = Array.from(container.querySelectorAll<HTMLElement>(selector));
  const idx = items.findIndex((el) => el === active || el.contains(active));
  return idx >= 0 ? idx : 0;
}

/**
 * Restores keyboard focus into `container` after a page turn without altering selection (`N03`).
 */
export function restoreFocusAfterPageTurn(
  container: HTMLElement | null | undefined,
  selector: string,
  preferredIndex: number,
): boolean {
  if (!container || typeof document === 'undefined') return false;
  const items = Array.from(container.querySelectorAll<HTMLElement>(selector)).filter(
    (el) => !(el as HTMLButtonElement).disabled,
  );
  if (items.length === 0) return false;
  const safeIdx = Math.min(Math.max(0, preferredIndex), items.length - 1);
  items[safeIdx].focus({ preventScroll: true });
  return true;
}

/**
 * Attaches PageUp / PageDown keyboard pagination to a scrollable table or grid container
 * cleanly inside a Svelte `$effect` without deprecated `use:` actions or a11y warnings.
 */
export function attachPageKeyNav(
  node: HTMLElement,
  handler: (event: KeyboardEvent) => void,
): () => void {
  const listener = (event: KeyboardEvent) => handler(event);
  node.addEventListener('keydown', listener);
  return () => {
    node.removeEventListener('keydown', listener);
  };
}
