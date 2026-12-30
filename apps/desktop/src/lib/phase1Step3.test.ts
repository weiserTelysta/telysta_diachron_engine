import { describe, expect, it } from 'vitest';
import { createCandidateAdoptGuard } from './candidateAdopt';

describe('Step 3 · Candidate Adoption Idempotency & Refresh-Failure Guard (C12/C16)', () => {
  it('reuses operationId on retry, rotates when candidate swaps, and locks after refresh failure', async () => {
    let seq = 0;
    const guard = createCandidateAdoptGuard(() => `op_adopt_${++seq}`);
    const seen: Array<{ op: string; cid: string }> = [];

    const b1 = {
      expectedRevision: 'rev_1',
      candidateId: 'cnd_b1',
      candidateDigest: 'dig_b1',
    };
    const b2 = {
      expectedRevision: 'rev_1',
      candidateId: 'cnd_b2',
      candidateDigest: 'dig_b2',
    };

    // 1. Transient failure on B1 keeps op_adopt_1 for idempotent retry
    const r1 = await guard.adopt(b1, async (req) => {
      seen.push({ op: req.operationId, cid: req.candidateId });
      return { status: 'adopt_failed', error: 'lost_receipt' };
    });
    expect(r1.status).toBe('adopt_failed');

    // 2. Retry B1 sends SAME op_adopt_1
    await guard.adopt(b1, async (req) => {
      seen.push({ op: req.operationId, cid: req.candidateId });
      return { status: 'adopt_failed', error: 'still_offline' };
    });
    expect(seen).toEqual([
      { op: 'op_adopt_1', cid: 'cnd_b1' },
      { op: 'op_adopt_1', cid: 'cnd_b1' },
    ]);

    // 3. Candidate swapped to B2 at same base revision -> MUST mint a brand-new op_adopt_2!
    // Simulate backend committing B2 at rev_2, while subsequent UI snapshot refresh fails -> LOCKS!
    const r3 = await guard.adopt(b2, async (req) => {
      seen.push({ op: req.operationId, cid: req.candidateId });
      return {
        status: 'adopted_refresh_failed',
        revisionId: 'rev_2',
        replayed: false,
        error: 'snapshot_refresh_err',
      };
    });
    expect(r3.status).toBe('adopted_refresh_failed');
    expect(seen[2]).toEqual({ op: 'op_adopt_2', cid: 'cnd_b2' });
    expect(guard.getState().lockedAdoptedRevision).toBe('rev_2');

    // 4. Clicking adopt again while locked MUST NOT invoke backend again
    const blocked = await guard.adopt(b2, async (req) => {
      seen.push({ op: req.operationId, cid: req.candidateId });
      return { status: 'adopted', revisionId: 'rev_3', replayed: false };
    });
    expect(blocked).toEqual({ status: 'blocked_locked', revisionId: 'rev_2' });
    expect(seen).toHaveLength(3);

    // 5. After refresh recovers, guard unlocks cleanly
    guard.markRefreshRecovered();
    expect(guard.getState().lockedAdoptedRevision).toBeNull();
  });
});
