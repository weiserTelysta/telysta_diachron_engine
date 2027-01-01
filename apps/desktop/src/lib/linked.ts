import { invoke } from '@tauri-apps/api/core';
import presets from './linkedPresets.json';
import ordinary from './ruleExamples.json';

export { presets };
export type Template = typeof presets[number];
export type Scope = 'event' | 'site';
export type Hit = {
  offset: number;
  outcome: 'skipped' | 'primary' | 'linked';
  primaryRoll: number;
  companionRoll: number | null;
};
export type Trace = { input: string; steps: { key: number; output: string; hits: Hit[] }[] };
export type Draft = {
  key: number;
  rule: string;
  chance: number | undefined;
  enabled: boolean;
  output: string;
  conditional: number | undefined;
};

export function newRound(key: number, template?: Template): Draft {
  return {
    key, rule: template?.rule ?? '', output: template?.output ?? '',
    chance: 100, enabled: false, conditional: 100,
  };
}

// Only attribute the exact illustration. Never attach a paper to a user's edits.
export function sourceFor(step: Draft) {
  return presets.find(p => p.rule === step.rule && p.output === step.output);
}

export const primaries = presets.filter((p, i) => presets.findIndex(q => q.rule === p.rule) === i);
export const extraPrimaries = primaries.filter(p => !Object.values(ordinary).some(ex => ex.rule === p.rule));

export function fromPrimary(rule: string): Draft {
  const normalized = rule.trim().replace(/\s+/g, ' ');
  return { ...newRound(1, primaries.find(p => p.rule === normalized)), rule: normalized };
}

export const companions = (rule: string) => presets.filter(p => p.rule === rule);

export function demoWords(rounds: Draft[]) {
  const forms = new Set<string>();
  for (const step of rounds) {
    const p = sourceFor(step);
    const sample = p?.sample ?? Object.values(ordinary).find(ex => ex.rule === step.rule)?.input;
    if (sample) forms.add(sample);
    // A first round dropping final n can feed or block a later d a rule.
    if (p?.id === 'nasal') forms.add('d a n');
  }
  if (forms.size) forms.add('k a');
  return [...forms].join('\n');
}

function isNatural(n: number | undefined, max: number): n is number {
  return n !== undefined && Number.isInteger(n) && n >= 0 && n <= max;
}

export function shares({ chance, enabled, conditional }: Draft) {
  const given = enabled ? conditional : 0;
  if (!isNatural(chance, 100) || !isNatural(given, 100)) return null;
  return {
    linked: chance * given / 100,
    primary: chance * (100 - given) / 100,
    skipped: 100 - chance,
  };
}

export function prepareTrial(
  scope: Scope, seed: number | undefined, samples: string, vowels: string[], drafts: Draft[],
) {
  const words = samples.split(/\r?\n/).map(s => s.trim()).filter(Boolean);
  if (!isNatural(seed, 0xffffffff)) return { problem: 'seed' } as const;
  if (words.length < 1 || words.length > 32) return { problem: 'words' } as const;
  for (const [i, step] of drafts.entries()) {
    if (!shares(step)) return { problem: 'chance', at: i + 1 } as const;
    if (!step.rule.trim() || (step.enabled && !step.output.trim())) {
      return { problem: 'blank', at: i + 1 } as const;
    }
  }
  return { request: {
    seed, scope, words, vowels: [...vowels],
    steps: drafts.map(d => ({
      key: d.key, rule: d.rule, chance: d.chance,
      companion: d.enabled ? { output: d.output, chance: d.conditional } : null,
    })),
  } } as const;
}

export function previewLinkedChanges(req: NonNullable<ReturnType<typeof prepareTrial>['request']>) {
  return invoke<Trace[]>('preview_linked_changes', { req });
}
