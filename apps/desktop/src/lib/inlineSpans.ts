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
  // KMP keeps long repeated prefixes linear in the paragraph and surface sizes.
  const prefix = new Uint32Array(n.length);
  for (let i = 1, j = 0; i < n.length; i++) {
    while (j && n[j] !== n[i]) j = prefix[j - 1];
    if (n[j] === n[i]) j++;
    prefix[i] = j;
  }
  for (let i = 0, j = 0; i < h.length; i++) {
    while (j && n[j] !== h[i]) j = prefix[j - 1];
    if (n[j] === h[i]) j++;
    if (j !== n.length) continue;
    const start = i + 1 - n.length;
    const end = i + 1;
    const before = h.slice(Math.max(0, start - 6), start).join('');
    const after = h.slice(end, end + 6).join('');
    matches.push({
      index: matches.length, start, end,
      excerpt: `${start > 6 ? '…' : ''}${before}[${needle}]${after}${end + 6 < h.length ? '…' : ''}`,
    });
    j = 0; // preserve non-overlapping matches for new passages
  }
  return matches;
}

export function passageRepairOptions(raw: string, selected: Occurrence, occurrences: Occurrence[]) {
  const occupied = occurrences
    .filter((o) => o.id !== selected.id && o.blockId === selected.blockId)
    .flatMap((o) => o.charStart == null || o.charEnd == null ? [] : [{start: o.charStart, end: o.charEnd}])
    .sort((a,b) => a.start - b.start);
  let cursor = 0;
  return findAllCharSpans(raw, selected.surface).filter(({start,end}) => {
    while (cursor < occupied.length && occupied[cursor].end <= start) cursor++;
    return cursor === occupied.length || occupied[cursor].start >= end;
  });
}
