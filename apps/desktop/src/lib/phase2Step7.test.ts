import { describe, expect, it } from 'vitest';
import { createSearchCoordinator, paginateItems, type SearchCoordinatorState } from './lexiconQuery';

describe('Step 7 · Stale Async Search Coordinator (P1-4 / C25)', () => {
  it('ignores a 500ms-late search result after the user clears the query', async () => {
    let resolveSlow!: (ids: string[]) => void;
    const slowPromise = new Promise<string[]>((res) => {
      resolveSlow = res;
    });

    const states: SearchCoordinatorState[] = [];
    const coord = createSearchCoordinator<'gloss_contains' | 'exact_literal'>(
      async () => slowPromise,
      (s) => states.push(s),
    );

    // 1. User types "海" -> slow 500ms IPC query starts
    const pending = coord.run('gloss_contains', '海');
    expect(coord.getState().searching).toBe(true);

    // 2. 90ms later user clears search box -> matchedIds resets to null immediately
    await coord.run('gloss_contains', '');
    expect(coord.getState().matchedIds).toBeNull();
    expect(coord.getState().searching).toBe(false);

    // 3. 500ms later stale IPC query resolves with 1 item -> MUST be discarded!
    resolveSlow(['lex_only_one']);
    await pending;
    expect(coord.getState().matchedIds).toBeNull();
    expect(coord.getState().error).toBeNull();
  });

  it('surfaces search errors explicitly instead of pretending all rows matched', async () => {
    const coord = createSearchCoordinator<'gloss_contains'>(
      async () => {
        throw new Error('search_backend_down');
      },
      () => {},
    );

    await coord.run('gloss_contains', '海');
    expect(coord.getState().error).toBeInstanceOf(Error);
    expect(coord.getState().matchedIds).toBeNull();
    expect(coord.getState().searching).toBe(false);
  });
});

describe('Step 7 · Pagination Slice Boundaries', () => {
  it('clamps page bounds cleanly for 0, 25, and 100 items', () => {
    const hundred = Array.from({ length: 100 }, (_, i) => i + 1);
    const p1 = paginateItems(hundred, 1, 25);
    expect(p1.totalPages).toBe(4);
    expect(p1.items).toHaveLength(25);
    expect(p1.startIndex).toBe(0);
    expect(p1.endIndex).toBe(25);

    const overflow = paginateItems(hundred, 99, 25);
    expect(overflow.page).toBe(4);
    expect(overflow.items[0]).toBe(76);
    expect(overflow.items[24]).toBe(100);

    const empty = paginateItems([], 2, 25);
    expect(empty.page).toBe(1);
    expect(empty.totalPages).toBe(1);
    expect(empty.items).toEqual([]);
  });
});
