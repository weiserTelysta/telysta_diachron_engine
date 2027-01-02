import { t, type UiLocale } from './i18n';
import { extraPrimaries } from './linked';
import { buildDslFromVisual, RULE_PRESETS, type RulePreset } from './ruleBuilder';
import examples from './ruleExamples.json';

export type RuleChoice = {
  id: string;
  name: string;
  group: string;
  example: string;
  rule: string;
  preset?: RulePreset;
};

const categories = [
  ['辅音变化', 'Consonants', ['intervocalic_voicing','intervocalic_lenition','final_devoicing','nasal_assimilation','palatal','velar_palatalization']],
  ['元音与滑音', 'Vowels and glides', ['diphthong_coalescence','hiatus_glide','final_lengthening','yod']],
  ['音段脱落', 'Segment loss', ['final_stop_loss','final_apocope','nasal','length','opening','coda']],
  ['辅音群', 'Clusters', ['vowel','aspiration']],
  ['调音与发声', 'Articulation and phonation', ['click','backing','register']],
] as const;

export function ruleChoices(locale: UiLocale): RuleChoice[] {
  const zh = locale === 'zh-CN';
  const copy = t(locale);
  return categories.flatMap(([cn, en, ids]) => ids.map(id => {
    const group = zh ? cn : en;
    const preset = RULE_PRESETS.find(p => p.id === id);
    if (preset) {
      const { input, output } = examples[preset.id];
      return {
        id, group, preset, rule: buildDslFromVisual(preset.config),
        name: copy.presets[preset.id].split(' · ')[0],
        example: [input, output].map(s => s.replaceAll(' ', '')).join(' → '),
      };
    }
    const extra = extraPrimaries.find(p => p.id === id);
    if (!extra) throw new Error(`Missing sound change ${id}`);
    return {
      id, group, rule: extra.rule, name: zh ? extra.zh : extra.en,
      example: [extra.sample, extra.primary].map(s => s.replaceAll(' ', '')).join(' → '),
    };
  }));
}

export function filterRules(items: RuleChoice[], query: string) {
  const folded = (s: string) => s.normalize('NFC').replace(/\s+/g, '').toLowerCase();
  const q = folded(query);
  return !q ? items : items.filter(item =>
    [item.group, item.name, item.example, item.rule].some(part => folded(part).includes(q)));
}
