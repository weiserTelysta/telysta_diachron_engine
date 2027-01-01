import type { Occurrence } from './ipc';

export type InlineSegment =
  | { kind: 'text'; text: string }
  | { kind: 'occurrence'; text: string; occurrence: Occurrence };

/**
 * Slices `rawText` by Unicode scalar offsets (`Array.from(rawText)`) into alternating
 * plain text runs and bound clickable `Occurrence` spans (`A04` / `C08`).
 * Never mutates or drops characters even when spans are missing or overlap.
 */
export function sliceBlockInlineSpans(
  rawText: string,
  occurrences: Occurrence[],
): InlineSegment[] {
  const chars = Array.from(rawText);
  const anchored = occurrences
    .filter(
      (o): o is Occurrence & { charStart: number; charEnd: number } =>
        o.charStart !== null &&
        o.charEnd !== null &&
        o.charStart >= 0 &&
        o.charEnd > o.charStart &&
        o.charEnd <= chars.length,
    )
    .sort((a, b) => a.charStart - b.charStart || a.charEnd - b.charEnd);

  const segments: InlineSegment[] = [];
  let cursor = 0;

  for (const occ of anchored) {
    if (occ.charStart < cursor) {
      continue;
    }
    if (occ.charStart > cursor) {
      segments.push({
        kind: 'text',
        text: chars.slice(cursor, occ.charStart).join(''),
      });
    }
    segments.push({
      kind: 'occurrence',
      text: chars.slice(occ.charStart, occ.charEnd).join(''),
      occurrence: occ,
    });
    cursor = occ.charEnd;
  }

  if (cursor < chars.length || segments.length === 0) {
    segments.push({
      kind: 'text',
      text: chars.slice(cursor).join(''),
    });
  }

  return segments;
}

/**
 * Find the Unicode scalar span `[start, end)` of the first occurrence of `needle` in `rawText`,
 * or `null` if not found.
 */
export function findFirstCharSpan(rawText: string, needle: string): [number, number] | null {
  const all = findAllCharSpans(rawText, needle);
  return all.length > 0 ? [all[0].start, all[0].end] : null;
}

export interface SurfaceSpanMatch {
  index: number;
  start: number;
  end: number;
  excerpt: string;
}

/**
 * Find ALL exact non-overlapping Unicode scalar spans `[start, end)` of `needle` in `rawText`
 * (`U05`, `C08`). Uses `Array.from` so non-BMP characters never skew offsets.
 */
export function findAllCharSpans(rawText: string, needle: string): SurfaceSpanMatch[] {
  const h = Array.from(rawText);
  const n = Array.from(needle);
  if (n.length === 0 || n.length > h.length) return [];

  const matches: SurfaceSpanMatch[] = [];
  let i = 0;
  while (i <= h.length - n.length) {
    let ok = true;
    for (let j = 0; j < n.length; j += 1) {
      if (h[i + j] !== n[j]) {
        ok = false;
        break;
      }
    }
    if (ok) {
      const start = i;
      const end = i + n.length;
      const ctxStart = Math.max(0, start - 6);
      const ctxEnd = Math.min(h.length, end + 6);
      const before = h.slice(ctxStart, start).join('');
      const hit = h.slice(start, end).join('');
      const after = h.slice(end, ctxEnd).join('');
      const prefix = ctxStart > 0 ? '…' : '';
      const suffix = ctxEnd < h.length ? '…' : '';
      matches.push({
        index: matches.length,
        start,
        end,
        excerpt: `${prefix}${before}[${hit}]${after}${suffix}`,
      });
      i += n.length;
    } else {
      i += 1;
    }
  }
  return matches;
}
