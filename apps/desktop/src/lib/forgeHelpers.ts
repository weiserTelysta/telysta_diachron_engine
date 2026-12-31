import type {
  CoreConcept,
  ScratchpadInputMode,
  ScratchpadPreviewReport,
  Sense,
} from './ipc';

/**
 * Parse non-negative integer seed without clobbering `0` via JS `|| fallback`.
 */
export function parseSeedInput(raw: string, fallback = 42): number {
  const trimmed = raw.trim();
  if (!trimmed) return fallback;
  const parsed = Number.parseInt(trimmed, 10);
  if (!Number.isFinite(parsed) || parsed < 0) return fallback;
  return parsed;
}

/**
 * Verify that a scratchpad preview report matches the exact input, mode, and phonology revision
 * currently displayed in the UI. Rejects stale responses from earlier inputs (e.g. `mora` vs `aki`).
 */
export function isScratchpadReportCurrent(
  report: ScratchpadPreviewReport | null,
  expectedRaw: string,
  expectedMode: ScratchpadInputMode,
  expectedRev: string,
): report is ScratchpadPreviewReport {
  if (!report) return false;
  return (
    report.inputRaw === expectedRaw.trim() &&
    report.inputMode === expectedMode &&
    report.phonologyRev === expectedRev
  );
}

/**
 * Check whether a Swadesh core concept is already covered by any active (non-retired) sense
 * in either English (`en`) or Chinese (`zh-CN`).
 */
export function isConceptCovered(concept: CoreConcept, senses: Sense[]): boolean {
  const enTarget = concept.en.trim().toLowerCase();
  const zhTarget = concept.zh.trim();
  for (const sense of senses) {
    if (sense.retired) continue;
    const enGloss = (sense.glosses.en ?? '').trim().toLowerCase();
    const zhGloss = (sense.glosses['zh-CN'] ?? '').trim();
    if ((enTarget && enGloss === enTarget) || (zhTarget && zhGloss === zhTarget)) {
      return true;
    }
  }
  return false;
}

export interface ScratchpadAdoptionPayload {
  spelling: string;
  ipa: string | null;
}

/**
 * Build the exact lexeme adoption payload from the Scratchpad.
 *
 * Invariants (`3B05`):
 * - When `spellingOnly === true`, `ipa` is ALWAYS `null` (never substitutes raw spelling for IPA).
 * - When `spellingOnly === false`, returns `null` (blocked) unless `report` is fresh for
 *   `(inputRaw, mode, phonologyRev)` and produced non-empty `inputSegments`.
 */
export function buildScratchpadAdoptionPayload(
  inputRaw: string,
  mode: ScratchpadInputMode,
  phonologyRev: string,
  report: ScratchpadPreviewReport | null,
  spellingOnly: boolean,
): ScratchpadAdoptionPayload | null {
  const trimmed = inputRaw.trim();
  if (!trimmed) return null;
  const spelling = trimmed.replace(/\s+/g, '');
  if (!spelling) return null;
  if (spellingOnly) {
    return { spelling, ipa: null };
  }
  if (!isScratchpadReportCurrent(report, trimmed, mode, phonologyRev)) {
    return null;
  }
  if (report.inputSegments.length === 0) {
    return null;
  }
  return {
    spelling,
    ipa: report.inputSegments.join(' '),
  };
}
