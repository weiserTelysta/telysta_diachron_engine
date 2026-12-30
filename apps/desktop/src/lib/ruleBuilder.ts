/**
 * Unidirectional visual rule builder state -> deterministic Telysta DSL string.
 * Everyday creators click presets, actions, environment selectors, and vowel checkboxes;
 * `telysta-core` remains the single source of truth for execution and validation.
 */

export type RuleAction = 'replace' | 'delete' | 'insert' | 'coalesce' | 'duplicate';
export type ContextKind = 'any' | 'word_start' | 'word_end' | 'vowel' | 'literal';

export interface VisualRuleConfig {
  action: RuleAction;
  target: string;
  replacement: string;
  leftKind: ContextKind;
  leftLiteral: string;
  rightKind: ContextKind;
  rightLiteral: string;
  vowels: string[];
}

export interface RulePreset {
  id: 'intervocalic_voicing' | 'final_stop_loss' | 'diphthong_coalescence' | 'hiatus_glide' | 'final_lengthening';
  config: VisualRuleConfig;
}

export const COMMON_VOWELS = ['a', 'e', 'i', 'o', 'u', 'ə', 'y', 'oː', 'eː'] as const;
export const COMMON_CONSONANTS = ['p', 'b', 't', 'd', 'k', 'g', 'f', 'v', 's', 'z', 'ʃ', 't͡ʃ', 'm', 'n', 'r', 'l', 'j', 'w'] as const;

export const RULE_PRESETS: RulePreset[] = [
  {
    id: 'intervocalic_voicing',
    config: {
      action: 'replace',
      target: 'p',
      replacement: 'b',
      leftKind: 'vowel',
      leftLiteral: '',
      rightKind: 'vowel',
      rightLiteral: '',
      vowels: ['a', 'u'],
    },
  },
  {
    id: 'final_stop_loss',
    config: {
      action: 'delete',
      target: 'p',
      replacement: '',
      leftKind: 'any',
      leftLiteral: '',
      rightKind: 'word_end',
      rightLiteral: '',
      vowels: ['a', 'e', 'i', 'o', 'u'],
    },
  },
  {
    id: 'diphthong_coalescence',
    config: {
      action: 'coalesce',
      target: 'a i',
      replacement: 'eː',
      leftKind: 'any',
      leftLiteral: '',
      rightKind: 'any',
      rightLiteral: '',
      vowels: ['a', 'e', 'i', 'o', 'u'],
    },
  },
  {
    id: 'hiatus_glide',
    config: {
      action: 'insert',
      target: '',
      replacement: 'j',
      leftKind: 'literal',
      leftLiteral: 'a',
      rightKind: 'literal',
      rightLiteral: 'i',
      vowels: ['a', 'e', 'i', 'o', 'u'],
    },
  },
  {
    id: 'final_lengthening',
    config: {
      action: 'duplicate',
      target: 'a',
      replacement: 'a a',
      leftKind: 'any',
      leftLiteral: '',
      rightKind: 'word_end',
      rightLiteral: '',
      vowels: ['a', 'e', 'i', 'o', 'u'],
    },
  },
];

function formatContext(kind: ContextKind, literal: string): string {
  switch (kind) {
    case 'any':
      return '*';
    case 'word_start':
    case 'word_end':
      return '#';
    case 'vowel':
      return 'V';
    case 'literal':
      return literal.trim() || '*';
  }
}

export function buildDslFromVisual(cfg: VisualRuleConfig): string {
  const cleanTarget = cfg.target.trim();
  const cleanReplacement = cfg.replacement.trim();
  let lhs = cleanTarget || 'p';
  let rhs = cleanReplacement || 'b';

  if (cfg.action === 'delete') {
    rhs = '0';
  } else if (cfg.action === 'insert') {
    lhs = '0';
    rhs = cleanReplacement || 'j';
  } else if (cfg.action === 'duplicate') {
    const unit = cleanTarget || 'a';
    lhs = unit;
    rhs = cleanReplacement || `${unit} ${unit}`;
  }

  const left = formatContext(cfg.leftKind, cfg.leftLiteral);
  const right = formatContext(cfg.rightKind, cfg.rightLiteral);
  return `${lhs} -> ${rhs} / ${left} _ ${right}`;
}

export function tokenizeIpaWord(raw: string): string[] {
  const trimmed = raw.trim();
  if (!trimmed) return [];
  if (trimmed.includes(' ')) {
    return trimmed.split(/\s+/).filter(Boolean);
  }
  return Array.from(trimmed);
}
