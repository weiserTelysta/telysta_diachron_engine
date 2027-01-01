import { describe, expect, it } from 'vitest';
import { alignFormalAVsCandidateB } from './diffAlignment';
import type { ProjectEvolutionRow } from './ipc';

describe('3BR14 · U07 provenance-aligned Formal A vs Candidate B diff highlighting', () => {
  it('deletion (/agi/ vs /ai/) NEVER highlights unchanged trailing /i/ and aligns k -> g / ∅', () => {
    const row: ProjectEvolutionRow = {
      lexemeId: 'lex_aki',
      citationSpelling: 'aki',
      shortGlossZh: '岬角',
      shortGlossEn: 'headland',
      underlyingSegments: ['a', 'k', 'i'],
      formalASegments: ['a', 'g', 'i'],
      candidateBSegments: ['a', 'i'],
      differsAVsB: true,
      status: 'changed',
      changedIndicesB: [1],
      nonMatchReasonB: null,
      occurrenceCount: 2,
      stepsA: [
        {
          ruleId: 'rul_a',
          eventId: 'evt_a',
          input: ['a', 'k', 'i'],
          output: ['a', 'g', 'i'],
          changedInputIndices: [1],
          correspondences: [
            { kind: 'preserved', inputPositions: [0], outputPositions: [0], inputSegments: ['a'], outputSegments: ['a'] },
            { kind: 'replaced', inputPositions: [1], outputPositions: [1], inputSegments: ['k'], outputSegments: ['g'] },
            { kind: 'preserved', inputPositions: [2], outputPositions: [2], inputSegments: ['i'], outputSegments: ['i'] },
          ],
          nonMatchReason: null,
        },
      ],
      stepsB: [
        {
          ruleId: 'rul_b',
          eventId: 'evt_b',
          input: ['a', 'k', 'i'],
          output: ['a', 'i'],
          changedInputIndices: [1],
          correspondences: [
            { kind: 'preserved', inputPositions: [0], outputPositions: [0], inputSegments: ['a'], outputSegments: ['a'] },
            { kind: 'deleted', inputPositions: [1], outputPositions: [], inputSegments: ['k'], outputSegments: [] },
            { kind: 'preserved', inputPositions: [2], outputPositions: [1], inputSegments: ['i'], outputSegments: ['i'] },
          ],
          nonMatchReason: null,
        },
      ],
    };

    const align = alignFormalAVsCandidateB(row);
    expect(align.aligned).toBe(true);
    // Neither `a` nor `i` changed! (Previously `a[1]='g' !== b[1]='i'` wrongly highlighted `i`!)
    expect(align.candidateBChangedMask).toEqual([false, false]);
    expect(align.slots.map((s) => [s.underlyingSegment, s.kind])).toEqual([
      ['a', 'unchanged'],
      ['k', 'deleted_in_b'],
      ['i', 'unchanged'],
    ]);
  });

  it('epenthesis (/aki/ vs /ajki/) highlights ONLY inserted /j/, never shifted /k/ or /i/', () => {
    const row: ProjectEvolutionRow = {
      lexemeId: 'lex_aki',
      citationSpelling: 'aki',
      shortGlossZh: null,
      shortGlossEn: null,
      underlyingSegments: ['a', 'k', 'i'],
      formalASegments: ['a', 'k', 'i'],
      candidateBSegments: ['a', 'j', 'k', 'i'],
      differsAVsB: true,
      status: 'changed',
      changedIndicesB: [],
      nonMatchReasonB: null,
      occurrenceCount: 0,
      stepsA: [],
      stepsB: [
        {
          ruleId: 'rul_ins',
          eventId: 'evt_ins',
          input: ['a', 'k', 'i'],
          output: ['a', 'j', 'k', 'i'],
          changedInputIndices: [],
          correspondences: [
            { kind: 'preserved', inputPositions: [0], outputPositions: [0], inputSegments: ['a'], outputSegments: ['a'] },
            { kind: 'epenthetic', inputPositions: [], outputPositions: [1], inputSegments: [], outputSegments: ['j'] },
            { kind: 'preserved', inputPositions: [1], outputPositions: [2], inputSegments: ['k'], outputSegments: ['k'] },
            { kind: 'preserved', inputPositions: [2], outputPositions: [3], inputSegments: ['i'], outputSegments: ['i'] },
          ],
          nonMatchReason: null,
        },
      ],
    };

    const align = alignFormalAVsCandidateB(row);
    expect(align.aligned).toBe(true);
    expect(align.candidateBChangedMask).toEqual([false, true, false, false]);
    expect(align.slots.some((s) => s.kind === 'inserted_in_b' && s.candidateBSegments[0] === 'j')).toBe(true);
  });

  it('honestly disables segment highlighting when step traces are absent (never guesses by index)', () => {
    const row: ProjectEvolutionRow = {
      lexemeId: 'lex_missing_trace',
      citationSpelling: 'aki',
      shortGlossZh: null,
      shortGlossEn: null,
      underlyingSegments: ['a', 'k', 'i'],
      formalASegments: ['a', 'g', 'i'],
      candidateBSegments: ['a', 'i'],
      differsAVsB: true,
      status: 'changed',
      changedIndicesB: [],
      nonMatchReasonB: null,
      occurrenceCount: 0,
    };

    const align = alignFormalAVsCandidateB(row);
    expect(align.aligned).toBe(false);
    expect(align.candidateBChangedMask).toEqual([false, false]);
  });
});
