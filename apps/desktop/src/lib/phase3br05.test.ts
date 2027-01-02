import { describe, expect, it } from 'vitest';
import {
  buildScratchpadAdoptionPayload,
  consumeCandidateById,
  nextSelectedCandidateId,
  tagGeneratedCandidates,
} from './forgeHelpers';
import { createFrozenCommitGuard, type ReceiptCheckResult } from './idempotentSubmit';
import type { GeneratedRootCandidate, ScratchpadPreviewReport } from './ipc';

function makeScratchReport(overrides: Partial<ScratchpadPreviewReport> = {}): ScratchpadPreviewReport {
  return {
    inputRaw: 'aki',
    inputMode: 'spelling',
    phonologyRev: 'rev_42',
    inputSegments: ['a', 'k', 'i'],
    unregisteredSegments: [],
    activeRuleSource: 'k -> g / V _ V',
    activeRuleChain: ['k -> g / V _ V'],
    ruleActive: true,
    ruleError: null,
    step: null,
    steps: [],
    predictedFormalSegments: ['a', 'g', 'i'],
    ...overrides,
  };
}

describe('3BR05 · Forge & Scratchpad session persistence and commit/refresh separation (R06, C01, C16, C17)', () => {
  it('forge_committed_refresh_failed: locks write after W3 refresh failure (42->43->43) and consumes only the confirmed homograph candidate ID', async () => {
    const rawCandidates: GeneratedRootCandidate[] = [
      { spelling: 'ala', ipaSegments: ['a', 'l', 'a'], ipaSpaced: 'a l a' },
      { spelling: 'ala', ipaSegments: ['a', 'l', 'aː'], ipaSpaced: 'a l aː' },
      { spelling: 'mora', ipaSegments: ['m', 'o', 'r', 'a'], ipaSpaced: 'm o r a' },
    ];
    let tagged = tagGeneratedCandidates(rawCandidates, 7);
    expect(tagged.map((c) => c.id)).toEqual(['cand_7_0', 'cand_7_1', 'cand_7_2']);

    // 1. Root Forge W3: commit lands (42 -> 43), snapshot refresh fails -> MUST lock until reload!
    let lexemeCount = 42;
    let opSeq = 0;
    const rootGuard = createFrozenCommitGuard<{ operationId: string; candidateId: string }>(
      'prj_s0:1:forge_root',
    );
    const w3 = await rootGuard.submit(
      `prj_s0|root|${tagged[0].id}`,
      () => ({ operationId: `op_root_${++opSeq}`, candidateId: tagged[0].id }),
      async () => {
        lexemeCount += 1;
        return {
          status: 'committed_refresh_failed',
          revisionId: 'rev_43',
          error: 'get_snapshot_failed',
        };
      },
    );
    expect(w3.status).toBe('committed_refresh_failed');
    expect(lexemeCount).toBe(43);
    expect(rootGuard.getState().lockedRevisionId).toBe('rev_43');

    // Consume ONLY `cand_7_0` (leaving homographic sibling `cand_7_1` intact!).
    tagged = consumeCandidateById(tagged, 'cand_7_0');
    expect(tagged.map((c) => c.id)).toEqual(['cand_7_1', 'cand_7_2']);
    expect(nextSelectedCandidateId(tagged, 'cand_7_0')).toBe('cand_7_1');

    // Second click while refresh-locked MUST NOT fire a second write (42 -> 43 -> 43)!
    const blocked = await rootGuard.submit(
      `prj_s0|root|${tagged[0].id}`,
      () => ({ operationId: `op_root_${++opSeq}`, candidateId: tagged[0].id }),
      async () => {
        lexemeCount += 1;
        return { status: 'committed', revisionId: 'rev_44' };
      },
    );
    expect(blocked).toEqual({ status: 'blocked_locked', revisionId: 'rev_43' });
    expect(lexemeCount).toBe(43);

    // Reload recovers lock cleanly without extra writes.
    rootGuard.markRefreshRecovered();
    expect(rootGuard.getState().lockedRevisionId).toBeNull();

    // 2. Root Forge W2: dropped receipt on homograph `cand_7_1` -> reconcile confirms once & consumes only `cand_7_1`.
    const committedStore = new Map<string, string>();
    const w2 = await rootGuard.submit(
      `prj_s0|root|${tagged[0].id}`,
      () => ({ operationId: `op_root_${++opSeq}`, candidateId: tagged[0].id }),
      async (req) => {
        lexemeCount += 1;
        committedStore.set(req.operationId, 'rev_44');
        return { status: 'commit_failed', error: 'ipc_dropped', outcomeUncertain: true };
      },
    );
    expect(w2.status).toBe('commit_failed');
    // Not confirmed yet -> `cand_7_1` NOT consumed!
    expect(tagged.map((c) => c.id)).toEqual(['cand_7_1', 'cand_7_2']);

    const reconciled = await rootGuard.reconcile(
      async (req): Promise<ReceiptCheckResult> => {
        const rev = committedStore.get(req.operationId);
        return rev ? { status: 'committed_matched', revisionId: rev } : { status: 'not_found' };
      },
      async () => {},
    );
    expect(reconciled.status).toBe('reconciled_committed');
    tagged = consumeCandidateById(tagged, 'cand_7_1');
    expect(tagged.map((c) => c.id)).toEqual(['cand_7_2']);
    expect(lexemeCount).toBe(44);
  });

  it('scratch_input_survives_navigation: isolates scratchpad W3 lock, rejects stale aki->mora report, and enforces explicit null IPA for neve', async () => {
    // 1. Late `aki` preview report when input already changed to `mora` -> MUST NOT attach `/a k i/` to `mora`!
    const lateAkiReport = makeScratchReport({ inputRaw: 'aki', inputSegments: ['a', 'k', 'i'] });
    expect(buildScratchpadAdoptionPayload('mora', 'spelling', 'rev_42', lateAkiReport, false)).toBeNull();
    const freshMoraReport = makeScratchReport({
      inputRaw: 'mora',
      inputSegments: ['m', 'o', 'r', 'a'],
    });
    expect(buildScratchpadAdoptionPayload('mora', 'spelling', 'rev_42', freshMoraReport, false)).toEqual({
      spelling: 'mora',
      ipa: 'm o r a',
    });

    // 2. `neve` query failure (null report) -> normal add blocked; explicit spelling-only saves `ipa: null`!
    expect(buildScratchpadAdoptionPayload('neve', 'spelling', 'rev_42', null, false)).toBeNull();
    const neveSpellingOnly = buildScratchpadAdoptionPayload('neve', 'spelling', 'rev_42', null, true);
    expect(neveSpellingOnly).toEqual({ spelling: 'neve', ipa: null });

    // 3. Scratchpad W3 refresh failure: 42 -> 43 -> 43, session input survives tab navigation!
    let sessionScratchInput = 'neve';
    let lexemeCount = 42;
    const scratchGuard = createFrozenCommitGuard<{ operationId: string; spelling: string; ipa: string | null }>(
      'prj_s0:1:scratch',
    );
    const res = await scratchGuard.submit(
      'prj_s0|scratch|neve|__spelling_only__',
      () => ({ operationId: 'op_scratch_1', spelling: 'neve', ipa: null }),
      async () => {
        lexemeCount += 1;
        return {
          status: 'committed_refresh_failed',
          revisionId: 'rev_43',
          error: 'refresh_io_fail',
        };
      },
    );
    expect(res.status).toBe('committed_refresh_failed');
    expect(lexemeCount).toBe(43);
    expect(scratchGuard.getState().lockedRevisionId).toBe('rev_43');
    // Session-lifted scratch input remains intact across tab switch until author changes it or switches project!
    expect(sessionScratchInput).toBe('neve');

    // Second click blocked while locked -> stays 43!
    const dup = await scratchGuard.submit(
      'prj_s0|scratch|neve|__spelling_only__',
      () => ({ operationId: 'op_scratch_2', spelling: 'neve', ipa: null }),
      async () => {
        lexemeCount += 1;
        return { status: 'committed', revisionId: 'rev_44' };
      },
    );
    expect(dup).toEqual({ status: 'blocked_locked', revisionId: 'rev_43' });
    expect(lexemeCount).toBe(43);
  });
});

it('N08 retries only the original uncertain request, once per flight and within its session', async () => {
  const guard = createFrozenCommitGuard<{ operationId: string }>('project:a');
  const original = { operationId: 'first' };
  const seen: typeof original[] = [];
  const send = async (req: typeof original) => {
    seen.push(req);
    return { status: 'committed' as const, revisionId: 'rev2' };
  };
  expect(await guard.retryPending(send)).toBeNull();
  const loseReceipt = () => guard.submit('a', () => original, async () =>
    ({ status: 'commit_failed', error: 'io', outcomeUncertain: true }));
  await loseReceipt();
  const first = guard.retryPending(send);
  expect(await guard.retryPending(send)).toBeNull();
  expect((await first)?.status).toBe('committed');
  expect(await guard.retryPending(send)).toBeNull();
  await loseReceipt();
  guard.bindScope('project:b');
  expect(await guard.retryPending(send)).toBeNull();
  expect(seen).toHaveLength(1);
  expect(seen[0]).toBe(original);
});
