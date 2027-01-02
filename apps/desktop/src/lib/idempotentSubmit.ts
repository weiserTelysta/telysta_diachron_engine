/**
 * Session-scoped frozen-request idempotent commit guard (`3B03`, `3B04`, `3BR03`, `C16`, `C17`).
 *
 * Guarantees:
 * 1. Operations are isolated by `(projectId, sessionToken, formKey)` via `bindScope(...)`;
 *    late completions or reconciliations from a previous session NEVER mutate the active session.
 * 2. On first submit, freezes the ENTIRE request payload (including `operationId`,
 *    `expectedRevision`, pre-generated entity IDs such as `LexemeId`/`SenseId`/`BlockId`,
 *    and exact `mutations`) along with `submittedEditVersion`.
 * 3. Retrying the same input resends the EXACT frozen request, so dropped-receipt retries
 *    hit server `operation_receipts` cleanly (`replayed: true`) and NEVER trigger
 *    `IdempotentKeyPayloadMismatch` or duplicate entities.
 * 4. `reconcile(...)` verifies the exact frozen request against server `operation_receipts`
 *    instead of blindly clearing the lock after a snapshot refresh:
 *    - `committed_matched` -> refreshes snapshot; clears form ONLY if `editVersion === submittedVersion`,
 *      or locks `committed_refresh_failed` if snapshot refresh fails.
 *    - `not_found` -> KEEPS the frozen request & uncertain lock intact so same-key retry stays safe.
 *    - `committed_payload_mismatch` -> surfaces explicit mismatch without minting a new key.
 * 5. Tracks `editVersion` so a late `committed` response NEVER clears newer text typed
 *    while the previous commit was in flight.
 */

export type ReceiptCheckResult =
  | { status: 'not_found' }
  | { status: 'committed_matched'; revisionId: string }
  | { status: 'committed_payload_mismatch'; revisionId: string };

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
  | { status: 'blocked_locked'; revisionId: string }
  | { status: 'stale_session' };

export type FrozenReconcileOutcome =
  | {
      status: 'reconciled_committed';
      revisionId: string;
      submittedVersion: number;
      shouldClearForm: boolean;
    }
  | {
      status: 'committed_refresh_failed';
      revisionId: string;
      error: unknown;
      submittedVersion: number;
    }
  | { status: 'not_found_keep_frozen' }
  | { status: 'payload_mismatch'; revisionId: string }
  | { status: 'check_failed'; error: unknown }
  | { status: 'in_flight' }
  | { status: 'no_pending' }
  | { status: 'stale_session' };

export interface FrozenCommitGuardState<TReq> {
  scopeKey: string;
  submitting: boolean;
  reconciling: boolean;
  lockedRevisionId: string | null;
  outcomeUncertain: boolean;
  hasPinnedRequest: boolean;
  pinnedRequest: TReq | null;
  pinnedEditVersion: number | null;
  editVersion: number;
}

export function createFrozenCommitGuard<TReq>(initialScope = 'default') {
  let scopeKey = initialScope;
  let pinned: { fingerprint: string; request: TReq; editVersion: number } | null = null;
  let submitting = false;
  let reconciling = false;
  let lockedRevisionId: string | null = null;
  let lockedEditVersion: number | null = null;
  let outcomeUncertain = false;
  let editVersion = 0;

  function clearStateOnly() {
    pinned = null;
    submitting = false;
    reconciling = false;
    lockedRevisionId = null;
    lockedEditVersion = null;
    outcomeUncertain = false;
    editVersion = 0;
  }

  const guard = {
    // Never consult the current form or mint a second operation after losing a receipt.
    async retryPending(
      execute: (req: TReq) => Promise<FrozenExecuteResult>,
    ): Promise<FrozenSubmitOutcome | null> {
      if (!pinned || !outcomeUncertain || submitting || reconciling || lockedRevisionId) return null;
      const original = pinned;
      return guard.submit(original.fingerprint, () => original.request, execute);
    },

    getState(): FrozenCommitGuardState<TReq> {
      return {
        scopeKey,
        submitting,
        reconciling,
        lockedRevisionId,
        outcomeUncertain,
        hasPinnedRequest: pinned !== null,
        pinnedRequest: pinned ? pinned.request : null,
        pinnedEditVersion: pinned ? pinned.editVersion : null,
        editVersion,
      };
    },

    /** Isolate guard state per `(projectId, sessionToken, formKey)` (`3BR03`). */
    bindScope(nextScopeKey: string) {
      scopeKey = nextScopeKey;
      clearStateOnly();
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
      if (submitting || reconciling) {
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
          editVersion,
        };
      }

      const scopeAtStart = scopeKey;
      const activeReq = pinned.request;
      const submittedVersion = pinned.editVersion;
      submitting = true;
      try {
        const res = await execute(activeReq);
        if (scopeKey !== scopeAtStart) {
          return { status: 'stale_session' };
        }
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
        if (scopeKey === scopeAtStart) {
          submitting = false;
        }
      }
    },

    /**
     * Reconcile an uncertain/pinned request against server `operation_receipts` (`3BR03`).
     * NEVER unlocks or discards `pinned` on `not_found` or while a request is still in flight.
     */
    async reconcile(
      checkReceipt: (req: TReq) => Promise<ReceiptCheckResult>,
      refreshAfterMatch: () => Promise<void>,
    ): Promise<FrozenReconcileOutcome> {
      if (submitting || reconciling) {
        return { status: 'in_flight' };
      }
      if (!pinned) {
        return { status: 'no_pending' };
      }

      const scopeAtStart = scopeKey;
      const activeReq = pinned.request;
      const submittedVersion = pinned.editVersion;
      reconciling = true;
      try {
        let receipt: ReceiptCheckResult;
        try {
          receipt = await checkReceipt(activeReq);
        } catch (error) {
          if (scopeKey !== scopeAtStart) {
            return { status: 'stale_session' };
          }
          outcomeUncertain = true;
          return { status: 'check_failed', error };
        }

        if (scopeKey !== scopeAtStart) {
          return { status: 'stale_session' };
        }

        if (receipt.status === 'not_found') {
          // Keep frozen request & uncertain lock intact so author can safely retry the exact same op!
          outcomeUncertain = true;
          return { status: 'not_found_keep_frozen' };
        }

        if (receipt.status === 'committed_payload_mismatch') {
          outcomeUncertain = true;
          return { status: 'payload_mismatch', revisionId: receipt.revisionId };
        }

        // receipt.status === 'committed_matched' -> server definitely committed this exact request!
        try {
          await refreshAfterMatch();
          if (scopeKey !== scopeAtStart) {
            return { status: 'stale_session' };
          }
          pinned = null;
          outcomeUncertain = false;
          lockedRevisionId = null;
          lockedEditVersion = null;
          return {
            status: 'reconciled_committed',
            revisionId: receipt.revisionId,
            submittedVersion,
            shouldClearForm: editVersion === submittedVersion,
          };
        } catch (error) {
          if (scopeKey !== scopeAtStart) {
            return { status: 'stale_session' };
          }
          pinned = null;
          outcomeUncertain = false;
          lockedRevisionId = receipt.revisionId;
          lockedEditVersion = submittedVersion;
          return {
            status: 'committed_refresh_failed',
            revisionId: receipt.revisionId,
            error,
            submittedVersion,
          };
        }
      } finally {
        if (scopeKey === scopeAtStart) {
          reconciling = false;
        }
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

    /** Explicit user discard (only allowed when not in-flight; never called by reload-check). */
    discardFrozen() {
      if (submitting || reconciling) return;
      outcomeUncertain = false;
      pinned = null;
    },

    /** Reset cleanly when switching or closing project. */
    reset() {
      scopeKey = `${scopeKey}:reset`;
      clearStateOnly();
    },
  };
  return guard;
}
