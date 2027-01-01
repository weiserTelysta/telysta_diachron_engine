import { describe, expect, it } from 'vitest';
import { evaluateAdoptEligibility, type AdoptEligibilityInput } from './ruleBuilder';

function baseEligible(): AdoptEligibilityInput {
  return {
    currentRevision: 'rev_10',
    draft: { ruleSource: 'k -> d / V _ V', vowels: ['a', 'u', 'i'], paused: false },
    tempCandidate: {
      id: 'cand_1',
      digest: 'dig_abc',
      baseRevision: 'rev_10',
      ruleSource: 'k -> d / V _ V',
      vowels: ['a', 'i', 'u'],
      paused: false,
    },
    evalLoading: false,
    ruleError: null,
    report: {
      evaluatedFormalRevision: 'rev_10',
      evaluatedCandidateId: 'cand_1',
      evaluatedCandidateDigest: 'dig_abc',
      reportId: 'rep_s1_1',
      formalAError: null,
      candidateBError: null,
      homophonyBaselineIncomplete: false,
      evalErrorCount: 0,
      needsAnchorReviewCount: 0,
    },
  };
}

describe('Phase 3B07-3B09 dual-state adopt guard & bilateral anchor blocks', () => {
  it('allows adoption when preview, candidate identity, digest, revision, and anchors all align (even with intentional MissingIpa)', () => {
    const res = evaluateAdoptEligibility(baseEligible());
    expect(res).toEqual({ allowed: true, reason: null });
  });

  it('blocks adoption when V class or rule text diverges from staged candidate B', () => {
    const input = baseEligible();
    input.draft.vowels = ['a', 'u']; // removed `i`
    expect(evaluateAdoptEligibility(input)).toEqual({
      allowed: false,
      reason: 'draft_diverged',
    });
  });

  it('blocks adoption when preview report belongs to a different candidate ID, digest, or formal revision', () => {
    const staleRev = baseEligible();
    staleRev.report!.evaluatedFormalRevision = 'rev_09';
    expect(evaluateAdoptEligibility(staleRev)).toEqual({
      allowed: false,
      reason: 'stale_revision',
    });

    const swappedDigest = baseEligible();
    swappedDigest.report!.evaluatedCandidateDigest = 'dig_old';
    expect(evaluateAdoptEligibility(swappedDigest)).toEqual({
      allowed: false,
      reason: 'candidate_mismatch',
    });

    const unstagedPreview = baseEligible();
    unstagedPreview.report!.evaluatedCandidateId = null;
    expect(evaluateAdoptEligibility(unstagedPreview)).toEqual({
      allowed: false,
      reason: 'candidate_mismatch',
    });
  });

  it('blocks adoption strictly on needsAnchorReviewCount > 0, evalLoading, or incomplete evaluation', () => {
    const anchorBlocked = baseEligible();
    anchorBlocked.report!.needsAnchorReviewCount = 1;
    expect(evaluateAdoptEligibility(anchorBlocked)).toEqual({
      allowed: false,
      reason: 'needs_anchor_review',
    });

    const loading = baseEligible();
    loading.evalLoading = true;
    expect(evaluateAdoptEligibility(loading)).toEqual({
      allowed: false,
      reason: 'computing',
    });

    const incomplete = baseEligible();
    incomplete.report!.homophonyBaselineIncomplete = true;
    expect(evaluateAdoptEligibility(incomplete)).toEqual({
      allowed: false,
      reason: 'eval_incomplete',
    });
  });
});
