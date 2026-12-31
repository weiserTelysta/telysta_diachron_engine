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
  bindSession: (
    projectId: string,
    sessionToken: number,
    initialContent: string,
    initialServerSeq?: number,
  ) => void;
  markDirty: (content: string) => void;
  flush: () => Promise<DraftFlushResult>;
  isDirtyOrFailed: () => boolean;
  getStatus: () => DraftControllerStatus;
  getLatestContent: () => string;
  getBoundSessionKey: () => string | null;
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
  // Local edit version is strictly separated from monotonic wire clientSeq (`3B01` / §4.1).
  let editVersion = 0;
  let savedEditVersion = 0;
  let wireSeq = 0;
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
      // Keep flushing until the latest local edit version has received confirmation (`3B01`).
      if (
        boundProjectId &&
        boundSessionToken > 0 &&
        (editVersion > savedEditVersion || (!first.ok && saveState === 'dirty'))
      ) {
        return flush();
      }
      return first;
    }

    if (!boundProjectId || boundSessionToken <= 0) {
      clearTimers();
      return { ok: true, skipped: true };
    }

    if (
      saveState === 'synced' &&
      editVersion === savedEditVersion &&
      latestContent === lastSavedContent
    ) {
      clearTimers();
      return { ok: true, skipped: true };
    }

    clearTimers();
    const targetProjectId = boundProjectId;
    const targetSessionToken = boundSessionToken;
    const targetContent = latestContent;
    const targetEditVersion = editVersion;
    // Always allocate a strictly monotonic server clientSeq across retries and tab switches.
    wireSeq += 1;
    const targetWireSeq = wireSeq;

    saveState = 'saving';
    lastError = null;
    emit();

    const run = (async (): Promise<DraftFlushResult> => {
      try {
        await options.saveFn({
          projectId: targetProjectId,
          sessionToken: targetSessionToken,
          clientSeq: targetWireSeq,
          key: options.draftKey,
          content: targetContent,
        });

        // Ignore late receipts if session was rebound/disposed while awaiting IPC.
        if (boundProjectId !== targetProjectId || boundSessionToken !== targetSessionToken) {
          return { ok: true };
        }

        savedEditVersion = Math.max(savedEditVersion, targetEditVersion);
        lastSavedContent = targetContent;

        // If newer edits arrived while this slow request was in flight, NEVER mark 'synced'!
        if (editVersion > savedEditVersion) {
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
          // If newer edits arrived while v1 failed, keep latest content pending in error/dirty state.
          saveState = 'error';
          lastError = err;
          emit();
          return { ok: false, error: err, pendingContent: latestContent };
        }
        return { ok: false, error: err, pendingContent: targetContent };
      } finally {
        inFlightPromise = null;
      }
    })();

    inFlightPromise = run;
    const res = await run;
    // If newer edits arrived while `run` was awaiting, drain immediately so callers
    // (manual save / project switch / window close) always await the newest edit version!
    if (
      res.ok &&
      boundProjectId === targetProjectId &&
      boundSessionToken === targetSessionToken &&
      editVersion > savedEditVersion
    ) {
      return flush();
    }
    return res;
  }

  return {
    bindSession(
      projectId: string,
      sessionToken: number,
      initialContent: string,
      initialServerSeq = 0,
    ) {
      // Idempotent guard: re-binding the SAME project session (e.g. tab switch) MUST NOT
      // reset monotonic wireSeq, drop unsaved edits, or cancel timers (`3B01`).
      if (boundProjectId === projectId && boundSessionToken === sessionToken) {
        return;
      }
      clearTimers();
      boundProjectId = projectId;
      boundSessionToken = sessionToken;
      latestContent = initialContent;
      lastSavedContent = initialContent;
      editVersion = 0;
      savedEditVersion = 0;
      wireSeq = Math.max(0, Math.floor(initialServerSeq));
      saveState = 'synced';
      lastError = null;
      emit();
    },

    markDirty(content: string) {
      if (!boundProjectId || boundSessionToken <= 0) return;
      latestContent = content;
      editVersion += 1;
      saveState = 'dirty';
      lastError = null;
      emit();
      scheduleTimers();
    },

    flush,

    isDirtyOrFailed() {
      return saveState !== 'synced' || editVersion > savedEditVersion;
    },

    getStatus() {
      return {
        state: saveState,
        lastError,
        pendingContent: saveState === 'synced' ? null : latestContent,
      };
    },

    getLatestContent() {
      return latestContent;
    },

    getBoundSessionKey() {
      return boundProjectId && boundSessionToken > 0
        ? `${boundProjectId}:${boundSessionToken}`
        : null;
    },

    discardDirty() {
      clearTimers();
      latestContent = lastSavedContent;
      savedEditVersion = editVersion;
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
