import { describe, expect, it, vi } from 'vitest';
import {
  buildDslFromVisual,
  createDebouncedEvalScheduler,
  evaluateAdoptEligibility,
  insertSegmentAtSelection,
  parseVisualFromDsl,
  validateVisualConfig,
  type VisualRuleConfig,
} from './ruleBuilder';

describe('3BR11 · U01 empty fields, U02 advanced lock, U10 caret insert, P02 debounce', () => {
  it('U01: clearing target, replacement, or literal contexts NEVER substitutes defaults and blocks adoption', () => {
    const base: VisualRuleConfig = {
      action: 'replace',
      target: 'k',
      replacement: '',
      leftKind: 'vowel',
      leftLiteral: '',
      rightKind: 'vowel',
      rightLiteral: '',
      vowels: ['a', 'u', 'i'],
    };
    const dsl = buildDslFromVisual(base);
    expect(dsl).toBe('k ->  / V _ V');
    expect(dsl).not.toContain('b');
    expect(validateVisualConfig(base)).toEqual(['missing_replacement']);

    // Parsing the incomplete visual draft keeps replacement empty and does NOT lock visual inputs!
    const parsed = parseVisualFromDsl(dsl, ['a', 'u', 'i']);
    expect(parsed.exactVisual).toBe(false);
    expect(parsed.visualModeLocked).toBe(false);
    expect(parsed.config.target).toBe('k');
    expect(parsed.config.replacement).toBe('');

    // Empty literal context stays empty (never silently becomes `*`)
    const litEmpty: VisualRuleConfig = {
      ...base,
      replacement: 'g',
      leftKind: 'literal',
      leftLiteral: '',
    };
    expect(buildDslFromVisual(litEmpty)).toBe('k -> g /  _ V');
    expect(validateVisualConfig(litEmpty)).toEqual(['missing_left_literal']);

    // Empty string `reportId` is rejected by `evaluateAdoptEligibility`
    const check = evaluateAdoptEligibility({
      currentRevision: 'rev_1',
      draft: { ruleSource: 'k -> g / V _ V', vowels: ['a', 'u', 'i'], paused: false },
      tempCandidate: {
        id: 'cand_1',
        baseRevision: 'rev_1',
        ruleSource: 'k -> g / V _ V',
        vowels: ['a', 'u', 'i'],
        paused: false,
        digest: 'dig_1',
      },
      evalLoading: false,
      ruleError: null,
      report: {
        evaluatedFormalRevision: 'rev_1',
        evaluatedCandidateId: 'cand_1',
        evaluatedCandidateDigest: 'dig_1',
        reportId: '   ',
        formalAError: null,
        candidateBError: null,
        evalErrorCount: 0,
      },
    });
    expect(check.allowed).toBe(false);
    expect(check.reason).toBe('candidate_mismatch');
  });

  it('U02: parallel palatalization and malformed double-arrow lock simple visual controls', () => {
    const pal = parseVisualFromDsl('k,g -> t͡ʃ,d͡ʒ / * _ i,e', ['a', 'e', 'i', 'o', 'u']);
    expect(pal.exactVisual).toBe(false);
    expect(pal.visualModeLocked).toBe(true);
    expect(pal.limitation).toBe('parallel_or_class_syntax');

    const doubleArrow = parseVisualFromDsl('k -> d -> g / V _ V', ['a', 'u', 'i']);
    expect(doubleArrow.exactVisual).toBe(false);
    expect(doubleArrow.visualModeLocked).toBe(true);
  });

  it('U10: insertSegmentAtSelection inserts at caret/selection cleanly without overwriting other text', () => {
    const mid = insertSegmentAtSelection('k a', 't͡ʃ', 1, 1);
    expect(mid.value).toBe('k t͡ʃ a');
    expect(mid.nextCursor).toBe('k t͡ʃ'.length);

    const replaced = insertSegmentAtSelection('p t k', 'd', 2, 3);
    expect(replaced.value).toBe('p d k');
    expect(replaced.nextCursor).toBe('p d'.length);
  });

  it('P02: 14 rapid keystrokes at 28ms intervals collapse to 1 debounced evaluation', () => {
    vi.useFakeTimers();
    try {
      const sched = createDebouncedEvalScheduler(150);
      const calls: number[] = [];
      for (let i = 1; i <= 14; i++) {
        sched.schedule(() => calls.push(i));
        vi.advanceTimersByTime(28);
      }
      expect(calls).toEqual([]);
      vi.advanceTimersByTime(150);
      expect(calls).toEqual([14]);

      // Cancel prevents pending evaluation from firing after tab/project switch
      sched.schedule(() => calls.push(99));
      sched.cancel();
      vi.advanceTimersByTime(300);
      expect(calls).toEqual([14]);
    } finally {
      vi.useRealTimers();
    }
  });
});
