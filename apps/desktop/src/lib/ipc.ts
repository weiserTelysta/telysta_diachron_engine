import { invoke } from '@tauri-apps/api/core';
import { open, save } from '@tauri-apps/plugin-dialog';
import type { Diagnostic, EngineInfo, UiLocale } from './i18n';

export type ReferentKind = 'person' | 'place' | 'polity' | 'era' | 'artifact' | 'other';
export type BlockKind = 'paragraph' | 'gazetteer_row';

export interface Lexeme {
  id: string;
  citationSpelling: string;
  underlyingIpa: string | null;
  pos: string | null;
  retired: boolean;
  privateNote: string | null;
}

export interface Sense {
  id: string;
  lexemeId: string;
  glosses: Record<string, string>;
  register: string | null;
  retired: boolean;
}

export interface Referent {
  id: string;
  kind: ReferentKind;
  labels: Record<string, string>;
  privateNote: string | null;
}

export interface Document {
  id: string;
  titles: Record<string, string>;
  defaultLang: string;
}

export interface DocumentBlock {
  id: string;
  documentId: string;
  position: number;
  kind: BlockKind;
  rawText: string;
  langTag: string;
}

export interface Occurrence {
  id: string;
  blockId: string;
  surface: string;
  spellingConfirmed: boolean;
  lexemeId: string | null;
  senseId: string | null;
  referentId: string | null;
  needsReview: boolean;
}

export interface WorkingDraft {
  key: string;
  content: string;
  updatedAtSeq: number;
}

export interface PublishedEdition {
  id: string;
  label: string;
  pinnedRevision: string;
  snapshotJson: string;
}

export interface ProjectSummary {
  projectId: string;
  name: string;
  defaultLang: string;
  currentRevision: string;
  lexemeCount: number;
  senseCount: number;
  referentCount: number;
  documentCount: number;
  blockCount: number;
  occurrenceCount: number;
  editionCount: number;
}

export interface ProjectSnapshot {
  projectId: string;
  name: string;
  defaultLang: string;
  currentRevision: string;
  lexemes: Lexeme[];
  senses: Sense[];
  referents: Referent[];
  documents: Document[];
  blocks: DocumentBlock[];
  occurrences: Occurrence[];
  drafts: WorkingDraft[];
  editions: PublishedEdition[];
}

export type Mutation =
  | { op: 'upsert_lexeme'; data: Lexeme }
  | { op: 'upsert_sense'; data: Sense }
  | { op: 'upsert_referent'; data: Referent }
  | { op: 'upsert_document'; data: Document }
  | { op: 'upsert_block'; data: DocumentBlock }
  | { op: 'upsert_occurrence'; data: Occurrence };

export interface CommitRequest {
  operationId: string;
  expectedRevision: string;
  summary: string;
  mutations: Mutation[];
}

export interface CommitReceipt {
  operationId: string;
  revisionId: string;
  replayed: boolean;
}

export type CorrespondenceKind =
  | 'preserved'
  | 'replaced'
  | 'deleted'
  | 'epenthetic'
  | 'coalesced'
  | 'duplicated';

export type NonMatchReason =
  | 'no_target_segment'
  | 'context_unsatisfied'
  | 'skipped_by_historical_anchor'
  | 'skipped_by_rule_exception'
  | 'paused_by_broken_draft'
  | 'paused_by_conflicting_input_override';

export interface StepCorrespondence {
  kind: CorrespondenceKind;
  inputPositions: number[];
  outputPositions: number[];
  inputSegments: string[];
  outputSegments: string[];
}

export interface StepResult {
  ruleId: string;
  eventId: string;
  input: string[];
  output: string[];
  changedInputIndices: number[];
  correspondences: StepCorrespondence[];
  nonMatchReason: NonMatchReason | null;
}

export type FormValue =
  | { kind: 'spelling'; value: string }
  | { kind: 'pronunciation'; value: string[] };

export interface CanonCheckOutcome {
  constraintId: string;
  attribute: 'spelling' | 'pronunciation';
  status: 'pass' | 'deviation' | 'unknown';
  expected: FormValue;
  actual: FormValue | null;
}

export interface ApaEntryComparison {
  caseId: string;
  anchorKind: string;
  spelling: string;
  underlyingIpa: string[];
  formalAIpa: string[];
  tempBIpa: string[];
  changedIndicesA: number[];
  differsBetweenAAndB: boolean;
  stepA: StepResult | null;
}

export interface ApaSandboxReport {
  ruleSource: string;
  vowels: string[];
  pauseInTempB: boolean;
  entries: ApaEntryComparison[];
  cityCanonChecks: CanonCheckOutcome[];
  counterexamples: StepResult[];
}

export function generateId(prefix: string): string {
  const bytes = new Uint8Array(12);
  if (typeof crypto !== 'undefined' && typeof crypto.getRandomValues === 'function') {
    crypto.getRandomValues(bytes);
  } else {
    for (let i = 0; i < bytes.length; i += 1) {
      bytes[i] = Math.floor(Math.random() * 256);
    }
  }
  const hex = Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
  return `${prefix}_${hex}`;
}

export function isDiagnostic(err: unknown): err is Diagnostic {
  return (
    typeof err === 'object' &&
    err !== null &&
    'code' in err &&
    'severity' in err &&
    'params' in err
  );
}

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export async function pickSaveProjectPath(defaultName: string, title: string): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const chosen = await save({
    title,
    defaultPath: defaultName.endsWith('.telysta') ? defaultName : `${defaultName}.telysta`,
    filters: [{ name: 'Telysta Project', extensions: ['telysta'] }],
  });
  return typeof chosen === 'string' ? chosen : null;
}

export async function pickOpenProjectPath(title: string): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const chosen = await open({
    title,
    multiple: false,
    filters: [{ name: 'Telysta Project', extensions: ['telysta'] }],
  });
  return typeof chosen === 'string' ? chosen : null;
}

export const ipc = {
  engineInfo: () => invoke<EngineInfo>('engine_info'),
  createProject: (path: string, name: string, defaultLang: string) =>
    invoke<ProjectSnapshot>('create_project', { path, name, defaultLang }),
  seedApaDemo: (uiLocale: UiLocale) => invoke<ProjectSnapshot>('seed_apa_demo', { uiLocale }),
  openProject: (path: string) => invoke<ProjectSnapshot>('open_project', { path }),
  getSnapshot: () => invoke<ProjectSnapshot>('get_snapshot'),
  saveDraft: (key: string, content: string) =>
    invoke<WorkingDraft>('save_draft', { key, content }),
  commitOperation: (req: CommitRequest) => invoke<CommitReceipt>('commit_operation', { req }),
  undoFormal: () => invoke<string>('undo_formal'),
  redoFormal: () => invoke<string>('redo_formal'),
  publishEdition: (editionId: string, label: string) =>
    invoke<PublishedEdition>('publish_edition', { editionId, label }),
  exportBackup: (dest: string) => invoke<ProjectSummary>('export_backup', { dest }),
  closeProject: () => invoke<void>('close_project'),
  previewSoundChangeRule: (ruleSource: string, vowels: string[], sampleInputs: string[][]) =>
    invoke<StepResult[]>('preview_sound_change_rule', { ruleSource, vowels, sampleInputs }),
  evaluateApaSandbox: (
    ruleSource: string,
    vowels: string[],
    pauseInTempB: boolean,
    extraPronCanon: boolean,
  ) =>
    invoke<ApaSandboxReport>('evaluate_apa_sandbox', {
      ruleSource,
      vowels,
      pauseInTempB,
      extraPronCanon,
    }),
};
