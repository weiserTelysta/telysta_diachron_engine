import { describe, expect, it } from 'vitest';
import { createDraftController } from './draftController';
import { createLeaveGuardCoordinator, type PendingWorkItem } from './leaveGuard';

describe('3BR06 · Unified close & project-switch leave guard across all pending forms (R05, C14, C17, C34)', () => {
  it('close_after_failed_write: blocks window close after W1/W2 failure, forbids discard while uncertain, restores focus on cancel, and prevents double-click re-entrancy', async () => {
    let pending: PendingWorkItem[] = [
      {
        id: 'lex_new',
        source: 'lexicon_new',
        kind: 'uncertain',
        detail: 'lam',
        copyableText: 'spelling=lam | ipa=/l a m/',
      },
    ];
    let windowDestroyed = false;
    let focusRestored = false;
    let discarded = false;

    const guard = createLeaveGuardCoordinator({
      collectPending: () => pending,
      hasRuleDraftPending: () => false,
      flushRuleDraft: async () => ({ ok: true, skipped: true }),
      discardAllDiscardable: () => {
        discarded = true;
        pending = [];
      },
    });

    expect(guard.hasAnyPending()).toBe(true);

    // 1. Normal window close MUST block with `canDiscard = false` while outcome is uncertain!
    const res1 = await guard.attemptLeave(
      'close',
      async () => {
        windowDestroyed = true;
      },
      () => () => {
        focusRestored = true;
      },
    );
    expect(res1.action).toBe('blocked');
    expect(windowDestroyed).toBe(false);
    if (res1.action === 'blocked') {
      expect(res1.block.canDiscard).toBe(false);
      expect(res1.block.copyableSummary).toContain('spelling=lam');
    }

    // Attempting explicit discard while uncertain MUST remain blocked!
    const discardBlocked = await guard.explicitDiscardAndProceed();
    expect(discardBlocked.action).toBe('blocked');
    expect(discarded).toBe(false);
    expect(windowDestroyed).toBe(false);

    // Canceling MUST restore focus back to the original field!
    guard.cancelLeave();
    expect(focusRestored).toBe(true);
    expect(guard.getBlockState()).toBeNull();

    // 2. Deterministic W1 failure (form_unsaved, NOT uncertain) -> blocks close, offers copy & explicit discard!
    pending = [
      {
        id: 'writer_new',
        source: 'writer_new',
        kind: 'form_unsaved',
        detail: '第 41 段草稿',
        copyableText: '第 41 段草稿',
      },
    ];
    const res2 = await guard.attemptLeave('close', async () => {
      windowDestroyed = true;
    });
    expect(res2.action).toBe('blocked');
    if (res2.action === 'blocked') {
      expect(res2.block.canDiscard).toBe(true);
      expect(res2.block.copyableSummary).toContain('第 41 段草稿');
    }

    // Explicit discard succeeds ONLY after author confirms (no auto-commit!).
    const resDiscard = await guard.explicitDiscardAndProceed();
    expect(resDiscard.action).toBe('proceeded');
    expect(discarded).toBe(true);
    expect(windowDestroyed).toBe(true);
  });

  it('switch_project_pending_save: drains slow rule draft d->n before switch, blocks double-click re-entrancy, and stops next project bind on flush failure', async () => {
    const savedSeqs: { seq: number; content: string }[] = [];
    let releaseFirstSave!: () => void;
    let firstSaveStarted!: () => void;
    const firstStartedPromise = new Promise<void>((r) => {
      firstSaveStarted = r;
    });
    let failSecondSave = true;

    const draftCtrl = createDraftController({
      draftKey: 'rule_draft',
      debounceMs: 10_000,
      maxWaitMs: 60_000,
      saveFn: async (req) => {
        if (req.clientSeq === 1) {
          firstSaveStarted();
          await new Promise<void>((r) => {
            releaseFirstSave = r;
          });
          savedSeqs.push({ seq: req.clientSeq, content: req.content });
          return;
        }
        if (failSecondSave) {
          throw new Error('disk_busy');
        }
        savedSeqs.push({ seq: req.clientSeq, content: req.content });
      },
    });
    draftCtrl.bindSession('prj_a', 1, 'k -> g / V _ V', 0);

    // Author types `d`, slow save starts, then author types `n` while `d` is still in flight!
    draftCtrl.markDirty('k -> d / V _ V');
    const slowFlush = draftCtrl.flush();
    await firstStartedPromise;
    draftCtrl.markDirty('k -> n / V _ V');

    let switchedToB = false;
    const guard = createLeaveGuardCoordinator({
      collectPending: () => {
        const st = draftCtrl.getStatus();
        if (st.state === 'saving') {
          return [{ id: 'rd', source: 'rule_draft', kind: 'in_flight', detail: 'saving' }];
        }
        if (draftCtrl.isDirtyOrFailed()) {
          return [
            {
              id: 'rd',
              source: 'rule_draft',
              kind: 'draft_unsaved',
              detail: draftCtrl.getLatestContent(),
              copyableText: draftCtrl.getLatestContent(),
            },
          ];
        }
        return [];
      },
      hasRuleDraftPending: () => draftCtrl.isDirtyOrFailed(),
      flushRuleDraft: () => draftCtrl.flush(),
      discardAllDiscardable: () => draftCtrl.discardDirty(),
    });

    // While `d` is actively in flight and `n` is queued, starting switch awaits drain `d -> n`,
    // and a re-entrant 2nd click while draining MUST return `busy_reentrant` (zero double-trigger)!
    const drainingAttempt = guard.attemptLeave('switch', async () => {
      switchedToB = true;
    });
    const reentrantClick = await guard.attemptLeave('switch', async () => {
      switchedToB = true;
    });
    expect(reentrantClick).toEqual({ action: 'busy_reentrant' });
    expect(switchedToB).toBe(false);

    // Release slow save of `d` -> `n` attempts flush and fails (`disk_busy`) -> switch MUST stay blocked!
    releaseFirstSave();
    await slowFlush;
    const failAttempt = await drainingAttempt;
    expect(failAttempt.action).toBe('blocked');
    expect(switchedToB).toBe(false);
    if (failAttempt.action === 'blocked') {
      expect(failAttempt.block.copyableSummary).toContain('k -> n / V _ V');
    }

    // Retry once disk recovers -> drains latest `n` (seq 3) and proceeds to bind Project B!
    failSecondSave = false;
    const retryRes = await guard.retryLeave();
    expect(retryRes.action).toBe('proceeded');
    expect(switchedToB).toBe(true);
    expect(savedSeqs[savedSeqs.length - 1]?.content).toBe('k -> n / V _ V');

    // Re-entrancy guard verification during slow async flush:
    let releaseSlowFlush!: () => void;
    const slowGuard = createLeaveGuardCoordinator({
      collectPending: () => [],
      hasRuleDraftPending: () => true,
      flushRuleDraft: async () => {
        await new Promise<void>((r) => {
          releaseSlowFlush = r;
        });
        return { ok: true };
      },
      discardAllDiscardable: () => {},
    });
    let closeCalls = 0;
    const click1 = slowGuard.attemptLeave('close', async () => {
      closeCalls += 1;
    });
    const click2 = await slowGuard.attemptLeave('close', async () => {
      closeCalls += 1;
    });
    expect(click2).toEqual({ action: 'busy_reentrant' });
    releaseSlowFlush();
    expect(await click1).toEqual({ action: 'proceeded' });
    expect(closeCalls).toBe(1);
  });
});
