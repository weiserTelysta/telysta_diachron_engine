import { describe, it, expect } from 'vitest';
import { buildAstraSampleRecipeV2, buildProfileFromDraft, createPhonologyDraft, isPhonologyDraftDirty } from './forgeHelpers';
import type { PhonologyProfile } from './ipc';

function sample(): PhonologyProfile {
  return { consonants: ['k'], vowels: ['i'], syllableTemplates: ['CV'], forbiddenSequences: [],
    forbidIdenticalAdjacent: true, orthographyMap: {}, segmentationMode: 'greedy_longest_first',
    wordShapeV2: { ...buildAstraSampleRecipeV2(), lengthWeights: {2:3,4:1} } };
}

describe('G1-02, G1-06 · validate the draft before writing', () => {
  it('preserves existing length weights on unrelated edits and while disabled', () => {
    const saved = sample();
    const draft = createPhonologyDraft(saved);
    expect(isPhonologyDraftDirty(draft,saved)).toBe(false);
    draft.forbiddenRaw = 'zzz';
    expect(buildProfileFromDraft(draft)?.wordShapeV2).toEqual(saved.wordShapeV2);
    draft.v2Enabled = false;
    expect(buildProfileFromDraft(draft)?.wordShapeV2).toEqual({...saved.wordShapeV2,enabled:false});
  });
  it('rejects invalid units, templates and lengths instead of saving literal weights', () => {
    const draft = createPhonologyDraft(sample());
    for (const field of ['v2OnsetsRaw','v2TemplatesRaw'] as const) {
      for (const bad of ['0','-1','3junk','1.2','4294967296','3:1','']) {
        expect(buildProfileFromDraft({...draft,[field]:(field==='v2OnsetsRaw'?'t r:':'CV:')+bad})).toBeNull();
      }
    }
    for (const invalid of ['CV.CV.CV.CV.CV.CV.CV','CV..CV','VX','CV.']) {
      expect(buildProfileFromDraft({...draft,v2FixedSeqRaw:invalid})).toBeNull();
    }
  });
});
