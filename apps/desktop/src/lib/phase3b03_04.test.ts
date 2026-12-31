import { describe, expect, it } from 'vitest';
import { createFrozenCommitGuard } from './idempotentSubmit';

interface FakeCommitReq {
  operationId: string;
  lexemeId: string;
  senseId: string;
  spelling: string;
}

describe('3B03 & 3B04 · Frozen Commit Guard for Lexicon & Prose (C16/C17)', () => {
  it('freezes exact operationId + entity IDs across retries so dropped receipts replay cleanly', async () => {
    let idCounter = 0;
    const guard = createFrozenCommitGuard<FakeCommitReq>();
    const sent: FakeCommitReq[] = [];

    const buildReq = (spelling: string): FakeCommitReq => ({
      operationId: `op_${++idCounter}`,
      lexemeId: `lex_${++idCounter}`,
      senseId: `sns_${++idCounter}`,
      spelling,
    });

    // Attempt 1: simulated dropped receipt (uncertain server outcome)
    const r1 = await guard.submit(
      'lam|l a m',
      () => buildReq('lam'),
      async (req) => {
        sent.push(req);
        return { status: 'commit_failed', error: 'ipc_timeout', outcomeUncertain: true };
      },
    );
    expect(r1.status).toBe('commit_failed');
    expect(guard.getState().outcomeUncertain).toBe(true);

    // While outcome is uncertain, trying to submit a DIFFERENT payload MUST be blocked!
    const blocked = await guard.submit(
      'lam2|l a m',
      () => buildReq('lam2'),
      async (req) => {
        sent.push(req);
        return { status: 'committed', revisionId: 'rev_2' };
      },
    );
    expect(blocked.status).toBe('commit_failed');
    expect(sent).toHaveLength(1);

    // Retrying the SAME payload sends the EXACT frozen operationId + lexemeId + senseId!
    const r2 = await guard.submit(
      'lam|l a m',
      () => buildReq('lam'),
      async (req) => {
        sent.push(req);
        return { status: 'committed', revisionId: 'rev_1' };
      },
    );
    expect(r2.status).toBe('committed');
    expect(sent).toHaveLength(2);
    expect(sent[1]).toEqual(sent[0]); // Identical opId, lexemeId, senseId!
  });

  it('mints a fresh operationId ONLY after a deterministic rejection and author editing input', async () => {
    let idCounter = 0;
    const guard = createFrozenCommitGuard<FakeCommitReq>();
    const sent: FakeCommitReq[] = [];

    const buildReq = (spelling: string): FakeCommitReq => ({
      operationId: `op_${++idCounter}`,
      lexemeId: `lex_${++idCounter}`,
      senseId: `sns_${++idCounter}`,
      spelling,
    });

    // Deterministic server domain rejection (`outcomeUncertain: false`)
    await guard.submit(
      'bad|',
      () => buildReq('bad'),
      async (req) => {
        sent.push(req);
        return { status: 'commit_failed', error: 'invalid_input', outcomeUncertain: false };
      },
    );

    // Author edits input -> fingerprint changes -> new operationId & entity IDs allowed!
    guard.noteEdited();
    const ok = await guard.submit(
      'good|g u d',
      () => buildReq('good'),
      async (req) => {
        sent.push(req);
        return { status: 'committed', revisionId: 'rev_3' };
      },
    );
    expect(ok.status).toBe('committed');
    expect(sent).toHaveLength(2);
    expect(sent[1].operationId).not.toBe(sent[0].operationId);
    expect(sent[1].lexemeId).not.toBe(sent[0].lexemeId);
  });

  it('never clears newer text typed while a slow commit was in flight (`3B04`)', async () => {
    let resolveCommit!: () => void;
    const guard = createFrozenCommitGuard<{ op: string; text: string }>();

    const pending = guard.submit(
      'v1',
      () => ({ op: 'op_1', text: 'v1' }),
      async () => {
        await new Promise<void>((r) => {
          resolveCommit = r;
        });
        return { status: 'committed', revisionId: 'rev_5' };
      },
    );

    // Author keeps typing v2 before v1 commit resolves!
    guard.noteEdited();
    resolveCommit();
    const res = await pending;
    expect(res.status).toBe('committed');
    if (res.status === 'committed') {
      expect(res.shouldClearForm).toBe(false);
    }
  });

  it('locks submit after committed_refresh_failed until snapshot refresh recovers', async () => {
    const guard = createFrozenCommitGuard<{ op: string }>();
    const r1 = await guard.submit(
      'blk_1',
      () => ({ op: 'op_1' }),
      async () => ({
        status: 'committed_refresh_failed',
        revisionId: 'rev_88',
        error: 'refresh_failed',
      }),
    );
    expect(r1.status).toBe('committed_refresh_failed');
    expect(guard.getState().lockedRevisionId).toBe('rev_88');

    const r2 = await guard.submit(
      'blk_1',
      () => ({ op: 'op_2' }),
      async () => ({ status: 'committed', revisionId: 'rev_89' }),
    );
    expect(r2).toEqual({ status: 'blocked_locked', revisionId: 'rev_88' });

    const shouldClear = guard.markRefreshRecovered();
    expect(shouldClear).toBe(true);
    expect(guard.getState().lockedRevisionId).toBeNull();
  });
});
