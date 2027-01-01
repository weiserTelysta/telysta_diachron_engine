import type { ProjectEvolutionRow, StepResult } from './ipc';

export interface OutputSegmentOrigin {
  segment: string;
  /** Original underlying segment indices contributing to this output segment (`[]` = epenthetic). */
  origins: number[];
  epenthetic: boolean;
}

export interface AlignedSlotDiff {
  underlyingIndex: number | null;
  underlyingSegment: string | null;
  formalASegments: string[];
  candidateBSegments: string[];
  differs: boolean;
  kind: 'unchanged' | 'changed' | 'deleted_in_b' | 'inserted_in_b';
}

export interface EvolutionRowAlignment {
  /** False when exact step provenance is unavailable; UI MUST NOT guess by raw array index (`U07`). */
  aligned: boolean;
  /** Exact per-segment highlight flags for `row.candidateBSegments`. */
  candidateBChangedMask: boolean[];
  /** Per-underlying-slot (plus epenthetic) breakdown comparing Formal A vs Candidate B from shared root. */
  slots: AlignedSlotDiff[];
}

/**
 * Trace a branch's output segments back to original underlying indices via `StepCorrespondence`.
 * Returns `null` if the trace cannot account for the final segment count honestly.
 */
export function traceBranchOrigins(
  underlying: string[],
  steps: StepResult[] | undefined,
  finalSegments: string[] | null,
): OutputSegmentOrigin[] | null {
  if (!finalSegments) return null;
  if (!steps || steps.length === 0) {
    // Valid identity trace when output matches underlying verbatim (no active rules applied)
    if (
      finalSegments.length === underlying.length &&
      finalSegments.every((seg, i) => seg === underlying[i])
    ) {
      return finalSegments.map((segment, i) => ({
        segment,
        origins: [i],
        epenthetic: false,
      }));
    }
    return null;
  }

  let currentOrigins: number[][] = underlying.map((_, i) => [i]);
  for (const step of steps) {
    if (!step.correspondences || step.correspondences.length === 0) {
      if (step.output.length === currentOrigins.length) {
        continue;
      }
      return null;
    }
    const nextOrigins: number[][] = Array.from({ length: step.output.length }, () => []);
    for (const corr of step.correspondences) {
      const merged = new Set<number>();
      for (const inPos of corr.inputPositions) {
        const orig = currentOrigins[inPos];
        if (orig) {
          for (const idx of orig) merged.add(idx);
        }
      }
      const sorted = Array.from(merged).sort((a, b) => a - b);
      for (const outPos of corr.outputPositions) {
        if (outPos >= 0 && outPos < nextOrigins.length) {
          nextOrigins[outPos] = sorted;
        }
      }
    }
    currentOrigins = nextOrigins;
  }

  if (currentOrigins.length !== finalSegments.length) {
    return null;
  }
  return finalSegments.map((segment, idx) => ({
    segment,
    origins: currentOrigins[idx],
    epenthetic: currentOrigins[idx].length === 0,
  }));
}

/**
 * Compute provenance-aligned Formal A vs Candidate B segment highlights (`U07`).
 *
 * Counterexamples prevented:
 * - Deletion (`/agi/` vs `/ai/`): `a` (origin 0) and `i` (origin 2) are NOT highlighted;
 *   `k` (origin 1) clearly shows `g` vs `∅` in `slots`.
 * - Epenthesis (`/aki/` vs `/ajki/`): ONLY inserted `j` is highlighted; `k` and `i` stay unhighlighted.
 * - Missing trace: returns `aligned: false` with all-false mask so shifted tail segments are NEVER mis-highlighted.
 */
export function alignFormalAVsCandidateB(row: ProjectEvolutionRow): EvolutionRowAlignment {
  const bSegs = row.candidateBSegments ?? [];
  const aSegs = row.formalASegments ?? [];
  const emptyMask = bSegs.map(() => false);

  if (!row.differsAVsB || bSegs.length === 0) {
    return { aligned: false, candidateBChangedMask: emptyMask, slots: [] };
  }

  const traceA = traceBranchOrigins(row.underlyingSegments, row.stepsA, row.formalASegments);
  const traceB = traceBranchOrigins(row.underlyingSegments, row.stepsB, row.candidateBSegments);
  if (!traceA || !traceB) {
    return { aligned: false, candidateBChangedMask: emptyMask, slots: [] };
  }

  // Group outputs by exact origin key (e.g. "1" or "0,1" for coalescence)
  const aByOrigin = new Map<number, string[]>();
  const bByOrigin = new Map<number, string[]>();
  for (const item of traceA) {
    for (const orig of item.origins) {
      const list = aByOrigin.get(orig) ?? [];
      list.push(item.segment);
      aByOrigin.set(orig, list);
    }
  }
  for (const item of traceB) {
    for (const orig of item.origins) {
      const list = bByOrigin.get(orig) ?? [];
      list.push(item.segment);
      bByOrigin.set(orig, list);
    }
  }

  // Build per-output-segment highlight mask for Candidate B strictly by origin realization equivalence
  const aEpentheticBag = traceA.filter((t) => t.epenthetic).map((t) => t.segment);
  const candidateBChangedMask = traceB.map((item) => {
    if (item.epenthetic) {
      // Highlight epenthetic segment in B unless A also had the exact same epenthetic segment
      return !aEpentheticBag.includes(item.segment);
    }
    return item.origins.some((orig) => {
      const aReal = (aByOrigin.get(orig) ?? []).join(' ');
      const bReal = (bByOrigin.get(orig) ?? []).join(' ');
      return aReal !== bReal;
    });
  });

  // Build ordered slot breakdown anchored to shared underlying input (+ epenthetic B segments)
  const slots: AlignedSlotDiff[] = [];
  for (let u = 0; u < row.underlyingSegments.length; u += 1) {
    const aReal = aByOrigin.get(u) ?? [];
    const bReal = bByOrigin.get(u) ?? [];
    const differs = aReal.join(' ') !== bReal.join(' ');
    const kind: AlignedSlotDiff['kind'] = !differs
      ? 'unchanged'
      : bReal.length === 0
        ? 'deleted_in_b'
        : 'changed';
    slots.push({
      underlyingIndex: u,
      underlyingSegment: row.underlyingSegments[u],
      formalASegments: aReal,
      candidateBSegments: bReal,
      differs,
      kind,
    });
  }

  for (const item of traceB) {
    if (item.epenthetic && !aEpentheticBag.includes(item.segment)) {
      slots.push({
        underlyingIndex: null,
        underlyingSegment: null,
        formalASegments: [],
        candidateBSegments: [item.segment],
        differs: true,
        kind: 'inserted_in_b',
      });
    }
  }

  void aSegs;
  return { aligned: true, candidateBChangedMask, slots };
}
