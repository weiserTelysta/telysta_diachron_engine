import { describe, expect, it } from 'vitest';
import { createFrozenCommitGuard, type ReceiptCheckResult } from './idempotentSubmit';
import type { UpdateBlockTextRequest } from './ipc';

describe('3BR04 · Idempotent inline block edit & receipt reconciliation (R04, C08, C16, C18)', () => {
  it('edit_replay_one_undo: freezes operationId + expectedRevision + blockId + newText across W2 retry and reconciles cleanly', async () => {
    let seq = 0;
    const guard = createFrozenCommitGuard<UpdateBlockTextRequest>('prj_s0:1:edit_block');
    const sent: UpdateBlockTextRequest[] = [];
    const committed = new Map<string, { req: UpdateBlockTextRequest; rev: string }>();

    const buildReq = (newText: string): UpdateBlockTextRequest => ({
      operationId: `op_edit_${++seq}`,
      expectedRevision: 'rev_before',
      blockId: 'blk_40',
      newText,
    });

    // W2: Server commits edit (rev_before -> rev_after) but IPC response drops.
    const first = await guard.submit(
      'prj_s0|blk_40|after',
      () => buildReq('after'),
      async (req) => {
        sent.push(req);
        committed.set(req.operationId, { req, rev: 'rev_after' });
        return { status: 'commit_failed', error: 'ipc_dropped', outcomeUncertain: true };
      },
    );
    expect(first.status).toBe('commit_failed');
    expect(guard.getState().outcomeUncertain).toBe(true);

    // Reconcile queries `checkUpdateBlockReceipt` with the EXACT frozen UpdateBlockTextRequest!
    let reconciled = false;
    const rec = await guard.reconcile(
      async (req): Promise<ReceiptCheckResult> => {
        expect(req).toEqual(sent[0]);
        const hit = committed.get(req.operationId);
        return hit ? { status: 'committed_matched', revisionId: hit.rev } : { status: 'not_found' };
      },
      async () => {
        reconciled = true;
      },
    );
    expect(reconciled).toBe(true);
    expect(rec).toEqual({
      status: 'reconciled_committed',
      revisionId: 'rev_after',
      submittedVersion: 0,
      shouldClearForm: true,
    });
    expect(sent).toHaveLength(1);
  });

  it('late_edit_preserves_newer_revision: keeps frozen on W1 not_found and resends identical UpdateBlockTextRequest', async () => {
    let seq = 0;
    const guard = createFrozenCommitGuard<UpdateBlockTextRequest>('prj_s0:1:edit_block');
    const sent: UpdateBlockTextRequest[] = [];

    const buildReq = (newText: string): UpdateBlockTextRequest => ({
      operationId: `op_edit_${++seq}`,
      expectedRevision: 'rev_0',
      blockId: 'blk_40',
      newText,
    });

    await guard.submit(
      'prj_s0|blk_40|after',
      () => buildReq('after'),
      async (req) => {
        sent.push(req);
        return { status: 'commit_failed', error: 'transport_fail', outcomeUncertain: true };
      },
    );

    const rec = await guard.reconcile(
      async () => ({ status: 'not_found' }),
      async () => {},
    );
    expect(rec).toEqual({ status: 'not_found_keep_frozen' });

    // Retry resends EXACT same request (same opId, expectedRevision, blockId, newText)!
    const retry = await guard.submit(
      'prj_s0|blk_40|after',
      () => buildReq('after'),
      async (req) => {
        sent.push(req);
        return { status: 'committed', revisionId: 'rev_1' };
      },
    );
    expect(retry.status).toBe('committed');
    expect(sent).toHaveLength(2);
    expect(sent[1]).toEqual(sent[0]);
  });
});
