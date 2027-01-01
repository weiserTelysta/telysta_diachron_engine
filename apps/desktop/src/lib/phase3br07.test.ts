import { describe, expect, it } from 'vitest';
import {
  collectRequiredCanonAckIds,
  evaluateAdoptEligibility,
  isCanonAckSatisfied,
} from './ruleBuilder';

describe('3BR07 · Canon deviation/unknown vs Watched alert separation & report-bound ack (R07, C22, C23)', () => {
  const baseInput = {
    currentRevision: 'rev_1',
    draft: { ruleSource: 'k -> d / V _ V', vowels: ['a', 'u', 'i'], paused: false },
    tempCandidate: {
      id: 'cnd_1',
      digest: 'dig_1',
      baseRevision: 'rev_1',
      ruleSource: 'k -> d / V _ V',
      vowels: ['a', 'u', 'i'],
      paused: false,
    },
    evalLoading: false,
    ruleError: null,
  };

  it('canon_and_watch_are_distinct: blocks unacknowledged Canon deviation, allows watched-only & spelling-only Canon, and keeps broken anchors hard-blocked', () => {
    const withCanonDeviation = {
      evaluatedFormalRevision: 'rev_1',
      evaluatedCandidateId: 'cnd_1',
      evaluatedCandidateDigest: 'dig_1',
      reportId: 'rep_s1_1',
      formalAError: null,
      candidateBError: null,
      evalErrorCount: 0,
      needsAnchorReviewCount: 0,
      homophonyBaselineIncomplete: false,
      canonDeviationCount: 1,
      canonUnknownCount: 0,
      canonDetails: [{ constraintId: 'cst_aki_pron', status: 'deviation' as const }],
    };

    expect(collectRequiredCanonAckIds(withCanonDeviation)).toEqual(['cst_aki_pron']);
    expect(
      evaluateAdoptEligibility({ ...baseInput, report: withCanonDeviation, canonAck: null }),
    ).toEqual({ allowed: false, reason: 'canon_ack_required' });

    // Watched-only or satisfied spelling-only Canon needs ZERO ack!
    const watchedOnly = {
      ...withCanonDeviation,
      canonDeviationCount: 0,
      canonUnknownCount: 0,
      canonDetails: [{ constraintId: 'cst_aki_spell', status: 'pass' as const }],
    };
    expect(
      evaluateAdoptEligibility({ ...baseInput, report: watchedOnly, canonAck: null }),
    ).toEqual({ allowed: true, reason: null });

    // Broken anchor remains hard-blocked EVEN IF Canon ack is provided!
    const brokenAnchorPlusCanon = {
      ...withCanonDeviation,
      needsAnchorReviewCount: 1,
    };
    expect(
      evaluateAdoptEligibility({
        ...baseInput,
        report: brokenAnchorPlusCanon,
        canonAck: { reportId: 'rep_s1_1', acknowledgedIds: ['cst_aki_pron'] },
      }),
    ).toEqual({ allowed: false, reason: 'needs_anchor_review' });
  });

  it('ack_bound_to_report: boolean confirmation for rep_s1_1 NEVER authorizes rep_s1_2', () => {
    const rep1 = {
      evaluatedFormalRevision: 'rev_1',
      evaluatedCandidateId: 'cnd_1',
      evaluatedCandidateDigest: 'dig_1',
      reportId: 'rep_s1_1',
      formalAError: null,
      candidateBError: null,
      evalErrorCount: 0,
      needsAnchorReviewCount: 0,
      homophonyBaselineIncomplete: false,
      canonDeviationCount: 1,
      canonUnknownCount: 0,
      canonDetails: [{ constraintId: 'cst_aki_pron', status: 'deviation' as const }],
    };
    const ackForRep1 = { reportId: 'rep_s1_1', acknowledgedIds: ['cst_aki_pron'] };
    expect(isCanonAckSatisfied(rep1, ackForRep1)).toBe(true);
    expect(
      evaluateAdoptEligibility({ ...baseInput, report: rep1, canonAck: ackForRep1 }),
    ).toEqual({ allowed: true, reason: null });

    // Report changes to `rep_s1_2` -> old `ackForRep1` MUST NOT carry over!
    const rep2 = { ...rep1, reportId: 'rep_s1_2' };
    expect(isCanonAckSatisfied(rep2, ackForRep1)).toBe(false);
    expect(
      evaluateAdoptEligibility({ ...baseInput, report: rep2, canonAck: ackForRep1 }),
    ).toEqual({ allowed: false, reason: 'canon_ack_required' });
  });
});
