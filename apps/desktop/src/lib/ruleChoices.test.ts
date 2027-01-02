import { expect, it } from 'vitest';
import { ruleChoices, filterRules } from './ruleChoices';
import { extraPrimaries } from './linked';
import { RULE_PRESETS } from './ruleBuilder';

it('offers every ordinary and additional rule exactly once in both locales', () => {
  const all = [...RULE_PRESETS, ...extraPrimaries].map(p => p.id).sort();
  for (const locale of ['en','zh-CN'] as const) {
    const rows = ruleChoices(locale);
    expect(rows.map(r => r.id).sort()).toEqual(all);
    expect(new Set(rows.map(r => r.rule)).size).toBe(all.length);
    expect(new Set(rows.map(r => r.group)).size).toBe(5);
  }
});

it('finds terms, compact IPA samples, groups and DSL without erasing contrasts', () => {
  expect(filterRules(ruleChoices('zh-CN'), '词尾鼻音').map(r => r.id)).toEqual(['nasal']);
  expect(filterRules(ruleChoices('en'), 'P A N').map(r => r.id)).toContain('nasal');
  expect(filterRules(ruleChoices('en'), 'kʲ').map(r => r.id)).toEqual(['palatal']);
  expect(filterRules(ruleChoices('zh-CN'), '辅音群')).toHaveLength(2);
  expect(filterRules(ruleChoices('en'), '-> b')).toHaveLength(1);
  expect(filterRules(ruleChoices('en'), 'zzzz')).toHaveLength(0);
});
