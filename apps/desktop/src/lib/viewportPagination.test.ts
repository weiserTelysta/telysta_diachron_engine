import { describe, expect, it } from 'vitest';
import { paginateItems } from './lexiconQuery';
import {
  computePageCapacity,
  pickVisibleResizeAnchor,
  resolvePageAfterResize,
} from './viewportPagination';

interface MockRow {
  id: string;
}

function makeRows(count: number): MockRow[] {
  return Array.from({ length: count }, (_, i) => ({ id: `row_${i + 1}` }));
}

describe('UX01 · Viewport pagination capacity & resize-stable entity recovery', () => {
  it('computes integer capacities cleanly for tables, multi-column grids, and tall single rows', () => {
    // 520px container - 40px header = 480px; 40px rows => 12 rows
    expect(
      computePageCapacity({ availableHeight: 520, reservedHeight: 40, rowHeight: 40 }),
    ).toBe(12);

    // Tall row / cramped viewport never drops below minRows (1)
    expect(
      computePageCapacity({ availableHeight: 64, reservedHeight: 40, rowHeight: 120 }),
    ).toBe(1);

    // 2-column candidate grid: floor((360 - 0) / 44) = 8 rows * 2 cols = 16 items
    expect(
      computePageCapacity({ availableHeight: 360, rowHeight: 44, columns: 2 }),
    ).toBe(16);

    // Exact boundary and boundary + 1
    const exact12 = paginateItems(makeRows(12), 1, 12);
    expect(exact12.totalPages).toBe(1);
    expect(exact12.items).toHaveLength(12);

    const thirteen = paginateItems(makeRows(13), 2, 12);
    expect(thirteen.totalPages).toBe(2);
    expect(thirteen.items.map((r) => r.id)).toEqual(['row_13']);
  });

  it('keeps the 17th item in view when shrinking from 12 rows/page (page 2) to 8 rows/page (page 3)', () => {
    const items = makeRows(37);
    // 17th item is zero-based index 16 => page 2 at size 12, page 3 at size 8
    expect(
      resolvePageAfterResize({
        items,
        getId: (r) => r.id,
        anchorId: 'row_17',
        fallbackId: 'row_13',
        currentPage: 2,
        newPageSize: 8,
      }),
    ).toBe(3);

    // Without an active anchor, falls back to first visible item on prior page (`row_13`, idx 12 -> page 2 at size 8)
    expect(
      resolvePageAfterResize({
        items,
        getId: (r) => r.id,
        anchorId: null,
        fallbackId: 'row_13',
        currentPage: 2,
        newPageSize: 8,
      }),
    ).toBe(2);
  });

  it('handles 0 items, 1 item, deleting the last item on the final page, and 100 resize roundtrips with zero drift', () => {
    expect(
      resolvePageAfterResize({
        items: [],
        getId: (r: MockRow) => r.id,
        anchorId: 'row_1',
        currentPage: 3,
        newPageSize: 10,
      }),
    ).toBe(1);

    expect(
      resolvePageAfterResize({
        items: makeRows(1),
        getId: (r) => r.id,
        anchorId: 'row_1',
        currentPage: 1,
        newPageSize: 10,
      }),
    ).toBe(1);

    // Had 13 items (page 2 had row_13); row_13 deleted => 12 items left, clamps cleanly to page 1
    expect(
      resolvePageAfterResize({
        items: makeRows(12),
        getId: (r) => r.id,
        anchorId: 'row_13',
        fallbackId: 'row_13',
        currentPage: 2,
        newPageSize: 12,
      }),
    ).toBe(1);

    // 100 rapid resize cycles between 12 and 8 rows/page keep row_17 deterministic with zero oscillation
    const items = makeRows(40);
    let page = 2;
    for (let i = 0; i < 100; i += 1) {
      const nextSize = i % 2 === 0 ? 8 : 12;
      page = resolvePageAfterResize({
        items,
        getId: (r) => r.id,
        anchorId: 'row_17',
        currentPage: page,
        newPageSize: nextSize,
      });
      expect(page).toBe(nextSize === 8 ? 3 : 2);
      const slice = paginateItems(items, page, nextSize);
      expect(slice.items.some((r) => r.id === 'row_17')).toBe(true);
    }
  });

  it('N03-resize: preserves current-page first item when historical selection is off-page', () => {
    const items = makeRows(18);
    const page3Slice = paginateItems(items, 3, 6);
    const visibleIds = page3Slice.items.map((r) => r.id);
    expect(visibleIds[0]).toBe('row_13');

    const anchor = pickVisibleResizeAnchor(visibleIds, 'row_2');
    expect(anchor).toBe('row_13');

    const nextPage = resolvePageAfterResize({
      items,
      getId: (r) => r.id,
      anchorId: anchor,
      fallbackId: visibleIds[0],
      currentPage: 3,
      newPageSize: 8,
    });
    expect(nextPage).toBe(2);
    expect(paginateItems(items, nextPage, 8).items.some((r) => r.id === 'row_13')).toBe(true);
    expect(pickVisibleResizeAnchor(visibleIds, 'row_17')).toBe('row_17');
  });

  it('traverses 1,000 items across all pages with zero omissions or duplicates', () => {
    const items = makeRows(1000);
    const seen: string[] = [];
    const pageSize = 13;
    const totalPages = Math.ceil(items.length / pageSize);
    for (let p = 1; p <= totalPages; p += 1) {
      const slice = paginateItems(items, p, pageSize);
      seen.push(...slice.items.map((r) => r.id));
    }
    expect(seen).toHaveLength(1000);
    expect(new Set(seen).size).toBe(1000);
  });
});
