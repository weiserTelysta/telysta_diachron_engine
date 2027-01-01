import type { DocumentBlock, Lexeme, Occurrence, PersistedRuleConfig, Sense } from './ipc';

export type FrozenPronStatus =
  | 'derived'
  | 'underlying_only'
  | 'missing_ipa'
  | 'eval_error'
  | 'legacy_unavailable';

export interface ParsedEditionLexeme {
  id: string;
  citationSpelling: string;
  underlyingIpa: string | null;
  frozenFormalIpa: string | null;
  formalPronStatus: FrozenPronStatus;
  formalPronError: string | null;
  retired: boolean;
}

export interface ParsedEditionFolio {
  format: 'folio_v1' | 'legacy_snapshot';
  name: string;
  defaultLang: string;
  pinnedRevision: string;
  blocks: DocumentBlock[];
  occurrences: Occurrence[];
  lexemes: ParsedEditionLexeme[];
  senses: Sense[];
  stageRules: PersistedRuleConfig[];
}

interface RawFolioV1Lexeme extends Lexeme {
  frozenFormalIpa?: string | null;
  formalPronStatus?: 'derived' | 'underlying_only' | 'missing_ipa' | 'eval_error';
  formalPronError?: string | null;
}

/**
 * Dual-format read-only edition parser (`3B12` / `3B13`).
 *
 * - For `EditionFolioV1` (`folioVersion === 1`): reads `frozenFormalIpa` and `formalPronStatus`
 *   verbatim from the frozen payload without touching any live rules.
 * - For pre-3B legacy `ProjectSnapshot` editions: NEVER backfills formal pronunciations from
 *   live rules; explicitly marks every entry `'legacy_unavailable'` so the reader displays
 *   "此卷未保存固化时正式读音（旧格式）".
 */
export function parseEditionSnapshot(snapshotJson: string): ParsedEditionFolio | null {
  let raw: unknown;
  try {
    raw = JSON.parse(snapshotJson);
  } catch {
    return null;
  }
  if (!raw || typeof raw !== 'object') return null;
  const obj = raw as Record<string, unknown>;
  const name = typeof obj.name === 'string' ? obj.name : '';
  const defaultLang = typeof obj.defaultLang === 'string' ? obj.defaultLang : 'zh-CN';
  const blocks = Array.isArray(obj.blocks) ? (obj.blocks as DocumentBlock[]) : [];
  const occurrences = Array.isArray(obj.occurrences) ? (obj.occurrences as Occurrence[]) : [];
  const senses = Array.isArray(obj.senses) ? (obj.senses as Sense[]) : [];
  const stageRules = Array.isArray(obj.stageRules) ? (obj.stageRules as PersistedRuleConfig[]) : [];

  if (obj.folioVersion === 1) {
    const rawLexemes = Array.isArray(obj.lexemes) ? (obj.lexemes as RawFolioV1Lexeme[]) : [];
    return {
      format: 'folio_v1',
      name,
      defaultLang,
      pinnedRevision: typeof obj.pinnedRevision === 'string' ? obj.pinnedRevision : '',
      blocks,
      occurrences,
      senses,
      stageRules,
      lexemes: rawLexemes.map((lex) => ({
        id: lex.id,
        citationSpelling: lex.citationSpelling,
        underlyingIpa: lex.underlyingIpa ?? null,
        frozenFormalIpa: lex.frozenFormalIpa ?? null,
        formalPronStatus: lex.formalPronStatus ?? (lex.underlyingIpa ? 'underlying_only' : 'missing_ipa'),
        formalPronError: lex.formalPronError ?? null,
        retired: Boolean(lex.retired),
      })),
    };
  }

  // Legacy pre-3B ProjectSnapshot format: strictly read-only, never backfills with current rules!
  if (Array.isArray(obj.lexemes)) {
    const legacyLexemes = obj.lexemes as Lexeme[];
    return {
      format: 'legacy_snapshot',
      name,
      defaultLang,
      pinnedRevision: typeof obj.currentRevision === 'string' ? obj.currentRevision : '',
      blocks,
      occurrences,
      senses,
      stageRules,
      lexemes: legacyLexemes.map((lex) => ({
        id: lex.id,
        citationSpelling: lex.citationSpelling,
        underlyingIpa: lex.underlyingIpa ?? null,
        frozenFormalIpa: null,
        formalPronStatus: 'legacy_unavailable',
        formalPronError: null,
        retired: Boolean(lex.retired),
      })),
    };
  }

  return null;
}

/** Count legacy titles too. Persisted IDs may contain gaps or use an older naming scheme. */
export function nextEdition(editions: readonly { id: string; label: string }[]) {
  let highest = editions.length;
  for (const ed of editions) {
    for (const token of [/^ed_e(\d+)$/.exec(ed.id), /^E(\d+)(?!\d)/.exec(ed.label)]) {
      if (!token) continue;
      const n = Number(token[1]);
      if (Number.isSafeInteger(n) && n < Number.MAX_SAFE_INTEGER) highest = Math.max(highest, n);
    }
  }
  const n = highest + 1;
  return { id: `ed_e${n}`, label: `E${n}` };
}
