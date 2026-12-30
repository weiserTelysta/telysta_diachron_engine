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
  const h = Array.from(rawText);
  const n = Array.from(needle);
  if (n.length === 0 || n.length > h.length) return null;
  for (let i = 0; i <= h.length - n.length; i += 1) {
    let ok = true;
    for (let j = 0; j < n.length; j += 1) {
      if (h[i + j] !== n[j]) {
        ok = false;
        break;
      }
    }
    if (ok) return [i, i + n.length];
  }
  return null;
}
