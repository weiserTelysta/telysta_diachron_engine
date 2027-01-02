import { describe, expect, it } from 'vitest';
import {
  buildProfileFromDraft,
  buildScratchpadAdoptionPayload,
  computeDraftPhonologyDigest,
  computePhonologyDigest,
  createPhonologyDraft,
  isCandidateBatchStale,
  isPhonologyDraftDirty,
  reconcileExternalPhonology,
  renderSpellingFromSegments,
} from './forgeHelpers';
import type { PhonologyProfile, ScratchpadPreviewReport } from './ipc';

const BASE_PHON: PhonologyProfile = {
  consonants: ['p', 't', 'k', 'm', 'n', 'r', 'l'],
  vowels: ['a', 'e', 'i', 'o', 'u'],
  syllableTemplates: ['CV', 'CVC'],
  forbiddenSequences: ['pp', 'tt', 'kk'],
  forbidIdenticalAdjacent: true,
  orthographyMap: { ch: 't͡ʃ', sh: 'ʃ' },
  segmentationMode: 'greedy_longest_first',
};

describe('3BR13 · U06 phonology draft isolation & batch provenance, U11 scratchpad spelling fidelity', () => {
  it('U06: unrelated commits keep dirty phonology draft intact, external phonology change flags conflict, empty templates rejected, stale batches blocked', () => {
    const draft = createPhonologyDraft(BASE_PHON);
    draft.forbiddenRaw = 'tao, kk';
    expect(isPhonologyDraftDirty(draft, BASE_PHON)).toBe(true);

    // 1. Another commit (e.g. adding a word from scratchpad) produces a new snapshot with SAME phonology ->
    //    reconcileExternalPhonology MUST preserve `tao, kk` untouched!
    const afterUnrelatedCommit = reconcileExternalPhonology(draft, { ...BASE_PHON });
    expect(afterUnrelatedCommit.forbiddenRaw).toBe('tao, kk');
    expect(afterUnrelatedCommit.externalConflict).toBe(false);

    // 2. External revision actually changes phonology while draft is dirty -> keep draft AND flag conflict!
    const externallyUpdated: PhonologyProfile = { ...BASE_PHON, vowels: ['a', 'i', 'u'] };
    const conflicted = reconcileExternalPhonology(afterUnrelatedCommit, externallyUpdated);
    expect(conflicted.forbiddenRaw).toBe('tao, kk');
    expect(conflicted.externalConflict).toBe(true);

    // 3. Clearing all syllable templates MUST fail validation (NEVER silently fall back to ['CV']!)
    const emptyTmplDraft = { ...draft, templates: [] };
    expect(buildProfileFromDraft(emptyTmplDraft)).toBeNull();

    // 4. Candidate batch generated under saved phonology is marked stale whenever draft is dirty or saved changed
    const savedDig = computePhonologyDigest(BASE_PHON);
    const dirtyDig = computeDraftPhonologyDigest(draft);
    const meta = {
      status: 'completed' as const,
      requested: 18,
      attemptsUsed: 20,
      phonologyDigest: savedDig,
    };
    expect(isCandidateBatchStale(meta, savedDig, savedDig)).toBeNull();
    expect(isCandidateBatchStale(meta, savedDig, dirtyDig)).toBe('draft_unsaved');
    expect(isCandidateBatchStale(meta, computePhonologyDigest(externallyUpdated), dirtyDig)).toBe(
      'saved_changed',
    );
  });

  it('U11: scratchpad spelling mode preserves multi-word spacing (Aki Mora), IPA mode uses orthography/explicit spelling', () => {
    // Spelling-only save MUST preserve `"Aki Mora"` (never concatenate into `"AkiMora"`)!
    const spellingOnly = buildScratchpadAdoptionPayload('Aki Mora', 'spelling', 'rev_1', null, true);
    expect(spellingOnly).toEqual({ spelling: 'Aki Mora', ipa: null });

    const ipaReport: ScratchpadPreviewReport = {
      inputRaw: 't͡ʃ a',
      inputMode: 'ipa',
      phonologyRev: 'rev_1',
      inputSegments: ['t͡ʃ', 'a'],
      unregisteredSegments: [],
      activeRuleSource: null,
      activeRuleChain: [],
      ruleActive: false,
      ruleError: null,
      step: null,
      steps: [],
      predictedFormalSegments: ['t͡ʃ', 'a'],
    };

    // IPA mode renders via orthographyMap (`t͡ʃ -> ch`) by default, and honors author override when given
    expect(
      buildScratchpadAdoptionPayload('t͡ʃ a', 'ipa', 'rev_1', ipaReport, false, {
        orthographyMap: BASE_PHON.orthographyMap,
      }),
    ).toEqual({ spelling: 'cha', ipa: 't͡ʃ a' });

    expect(
      buildScratchpadAdoptionPayload('t͡ʃ a', 'ipa', 'rev_1', ipaReport, false, {
        explicitSpelling: 'Cha Mora',
        orthographyMap: BASE_PHON.orthographyMap,
      }),
    ).toEqual({ spelling: 'Cha Mora', ipa: 't͡ʃ a' });
  });
});

it('chooses aliases by Rust BTreeMap order regardless of insertion or numeric keys', () => {
  const map = { k: 'k', c: 'k', '2': 't', '10': 't', '𐀀': 's', 'Ａ': 's' };
  expect(renderSpellingFromSegments(['k', 't', 's'], map)).toBe('c10Ａ');
});
