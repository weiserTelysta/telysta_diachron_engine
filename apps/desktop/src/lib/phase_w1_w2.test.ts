import { describe, expect, it } from 'vitest';
import {
  buildAstraSampleRecipeV2,
  buildProfileFromDraft,
  createPhonologyDraft,
  formatForbiddenSegmentSequences,
  formatWeightedUnits,
  parseForbiddenSegmentSequences,
  parseWeightedUnits,
  validateSyllableRange,
} from './forgeHelpers';
import type { PhonologyProfile } from './ipc';

describe('W1 & W2 · 1-6 syllable bounds validation and v2 phonotactic recipe parsing', () => {
  it('W1: validates 1..=6 bounds and rejects 0, >6, and reversed ranges', () => {
    expect(validateSyllableRange(1, 1)).toBeNull();
    expect(validateSyllableRange(4, 4)).toBeNull();
    expect(validateSyllableRange(6, 6)).toBeNull();
    expect(validateSyllableRange(4, 6)).toBeNull();
    expect(validateSyllableRange(0, 2)).toBe('invalid_min_syllables');
    expect(validateSyllableRange(7, 7)).toBe('invalid_min_syllables');
    expect(validateSyllableRange(1, 7)).toBe('invalid_max_syllables');
    expect(validateSyllableRange(3, 2)).toBe('reversed_syllable_range');
  });

  it('W2: roundtrips weighted onset clusters, segment-boundary bans, and as.tra recipe in draft', () => {
    const units = parseWeightedUnits('t r:3, d r:2, p');
    expect(units).toEqual([
      { segments: ['t', 'r'], weight: 3 },
      { segments: ['d', 'r'], weight: 2 },
      { segments: ['p'], weight: 1 },
    ]);
    expect(formatWeightedUnits(units)).toBe('t r:3, d r:2, p');

    const bans = parseForbiddenSegmentSequences('t r, n l, ʃ');
    expect(bans).toEqual([['t', 'r'], ['n', 'l'], ['ʃ']]);
    expect(formatForbiddenSegmentSequences(bans)).toBe('t r, n l, ʃ');

    const base: PhonologyProfile = {
      consonants: ['p', 't', 'k', 'r', 's'],
      vowels: ['a', 'e', 'i'],
      syllableTemplates: ['CV'],
      forbiddenSequences: [],
      forbidIdenticalAdjacent: true,
      orthographyMap: {},
      segmentationMode: 'greedy_longest_first',
      wordShapeV2: buildAstraSampleRecipeV2(),
    };
    const draft = createPhonologyDraft(base);
    expect(draft.v2Enabled).toBe(true);
    expect(draft.v2FixedSeqRaw).toBe('VC.CCV');
    const rebuilt = buildProfileFromDraft(draft);
    expect(rebuilt?.wordShapeV2?.fixedSyllableSequence).toEqual(['VC', 'CCV']);
    expect(rebuilt?.wordShapeV2?.enabled).toBe(true);
  });
});
