import { expect, it } from 'vitest';
import { ruleChoices, filterRules } from './ruleChoices';
import { extraPrimaries } from './linked';
import { NATURAL_CLASS_RULES } from './naturalClassRules';
import { RULE_PRESETS } from './ruleBuilder';

it('offers every natural-class, starter, and literature rule exactly once with unique canonical DSL in both locales', () => {
  const all = [...NATURAL_CLASS_RULES, ...RULE_PRESETS, ...extraPrimaries].map((p) => p.id).sort();
  for (const locale of ['en', 'zh-CN'] as const) {
    const rows = ruleChoices(locale);
    expect(rows.map((r) => r.id).sort()).toEqual(all);
    expect(new Set(rows.map((r) => r.rule)).size).toBe(all.length);
    // 4 natural-class groups + 1 visual starter group + 1 literature case group = 6 groups
    expect(new Set(rows.map((r) => r.group)).size).toBe(6);
    // Clean menu preview for palatalization (never shows internal `kikʲi` test sample)
    const palatal = rows.find((r) => r.id === 'palatal');
    expect(palatal?.example).toBe('ki → kʲi');
  }
});

it('finds terms, natural-class rules, compact IPA samples, groups and DSL without erasing contrasts', () => {
  expect(filterRules(ruleChoices('zh-CN'), '词尾鼻音').map((r) => r.id)).toEqual(['nasal']);
  expect(filterRules(ruleChoices('en'), 'p a n').map((r) => r.id)).toContain('nasal');
  expect(filterRules(ruleChoices('en'), 'kʲ').map((r) => r.id)).toEqual(['palatal']);
  expect(filterRules(ruleChoices('zh-CN'), '格林').map((r) => r.id)).toEqual([
    'nc_voiceless_stop_spirantization',
  ]);
  expect(filterRules(ruleChoices('en'), 'p,t,k -> b,d,g').map((r) => r.id)).toEqual([
    'nc_intervocalic_stop_voicing',
  ]);
  expect(filterRules(ruleChoices('zh-CN'), '文献案例').length).toBe(extraPrimaries.length);
  expect(filterRules(ruleChoices('en'), 'zzzz')).toHaveLength(0);
});
