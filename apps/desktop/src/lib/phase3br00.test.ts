import { describe, expect, it } from 'vitest';
import { sliceBlockInlineSpans } from './inlineSpans';
import type { Occurrence } from './ipc';

const BLOCK_40_TEXT = '第 40 段：先提 aki，再望远处 aki。';

function makeOcc(id: string, charStart: number, charEnd: number): Occurrence {
  return {
    id,
    blockId: 'blk_40',
    surface: 'aki',
    charStart,
    charEnd,
    spellingConfirmed: true,
    lexemeId: 'lex_aki',
    senseId: 'sns_aki',
    referentId: null,
    needsReview: false,
  };
}

describe('3BR00 unified S0 Block 40 Unicode scalar spans & non-BMP prefix', () => {
  it('slices exact "aki" for [10,13) and [19,22) and distinguishes 1st vs 2nd occurrenceId', () => {
    const segs = sliceBlockInlineSpans(BLOCK_40_TEXT, [
      makeOcc('occ_first', 10, 13),
      makeOcc('occ_second', 19, 22),
    ]);
    const occSegs = segs.filter((s) => s.kind === 'occurrence');
    expect(occSegs).toHaveLength(2);
    expect(occSegs[0]).toMatchObject({ text: 'aki', occurrence: { id: 'occ_first' } });
    expect(occSegs[1]).toMatchObject({ text: 'aki', occurrence: { id: 'occ_second' } });
    expect(segs.map((s) => s.text).join('')).toBe(BLOCK_40_TEXT);
  });

  it('uses Unicode scalar offsets (NOT UTF-16 code units) with non-BMP emoji prefix', () => {
    const textWithEmoji = `🌊${BLOCK_40_TEXT}`;
    // Confirm UTF-16 length exceeds scalar length by 1
    expect(textWithEmoji.length).toBe(Array.from(textWithEmoji).length + 1);

    const segs = sliceBlockInlineSpans(textWithEmoji, [
      makeOcc('occ_first', 11, 14),
      makeOcc('occ_second', 20, 23),
    ]);
    const occSegs = segs.filter((s) => s.kind === 'occurrence');
    expect(occSegs).toHaveLength(2);
    expect(occSegs[0]).toMatchObject({ text: 'aki', occurrence: { id: 'occ_first' } });
    expect(occSegs[1]).toMatchObject({ text: 'aki', occurrence: { id: 'occ_second' } });
    expect(segs.map((s) => s.text).join('')).toBe(textWithEmoji);
  });
});
