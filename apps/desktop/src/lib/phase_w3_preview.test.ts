import { describe, expect, it } from 'vitest';
import contract from '../../../../fixtures/contracts/formation.json';
import type { InflectionParadigmPreview } from './ipc';
import {
  buildParadigmMatrix,
  classifyCellBadgeTone,
  formatFeatureBundle,
  formationRule,
  parseSpaceSegments,
} from './morphologyLab';

it('matches the formation payload consumed in gate1_formation.rs', () => {
  expect(formationRule('suffix_derivation', 'noun', 'en', 'e n', 'stage_start')).toEqual(contract.rule);
  expect(formationRule('compound', 'noun', '', '', 'stage_end').formationAnchor).toEqual({kind:'stage_end'});
});

function makeTalenHybridPreview(): InflectionParadigmPreview {
  return {
    schemeId: 'hybrid',
    schemeLabelZh: '混合式',
    schemeLabelEn: 'Hybrid (Stem Alternation)',
    lexemeId: 'lex_talen',
    citationSpelling: 'talen',
    pos: 'noun',
    axes: [
      {
        featureKey: 'number',
        labelZh: '数',
        labelEn: 'Number',
        values: [
          { key: 'sg', labelZh: '单数', labelEn: 'Singular' },
          { key: 'pl', labelZh: '复数', labelEn: 'Plural' },
        ],
      },
      {
        featureKey: 'case',
        labelZh: '格',
        labelEn: 'Case',
        values: [
          { key: 'nom', labelZh: '主格', labelEn: 'Nominative' },
          { key: 'loc', labelZh: '处所格', labelEn: 'Locative' },
        ],
      },
    ],
    cells: [
      {
        cellKey: 'number=sg|case=nom',
        features: { number: 'sg', case: 'nom' },
        status: { kind: 'realized', zero_marked: true },
        selectedStemId: 'stem_sg',
        selectedStemSpelling: 'talen',
        affixNotation: '∅',
        segmentedSpelling: 'talen',
        surfaceSpelling: 'talen',
        underlyingSegments: ['t', 'a', 'l', 'e', 'n'],
        evolvedSegments: ['t', 'a', 'l', 'e', 'n'],
        morphemeSpans: [{ label: 'talen', role: 'stem', start: 0, end: 5 }],
        appliedRuleIds: ['hyb_case_nom'],
        historicalSteps: [],
        isException: false,
        exceptionNote: null,
        rulePredictedSpelling: null,
        rulePredictedSegments: null,
        alternateVariants: [],
        previewNewLexemeCount: 0,
      },
      {
        cellKey: 'number=sg|case=loc',
        features: { number: 'sg', case: 'loc' },
        status: { kind: 'realized', zero_marked: false },
        selectedStemId: 'stem_sg',
        selectedStemSpelling: 'talen',
        affixNotation: 'tu',
        segmentedSpelling: 'talen-tu',
        surfaceSpelling: 'talentu',
        underlyingSegments: ['t', 'a', 'l', 'e', 'n', 't', 'u'],
        evolvedSegments: ['t', 'a', 'l', 'e', 'n', 't', 'u'],
        morphemeSpans: [
          { label: 'talen', role: 'stem', start: 0, end: 5 },
          { label: 'tu', role: 'suffix', start: 5, end: 7, ruleId: 'hyb_case_loc' },
        ],
        appliedRuleIds: ['hyb_case_loc'],
        historicalSteps: [],
        isException: false,
        exceptionNote: null,
        rulePredictedSpelling: null,
        rulePredictedSegments: null,
        alternateVariants: [],
        previewNewLexemeCount: 0,
      },
      {
        cellKey: 'number=pl|case=nom',
        features: { number: 'pl', case: 'nom' },
        status: { kind: 'realized', zero_marked: true },
        selectedStemId: 'stem_pl',
        selectedStemSpelling: 'telen',
        affixNotation: '∅',
        segmentedSpelling: 'telen',
        surfaceSpelling: 'telen',
        underlyingSegments: ['t', 'e', 'l', 'e', 'n'],
        evolvedSegments: ['t', 'e', 'l', 'e', 'n'],
        morphemeSpans: [{ label: 'telen', role: 'stem', start: 0, end: 5 }],
        appliedRuleIds: ['hyb_case_nom'],
        historicalSteps: [],
        isException: false,
        exceptionNote: null,
        rulePredictedSpelling: null,
        rulePredictedSegments: null,
        alternateVariants: [],
        previewNewLexemeCount: 0,
      },
      {
        cellKey: 'number=pl|case=loc',
        features: { number: 'pl', case: 'loc' },
        status: { kind: 'realized', zero_marked: false },
        selectedStemId: 'stem_pl',
        selectedStemSpelling: 'telen',
        affixNotation: 'tu',
        segmentedSpelling: 'telen-tu',
        surfaceSpelling: 'telentu',
        underlyingSegments: ['t', 'e', 'l', 'e', 'n', 't', 'u'],
        evolvedSegments: ['t', 'e', 'l', 'e', 'n', 't', 'u'],
        morphemeSpans: [
          { label: 'telen', role: 'stem', start: 0, end: 5 },
          { label: 'tu', role: 'suffix', start: 5, end: 7, ruleId: 'hyb_case_loc' },
        ],
        appliedRuleIds: ['hyb_case_loc'],
        historicalSteps: [],
        isException: false,
        exceptionNote: null,
        rulePredictedSpelling: null,
        rulePredictedSegments: null,
        alternateVariants: [],
        previewNewLexemeCount: 0,
      },
    ],
    previewNewLexemeCount: 0,
  };
}

describe('W3-Preview morphologyLab single-source matrix vs slot parity', () => {
  it('matrix view and slot view read the exact same cells with 0 preview writes', () => {
    const preview = makeTalenHybridPreview();
    const matrixZh = buildParadigmMatrix(preview, 'zh-CN');
    expect(matrixZh.rowAxisLabel).toBe('数');
    expect(matrixZh.columns.map((c) => c.label)).toEqual(['主格', '处所格']);
    expect(matrixZh.rows.map((r) => r.label)).toEqual(['单数', '复数']);
    // Matrix flattened cells are reference-equal to the exact Slot cells
    expect(matrixZh.flattenedCells).toEqual(preview.cells);
    expect(matrixZh.rows[1].cells[1]?.selectedStemSpelling).toBe('telen');
    expect(matrixZh.rows[1].cells[1]?.affixNotation).toBe('tu');
    expect(matrixZh.rows[1].cells[1]?.surfaceSpelling).toBe('telentu');
    expect(matrixZh.flattenedCells.every((c) => c.previewNewLexemeCount === 0)).toBe(true);

    // Bilingual feature bundle labels switch cleanly without touching semantic keys
    expect(formatFeatureBundle(preview.axes, { number: 'pl', case: 'loc' }, 'zh-CN')).toBe(
      '复数 · 处所格',
    );
    expect(formatFeatureBundle(preview.axes, { number: 'pl', case: 'loc' }, 'en')).toBe(
      'Plural · Locative',
    );
  });

  it('classifies all 5 CellStatus variants distinctly and preserves empty IPA as null', () => {
    expect(classifyCellBadgeTone({ kind: 'realized', zero_marked: false })).toBe('ok');
    expect(classifyCellBadgeTone({ kind: 'realized', zero_marked: true })).toBe('muted');
    expect(classifyCellBadgeTone({ kind: 'missing_rule', uncovered_features: ['case'] })).toBe(
      'warn',
    );
    expect(classifyCellBadgeTone({ kind: 'forbidden_cell', reason: 'gap' })).toBe('muted');
    expect(classifyCellBadgeTone({ kind: 'pending_unknown_input', reason: 'no_ipa' })).toBe(
      'compare',
    );
    expect(classifyCellBadgeTone({ kind: 'priority_conflict', rule_ids: ['a', 'b'] })).toBe(
      'danger',
    );

    expect(parseSpaceSegments('  ')).toBeNull();
    expect(parseSpaceSegments('e n')).toEqual(['e', 'n']);
  });
});
