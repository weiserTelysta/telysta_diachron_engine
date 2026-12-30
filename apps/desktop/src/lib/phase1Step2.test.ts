import { describe, expect, it, vi } from 'vitest';
import {
  createDraftController,
  decodeRuleDraft,
  encodeRuleDraft,
  type DraftSaveRequest,
} from './draftController';
import { createImeGuard } from './ime';
import { createLexemeSubmitGuard } from './lexemeSubmit';

describe('Step 2 · macOS WKWebView IME Guard', () => {
  it('blocks composing, keyCode 229, and WKWebView trailing Enter right after compositionend', () => {
    let now = 100;
    const guard = createImeGuard(() => now, 50);

    guard.onCompositionStart();
    expect(guard.shouldIgnoreEnter({ key: 'Enter', isComposing: true })).toBe(true);
    expect(guard.shouldIgnoreEnter({ key: 'Enter', keyCode: 229 })).toBe(true);

    // WKWebView fires compositionend FIRST, then dispatches confirming Enter 4ms later with isComposing=false
    guard.onCompositionEnd();
    now += 4;
    expect(guard.shouldIgnoreEnter({ key: 'Enter', isComposing: false, keyCode: 13 })).toBe(true);

    // A second deliberate Enter immediately after IS allowed to submit
    now += 10;
    expect(guard.shouldIgnoreEnter({ key: 'Enter', isComposing: false, keyCode: 13 })).toBe(false);
  });

  it('allows normal non-IME Enter immediately', () => {
    const guard = createImeGuard(() => 500, 50);
    expect(guard.shouldIgnoreEnter({ key: 'Enter', isComposing: false, keyCode: 13 })).toBe(false);
  });
});

describe('Step 2 · Session-Scoped Draft Controller (C17/C34)', () => {
  it('flushes dirty draft against OLD (projectId, sessionToken) before switching projects and never lies on error', async () => {
    vi.useFakeTimers();
    const sent: DraftSaveRequest[] = [];
    let failNext = false;

    const controller = createDraftController({
      draftKey: 'rule_draft',
      debounceMs: 2000,
      maxWaitMs: 15000,
      saveFn: async (req) => {
        sent.push(req);
        if (failNext) {
          throw new Error('disk_error');
        }
      },
    });

    controller.bindSession('prj_alpha', 1, 'p -> b / V _ V');
    controller.markDirty('p -> d / V _ V');
    expect(controller.getStatus().state).toBe('dirty');

    // Explicit flush before closing Project Alpha (within 2s debounce window!)
    const flushed = await controller.flush();
    expect(flushed.ok).toBe(true);
    expect(sent).toHaveLength(1);
    expect(sent[0]).toMatchObject({
      projectId: 'prj_alpha',
      sessionToken: 1,
      content: 'p -> d / V _ V',
    });
    expect(controller.getStatus().state).toBe('synced');

    // Switch to Project Beta — old timers cannot fire into Beta
    controller.bindSession('prj_beta', 2, 'k -> g / V _ V');
    vi.advanceTimersByTime(20000);
    expect(sent).toHaveLength(1);

    // Simulate disk failure on Beta -> status MUST show 'error' (NEVER 'synced')
    failNext = true;
    controller.markDirty('k -> x / V _ V');
    const failed = await controller.flush();
    expect(failed.ok).toBe(false);
    expect(controller.getStatus().state).toBe('error');
    expect(controller.isDirtyOrFailed()).toBe(true);

    // Retry succeeds -> transitions cleanly to 'synced'
    failNext = false;
    const retried = await controller.flush();
    expect(retried.ok).toBe(true);
    expect(controller.getStatus().state).toBe('synced');
    expect(sent[sent.length - 1]).toMatchObject({
      projectId: 'prj_beta',
      sessionToken: 2,
      content: 'k -> x / V _ V',
    });

    vi.useRealTimers();
  });

  it('forces flush at 15s maxWait during continuous typing without resetting forever', async () => {
    vi.useFakeTimers();
    const sent: DraftSaveRequest[] = [];
    const controller = createDraftController({
      draftKey: 'rule_draft',
      debounceMs: 2000,
      maxWaitMs: 15000,
      saveFn: async (req) => {
        sent.push(req);
      },
    });

    controller.bindSession('prj_a', 1, '');
    // Type every 1000ms for 16 seconds — debounce keeps resetting, but maxWait MUST fire at 15s
    for (let sec = 1; sec <= 16; sec += 1) {
      controller.markDirty(`step_${sec}`);
      await vi.advanceTimersByTimeAsync(1000);
    }

    expect(sent.length).toBeGreaterThanOrEqual(1);
    expect(sent[0].projectId).toBe('prj_a');
    expect(sent[0].sessionToken).toBe(1);
    vi.useRealTimers();
  });

  it('roundtrips structured rule drafts and decodes legacy plain-text drafts', () => {
    const encoded = encodeRuleDraft({
      ruleSource: 'k -> g / V _ V',
      vowels: ['a', 'e', 'i'],
      paused: false,
      order: 0,
    });
    expect(decodeRuleDraft(encoded)).toEqual({
      v: 1,
      ruleSource: 'k -> g / V _ V',
      vowels: ['a', 'e', 'i'],
      paused: false,
      order: 0,
    });

    const legacy = decodeRuleDraft('p -> b / V _ V', ['a', 'u']);
    expect(legacy.ruleSource).toBe('p -> b / V _ V');
    expect(legacy.vowels).toEqual(['a', 'u']);
  });
});

describe('Step 2 · Three-State New-Lexeme Submit Guard (C16/C17)', () => {
  it('reuses same operationId after commit_failed and locks submit after committed_refresh_failed', async () => {
    let seq = 0;
    const guard = createLexemeSubmitGuard(() => `op_${++seq}`);
    const seenOpIds: string[] = [];

    // 1. Simulated backend commit failure -> keeps same op_1 for idempotent retry
    const res1 = await guard.submit(async (opId) => {
      seenOpIds.push(opId);
      return { status: 'commit_failed', error: 'simulated_io_error' };
    });
    expect(res1.status).toBe('commit_failed');
    expect(guard.getState().pendingOperationId).toBe('op_1');
    expect(guard.getState().lockedCommittedRevision).toBeNull();

    // 2. Retry reuses op_1; backend commits rev_99, but UI refresh fails -> LOCKS submit!
    const res2 = await guard.submit(async (opId) => {
      seenOpIds.push(opId);
      return {
        status: 'committed_refresh_failed',
        revisionId: 'rev_99',
        error: 'refresh_timeout',
      };
    });
    expect(res2.status).toBe('committed_refresh_failed');
    expect(seenOpIds).toEqual(['op_1', 'op_1']);
    expect(guard.getState().lockedCommittedRevision).toBe('rev_99');

    // 3. Clicking submit again while locked MUST be blocked (no duplicate lexeme!)
    const res3 = await guard.submit(async (opId) => {
      seenOpIds.push(opId);
      return { status: 'committed', revisionId: 'rev_100' };
    });
    expect(res3).toEqual({ status: 'blocked_locked', revisionId: 'rev_99' });
    expect(seenOpIds).toEqual(['op_1', 'op_1']);

    // 4. After refresh recovers, guard unlocks and mints fresh op_2
    guard.markRefreshRecovered();
    expect(guard.getState().lockedCommittedRevision).toBeNull();
    expect(guard.getState().pendingOperationId).toBe('op_2');
  });
});
