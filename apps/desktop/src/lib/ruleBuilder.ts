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
  id:
    | 'intervocalic_voicing'
    | 'velar_palatalization'
    | 'intervocalic_lenition'
    | 'final_devoicing'
    | 'final_stop_loss'
    | 'final_apocope'
    | 'diphthong_coalescence'
    | 'hiatus_glide'
    | 'nasal_assimilation'
    | 'final_lengthening';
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
    id: 'velar_palatalization',
    config: {
      action: 'replace',
      target: 'k',
      replacement: 't͡ʃ',
      leftKind: 'any',
      leftLiteral: '',
      rightKind: 'literal',
      rightLiteral: 'i',
      vowels: ['a', 'e', 'i', 'o', 'u'],
    },
  },
  {
    id: 'intervocalic_lenition',
    config: {
      action: 'replace',
      target: 'b',
      replacement: 'v',
      leftKind: 'vowel',
      leftLiteral: '',
      rightKind: 'vowel',
      rightLiteral: '',
      vowels: ['a', 'e', 'i', 'o', 'u'],
    },
  },
  {
    id: 'final_devoicing',
    config: {
      action: 'replace',
      target: 'd',
      replacement: 't',
      leftKind: 'any',
      leftLiteral: '',
      rightKind: 'word_end',
      rightLiteral: '',
      vowels: ['a', 'e', 'i', 'o', 'u'],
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
    id: 'final_apocope',
    config: {
      action: 'delete',
      target: 'i',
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
    id: 'nasal_assimilation',
    config: {
      action: 'replace',
      target: 'n',
      replacement: 'm',
      leftKind: 'any',
      leftLiteral: '',
      rightKind: 'literal',
      rightLiteral: 'p',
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

export type VisualFieldError =
  | 'missing_target'
  | 'missing_replacement'
  | 'missing_left_literal'
  | 'missing_right_literal';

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
      // U01: NEVER substitute '*' when the author explicitly cleared a literal context box!
      return literal.trim();
  }
}

/**
 * Validate required visual fields BEFORE staging or adoption (`U01`).
 * Empty required boxes remain empty instead of silently filling defaults (`p`, `b`, `j`, `*`).
 */
export function validateVisualConfig(cfg: VisualRuleConfig): VisualFieldError[] {
  const errors: VisualFieldError[] = [];
  if (cfg.action !== 'insert' && !cfg.target.trim()) {
    errors.push('missing_target');
  }
  if (cfg.action !== 'delete' && !cfg.replacement.trim()) {
    errors.push('missing_replacement');
  }
  if (cfg.leftKind === 'literal' && !cfg.leftLiteral.trim()) {
    errors.push('missing_left_literal');
  }
  if (cfg.rightKind === 'literal' && !cfg.rightLiteral.trim()) {
    errors.push('missing_right_literal');
  }
  return errors;
}

export function buildDslFromVisual(cfg: VisualRuleConfig): string {
  const cleanTarget = cfg.target.trim();
  const cleanReplacement = cfg.replacement.trim();
  let lhs = cleanTarget;
  let rhs = cleanReplacement;

  if (cfg.action === 'delete') {
    rhs = '0';
  } else if (cfg.action === 'insert') {
    lhs = '0';
  }

  const left = formatContext(cfg.leftKind, cfg.leftLiteral);
  const right = formatContext(cfg.rightKind, cfg.rightLiteral);
  return `${lhs} -> ${rhs} / ${left} _ ${right}`;
}

/**
 * Insert an IPA segment at the tracked cursor/selection range (`U10`), preserving clean
 * single-space token separation and returning the exact post-insert cursor offset.
 */
export function insertSegmentAtSelection(
  current: string,
  segment: string,
  selStart: number | null,
  selEnd: number | null,
): { value: string; nextCursor: number } {
  const start = selStart === null ? current.length : Math.max(0, Math.min(selStart, current.length));
  const end = selEnd === null ? start : Math.max(start, Math.min(selEnd, current.length));
  const before = current.slice(0, start);
  const after = current.slice(end);
  const needSpaceBefore = before.length > 0 && !/\s$/.test(before);
  const needSpaceAfter = after.length > 0 && !/^\s/.test(after);
  const prefix = needSpaceBefore ? `${before} ` : before;
  const inserted = `${prefix}${segment}`;
  const value = needSpaceAfter ? `${inserted} ${after}` : `${inserted}${after}`;
  return { value, nextCursor: inserted.length };
}

export interface DebouncedEvalScheduler {
  schedule: (fn: () => void) => void;
  cancel: () => void;
}

/**
 * Debounced evaluator scheduler (`P02`): collapses rapid typing bursts into at most one trailing
 * full-project evaluation and cleanly cancels pending work on unmount or project switch.
 */
export function createDebouncedEvalScheduler(delayMs = 150): DebouncedEvalScheduler {
  let timer: ReturnType<typeof setTimeout> | null = null;
  return {
    schedule(fn: () => void) {
      if (timer !== null) {
        clearTimeout(timer);
      }
      timer = setTimeout(() => {
        timer = null;
        fn();
      }, delayMs);
    },
    cancel() {
      if (timer !== null) {
        clearTimeout(timer);
        timer = null;
      }
    },
  };
}

export function tokenizeIpaWord(raw: string): string[] {
  const trimmed = raw.trim();
  if (!trimmed) return [];
  if (trimmed.includes(' ')) {
    return trimmed.split(/\s+/).filter(Boolean);
  }
  return Array.from(trimmed);
}

export interface VisualParseResult {
  config: VisualRuleConfig;
  exactVisual: boolean;
  /** True when raw DSL uses non-visual / parallel / malformed syntax that MUST lock simple visual controls (`U02`). */
  visualModeLocked: boolean;
  limitation: 'parallel_or_class_syntax' | 'incomplete_or_custom_syntax' | null;
  matchedPresetId: RulePreset['id'] | null;
}

function normalizeWhitespace(s: string): string {
  return s.trim().replace(/\s+/g, ' ');
}

function normalizeDslForCompare(dsl: string): string {
  const trimmed = dsl.trim();
  const slashIdx = trimmed.indexOf('/');
  if (slashIdx < 0) return normalizeWhitespace(trimmed);
  const core = trimmed.slice(0, slashIdx);
  const env = trimmed.slice(slashIdx + 1);
  const arrowIdx = core.indexOf('->');
  const underIdx = env.indexOf('_');
  if (arrowIdx < 0 || underIdx < 0) return normalizeWhitespace(trimmed);
  let lhs = normalizeWhitespace(core.slice(0, arrowIdx));
  let rhs = normalizeWhitespace(core.slice(arrowIdx + 2));
  if (lhs === '∅') lhs = '0';
  if (rhs === '∅') rhs = '0';
  const left = normalizeWhitespace(env.slice(0, underIdx)) || '*';
  const right = normalizeWhitespace(env.slice(underIdx + 1)) || '*';
  return `${lhs} -> ${rhs} / ${left} _ ${right}`;
}

function parseContextSide(
  raw: string,
  side: 'left' | 'right',
): { kind: ContextKind; literal: string } | null {
  const t = raw.trim();
  if (!t || t === '*') return { kind: 'any', literal: '' };
  if (t.includes(',') || /\s/.test(t)) return null;
  if (t === '#') {
    return { kind: side === 'left' ? 'word_start' : 'word_end', literal: '' };
  }
  if (t === 'V') return { kind: 'vowel', literal: '' };
  return { kind: 'literal', literal: t };
}

/**
 * Lossless visual roundtrip parser (`3B02`).
 *
 * ONLY returns `exactVisual: true` when re-encoding the parsed `VisualRuleConfig` via
 * `buildDslFromVisual` produces a canonical string identical to `dsl`. Parallel natural-class
 * rules (`p,t,k -> b,d,g / V _ V`), comma contexts (`* _ i,e`), and incomplete drafts ALWAYS
 * return `exactVisual: false` so raw DSL text is preserved verbatim without silent clobbering.
 */
export function parseVisualFromDsl(dsl: string, vowels: string[]): VisualParseResult {
  const fallback: VisualRuleConfig = {
    ...RULE_PRESETS[0].config,
    vowels: [...vowels],
  };
  const trimmed = dsl.trim();
  if (!trimmed) {
    return {
      config: fallback,
      exactVisual: false,
      visualModeLocked: true,
      limitation: 'incomplete_or_custom_syntax',
      matchedPresetId: null,
    };
  }
  if (trimmed.includes(',')) {
    return {
      config: fallback,
      exactVisual: false,
      visualModeLocked: true,
      limitation: 'parallel_or_class_syntax',
      matchedPresetId: null,
    };
  }

  const slashParts = trimmed.split('/');
  if (slashParts.length !== 2) {
    return {
      config: fallback,
      exactVisual: false,
      visualModeLocked: true,
      limitation: 'incomplete_or_custom_syntax',
      matchedPresetId: null,
    };
  }
  const arrowParts = slashParts[0].split('->');
  const envParts = slashParts[1].split('_');
  if (arrowParts.length !== 2 || envParts.length !== 2) {
    return {
      config: fallback,
      exactVisual: false,
      visualModeLocked: true,
      limitation: 'incomplete_or_custom_syntax',
      matchedPresetId: null,
    };
  }

  const lhs = normalizeWhitespace(arrowParts[0]);
  const rhs = normalizeWhitespace(arrowParts[1]);
  const leftParsed = parseContextSide(envParts[0], 'left');
  const rightParsed = parseContextSide(envParts[1], 'right');
  if (!leftParsed || !rightParsed) {
    return {
      config: fallback,
      exactVisual: false,
      visualModeLocked: true,
      limitation: 'incomplete_or_custom_syntax',
      matchedPresetId: null,
    };
  }

  if (!lhs || !rhs) {
    const partialAction: RuleAction =
      lhs === '0' || lhs === '∅' ? 'insert' : rhs === '0' || rhs === '∅' ? 'delete' : 'replace';
    return {
      config: {
        action: partialAction,
        target: partialAction === 'insert' ? '' : lhs,
        replacement: partialAction === 'delete' ? '' : rhs,
        leftKind: leftParsed.kind,
        leftLiteral: leftParsed.literal,
        rightKind: rightParsed.kind,
        rightLiteral: rightParsed.literal,
        vowels: [...vowels],
      },
      exactVisual: false,
      visualModeLocked: false,
      limitation: 'incomplete_or_custom_syntax',
      matchedPresetId: null,
    };
  }

  const lhsTokens = lhs.split(' ').filter(Boolean);
  const rhsTokens = rhs.split(' ').filter(Boolean);
  let action: RuleAction = 'replace';
  let target = lhs;
  let replacement = rhs;

  if (lhs === '0' || lhs === '∅') {
    if (rhs === '0' || rhs === '∅') {
      return {
        config: fallback,
        exactVisual: false,
        visualModeLocked: true,
        limitation: 'incomplete_or_custom_syntax',
        matchedPresetId: null,
      };
    }
    action = 'insert';
    target = '';
    replacement = rhs;
  } else if (rhs === '0' || rhs === '∅') {
    action = 'delete';
    target = lhs;
    replacement = '';
  } else if (lhsTokens.length > 1 && rhsTokens.length === 1) {
    action = 'coalesce';
  } else if (lhsTokens.length === 1 && rhsTokens.length === 2 && rhsTokens[0] === lhsTokens[0] && rhsTokens[1] === lhsTokens[0]) {
    action = 'duplicate';
  }

  const parsedConfig: VisualRuleConfig = {
    action,
    target,
    replacement,
    leftKind: leftParsed.kind,
    leftLiteral: leftParsed.literal,
    rightKind: rightParsed.kind,
    rightLiteral: rightParsed.literal,
    vowels: [...vowels],
  };

  // Strict lossless roundtrip proof: never claim exact visual match unless re-encoding matches!
  const rebuilt = buildDslFromVisual(parsedConfig);
  if (normalizeDslForCompare(rebuilt) !== normalizeDslForCompare(trimmed)) {
    return {
      config: fallback,
      exactVisual: false,
      visualModeLocked: true,
      limitation: 'incomplete_or_custom_syntax',
      matchedPresetId: null,
    };
  }

  const matchedPreset =
    RULE_PRESETS.find(
      (p) =>
        normalizeDslForCompare(buildDslFromVisual(p.config)) === normalizeDslForCompare(trimmed) &&
        canonicalVowelsKey(p.config.vowels) === canonicalVowelsKey(vowels),
    )?.id ?? null;

  return {
    config: parsedConfig,
    exactVisual: true,
    visualModeLocked: false,
    limitation: null,
    matchedPresetId: matchedPreset,
  };
}

export function canonicalVowelsKey(vowels: string[]): string {
  return Array.from(new Set(vowels.map((v) => v.trim()).filter(Boolean)))
    .sort()
    .join(',');
}

/**
 * Checks whether the current live editor draft matches a persisted Candidate B (`3B02`/`3B08`).
 * Used to detect divergence immediately when rule text, vowel class V, or pause state changes.
 */
export function isDraftAlignedWithCandidate(
  draft: { ruleSource: string; vowels: string[]; paused: boolean },
  candidate: { ruleSource: string; vowels: string[]; paused: boolean } | null | undefined,
): boolean {
  if (!candidate) return false;
  return (
    draft.ruleSource.trim() === candidate.ruleSource.trim() &&
    draft.paused === candidate.paused &&
    canonicalVowelsKey(draft.vowels) === canonicalVowelsKey(candidate.vowels)
  );
}

/**
 * Human-first summary of a sound-change rule + explicit active vowel class `V` (`3B02`/`3B08`).
 */
export function describeRulePlain(
  locale: 'zh-CN' | 'en',
  ruleSource: string,
  vowels: string[],
  paused: boolean,
): string {
  const cleanVowels = Array.from(new Set(vowels.map((v) => v.trim()).filter(Boolean)));
  const usesV = /\/\s*[^_]*\bV\b|_\s*[^/]*\bV\b/.test(ruleSource);
  const vSuffix = usesV
    ? locale === 'zh-CN'
      ? `（元音类 V = ${cleanVowels.length > 0 ? cleanVowels.join(', ') : '空'}）`
      : ` (V = ${cleanVowels.length > 0 ? cleanVowels.join(', ') : 'empty'})`
    : '';
  const pausePrefix = paused ? (locale === 'zh-CN' ? '【已暂停】' : '[Paused] ') : '';

  const parsed = parseVisualFromDsl(ruleSource, cleanVowels);
  if (!parsed.exactVisual) {
    return `${pausePrefix}${ruleSource.trim() || '—'}${vSuffix}`;
  }
  const c = parsed.config;
  const envDesc = (() => {
    if (c.leftKind === 'vowel' && c.rightKind === 'vowel') {
      return locale === 'zh-CN' ? '在元音之间' : 'between vowels';
    }
    if (c.leftKind === 'any' && c.rightKind === 'word_end') {
      return locale === 'zh-CN' ? '在词尾' : 'word-finally';
    }
    if (c.leftKind === 'word_start' && c.rightKind === 'any') {
      return locale === 'zh-CN' ? '在词首' : 'word-initially';
    }
    if (c.leftKind === 'any' && c.rightKind === 'any') {
      return locale === 'zh-CN' ? '无条件' : 'unconditionally';
    }
    const leftTxt =
      c.leftKind === 'any'
        ? '*'
        : c.leftKind === 'word_start'
          ? '#'
          : c.leftKind === 'vowel'
            ? 'V'
            : c.leftLiteral;
    const rightTxt =
      c.rightKind === 'any'
        ? '*'
        : c.rightKind === 'word_end'
          ? '#'
          : c.rightKind === 'vowel'
            ? 'V'
            : c.rightLiteral;
    return locale === 'zh-CN' ? `在 ${leftTxt} _ ${rightTxt} 环境下` : `in ${leftTxt} _ ${rightTxt}`;
  })();

  if (c.action === 'delete') {
    return locale === 'zh-CN'
      ? `${pausePrefix}${envDesc}删除 /${c.target}/${vSuffix}`
      : `${pausePrefix}Delete /${c.target}/ ${envDesc}${vSuffix}`;
  }
  if (c.action === 'insert') {
    return locale === 'zh-CN'
      ? `${pausePrefix}${envDesc}插入 /${c.replacement}/${vSuffix}`
      : `${pausePrefix}Insert /${c.replacement}/ ${envDesc}${vSuffix}`;
  }
  return locale === 'zh-CN'
    ? `${pausePrefix}${envDesc}将 /${c.target}/ 变为 /${c.replacement}/${vSuffix}`
    : `${pausePrefix}Change /${c.target}/ to /${c.replacement}/ ${envDesc}${vSuffix}`;
}

export interface CanonAckBinding {
  reportId: string;
  acknowledgedIds: string[];
}

export interface AdoptEligibilityInput {
  currentRevision: string;
  draft: { ruleSource: string; vowels: string[]; paused: boolean };
  tempCandidate: {
    id: string;
    digest: string;
    baseRevision: string;
    ruleSource: string;
    vowels: string[];
    paused: boolean;
  } | null;
  evalLoading: boolean;
  ruleError: string | null;
  canonAck?: CanonAckBinding | null;
  report: {
    evaluatedFormalRevision?: string | null;
    evaluatedCandidateId?: string | null;
    evaluatedCandidateDigest?: string | null;
    reportId?: string | null;
    formalAError: string | null;
    candidateBError: string | null;
    homophonyBaselineIncomplete?: boolean;
    evalErrorCount: number;
    needsAnchorReviewCount?: number;
    canonDeviationCount?: number;
    canonUnknownCount?: number;
    canonChecks?: { constraintId: string; status: 'pass' | 'deviation' | 'unknown' }[];
    canonDetails?: { constraintId: string; status: 'pass' | 'deviation' | 'unknown' }[];
    v3AdoptionPlan?: { kind: string; reason?: string } | null;
  } | null;
}

export type AdoptBlockReason =
  | 'no_candidate'
  | 'draft_diverged'
  | 'computing'
  | 'rule_error'
  | 'no_report'
  | 'v3_trial_only'
  | 'stale_revision'
  | 'candidate_mismatch'
  | 'needs_anchor_review'
  | 'eval_incomplete'
  | 'canon_ack_required';

/**
 * Extract sorted unique Canon constraint IDs that require explicit report-bound acknowledgment
 * (`deviation` or `unknown`) before adopting a candidate (`3BR07`, `R07`, `C22`, `C23`).
 */
export function collectRequiredCanonAckIds(
  report: AdoptEligibilityInput['report'],
): string[] {
  if (!report) return [];
  const source =
    report.canonDetails && report.canonDetails.length > 0
      ? report.canonDetails
      : (report.canonChecks ?? []);
  const ids = new Set<string>();
  for (const item of source) {
    if (item.status === 'deviation' || item.status === 'unknown') {
      ids.add(item.constraintId);
    }
  }
  return Array.from(ids).sort();
}

/**
 * Verify that an author acknowledgment strictly binds to the CURRENT `report.reportId`
 * and covers every required `deviation`/`unknown` Canon constraint ID.
 * A boolean checkbox from an earlier report NEVER carries over to a different `reportId`!
 */
export function isCanonAckSatisfied(
  report: AdoptEligibilityInput['report'],
  canonAck: CanonAckBinding | null | undefined,
): boolean {
  const required = collectRequiredCanonAckIds(report);
  const countRequired =
    (report?.canonDeviationCount ?? 0) + (report?.canonUnknownCount ?? 0);
  if (required.length === 0 && countRequired === 0) {
    return true;
  }
  if (!report?.reportId || !canonAck || canonAck.reportId !== report.reportId) {
    return false;
  }
  const ackSet = new Set(canonAck.acknowledgedIds);
  if (required.length === 0) {
    return ackSet.size > 0;
  }
  return required.every((id) => ackSet.has(id));
}

/**
 * Two-axis adoption guard (`3B08`, `3B09`, `3BR01`, `3BR02`, `3BR07`):
 * - Strictly blocks on divergence, stale revision, mismatched candidate identity/digest,
 *   in-flight evaluation, rule/eval errors, broken bilateral anchors (`needsAnchorReviewCount > 0`),
 *   v3 single-step-trial-only chains, or unacknowledged Canon Deviation/Unknown constraints.
 * - NEVER blocks on intentional `missingIpaCount > 0` or watched-only alerts.
 */
export function evaluateAdoptEligibility(
  input: AdoptEligibilityInput,
): { allowed: boolean; reason: AdoptBlockReason | null } {
  const { currentRevision, draft, tempCandidate, evalLoading, ruleError, report, canonAck } = input;
  if (!tempCandidate) return { allowed: false, reason: 'no_candidate' };
  if (!isDraftAlignedWithCandidate(draft, tempCandidate)) {
    return { allowed: false, reason: 'draft_diverged' };
  }
  if (evalLoading) return { allowed: false, reason: 'computing' };
  if (ruleError) return { allowed: false, reason: 'rule_error' };
  if (!report) return { allowed: false, reason: 'no_report' };
  if (report.v3AdoptionPlan?.kind === 'single_step_trial_only') {
    return { allowed: false, reason: 'v3_trial_only' };
  }
  if (
    tempCandidate.baseRevision !== currentRevision ||
    report.evaluatedFormalRevision !== currentRevision
  ) {
    return { allowed: false, reason: 'stale_revision' };
  }
  if (
    report.evaluatedCandidateId !== tempCandidate.id ||
    report.evaluatedCandidateDigest !== tempCandidate.digest ||
    !report.reportId ||
    !report.reportId.trim()
  ) {
    return { allowed: false, reason: 'candidate_mismatch' };
  }
  if ((report.needsAnchorReviewCount ?? 0) > 0) {
    return { allowed: false, reason: 'needs_anchor_review' };
  }
  if (
    report.formalAError ||
    report.candidateBError ||
    report.evalErrorCount > 0 ||
    report.homophonyBaselineIncomplete
  ) {
    return { allowed: false, reason: 'eval_incomplete' };
  }
  if (!isCanonAckSatisfied(report, canonAck)) {
    return { allowed: false, reason: 'canon_ack_required' };
  }
  return { allowed: true, reason: null };
}
