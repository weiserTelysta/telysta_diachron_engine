/**
 * Unified session-level close & project-switch leave guard (`3BR06`, `R05`, `C14`, `C15`, `C16`, `C17`, `C34`).
 *
 * Covers ALL pending sources in one single transition pipeline:
 * 1. Rule working draft (`ruleDraftController`)
 * 2. Lexicon new-word form & frozen commit guard
 * 3. Writer new-block form & frozen commit guard
 * 4. Writer inline block edit & frozen commit guard
 * 5. Forge root adoption guard
 * 6. Scratchpad input & frozen commit guard
 * 7. Candidate B adoption / refresh lock
 *
 * Invariants:
 * - Re-entrant close/switch clicks while a guard check is already running are ignored (no double close/switch).
 * - Checks in-flight / uncertain operations FIRST before flushing rule draft.
 * - Flushes rule draft to its latest edit version (`d -> n`), NEVER silently auto-committing formal forms.
 * - Explicit Discard is strictly DISABLED whenever ANY operation is `in_flight` or `uncertain`.
 * - Canceling restores keyboard focus to the element active before the leave attempt.
 */

import type { DraftFlushResult } from './draftController';

export type PendingSource =
  | 'rule_draft'
  | 'lexicon_new'
  | 'writer_new'
  | 'writer_edit'
  | 'forge_root'
  | 'scratchpad'
  | 'phonology_draft'
  | 'candidate_adopt';

export type PendingKind =
  | 'in_flight'
  | 'uncertain'
  | 'refresh_locked'
  | 'draft_unsaved'
  | 'form_unsaved';

export interface PendingWorkItem {
  id: string;
  source: PendingSource;
  kind: PendingKind;
  detail: string;
  copyableText?: string;
}

export type LeaveTrigger = 'close' | 'switch';

export interface LeaveGuardBlockState {
  trigger: LeaveTrigger;
  items: PendingWorkItem[];
  canDiscard: boolean;
  copyableSummary: string;
}

export type LeaveGuardAttemptResult =
  | { action: 'proceeded' }
  | { action: 'blocked'; block: LeaveGuardBlockState }
  | { action: 'busy_reentrant' };

export interface LeaveGuardDeps {
  collectPending: () => PendingWorkItem[];
  hasRuleDraftPending: () => boolean;
  flushRuleDraft: () => Promise<DraftFlushResult>;
  discardAllDiscardable: () => void;
  onBlockStateChange?: (block: LeaveGuardBlockState | null) => void;
}

export function buildCopyableSummary(items: PendingWorkItem[]): string {
  return items
    .filter((item) => item.copyableText && item.copyableText.trim().length > 0)
    .map((item) => `[${item.source}] ${item.copyableText!.trim()}`)
    .join('\n\n');
}

export function canDiscardPendingItems(items: PendingWorkItem[]): boolean {
  return !items.some((item) => item.kind === 'in_flight' || item.kind === 'uncertain');
}

export function createLeaveGuardCoordinator(deps: LeaveGuardDeps) {
  let busy = false;
  let activeBlock: LeaveGuardBlockState | null = null;
  let pendingProceed: (() => Promise<void>) | null = null;
  let restoreFocusFn: (() => void) | null = null;

  function setBlock(next: LeaveGuardBlockState | null) {
    activeBlock = next;
    deps.onBlockStateChange?.(next);
  }

  return {
    getBlockState(): LeaveGuardBlockState | null {
      return activeBlock;
    },

    isBusy(): boolean {
      return busy;
    },

    /** Fast synchronous check for `onCloseRequested` so completely clean sessions close immediately. */
    hasAnyPending(): boolean {
      return deps.hasRuleDraftPending() || deps.collectPending().length > 0;
    },

    /**
     * Unified transition check for BOTH normal window close and project switch (`open/create/demo/close`).
     * Never re-enters on double-click; never auto-commits formal forms.
     */
    async attemptLeave(
      trigger: LeaveTrigger,
      proceed: () => Promise<void>,
      captureFocusRestore?: () => () => void,
    ): Promise<LeaveGuardAttemptResult> {
      if (busy) {
        return { action: 'busy_reentrant' };
      }
      busy = true;
      if (!restoreFocusFn && captureFocusRestore) {
        restoreFocusFn = captureFocusRestore();
      }
      try {
        // 1. Inspect formal-operation in-flight & uncertain states FIRST before touching drafts or switching.
        //    (An in-flight working `rule_draft` save is intentionally drained to latest editVersion in Step 2!)
        const initialItems = deps.collectPending();
        const hasBlockingFormalOp = initialItems.some(
          (item) =>
            item.source !== 'rule_draft' &&
            (item.kind === 'in_flight' || item.kind === 'uncertain'),
        );
        if (!hasBlockingFormalOp && deps.hasRuleDraftPending()) {
          // 2. Drain working rule draft to its latest edit version (never touches formal data!).
          await deps.flushRuleDraft();
        }

        // 3. Re-evaluate ALL pending items after draft flush attempt.
        const items = deps.collectPending();
        if (items.length === 0) {
          pendingProceed = null;
          restoreFocusFn = null;
          setBlock(null);
          await proceed();
          return { action: 'proceeded' };
        }

        const block: LeaveGuardBlockState = {
          trigger,
          items,
          canDiscard: canDiscardPendingItems(items),
          copyableSummary: buildCopyableSummary(items),
        };
        pendingProceed = proceed;
        setBlock(block);
        return { action: 'blocked', block };
      } finally {
        busy = false;
      }
    },

    /** Re-run flush & pending check (e.g. after author retries saving or checks a receipt). */
    async retryLeave(): Promise<LeaveGuardAttemptResult> {
      if (!activeBlock || !pendingProceed) {
        return { action: 'proceeded' };
      }
      return this.attemptLeave(activeBlock.trigger, pendingProceed);
    },

    /**
     * Explicit author discard — strictly refused whenever ANY item is `in_flight` or `uncertain`
     * so an unknown-outcome server write can NEVER be silently abandoned.
     */
    async explicitDiscardAndProceed(): Promise<LeaveGuardAttemptResult> {
      if (busy) {
        return { action: 'busy_reentrant' };
      }
      if (!activeBlock || !pendingProceed) {
        return { action: 'proceeded' };
      }
      const liveItems = deps.collectPending();
      if (!canDiscardPendingItems(liveItems)) {
        const refreshedBlock: LeaveGuardBlockState = {
          trigger: activeBlock.trigger,
          items: liveItems,
          canDiscard: false,
          copyableSummary: buildCopyableSummary(liveItems),
        };
        setBlock(refreshedBlock);
        return { action: 'blocked', block: refreshedBlock };
      }

      const proceed = pendingProceed;
      busy = true;
      try {
        deps.discardAllDiscardable();
        pendingProceed = null;
        restoreFocusFn = null;
        setBlock(null);
        await proceed();
        return { action: 'proceeded' };
      } finally {
        busy = false;
      }
    },

    /** Cancel leaving and restore keyboard focus to the field that was active prior to closing/switching. */
    cancelLeave() {
      const restore = restoreFocusFn;
      pendingProceed = null;
      restoreFocusFn = null;
      setBlock(null);
      restore?.();
    },

    /** Reset cleanly when session closes cleanly. */
    reset() {
      busy = false;
      pendingProceed = null;
      restoreFocusFn = null;
      setBlock(null);
    },
  };
}
