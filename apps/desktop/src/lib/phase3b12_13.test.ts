import { describe, expect, it } from 'vitest';
import { parseEditionSnapshot } from './editionFolio';

describe('Phase 3B12 & 3B13 EditionFolioV1 & legacy edition reader', () => {
  it('reads EditionFolioV1 underlying and frozen formal pronunciations verbatim without running live rules', () => {
    const folioJson = JSON.stringify({
      folioVersion: 1,
      projectId: 'prj_1',
      name: '雾津港记',
      defaultLang: 'zh-CN',
      pinnedRevision: 'rev_e1',
      documents: [],
      blocks: [],
      occurrences: [],
      referents: [],
      lexemes: [
        {
          id: 'lex_aki',
          citationSpelling: 'aki',
          underlyingIpa: 'a k i',
          pos: 'noun',
          retired: false,
          privateNote: null,
          frozenFormalIpa: 'a g i',
          formalPronStatus: 'derived',
          formalPronError: null,
        },
        {
          id: 'lex_neve',
          citationSpelling: 'Neve',
          underlyingIpa: null,
          pos: 'proper_noun',
          retired: false,
          privateNote: null,
          frozenFormalIpa: null,
          formalPronStatus: 'missing_ipa',
          formalPronError: null,
        },
      ],
      senses: [],
      stageRules: [],
      canonRules: [],
      phonology: {},
    });

    const parsed = parseEditionSnapshot(folioJson);
    expect(parsed).not.toBeNull();
    expect(parsed!.format).toBe('folio_v1');
    expect(parsed!.lexemes[0]).toMatchObject({
      citationSpelling: 'aki',
      underlyingIpa: 'a k i',
      frozenFormalIpa: 'a g i',
      formalPronStatus: 'derived',
    });
    expect(parsed!.lexemes[1]).toMatchObject({
      citationSpelling: 'Neve',
      underlyingIpa: null,
      frozenFormalIpa: null,
      formalPronStatus: 'missing_ipa',
    });
  });

  it('marks legacy pre-3B ProjectSnapshot editions explicitly as legacy_unavailable without backfilling live rules', () => {
    const legacyJson = JSON.stringify({
      projectId: 'prj_1',
      name: '旧卷工程',
      defaultLang: 'zh-CN',
      currentRevision: 'rev_old',
      documents: [],
      blocks: [],
      occurrences: [],
      referents: [],
      lexemes: [
        {
          id: 'lex_apa',
          citationSpelling: 'apa',
          underlyingIpa: 'a p a',
          pos: 'noun',
          retired: false,
          privateNote: null,
        },
      ],
      senses: [],
      stageRules: [
        {
          id: 'rul_primary',
          label: 'Voicing',
          ruleSource: 'p -> b / V _ V',
          vowels: ['a'],
          active: true,
        },
      ],
      editions: [],
      drafts: [],
    });

    const parsed = parseEditionSnapshot(legacyJson);
    expect(parsed).not.toBeNull();
    expect(parsed!.format).toBe('legacy_snapshot');
    expect(parsed!.lexemes[0].underlyingIpa).toBe('a p a');
    expect(parsed!.lexemes[0].frozenFormalIpa).toBeNull();
    expect(parsed!.lexemes[0].formalPronStatus).toBe('legacy_unavailable');
  });

  it('returns null cleanly on malformed edition JSON', () => {
    expect(parseEditionSnapshot('{broken')).toBeNull();
    expect(parseEditionSnapshot('null')).toBeNull();
  });
});
