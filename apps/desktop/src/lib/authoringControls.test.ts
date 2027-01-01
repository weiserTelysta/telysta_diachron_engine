import { describe, expect, it } from 'vitest';
import {
  buildDeleteCanonCommitRequest,
  buildDeleteWatchCommitRequest,
  buildUpdateLexemeCommitRequest,
  buildUpdateSenseCommitRequest,
  buildUpsertCanonCommitRequest,
  buildUpsertWatchCommitRequest,
  LEXEME_POS_OPTIONS,
} from './authoringControls';
import { buildDslFromVisual, parseVisualFromDsl, RULE_PRESETS } from './ruleBuilder';
import { t } from './i18n';
import examples from './ruleExamples.json';

describe('authoringControls & 10-preset diachronic library (v3)', () => {
  it('edits lexeme and sense in place while preserving stable IDs and extra BCP 47 glosses', () => {
    const lexReq = buildUpdateLexemeCommitRequest({
      operationId: 'op_1',
      expectedRevision: 'rev_1',
      existing: {
        id: 'lex_aki',
        citationSpelling: 'aki',
        underlyingIpa: 'a k i',
        pos: 'noun',
        retired: false,
        privateNote: null,
      },
      edits: {
        citationSpelling: 'akī',
        underlyingIpa: 'a k iː',
        pos: 'verb',
        privateNote: 'spoiler note',
      },
    });
    expect(lexReq).not.toBeNull();
    expect(lexReq!.mutations[0]).toEqual({
      op: 'upsert_lexeme',
      data: {
        id: 'lex_aki',
        citationSpelling: 'akī',
        underlyingIpa: 'a k iː',
        pos: 'verb',
        retired: false,
        privateNote: 'spoiler note',
      },
    });

    // Blank spelling is rejected
    expect(
      buildUpdateLexemeCommitRequest({
        operationId: 'op_2',
        expectedRevision: 'rev_1',
        existing: {
          id: 'lex_aki',
          citationSpelling: 'aki',
          underlyingIpa: null,
          pos: 'noun',
          retired: false,
          privateNote: null,
        },
        edits: { citationSpelling: '   ', underlyingIpa: '', pos: 'noun', privateNote: '' },
      }),
    ).toBeNull();

    // Sense edit keeps SenseId, LexemeId, and unrelated language keys (`fr`)
    const senseReq = buildUpdateSenseCommitRequest({
      operationId: 'op_3',
      expectedRevision: 'rev_1',
      existing: {
        id: 'sns_1',
        lexemeId: 'lex_aki',
        glosses: { 'zh-CN': '岬角', en: 'headland', fr: 'cap' },
        register: 'archaic',
        semanticNote: null,
        retired: false,
      },
      edits: {
        zh: '海岬',
        en: 'promontory',
        register: 'literary',
        semanticNote: 'narrowed from coast',
      },
    });
    expect(senseReq!.mutations[0]).toEqual({
      op: 'upsert_sense',
      data: {
        id: 'sns_1',
        lexemeId: 'lex_aki',
        glosses: { fr: 'cap', 'zh-CN': '海岬', en: 'promontory' },
        register: 'literary',
        semanticNote: 'narrowed from coast',
        retired: false,
      },
    });
    expect(LEXEME_POS_OPTIONS).toContain('verb');
  });

  it('builds WatchedPassage and orthogonal CanonConstraint commits without fabricating IPA', () => {
    const occ = {
      id: 'occ_1',
      blockId: 'blk_1',
      surface: 'Apa',
      charStart: 2,
      charEnd: 5,
      spellingConfirmed: true,
      lexemeId: 'lex_apa',
      senseId: 'sns_1',
      referentId: 'ref_city',
      needsReview: false,
    };

    // Must select at least one watched attribute
    expect(
      buildUpsertWatchCommitRequest({
        operationId: 'op_w0',
        expectedRevision: 'rev_1',
        occurrence: occ,
        newWatchId: 'wat_1',
        values: { label: 'Apa', watchSpelling: false, watchPronunciation: false, watchReferent: false },
        observedFormalPronunciation: null,
      }),
    ).toBeNull();

    // Missing formal pron stays null (never fabricated!)
    const watchReq = buildUpsertWatchCommitRequest({
      operationId: 'op_w1',
      expectedRevision: 'rev_1',
      occurrence: occ,
      newWatchId: 'wat_1',
      values: { label: '城名读音', watchSpelling: false, watchPronunciation: true, watchReferent: false },
      observedFormalPronunciation: null,
    });
    expect(watchReq!.mutations[0]).toEqual({
      op: 'upsert_watched_passage',
      data: {
        id: 'wat_1',
        occurrenceId: 'occ_1',
        label: '城名读音',
        watchSpelling: false,
        watchPronunciation: true,
        watchReferent: false,
        baselineSpelling: 'Apa',
        baselinePronunciation: null,
        baselineReferentId: 'ref_city',
      },
    });

    const delWatch = buildDeleteWatchCommitRequest({
      operationId: 'op_w2',
      expectedRevision: 'rev_2',
      watchId: 'wat_1',
      label: '城名读音',
    });
    expect(delWatch.mutations[0]).toEqual({ op: 'delete_watched_passage', data: { id: 'wat_1' } });

    const canonReq = buildUpsertCanonCommitRequest({
      operationId: 'op_c1',
      expectedRevision: 'rev_2',
      occurrenceId: 'occ_1',
      newConstraintId: 'cst_1',
      values: { attribute: 'pronunciation', expectedText: 'a g i' },
    });
    expect(canonReq!.mutations[0]).toEqual({
      op: 'upsert_canon_rule',
      data: {
        id: 'cst_1',
        occurrenceId: 'occ_1',
        attribute: 'pronunciation',
        expectedText: 'a g i',
      },
    });

    const delCanon = buildDeleteCanonCommitRequest({
      operationId: 'op_c2',
      expectedRevision: 'rev_3',
      constraintId: 'cst_1',
    });
    expect(delCanon.mutations[0]).toEqual({ op: 'delete_canon_rule', data: { id: 'cst_1' } });
  });

  it('roundtrips all 10 curated diachronic sound-change presets with bilingual labels', () => {
    expect(RULE_PRESETS).toHaveLength(10);
    expect(RULE_PRESETS[0].id).toBe('intervocalic_voicing');

    const zh = t('zh-CN');
    const en = t('en');
    for (const preset of RULE_PRESETS) {
      expect(zh.presets[preset.id].trim().length).toBeGreaterThan(0);
      expect(en.presets[preset.id].trim().length).toBeGreaterThan(0);
      const dsl = buildDslFromVisual(preset.config);
      const example = examples[preset.id];
      expect(dsl).toBe(example.rule);
      for (const copy of [zh, en]) {
        const pair = [example.input, example.output].map(form => form.replaceAll(' ', '')).join(' → ');
        expect(copy.presets[preset.id]).toContain(pair);
      }
      const parsed = parseVisualFromDsl(dsl, preset.config.vowels);
      expect(parsed.exactVisual).toBe(true);
      expect(parsed.visualModeLocked).toBe(false);
      expect(parsed.matchedPresetId).toBe(preset.id);
    }
  });
});
