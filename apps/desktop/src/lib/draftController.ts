/**
 * Session-scoped working draft controller (`Step 2`, `C17`, `C34`).
 *
 * Guarantees:
 * - Every draft save carries `(projectId, sessionToken, clientSeq)`.
 * - Implements 2s idle debounce + 15s max-wait cap during continuous typing.
 * - Never claims `'synced'` while a save is in-flight, dirty, or failed.
 * - Explicit `flush()` saves dirty content against the OLD `(projectId, sessionToken)`
 *   before switching projects or closing the Tauri window; failures are surfaced so the
 *   caller can block transitions and let the author retry, copy, or explicitly discard.
 */

export type DraftSaveState = 'synced' | 'dirty' | 'saving' | 'error';

export interface StructuredRuleDraft {
  v: 1;
  ruleSource: string;
  vowels: string[];
  paused: boolean;
  order: number;
}

export function encodeRuleDraft(payload: Omit<StructuredRuleDraft, 'v'>): string {
  const doc: StructuredRuleDraft = {
    v: 1,
    ruleSource: payload.ruleSource,
    vowels: [...payload.vowels],
    paused: payload.paused,
    order: payload.order,
  };
  return JSON.stringify(doc);
}

export function decodeRuleDraft(
  raw: string | null | undefined,
  fallbackVowels: string[] = ['a', 'u'],
): StructuredRuleDraft {
  const trimmed = (raw ?? '').trim();
  if (!trimmed) {
    return {
      v: 1,
      ruleSource: 'p -> b / V _ V',
      vowels: [...fallbackVowels],
      paused: false,
      order: 0,
    };
  }
  if (trimmed.startsWith('{')) {
    try {
      const parsed = JSON.parse(trimmed) as Partial<StructuredRuleDraft>;
      if (parsed && parsed.v === 1 && typeof parsed.ruleSource === 'string') {
        const vowels =
          Array.isArray(parsed.vowels) && parsed.vowels.every((x) => typeof x === 'string')
            ? parsed.vowels
            : [...fallbackVowels];
        return {
          v: 1,
          ruleSource: parsed.ruleSource,
          vowels,
          paused: typeof parsed.paused === 'boolean' ? parsed.paused : false,
          order: typeof parsed.order === 'number' ? parsed.order : 0,
        };
      }
    } catch {
      // Fall back to treating raw string as legacy plain-text DSL
    }
  }
  return {
    v: 1,
    ruleSource: trimmed,
    vowels: [...fallbackVowels],
    paused: false,
    order: 0,
  };
}

export interface DraftSaveRequest {
  projectId: string;
  sessionToken: number;
  clientSeq: number;
  key: string;
  content: string;
}

export type DraftFlushResult =
  | { ok: true; skipped?: boolean }
  | { ok: false; error: unknown; pendingContent: string };

export interface DraftControllerStatus {
  state: DraftSaveState;
  lastError: unknown | null;
  pendingContent: string | null;
}

export interface DraftControllerOptions {
  draftKey: string;
  saveFn: (req: DraftSaveRequest) => Promise<unknown>;
  onStatusChange?: (status: DraftControllerStatus) => void;
  debounceMs?: number;
  maxWaitMs?: number;
}

export interface DraftController {
  bindSession: (projectId: string, sessionToken: number, initialContent: string) => void;
  markDirty: (content: string) => void;
  flush: () => Promise<DraftFlushResult>;
  isDirtyOrFailed: () => boolean;
  getStatus: () => DraftControllerStatus;
  discardDirty: () => void;
  dispose: () => void;
}

export function createDraftController(options: DraftControllerOptions): DraftController {
  const debounceMs = options.debounceMs ?? 2000;
  const maxWaitMs = options.maxWaitMs ?? 15000;

  let boundProjectId: string | null = null;
  let boundSessionToken = 0;
  let latestContent = '';
  let lastSavedContent = '';
  let editSeq = 0;
  let savedSeq = 0;
  let saveState: DraftSaveState = 'synced';
  let lastError: unknown | null = null;

  let debounceTimer: ReturnType<typeof setTimeout> | null = null;
  let maxWaitTimer: ReturnType<typeof setTimeout> | null = null;
  let inFlightPromise: Promise<DraftFlushResult> | null = null;

  function emit() {
    options.onStatusChange?.({
      state: saveState,
      lastError,
      pendingContent: saveState === 'synced' ? null : latestContent,
    });
  }

  function clearTimers() {
    if (debounceTimer) {
      clearTimeout(debounceTimer);
      debounceTimer = null;
    }
    if (maxWaitTimer) {
      clearTimeout(maxWaitTimer);
      maxWaitTimer = null;
    }
  }

  function scheduleTimers() {
    if (debounceTimer) {
      clearTimeout(debounceTimer);
    }
    debounceTimer = setTimeout(() => {
      debounceTimer = null;
      void flush();
    }, debounceMs);

    if (!maxWaitTimer) {
      maxWaitTimer = setTimeout(() => {
        maxWaitTimer = null;
        void flush();
      }, maxWaitMs);
    }
  }

  async function flush(): Promise<DraftFlushResult> {
    if (inFlightPromise) {
      const first = await inFlightPromise;
      // If more edits arrived while saving, flush the latest snapshot now.
      if (first.ok && editSeq > savedSeq && boundProjectId && boundSessionToken > 0) {
        return flush();
      }
      return first;
    }

    if (!boundProjectId || boundSessionToken <= 0) {
      clearTimers();
      return { ok: true, skipped: true };
    }

    if (saveState === 'synced' && editSeq === savedSeq && latestContent === lastSavedContent) {
      clearTimers();
      return { ok: true, skipped: true };
    }

    clearTimers();
    const targetProjectId = boundProjectId;
    const targetSessionToken = boundSessionToken;
    const targetContent = latestContent;
    const targetSeq = editSeq === savedSeq ? ++editSeq : editSeq;

    saveState = 'saving';
    lastError = null;
    emit();

    const run = (async (): Promise<DraftFlushResult> => {
      try {
        await options.saveFn({
          projectId: targetProjectId,
          sessionToken: targetSessionToken,
          clientSeq: targetSeq,
          key: options.draftKey,
          content: targetContent,
        });

        // Ignore late receipts if session was rebound/disposed while awaiting IPC.
        if (boundProjectId !== targetProjectId || boundSessionToken !== targetSessionToken) {
          return { ok: true };
        }

        savedSeq = Math.max(savedSeq, targetSeq);
        lastSavedContent = targetContent;

        if (editSeq > savedSeq) {
          saveState = 'dirty';
          emit();
          scheduleTimers();
        } else {
          saveState = 'synced';
          lastError = null;
          emit();
        }
        return { ok: true };
      } catch (err) {
        if (boundProjectId === targetProjectId && boundSessionToken === targetSessionToken) {
          saveState = 'error';
          lastError = err;
          emit();
        }
        return { ok: false, error: err, pendingContent: targetContent };
      } finally {
        inFlightPromise = null;
      }
    })();

    inFlightPromise = run;
    return run;
  }

  return {
    bindSession(projectId: string, sessionToken: number, initialContent: string) {
      clearTimers();
      boundProjectId = projectId;
      boundSessionToken = sessionToken;
      latestContent = initialContent;
      lastSavedContent = initialContent;
      editSeq = 0;
      savedSeq = 0;
      saveState = 'synced';
      lastError = null;
      emit();
    },

    markDirty(content: string) {
      if (!boundProjectId || boundSessionToken <= 0) return;
      latestContent = content;
      editSeq += 1;
      saveState = 'dirty';
      lastError = null;
      emit();
      scheduleTimers();
    },

    flush,

    isDirtyOrFailed() {
      return saveState !== 'synced' || editSeq > savedSeq;
    },

    getStatus() {
      return {
        state: saveState,
        lastError,
        pendingContent: saveState === 'synced' ? null : latestContent,
      };
    },

    discardDirty() {
      clearTimers();
      latestContent = lastSavedContent;
      savedSeq = editSeq;
      saveState = 'synced';
      lastError = null;
      emit();
    },

    dispose() {
      clearTimers();
      boundProjectId = null;
      boundSessionToken = 0;
    },
  };
}
