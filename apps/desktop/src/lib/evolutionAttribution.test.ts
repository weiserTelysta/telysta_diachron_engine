import { describe, expect, it } from 'vitest';
import {
  classifyEvolutionRow,
  didCandidateRuleFire,
  summarizeAttribution,
} from './evolutionAttribution';
import type { ProjectEvolutionRow } from './ipc';

function makeRow(overrides: Partial<ProjectEvolutionRow>): ProjectEvolutionRow {
  return {
    lexemeId: 'lex_1',
    citationSpelling: 'apa',
    shortGlossZh: '渡口',
    shortGlossEn: 'ford',
    underlyingSegments: ['a', 'p', 'a'],
    formalASegments: ['a', 'b', 'a'],
    candidateBSegments: ['a', 'p', 'a'],
    differsAVsB: true,
    status: 'changed',
    changedIndicesB: [],
    nonMatchReasonB: 'no_target_segment',
    occurrenceCount: 1,
    ...overrides,
  };
}

describe('UX04 · Direct rule hit vs replaced-rule difference attribution', () => {
  it('classifies the Apa counterexample (Formal A had p->b, Candidate B is an->a) as replaced_rule_diff, not direct_hit', () => {
    const apa = makeRow({
      lexemeId: 'lex_apa',
      citationSpelling: 'Apa',
      formalASegments: ['a', 'b', 'a'],
      candidateBSegments: ['a', 'p', 'a'],
      differsAVsB: true,
      changedIndicesB: [],
      nonMatchReasonB: 'no_target_segment',
    });

    expect(didCandidateRuleFire(apa)).toBe(false);
    expect(classifyEvolutionRow(apa)).toBe('replaced_rule_diff');
  });

  it('classifies direct hits with diff, direct hits cancelling back to Formal A, and epenthetic insertions cleanly', () => {
    const directHit = makeRow({
      lexemeId: 'lex_aki',
      citationSpelling: 'aki',
      formalASegments: ['a', 'k', 'i'],
      candidateBSegments: ['a', 't͡ʃ', 'i'],
      differsAVsB: true,
      changedIndicesB: [1],
      nonMatchReasonB: null,
    });
    expect(classifyEvolutionRow(directHit)).toBe('direct_hit_diff');

    // Multi-step rule fires (or matches same result as Formal A) => direct_hit_same
    const sameResult = makeRow({
      lexemeId: 'lex_same',
      formalASegments: ['a', 'b', 'a'],
      candidateBSegments: ['a', 'b', 'a'],
      differsAVsB: false,
      status: 'unchanged',
      changedIndicesB: [1],
      nonMatchReasonB: null,
    });
    expect(classifyEvolutionRow(sameResult)).toBe('direct_hit_same');

    // Epenthetic glide insertion has empty changedIndicesB but an epenthetic correspondence in stepsB
    const epenthetic = makeRow({
      lexemeId: 'lex_ai',
      formalASegments: ['a', 'i'],
      candidateBSegments: ['a', 'j', 'i'],
      differsAVsB: true,
      changedIndicesB: [],
      nonMatchReasonB: null,
      stepsB: [
        {
          ruleId: 'rul_1',
          eventId: 'evt_1',
          input: ['a', 'i'],
          output: ['a', 'j', 'i'],
          changedInputIndices: [],
          correspondences: [
            {
              kind: 'epenthetic',
              inputPositions: [],
              outputPositions: [1],
              inputSegments: [],
              outputSegments: ['j'],
            },
          ],
          nonMatchReason: null,
        },
      ],
    });
    expect(didCandidateRuleFire(epenthetic)).toBe(true);
    expect(classifyEvolutionRow(epenthetic)).toBe('direct_hit_diff');
  });

  it('summarizes direct hits, replaced-rule diffs, and unresolved rows accurately', () => {
    const summary = summarizeAttribution([
      makeRow({ lexemeId: '1', differsAVsB: true, changedIndicesB: [1] }),
      makeRow({ lexemeId: '2', differsAVsB: true, changedIndicesB: [] }),
      makeRow({ lexemeId: '3', differsAVsB: false, status: 'unchanged', changedIndicesB: [] }),
      makeRow({ lexemeId: '4', differsAVsB: false, status: 'missing_ipa', changedIndicesB: [] }),
      makeRow({ lexemeId: '5', differsAVsB: false, status: 'needs_anchor_review', changedIndicesB: [] }),
    ]);

    expect(summary).toEqual({
      directHitDiff: 1,
      replacedRuleDiff: 1,
      directHitSame: 0,
      unchanged: 1,
      unresolved: 2,
      totalDiff: 2,
    });
  });
});
