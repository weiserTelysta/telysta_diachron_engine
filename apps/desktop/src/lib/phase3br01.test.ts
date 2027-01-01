import { describe, expect, it } from 'vitest';
import { evaluateAdoptEligibility } from './ruleBuilder';

const BASE_DRAFT = {
  ruleSource: 'k -> d / V _ V',
  vowels: ['a', 'u', 'i'],
  paused: false,
};

const BASE_CAND = {
  id: 'cnd_1',
  digest: 'dig_1',
  baseRevision: 'rev_1',
  ...BASE_DRAFT,
};

describe('3BR01 v3 single-step adoption plan UI eligibility guard', () => {
  it('blocks adoption with v3_trial_only when Formal A is multi-step or non-primary', () => {
    const res = evaluateAdoptEligibility({
      currentRevision: 'rev_1',
      draft: BASE_DRAFT,
      tempCandidate: BASE_CAND,
      evalLoading: false,
      ruleError: null,
      report: {
        evaluatedFormalRevision: 'rev_1',
        evaluatedCandidateId: 'cnd_1',
        evaluatedCandidateDigest: 'dig_1',
        formalAError: null,
        candidateBError: null,
        evalErrorCount: 0,
        needsAnchorReviewCount: 0,
        homophonyBaselineIncomplete: false,
        v3AdoptionPlan: {
          kind: 'single_step_trial_only',
          reason: 'v3_multi_step_formal_chain',
        },
      },
    });
    expect(res).toEqual({ allowed: false, reason: 'v3_trial_only' });
  });

  it('allows adoption for insert_first_primary and update_sole_primary plans', () => {
    for (const kind of ['insert_first_primary', 'update_sole_primary'] as const) {
      const res = evaluateAdoptEligibility({
        currentRevision: 'rev_1',
        draft: BASE_DRAFT,
        tempCandidate: BASE_CAND,
        evalLoading: false,
        ruleError: null,
        report: {
          evaluatedFormalRevision: 'rev_1',
          evaluatedCandidateId: 'cnd_1',
          evaluatedCandidateDigest: 'dig_1',
          reportId: 'rep_s1_1',
          formalAError: null,
          candidateBError: null,
          evalErrorCount: 0,
          needsAnchorReviewCount: 0,
          homophonyBaselineIncomplete: false,
          v3AdoptionPlan: { kind },
        },
      });
      expect(res).toEqual({ allowed: true, reason: null });
    }
  });
});
