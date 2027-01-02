import { describe, expect, it } from 'vitest';
import { NATURAL_CLASS_RULES } from './naturalClassRules';

describe('UX04 · Natural-class diachronic sound-change catalog invariants', () => {
  it('has unique IDs, unique canonical DSL rules, and valid telysta-core arrow/context syntax', () => {
    const ids = new Set<string>();
    const rules = new Set<string>();

    for (const preset of NATURAL_CLASS_RULES) {
      expect(ids.has(preset.id)).toBe(false);
      ids.add(preset.id);

      const canonical = preset.rule.trim().replace(/\s+/g, ' ');
      expect(rules.has(canonical)).toBe(false);
      rules.add(canonical);

      // Must contain `->`, `/`, and `_` with non-empty LHS, RHS, left, and right contexts
      const [core, env] = canonical.split('/').map((s) => s.trim());
      expect(core).toBeTruthy();
      expect(env).toBeTruthy();
      const [lhs, rhs] = core.split('->').map((s) => s.trim());
      const [left, right] = env.split('_').map((s) => s.trim());
      expect(lhs).toBeTruthy();
      expect(rhs).toBeTruthy();
      expect(left).toBeTruthy();
      expect(right).toBeTruthy();

      // Parallel mappings must have matching arity or many-to-one (rhs has 1 target)
      const lhsAlts = lhs.split(',').map((s) => s.trim());
      const rhsAlts = rhs.split(',').map((s) => s.trim());
      expect(rhsAlts.length === 1 || rhsAlts.length === lhsAlts.length).toBe(true);

      // `usesVowelClass` must accurately match presence of `V` in env
      const envUsesV = left === 'V' || right === 'V';
      expect(preset.usesVowelClass).toBe(envUsesV);
    }

    expect(NATURAL_CLASS_RULES.length).toBeGreaterThanOrEqual(15);
  });
});
