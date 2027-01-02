import type { ProjectEvolutionRow } from './ipc';

// Partition once, before pagination. Keep the engine order within each group.
// This is a view of the report. The report and its adoption receipt stay intact.
export function reviewOrder<T extends Pick<ProjectEvolutionRow, 'status' | 'differsAVsB'>>(rows: readonly T[]): T[] {
  const changed: T[] = [];
  const unresolved: T[] = [];
  const unchanged: T[] = [];
  for (const row of rows) {
    if (row.differsAVsB) changed.push(row);
    else if (row.status === 'unchanged') unchanged.push(row);
    else unresolved.push(row);
  }
  return changed.concat(unresolved, unchanged);
}
