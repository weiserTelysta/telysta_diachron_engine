/**
 * Pure deterministic attribution classifier for Formal A vs Candidate B evolution rows (`UX04`).
 *
 * Separates "directly matched by the current candidate rule" from "differs from Formal A because
 * the candidate replaced or paused an earlier formal rule" (e.g. the `Apa /aba/ -> /apa/` case).
 */

import type { ProjectEvolutionRow } from './ipc';

export type EvolutionAttributionKind =
  | 'direct_hit_diff'
  | 'replaced_rule_diff'
  | 'direct_hit_same'
  | 'unchanged'
  | 'missing_ipa'
  | 'needs_anchor_review'
  | 'eval_error';

export function didCandidateRuleFire(
  row: Pick<ProjectEvolutionRow, 'changedIndicesB' | 'stepsB'>,
): boolean {
  if (row.changedIndicesB.length > 0) return true;
  if (!row.stepsB?.length) return false;
  return row.stepsB.some(
    (step) =>
      step.changedInputIndices.length > 0 ||
      step.correspondences.some((c) => c.kind === 'epenthetic'),
  );
}

export function classifyEvolutionRow(
  row: Pick<ProjectEvolutionRow, 'status' | 'differsAVsB' | 'changedIndicesB' | 'stepsB'>,
): EvolutionAttributionKind {
  if (row.status === 'missing_ipa') return 'missing_ipa';
  if (row.status === 'needs_anchor_review') return 'needs_anchor_review';
  if (row.status === 'eval_error') return 'eval_error';

  const fired = didCandidateRuleFire(row);
  if (fired && row.differsAVsB) return 'direct_hit_diff';
  if (!fired && row.differsAVsB) return 'replaced_rule_diff';
  if (fired && !row.differsAVsB) return 'direct_hit_same';
  return 'unchanged';
}

export interface AttributionSummary {
  directHitDiff: number;
  replacedRuleDiff: number;
  directHitSame: number;
  unchanged: number;
  unresolved: number;
  totalDiff: number;
}

export function summarizeAttribution(
  rows: readonly Pick<ProjectEvolutionRow, 'status' | 'differsAVsB' | 'changedIndicesB' | 'stepsB'>[],
): AttributionSummary {
  let directHitDiff = 0;
  let replacedRuleDiff = 0;
  let directHitSame = 0;
  let unchanged = 0;
  let unresolved = 0;

  for (const row of rows) {
    switch (classifyEvolutionRow(row)) {
      case 'direct_hit_diff':
        directHitDiff += 1;
        break;
      case 'replaced_rule_diff':
        replacedRuleDiff += 1;
        break;
      case 'direct_hit_same':
        directHitSame += 1;
        break;
      case 'unchanged':
        unchanged += 1;
        break;
      case 'missing_ipa':
      case 'needs_anchor_review':
      case 'eval_error':
        unresolved += 1;
        break;
    }
  }

  return {
    directHitDiff,
    replacedRuleDiff,
    directHitSame,
    unchanged,
    unresolved,
    totalDiff: directHitDiff + replacedRuleDiff,
  };
}
