import { expect, it } from 'vitest';
import { findAllCharSpans, passageRepairOptions } from './inlineSpans';
import type { Occurrence } from './ipc';

const occ: Occurrence = {
  id: 'second', blockId: 'b', surface: 'aki', charStart: null, charEnd: null, needsReview: true,
  lexemeId: 'lex', senseId: 'sense', referentId: null, spellingConfirmed: true,
};

it('offers scalar positions with context and excludes occupied ranges in the same block', () => {
  const first = { ...occ, id: 'first', charStart: 2, charEnd: 5, needsReview: false };
  const elsewhere = { ...first, blockId: 'other', charStart: 7, charEnd: 10 };
  expect(passageRepairOptions('🌊 aki, aki', occ, [occ, first, elsewhere])).toEqual([
    { start: 7, end: 10, index: 1, excerpt: '… aki, [aki]' },
  ]);
  expect(passageRepairOptions('🌊 aki', occ, [first])).toEqual([]);
  expect(passageRepairOptions('🌊 aki', first, [first])).toHaveLength(1);
});

it('handles long common prefixes, combining characters and nonoverlapping matches', () => {
  expect(findAllCharSpans('aaaaa', 'aa').map((m) => m.start)).toEqual([0, 2]);
  expect(findAllCharSpans('a'.repeat(55000)+'b', 'a'.repeat(8000)+'b')[0].start).toBe(47000);
  expect(findAllCharSpans('🌊a\u0301a\u0301', 'a\u0301').map((m) => m.start)).toEqual([1, 3]);
});
