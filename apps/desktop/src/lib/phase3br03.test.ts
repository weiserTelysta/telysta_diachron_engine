import { describe, expect, it } from 'vitest';
import { createFrozenCommitGuard, type ReceiptCheckResult } from './idempotentSubmit';

interface FakeBlockReq {
  operationId: string;
  blockId: string;
  text: string;
}

interface FakeLexemeReq {
  operationId: string;
  lexemeId: string;
  senseId: string;
  spelling: string;
}

describe('3BR03 · Receipt-based reconciliation for New Block & New Lexeme (R03, C16, C17)', () => {
  it('receipt_reconcile_new_block: keeps frozen on not_found, reconciles 40->41->41 on dropped receipt, preserves newer edits, and allows intentional 42', async () => {
    let seq = 0;
    const guard = createFrozenCommitGuard<FakeBlockReq>('prj_a:1:new_block');
    const committedStore = new Map<string, { req: FakeBlockReq; rev: string }>();
    let blockCount = 40;

    const buildReq = (text: string): FakeBlockReq => ({
      operationId: `op_${++seq}`,
      blockId: `blk_${seq}`,
      text,
    });

    // W1: Transport error BEFORE server writes -> reconcile gets `not_found` -> MUST keep frozen!
    const w1 = await guard.submit(
      'prj_a|paragraph|para 41|',
      () => buildReq('para 41'),
      async () => ({ status: 'commit_failed', error: 'ipc_timeout', outcomeUncertain: true }),
    );
    expect(w1.status).toBe('commit_failed');
    const pinnedBefore = guard.getState().pinnedRequest!;

    const recNotFound = await guard.reconcile(
      async (req): Promise<ReceiptCheckResult> => {
        const hit = committedStore.get(req.operationId);
        return hit ? { status: 'committed_matched', revisionId: hit.rev } : { status: 'not_found' };
      },
      async () => {},
    );
    expect(recNotFound).toEqual({ status: 'not_found_keep_frozen' });
    expect(guard.getState().outcomeUncertain).toBe(true);
    expect(guard.getState().pinnedRequest).toEqual(pinnedBefore);

    // W2: Retry exact same frozen request -> server commits (40 -> 41) but response drops!
    const w2 = await guard.submit(
      'prj_a|paragraph|para 41|',
      () => buildReq('para 41'),
      async (req) => {
        expect(req).toEqual(pinnedBefore);
        if (!committedStore.has(req.operationId)) {
          blockCount += 1;
          committedStore.set(req.operationId, { req, rev: 'rev_41' });
        }
        return { status: 'commit_failed', error: 'response_dropped', outcomeUncertain: true };
      },
    );
    expect(w2.status).toBe('commit_failed');
    expect(blockCount).toBe(41);

    // W3 after W2: Reconcile finds `committed_matched` (`rev_41`), but snapshot refresh fails!
    const recRefreshFail = await guard.reconcile(
      async (req): Promise<ReceiptCheckResult> => {
        const hit = committedStore.get(req.operationId);
        return hit ? { status: 'committed_matched', revisionId: hit.rev } : { status: 'not_found' };
      },
      async () => {
        throw new Error('snapshot_io_fail');
      },
    );
    expect(recRefreshFail.status).toBe('committed_refresh_failed');
    expect(guard.getState().lockedRevisionId).toBe('rev_41');

    // Locked state blocks duplicate writes (41 -> 41)!
    const blocked = await guard.submit(
      'prj_a|paragraph|para 41|',
      () => buildReq('para 41'),
      async () => ({ status: 'committed', revisionId: 'rev_dup' }),
    );
    expect(blocked).toEqual({ status: 'blocked_locked', revisionId: 'rev_41' });
    expect(blockCount).toBe(41);

    // Refresh recovery unlocks cleanly & reports `shouldClearForm = true` (editVersion unchanged).
    expect(guard.markRefreshRecovered()).toBe(true);
    expect(guard.getState().lockedRevisionId).toBeNull();

    // Intentional brand-new identical paragraph now mints fresh opId/blockId -> 42!
    const intentional = await guard.submit(
      'prj_a|paragraph|para 41|',
      () => buildReq('para 41'),
      async (req) => {
        expect(req.operationId).not.toBe(pinnedBefore.operationId);
        blockCount += 1;
        committedStore.set(req.operationId, { req, rev: 'rev_42' });
        return { status: 'committed', revisionId: 'rev_42' };
      },
    );
    expect(intentional.status).toBe('committed');
    expect(blockCount).toBe(42);
  });

  it('receipt_reconcile_lexeme: blocks reconcile while in-flight, isolates across project switch, and protects newer edits', async () => {
    let seq = 0;
    const guard = createFrozenCommitGuard<FakeLexemeReq>('prj_a:1:lex');
    let resolveInFlight!: () => void;

    const buildLex = (spelling: string): FakeLexemeReq => ({
      operationId: `op_${++seq}`,
      lexemeId: `lex_${seq}`,
      senseId: `sns_${seq}`,
      spelling,
    });

    // In-flight submit -> calling reconcile MUST return `in_flight` and NEVER clear pin!
    const inFlightSubmit = guard.submit(
      'prj_a|lam',
      () => buildLex('lam'),
      async () => {
        await new Promise<void>((r) => {
          resolveInFlight = r;
        });
        return { status: 'commit_failed', error: 'dropped', outcomeUncertain: true };
      },
    );
    const duringFlight = await guard.reconcile(
      async () => ({ status: 'committed_matched', revisionId: 'rev_1' }),
      async () => {},
    );
    expect(duringFlight).toEqual({ status: 'in_flight' });
    resolveInFlight();
    await inFlightSubmit;
    expect(guard.getState().outcomeUncertain).toBe(true);

    // Author types newer text before reconcile resolves -> reconciled_committed MUST return `shouldClearForm = false`!
    guard.noteEdited();
    const recMatched = await guard.reconcile(
      async () => ({ status: 'committed_matched', revisionId: 'rev_43' }),
      async () => {},
    );
    expect(recMatched).toEqual({
      status: 'reconciled_committed',
      revisionId: 'rev_43',
      submittedVersion: 0,
      shouldClearForm: false,
    });

    // Cross-project isolation: late commit from `prj_a:1` after `bindScope('prj_b:2:lex')` returns `stale_session`!
    let resolveOldProject!: () => void;
    const oldProjSubmit = guard.submit(
      'prj_a|oldword',
      () => buildLex('oldword'),
      async () => {
        await new Promise<void>((r) => {
          resolveOldProject = r;
        });
        return { status: 'committed', revisionId: 'rev_old' };
      },
    );
    guard.bindScope('prj_b:2:lex');
    resolveOldProject();
    expect(await oldProjSubmit).toEqual({ status: 'stale_session' });
    expect(guard.getState().scopeKey).toBe('prj_b:2:lex');
    expect(guard.getState().submitting).toBe(false);
    expect(guard.getState().hasPinnedRequest).toBe(false);
  });
});
