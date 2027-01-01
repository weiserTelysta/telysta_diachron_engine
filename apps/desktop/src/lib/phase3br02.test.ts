import { describe, expect, it } from 'vitest';
import { createCandidateAdoptGuard } from './candidateAdopt';
import { evaluateAdoptEligibility } from './ruleBuilder';

describe('3BR02 report-bound adoption guard & operationId rotation', () => {
  it('blocks adoption when reportId is null (unregistered/partial preview)', () => {
    const res = evaluateAdoptEligibility({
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
      report: {
        evaluatedFormalRevision: 'rev_1',
        evaluatedCandidateId: 'cnd_1',
        evaluatedCandidateDigest: 'dig_1',
        reportId: null,
        formalAError: null,
        candidateBError: null,
        evalErrorCount: 0,
        needsAnchorReviewCount: 0,
        homophonyBaselineIncomplete: false,
      },
    });
    expect(res).toEqual({ allowed: false, reason: 'candidate_mismatch' });
  });

  it('reuses operationId when retrying the same reviewedReportId and rotates when reportId changes', async () => {
    let seq = 0;
    const guard = createCandidateAdoptGuard(() => `op_${++seq}`);
    const seen: string[] = [];

    const target1 = {
      expectedRevision: 'rev_1',
      candidateId: 'cnd_1',
      candidateDigest: 'dig_1',
      reviewedReportId: 'rep_1',
    };
    await guard.adopt(target1, async (req) => {
      seen.push(req.operationId);
      return { status: 'adopt_failed', error: 'lost' };
    });
    await guard.adopt(target1, async (req) => {
      seen.push(req.operationId);
      return { status: 'adopt_failed', error: 'lost_again' };
    });
    await guard.adopt({ ...target1, reviewedReportId: 'rep_2' }, async (req) => {
      seen.push(req.operationId);
      return { status: 'adopted', revisionId: 'rev_2', replayed: false };
    });

    expect(seen).toEqual(['op_1', 'op_1', 'op_2']);
  });
});
