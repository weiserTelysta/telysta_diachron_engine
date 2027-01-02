import { t, type UiLocale } from './i18n';
import { extraPrimaries } from './linked';
import { NATURAL_CLASS_RULES, type NaturalClassCategory } from './naturalClassRules';
import { buildDslFromVisual, RULE_PRESETS, type RulePreset } from './ruleBuilder';
import examples from './ruleExamples.json';

export type RuleChoiceTier = 'natural_class' | 'visual_starter' | 'literature_case';

export type RuleChoice = {
  id: string;
  name: string;
  group: string;
  tier: RuleChoiceTier;
  example: string;
  rule: string;
  usesVowelClass?: boolean;
  note?: string;
  preset?: RulePreset;
};

const NATURAL_GROUPS: Record<NaturalClassCategory, [string, string]> = {
  lenition_voicing: ['通用音变 · 弱化与清浊', 'General · Lenition & Voicing'],
  palatal_assimilation: ['通用音变 · 腭化与同化', 'General · Palatalization & Assimilation'],
  vowel_shifts: ['通用音变 · 元音演变', 'General · Vowel Shifts'],
  loss_debuccalization: ['通用音变 · 脱落与弱化', 'General · Loss & Weakening'],
};

// Clean human-readable menu preview overrides for internal counterexample samples
// (keeps `linkedPresets.json` test samples untouched while removing confusing `kikʲi` from dropdowns).
const LITERATURE_MENU_EXAMPLES: Record<string, string> = {
  palatal: 'ki → kʲi',
};

export function ruleChoices(locale: UiLocale): RuleChoice[] {
  const zh = locale === 'zh-CN';
  const copy = t(locale);

  const naturalEntries: RuleChoice[] = NATURAL_CLASS_RULES.map((nc) => ({
    id: nc.id,
    name: zh ? nc.nameZh : nc.nameEn,
    group: zh ? NATURAL_GROUPS[nc.category][0] : NATURAL_GROUPS[nc.category][1],
    tier: 'natural_class',
    example: nc.example,
    rule: nc.rule,
    usesVowelClass: nc.usesVowelClass,
    note: zh ? nc.noteZh : nc.noteEn,
  }));

  const starterGroup = zh ? '单音入门 · 可视微调' : 'Single-Segment · Visual Starter';
  const starterEntries: RuleChoice[] = RULE_PRESETS.map((preset) => {
    const { input, output } = examples[preset.id];
    const rule = buildDslFromVisual(preset.config);
    return {
      id: preset.id,
      name: copy.presets[preset.id].split(' · ')[0],
      group: starterGroup,
      tier: 'visual_starter',
      example: [input, output].map((s) => s.replaceAll(' ', '')).join(' → '),
      rule,
      usesVowelClass: preset.config.leftKind === 'vowel' || preset.config.rightKind === 'vowel',
      preset,
    };
  });

  const litGroup = zh ? '文献案例 · 伴随试演模板' : 'Literature Cases · Companion Trials';
  const literatureEntries: RuleChoice[] = extraPrimaries.map((extra) => ({
    id: extra.id,
    name: zh ? extra.zh : extra.en,
    group: litGroup,
    tier: 'literature_case',
    example:
      LITERATURE_MENU_EXAMPLES[extra.id] ??
      [extra.sample, extra.primary].map((s) => s.replaceAll(' ', '')).join(' → '),
    rule: extra.rule,
    note: zh ? `${extra.source} · ${extra.noteZh}` : `${extra.source} · ${extra.noteEn}`,
  }));

  return [...naturalEntries, ...starterEntries, ...literatureEntries];
}

export function filterRules(items: RuleChoice[], query: string) {
  const folded = (s: string) => s.normalize('NFC').replace(/\s+/g, '').toLowerCase();
  const q = folded(query);
  if (!q) return items;
  return items.filter((item) =>
    [item.group, item.name, item.example, item.rule, item.note ?? ''].some((part) =>
      folded(part).includes(q),
    ),
  );
}
