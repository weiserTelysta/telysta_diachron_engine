import { describe, expect, it, vi } from 'vitest';
import { createDraftController, type DraftSaveRequest } from './draftController';
import {
  buildDslFromVisual,
  describeRulePlain,
  isDraftAlignedWithCandidate,
  parseVisualFromDsl,
} from './ruleBuilder';

describe('3B01 · Session-Lived Rule Draft Controller, Monotonic Seq & Slow-Save Close Queue', () => {
  it('preserves unsaved draft and keeps clientSeq strictly monotonic across same-session rebinds (tab switches)', async () => {
    const sent: DraftSaveRequest[] = [];
    const controller = createDraftController({
      draftKey: 'rule_draft',
      debounceMs: 2000,
      maxWaitMs: 15000,
      saveFn: async (req) => {
        sent.push(req);
      },
    });

    controller.bindSession('prj_harbor', 7, 'p -> b / V _ V', 0);
    controller.markDirty('k -> g / V _ V');

    // Simulates switching to Lexicon and returning to Rules (same projectId + sessionToken):
    // MUST NOT drop dirty content or reset wireSeq!
    controller.bindSession('prj_harbor', 7, 'p -> b / V _ V', 0);
    expect(controller.getLatestContent()).toBe('k -> g / V _ V');
    expect(controller.getStatus().state).toBe('dirty');

    const res1 = await controller.flush();
    expect(res1.ok).toBe(true);
    expect(sent).toHaveLength(1);
    expect(sent[0].clientSeq).toBe(1);

    // Edit again after tab roundtrip -> MUST send clientSeq = 2 (NEVER replay 1!)
    controller.bindSession('prj_harbor', 7, 'k -> g / V _ V', 1);
    controller.markDirty('k -> d / V _ V');
    const res2 = await controller.flush();
    expect(res2.ok).toBe(true);
    expect(sent).toHaveLength(2);
    expect(sent[1].clientSeq).toBe(2);
    expect(sent[1].content).toBe('k -> d / V _ V');
  });

  it('never marks v2 synced when slow v1 finishes; flush waits until v2 is confirmed before close', async () => {
    let resolveFirst!: () => void;
    const sent: DraftSaveRequest[] = [];
    const observedStates: string[] = [];

    const controller = createDraftController({
      draftKey: 'rule_draft',
      debounceMs: 2000,
      maxWaitMs: 15000,
      onStatusChange: (s) => observedStates.push(`${s.state}:${s.pendingContent ?? ''}`),
      saveFn: async (req) => {
        sent.push(req);
        if (sent.length === 1) {
          await new Promise<void>((resolve) => {
            resolveFirst = resolve;
          });
        }
      },
    });

    controller.bindSession('prj_harbor', 3, 'p -> b / V _ V');
    controller.markDirty('k -> g / V _ V');
    const firstFlush = controller.flush(); // starts slow v1 save (seq=1)

    // While v1 is still in flight, author types v2 and immediately hits manual save / close!
    controller.markDirty('k -> d / V _ V');
    const closeFlush = controller.flush();

    // Now v1 finishes -> MUST NOT mark 'synced'; MUST automatically send v2 (seq=2)!
    resolveFirst();
    const [r1, r2] = await Promise.all([firstFlush, closeFlush]);
    expect(r1.ok).toBe(true);
    expect(r2.ok).toBe(true);
    expect(sent.map((s) => [s.clientSeq, s.content])).toEqual([
      [1, 'k -> g / V _ V'],
      [2, 'k -> d / V _ V'],
    ]);
    expect(controller.getStatus().state).toBe('synced');
    expect(controller.getLatestContent()).toBe('k -> d / V _ V');
    // v1 resolving MUST NOT have emitted 'synced:' while v2 was dirty (index 0 is initial bindSession)
    const afterBindStates = observedStates.slice(1);
    const firstSyncedIdx = afterBindStates.indexOf('synced:');
    expect(firstSyncedIdx).toBe(afterBindStates.length - 1);
  });

  it('allocates fresh monotonic clientSeq on retry after failure and blocks transition with latest content', async () => {
    vi.useFakeTimers();
    const sent: DraftSaveRequest[] = [];
    let fail = true;
    const controller = createDraftController({
      draftKey: 'rule_draft',
      debounceMs: 2000,
      maxWaitMs: 15000,
      saveFn: async (req) => {
        sent.push(req);
        if (fail) throw new Error('simulated_io_error');
      },
    });

    controller.bindSession('prj_a', 2, 'init', 4);
    controller.markDirty('v_latest');
    const failed = await controller.flush();
    expect(failed.ok).toBe(false);
    if (!failed.ok) {
      expect(failed.pendingContent).toBe('v_latest');
    }
    expect(sent[0].clientSeq).toBe(5);

    fail = false;
    const retried = await controller.flush();
    expect(retried.ok).toBe(true);
    expect(sent[1].clientSeq).toBe(6);
    expect(controller.getStatus().state).toBe('synced');
    vi.useRealTimers();
  });
});

describe('3B02 · Lossless Visual Rule Roundtrip & Candidate Divergence', () => {
  it('roundtrips standard single rules losslessly and preserves complex/parallel/incomplete DSL verbatim', () => {
    const simpleCases = [
      'k -> g / V _ V',
      'p -> 0 / * _ #',
      '0 -> j / a _ i',
      'a i -> eː / * _ *',
      'a -> a a / * _ #',
    ];
    for (const dsl of simpleCases) {
      const parsed = parseVisualFromDsl(dsl, ['a', 'u', 'i']);
      expect(parsed.exactVisual).toBe(true);
      expect(parsed.limitation).toBeNull();
      expect(buildDslFromVisual(parsed.config)).toBe(dsl);
    }

    // Parallel natural-class rule MUST NOT be clobbered by visual controls
    const parallel = parseVisualFromDsl('p,t,k -> b,d,g / V _ V', ['a', 'e', 'i', 'o', 'u']);
    expect(parallel.exactVisual).toBe(false);
    expect(parallel.limitation).toBe('parallel_or_class_syntax');

    // Comma context rule MUST preserve raw DSL
    const pal = parseVisualFromDsl('k,g -> t͡ʃ,d͡ʒ / * _ i,e', ['a', 'e', 'i']);
    expect(pal.exactVisual).toBe(false);
    expect(pal.limitation).toBe('parallel_or_class_syntax');

    // Incomplete draft MUST preserve raw DSL
    const half = parseVisualFromDsl('k -> ', ['a', 'i']);
    expect(half.exactVisual).toBe(false);
    expect(half.limitation).toBe('incomplete_or_custom_syntax');
  });

  it('detects divergence when ruleSource, vowel set V, or paused state changes', () => {
    const cand = {
      ruleSource: 'k -> g / V _ V',
      vowels: ['a', 'u', 'i'],
      paused: false,
    };
    expect(
      isDraftAlignedWithCandidate({ ruleSource: 'k -> g / V _ V', vowels: ['i', 'a', 'u'], paused: false }, cand),
    ).toBe(true);
    expect(
      isDraftAlignedWithCandidate({ ruleSource: 'k -> d / V _ V', vowels: ['a', 'u', 'i'], paused: false }, cand),
    ).toBe(false);
    // Removing `i` from V MUST invalidate candidate alignment (`QA03`)!
    expect(
      isDraftAlignedWithCandidate({ ruleSource: 'k -> g / V _ V', vowels: ['a', 'u'], paused: false }, cand),
    ).toBe(false);
    expect(
      isDraftAlignedWithCandidate({ ruleSource: 'k -> g / V _ V', vowels: ['a', 'u', 'i'], paused: true }, cand),
    ).toBe(false);

    expect(describeRulePlain('zh-CN', 'k -> d / V _ V', ['a', 'u', 'i'], false)).toContain('V = a, u, i');
  });
});
