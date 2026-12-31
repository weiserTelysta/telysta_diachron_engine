/**
 * Session-scoped frozen-request idempotent commit guard (`3B03`, `3B04`, `C16`, `C17`).
 *
 * Guarantees:
 * 1. On first submit, freezes the ENTIRE request payload (including `operationId`,
 *    `expectedRevision`, pre-generated entity IDs such as `LexemeId`/`SenseId`/`BlockId`,
 *    and exact `mutations`).
 * 2. Retrying the same input resends the EXACT frozen request, so dropped-receipt retries
 *    hit server `operation_receipts` cleanly (`replayed: true`) and NEVER trigger
 *    `IdempotentKeyPayloadMismatch` or duplicate entities.
 * 3. If a transport/unknown error leaves the server outcome uncertain, blocks minting a
 *    divergent new request until the frozen request is retried or refreshed.
 * 4. Tracks `editVersion` so a late `committed` response NEVER clears newer text typed
 *    while the previous commit was in flight.
 */

export type FrozenExecuteResult =
  | { status: 'committed'; revisionId: string }
  | { status: 'commit_failed'; error: unknown; outcomeUncertain?: boolean }
  | { status: 'committed_refresh_failed'; revisionId: string; error: unknown };

export type FrozenSubmitOutcome =
  | { status: 'committed'; revisionId: string; submittedVersion: number; shouldClearForm: boolean }
  | { status: 'commit_failed'; error: unknown; outcomeUncertain: boolean }
  | {
      status: 'committed_refresh_failed';
      revisionId: string;
      error: unknown;
      submittedVersion: number;
    }
  | { status: 'blocked_locked'; revisionId: string };

export interface FrozenCommitGuardState<TReq> {
  submitting: boolean;
  lockedRevisionId: string | null;
  outcomeUncertain: boolean;
  hasPinnedRequest: boolean;
  pinnedRequest: TReq | null;
  editVersion: number;
}

export function createFrozenCommitGuard<TReq>() {
  let pinned: { fingerprint: string; request: TReq } | null = null;
  let submitting = false;
  let lockedRevisionId: string | null = null;
  let lockedEditVersion: number | null = null;
  let outcomeUncertain = false;
  let editVersion = 0;

  return {
    getState(): FrozenCommitGuardState<TReq> {
      return {
        submitting,
        lockedRevisionId,
        outcomeUncertain,
        hasPinnedRequest: pinned !== null,
        pinnedRequest: pinned ? pinned.request : null,
        editVersion,
      };
    },

    /** Call whenever the author edits inputs in the guarded form. */
    noteEdited() {
      editVersion += 1;
    },

    /**
     * Submit with a frozen request keyed by `fingerprint`.
     * Same fingerprint retries resend the exact frozen `request` (same opId + entity IDs).
     */
    async submit(
      fingerprint: string,
      buildRequest: () => TReq,
      execute: (req: TReq) => Promise<FrozenExecuteResult>,
    ): Promise<FrozenSubmitOutcome> {
      if (lockedRevisionId) {
        return { status: 'blocked_locked', revisionId: lockedRevisionId };
      }
      if (submitting) {
        return {
          status: 'commit_failed',
          error: 'submit_in_flight',
          outcomeUncertain: false,
        };
      }

      if (pinned && pinned.fingerprint !== fingerprint) {
        if (outcomeUncertain) {
          // Do NOT mint a brand-new operation while the previous write's outcome is unknown!
          return {
            status: 'commit_failed',
            error: 'previous_outcome_uncertain',
            outcomeUncertain: true,
          };
        }
        pinned = null;
      }

      if (!pinned) {
        pinned = {
          fingerprint,
          request: buildRequest(),
        };
      }

      const activeReq = pinned.request;
      const submittedVersion = editVersion;
      submitting = true;
      try {
        const res = await execute(activeReq);
        if (res.status === 'committed') {
          pinned = null;
          outcomeUncertain = false;
          lockedRevisionId = null;
          lockedEditVersion = null;
          return {
            status: 'committed',
            revisionId: res.revisionId,
            submittedVersion,
            shouldClearForm: editVersion === submittedVersion,
          };
        }
        if (res.status === 'committed_refresh_failed') {
          pinned = null;
          outcomeUncertain = false;
          lockedRevisionId = res.revisionId;
          lockedEditVersion = submittedVersion;
          return {
            status: 'committed_refresh_failed',
            revisionId: res.revisionId,
            error: res.error,
            submittedVersion,
          };
        }
        // commit_failed -> KEEP `pinned` intact so retrying same input sends identical payload!
        outcomeUncertain = Boolean(res.outcomeUncertain);
        return {
          status: 'commit_failed',
          error: res.error,
          outcomeUncertain,
        };
      } finally {
        submitting = false;
      }
    },

    /** Called after snapshot refresh succeeds; returns true if safe to clear form inputs. */
    markRefreshRecovered(): boolean {
      const shouldClear = lockedEditVersion !== null && editVersion === lockedEditVersion;
      lockedRevisionId = null;
      lockedEditVersion = null;
      outcomeUncertain = false;
      pinned = null;
      return shouldClear;
    },

    /** Explicitly clear an uncertain pin ONLY after snapshot reload confirms write status. */
    clearUncertainAfterCheck() {
      outcomeUncertain = false;
      pinned = null;
    },

    /** Reset cleanly when switching or closing project. */
    reset() {
      pinned = null;
      submitting = false;
      lockedRevisionId = null;
      lockedEditVersion = null;
      outcomeUncertain = false;
      editVersion = 0;
    },
  };
}
