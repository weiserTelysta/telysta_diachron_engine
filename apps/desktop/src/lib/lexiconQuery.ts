/**
 * Stale-safe async search coordinator & deterministic pagination helper (`Step 6` / `Step 7`, `C25`).
 *
 * Fixes `P1-4`: clearing the search box, changing search mode, switching projects, or advancing
 * formal revisions ALWAYS increments `generation` BEFORE returning early, so an in-flight stale
 * response arriving 500ms later can NEVER overwrite the full lexicon or newer query results.
 * Search failures return an explicit error state instead of silently pretending all rows matched.
 */

export interface PageSlice<T> {
  items: T[];
  page: number;
  pageSize: number;
  totalItems: number;
  totalPages: number;
  startIndex: number;
  endIndex: number;
}

export function paginateItems<T>(items: readonly T[], page: number, pageSize: number): PageSlice<T> {
  const safeSize = Math.max(1, Math.floor(pageSize));
  const totalItems = items.length;
  const totalPages = Math.max(1, Math.ceil(totalItems / safeSize));
  const safePage = Math.min(Math.max(1, Math.floor(page)), totalPages);
  const startIndex = (safePage - 1) * safeSize;
  const endIndex = Math.min(startIndex + safeSize, totalItems);
  return {
    items: items.slice(startIndex, endIndex),
    page: safePage,
    pageSize: safeSize,
    totalItems,
    totalPages,
    startIndex,
    endIndex,
  };
}

export interface SearchCoordinatorState {
  matchedIds: Set<string> | null;
  searching: boolean;
  error: unknown | null;
}

export interface SearchCoordinator<Mode extends string> {
  run: (mode: Mode, rawQuery: string) => Promise<void>;
  invalidate: () => void;
  getState: () => SearchCoordinatorState;
}

export function createSearchCoordinator<Mode extends string>(
  searchFn: (mode: Mode, query: string) => Promise<string[]>,
  onChange: (state: SearchCoordinatorState) => void,
): SearchCoordinator<Mode> {
  let generation = 0;
  let state: SearchCoordinatorState = {
    matchedIds: null,
    searching: false,
    error: null,
  };

  function emit(next: SearchCoordinatorState) {
    state = next;
    onChange(next);
  }

  return {
    invalidate() {
      generation += 1;
      emit({ matchedIds: null, searching: false, error: null });
    },

    async run(mode: Mode, rawQuery: string) {
      // Unconditionally bump generation FIRST — even when query becomes empty!
      const seq = ++generation;
      const trimmed = rawQuery.trim();
      if (!trimmed) {
        emit({ matchedIds: null, searching: false, error: null });
        return;
      }

      emit({ matchedIds: state.matchedIds, searching: true, error: null });
      try {
        const ids = await searchFn(mode, trimmed);
        if (seq !== generation) return;
        emit({ matchedIds: new Set(ids), searching: false, error: null });
      } catch (err) {
        if (seq !== generation) return;
        // Surface search error explicitly — NEVER silently pretend all rows matched!
        emit({ matchedIds: null, searching: false, error: err });
      }
    },

    getState() {
      return state;
    },
  };
}
