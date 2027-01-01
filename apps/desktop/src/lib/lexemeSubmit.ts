/**
 * Three-state new-lexeme submission controller (`Step 2`, `C16`, `C17`).
 *
 * Prevents two classic failure modes:
 * 1) Commit failure clearing the author's form inputs (input loss).
 * 2) Commit succeeding on disk while the subsequent UI refresh fails, causing an anxious
 *    author to click "Submit" a second time and create duplicate lexemes.
 *    We pin a stable `pendingOperationId` per draft form and LOCK submit after
 *    `committed_refresh_failed` until the UI refresh succeeds or the author explicitly resets.
 */

export interface LexemeDraftInput {
  spelling: string;
  ipa: string;
  pos?: string;
  zh: string;
  en: string;
  register: string;
  semanticNote: string;
  privateNote: string;
}

export type LexemeCommitOutcome =
  | { status: 'committed'; revisionId: string }
  | { status: 'commit_failed'; error: unknown }
  | { status: 'committed_refresh_failed'; revisionId: string; error: unknown };

export interface LexemeSubmitState {
  pendingOperationId: string;
  submitting: boolean;
  lockedCommittedRevision: string | null;
}

export function createLexemeSubmitGuard(idFactory: () => string) {
  let state: LexemeSubmitState = {
    pendingOperationId: idFactory(),
    submitting: false,
    lockedCommittedRevision: null,
  };

  return {
    getState(): LexemeSubmitState {
      return { ...state };
    },

    /** Submit once using the pinned `pendingOperationId`. Never submits while locked after refresh failure. */
    async submit(
      executor: (operationId: string) => Promise<LexemeCommitOutcome>,
    ): Promise<LexemeCommitOutcome | { status: 'blocked_locked'; revisionId: string }> {
      if (state.lockedCommittedRevision) {
        return { status: 'blocked_locked', revisionId: state.lockedCommittedRevision };
      }
      if (state.submitting) {
        return { status: 'commit_failed', error: 'submit_in_flight' };
      }
      state.submitting = true;
      try {
        const outcome = await executor(state.pendingOperationId);
        if (outcome.status === 'committed') {
          state.pendingOperationId = idFactory();
          state.lockedCommittedRevision = null;
        } else if (outcome.status === 'committed_refresh_failed') {
          // Lock submit button so author cannot double-commit; keep revision receipt visible.
          state.lockedCommittedRevision = outcome.revisionId;
        }
        // On `commit_failed`, intentionally KEEP `pendingOperationId` so retry is idempotent!
        return outcome;
      } finally {
        state.submitting = false;
      }
    },

    /** Called once the author retries refreshing the snapshot and succeeds. */
    markRefreshRecovered() {
      state.lockedCommittedRevision = null;
      state.pendingOperationId = idFactory();
    },

    /** Explicit reset (e.g. switching projects). */
    reset() {
      state.submitting = false;
      state.lockedCommittedRevision = null;
      state.pendingOperationId = idFactory();
    },
  };
}
