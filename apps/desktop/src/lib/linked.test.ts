import { buildDslFromVisual, parseVisualFromDsl, RULE_PRESETS } from './ruleBuilder';
import { expect, it } from 'vitest';
import { companions, demoWords, extraPrimaries, fromPrimary, primaries, newRound, prepareTrial, presets, shares, sourceFor } from './linked';

it('starts with the current rule, never arms a companion, and preserves the ordinary wizard', () => {
  for (const primary of extraPrimaries) {
    const parsed = parseVisualFromDsl(primary.rule, ['a', 'u']);
    expect(parsed.visualModeLocked).toBe(false);
    expect(buildDslFromVisual(parsed.config)).toBe(primary.rule);
    expect(fromPrimary(primary.rule).enabled).toBe(false);
  }
  for (const {config} of RULE_PRESETS) {
    const dsl = buildDslFromVisual(config);
    const first = fromPrimary(dsl);
    expect(first.rule).toBe(dsl);
    expect(demoWords([first])).toBeTruthy();
    expect(first.enabled).toBe(false);
  }
  expect(demoWords([fromPrimary('x -> y / * _ *')])).toBe('');
});

it('offers one choice per primary with alternative companions and matching demo words', () => {
  for (const p of presets) {
    expect(primaries.filter(primary => primary.rule === p.rule)).toHaveLength(1);
    expect(companions(p.rule)).toContain(p);
    expect(demoWords([newRound(1, p)]).split('\n')).toContain(p.sample);
    for (const q of companions(p.rule)) {
      expect(q.primary).toBe(p.primary);
      expect(q.sample).toBe(p.sample);
    }
  }
  expect(companions('e s m -> e m / * _ i')).toHaveLength(2);
});

it('splits only the mass that reached the parent, without probability rounding drift', () => {
  const step = { ...newRound(1), chance: 60, conditional: 25 };
  expect(shares(step)).toEqual({ skipped: 40, primary: 60, linked: 0 });
  step.enabled = true;
  expect(shares(step)).toEqual({ skipped: 40, primary: 45, linked: 15 });
  expect(shares({ ...step, chance: 7, conditional: 3 })).toEqual({ skipped: 93, primary: 6.79, linked: 0.21 });
  expect(shares({ ...step, chance: 0 })).toEqual({ skipped: 100, primary: 0, linked: 0 });
});

it('sends stable keys, no dormant output, no locale or paper metadata', () => {
  const a = newRound(4, presets[0]);
  const b = { ...newRound(8, presets[1]), enabled: true };
  const vowels = ['a'];
  const req = prepareTrial('site', 0, '  a n\n\n ǃ a ', vowels, [b, a]).request;
  vowels.push('i');
  a.rule = '';
  expect(req).toEqual({ scope: 'site', seed: 0, words: ['a n', 'ǃ a'], vowels: ['a'], steps: [
    { key: 8, rule: b.rule, chance: 100, companion: { output: b.output, chance: 100 } },
    { key: 4, rule: presets[0].rule, chance: 100, companion: null },
  ] });
});

it('rejects empty or noninteger controls while allowing zero', () => {
  const step = { ...newRound(1, presets[0]), enabled: true };
  for (const n of [undefined, NaN, -1, 0.5, 101]) {
    expect(shares({ ...step, chance: n })).toBeNull();
    expect(shares({ ...step, conditional: n })).toBeNull();
  }
  expect(prepareTrial('event', 2**32, 'a', [], [step]).problem).toBe('seed');
  expect(prepareTrial('event', 0, 'a\n'.repeat(33), [], [step]).problem).toBe('words');
  expect(prepareTrial('event', 42, 'a', [], [{ ...step, output: ' ' }]).problem).toBe('blank');
});

it('drops attribution for custom rules and distinguishes competing outcomes', () => {
  expect(new Set(presets.map(p => p.id)).size).toBe(presets.length);
  for (const p of presets) {
    const step = newRound(1, p);
    expect(sourceFor(step)).toBe(p);
    expect(sourceFor({ ...step, rule: 'k -> g / * _ *' })).toBeUndefined();
    expect(sourceFor({ ...step, output: 'x' })).toBeUndefined();
  }
});
