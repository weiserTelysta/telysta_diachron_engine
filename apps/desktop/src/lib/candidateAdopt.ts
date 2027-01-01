/**
 * Idempotent Temporary Candidate B adoption controller (`Step 3`, `C04`, `C12`, `C16`).
 *
 * Guarantees:
 * - Pins one `operationId` to a specific `(candidateId, candidateDigest, expectedRevision)`.
 * - Reuses the exact same `operationId` on retry after a lost receipt or transient error.
 * - Mints a fresh `operationId` automatically if the candidate identity or digest changes.
 * - If backend adoption succeeds (`CommitReceipt`) but UI snapshot refresh fails,
 *   locks adoption and surfaces the committed revision receipt + retry-refresh action.
 */

export interface AdoptCandidateTarget {
  candidateId: string;
  candidateDigest: string;
  expectedRevision: string;
  reviewedReportId?: string | null;
  acknowledgedCanonIds?: string[];
}

export type CandidateAdoptOutcome =
  | { status: 'adopted'; revisionId: string; replayed: boolean }
  | { status: 'adopt_failed'; error: unknown }
  | { status: 'adopted_refresh_failed'; revisionId: string; replayed: boolean; error: unknown };

export interface CandidateAdoptGuardState {
  targetKey: string | null;
  pendingOperationId: string | null;
  adopting: boolean;
  lockedAdoptedRevision: string | null;
}

function makeTargetKey(target: AdoptCandidateTarget): string {
  const ack = [...(target.acknowledgedCanonIds ?? [])].sort().join(',');
  return `${target.expectedRevision}::${target.candidateId}::${target.candidateDigest}::${target.reviewedReportId ?? ''}::${ack}`;
}

export function createCandidateAdoptGuard(idFactory: () => string) {
  let state: CandidateAdoptGuardState = {
    targetKey: null,
    pendingOperationId: null,
    adopting: false,
    lockedAdoptedRevision: null,
  };

  function ensureOpForTarget(target: AdoptCandidateTarget): string {
    const key = makeTargetKey(target);
    if (state.targetKey !== key || !state.pendingOperationId) {
      state.targetKey = key;
      state.pendingOperationId = idFactory();
      state.lockedAdoptedRevision = null;
    }
    return state.pendingOperationId;
  }

  return {
    getState(): CandidateAdoptGuardState {
      return { ...state };
    },

    async adopt(
      target: AdoptCandidateTarget,
      executor: (
        req: AdoptCandidateTarget & { operationId: string },
      ) => Promise<CandidateAdoptOutcome>,
    ): Promise<CandidateAdoptOutcome | { status: 'blocked_locked'; revisionId: string }> {
      const key = makeTargetKey(target);
      if (state.lockedAdoptedRevision && state.targetKey === key) {
        return { status: 'blocked_locked', revisionId: state.lockedAdoptedRevision };
      }
      if (state.adopting) {
        return { status: 'adopt_failed', error: 'adopt_in_flight' };
      }
      const operationId = ensureOpForTarget(target);
      state.adopting = true;
      try {
        const outcome = await executor({ ...target, operationId });
        if (outcome.status === 'adopted') {
          state.targetKey = null;
          state.pendingOperationId = null;
          state.lockedAdoptedRevision = null;
        } else if (outcome.status === 'adopted_refresh_failed') {
          state.lockedAdoptedRevision = outcome.revisionId;
        }
        // On `adopt_failed`, preserve `pendingOperationId` for idempotent retry of the same candidate!
        return outcome;
      } finally {
        state.adopting = false;
      }
    },

    markRefreshRecovered() {
      state.targetKey = null;
      state.pendingOperationId = null;
      state.lockedAdoptedRevision = null;
    },

    reset() {
      state.targetKey = null;
      state.pendingOperationId = null;
      state.adopting = false;
      state.lockedAdoptedRevision = null;
    },
  };
}
