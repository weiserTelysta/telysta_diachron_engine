import type {
  CommitRequest,
  FormAttribute,
  Lexeme,
  Occurrence,
  PersistedCanonRule,
  Sense,
  WatchedPassage,
} from './ipc';

export const LEXEME_POS_OPTIONS = [
  'noun',
  'verb',
  'adj',
  'adv',
  'pron',
  'adp',
  'part',
  'propn',
] as const;

export type LexemePos = (typeof LEXEME_POS_OPTIONS)[number];

export interface LexemeEditValues {
  citationSpelling: string;
  underlyingIpa: string;
  pos: string;
  privateNote: string;
}

export interface SenseEditValues {
  zh: string;
  en: string;
  register: string;
  semanticNote: string;
}

export interface WatchDraftValues {
  label: string;
  watchSpelling: boolean;
  watchPronunciation: boolean;
  watchReferent: boolean;
}

export interface CanonDraftValues {
  attribute: FormAttribute;
  expectedText: string;
}

/**
 * Build an idempotent in-place lexeme edit commit request (`13A1` on `v3`).
 * Strictly preserves `lexeme.id` and `lexeme.retired`; never alters text occurrences or frozen editions.
 */
export function buildUpdateLexemeCommitRequest(args: {
  operationId: string;
  expectedRevision: string;
  existing: Lexeme;
  edits: LexemeEditValues;
}): CommitRequest | null {
  const spelling = args.edits.citationSpelling.trim();
  if (!spelling) return null;
  const ipa = args.edits.underlyingIpa.trim();
  const pos = args.edits.pos.trim();
  const privateNote = args.edits.privateNote.trim();

  return {
    operationId: args.operationId,
    expectedRevision: args.expectedRevision,
    summary: `edit lexeme ${spelling}`,
    mutations: [
      {
        op: 'upsert_lexeme',
        data: {
          id: args.existing.id,
          citationSpelling: spelling,
          underlyingIpa: ipa ? ipa : null,
          pos: pos ? pos : null,
          retired: args.existing.retired,
          privateNote: privateNote ? privateNote : null,
        },
      },
    ],
  };
}

/**
 * Build an idempotent in-place sense edit commit request (`13A1` on `v3`).
 * Strictly preserves `sense.id`, `sense.lexemeId`, `sense.retired`, and any additional BCP 47 glosses.
 */
export function buildUpdateSenseCommitRequest(args: {
  operationId: string;
  expectedRevision: string;
  existing: Sense;
  edits: SenseEditValues;
}): CommitRequest | null {
  const nextGlosses: Record<string, string> = {};
  for (const [lang, text] of Object.entries(args.existing.glosses)) {
    if (lang !== 'zh-CN' && lang !== 'en' && text.trim()) {
      nextGlosses[lang] = text;
    }
  }
  const zh = args.edits.zh.trim();
  const en = args.edits.en.trim();
  if (zh) nextGlosses['zh-CN'] = zh;
  if (en) nextGlosses.en = en;
  if (Object.keys(nextGlosses).length === 0) return null;

  const reg = args.edits.register.trim();
  const note = args.edits.semanticNote.trim();

  return {
    operationId: args.operationId,
    expectedRevision: args.expectedRevision,
    summary: `edit sense ${args.existing.id}`,
    mutations: [
      {
        op: 'upsert_sense',
        data: {
          id: args.existing.id,
          lexemeId: args.existing.lexemeId,
          glosses: nextGlosses,
          register: reg ? reg : null,
          semanticNote: note ? note : null,
          retired: args.existing.retired,
        },
      },
    ],
  };
}

/**
 * Build an idempotent WatchedPassage create/update commit request (`13A4` / `C23` on `v3`).
 * Requires at least one watched attribute and records observed baseline verbatim without fabricating IPA.
 */
export function buildUpsertWatchCommitRequest(args: {
  operationId: string;
  expectedRevision: string;
  occurrence: Occurrence;
  existingWatch?: WatchedPassage | null;
  newWatchId: string;
  values: WatchDraftValues;
  observedFormalPronunciation: string | null;
}): CommitRequest | null {
  const { watchSpelling, watchPronunciation, watchReferent } = args.values;
  if (!watchSpelling && !watchPronunciation && !watchReferent) {
    return null;
  }
  const label = args.values.label.trim() || args.occurrence.surface;
  const watchId = args.existingWatch?.id ?? args.newWatchId;

  return {
    operationId: args.operationId,
    expectedRevision: args.expectedRevision,
    summary: args.existingWatch ? `update watch ${label}` : `add watch ${label}`,
    mutations: [
      {
        op: 'upsert_watched_passage',
        data: {
          id: watchId,
          occurrenceId: args.occurrence.id,
          label,
          watchSpelling,
          watchPronunciation,
          watchReferent,
          baselineSpelling: args.occurrence.surface,
          baselinePronunciation: args.observedFormalPronunciation?.trim() || null,
          baselineReferentId: args.occurrence.referentId ?? null,
        },
      },
    ],
  };
}

export function buildDeleteWatchCommitRequest(args: {
  operationId: string;
  expectedRevision: string;
  watchId: string;
  label: string;
}): CommitRequest {
  return {
    operationId: args.operationId,
    expectedRevision: args.expectedRevision,
    summary: `remove watch ${args.label}`,
    mutations: [{ op: 'delete_watched_passage', data: { id: args.watchId } }],
  };
}

/**
 * Build an idempotent Canon constraint creation commit request (`C01` / `C22` on `v3`).
 * Spelling and pronunciation constraints remain strictly orthogonal and never rewrite prose.
 */
export function buildUpsertCanonCommitRequest(args: {
  operationId: string;
  expectedRevision: string;
  occurrenceId: string;
  newConstraintId: string;
  values: CanonDraftValues;
}): CommitRequest | null {
  const expectedText = args.values.expectedText.trim();
  if (!expectedText) return null;

  const rule: PersistedCanonRule = {
    id: args.newConstraintId,
    occurrenceId: args.occurrenceId,
    attribute: args.values.attribute,
    expectedText,
  };

  return {
    operationId: args.operationId,
    expectedRevision: args.expectedRevision,
    summary: `add ${rule.attribute} canon ${expectedText}`,
    mutations: [{ op: 'upsert_canon_rule', data: rule }],
  };
}

export function buildDeleteCanonCommitRequest(args: {
  operationId: string;
  expectedRevision: string;
  constraintId: string;
}): CommitRequest {
  return {
    operationId: args.operationId,
    expectedRevision: args.expectedRevision,
    summary: `remove canon ${args.constraintId}`,
    mutations: [{ op: 'delete_canon_rule', data: { id: args.constraintId } }],
  };
}
