import { invoke } from '@tauri-apps/api/core';
import { open, save } from '@tauri-apps/plugin-dialog';
import type { Diagnostic, EngineInfo, UiLocale } from './i18n';

export type ReferentKind = 'person' | 'place' | 'polity' | 'era' | 'artifact' | 'other';
export type BlockKind = 'paragraph' | 'gazetteer_row';
export type FormAttribute = 'spelling' | 'pronunciation';
export type SegmentationMode = 'greedy_longest_first' | 'explicit_space_separated';
export type LexiconSearchMode = 'exact_literal' | 'gloss_contains' | 'phoneme_sequence';
export type RootGenerationStatus = 'completed' | 'space_exhausted' | 'budget_exhausted';

export interface CoreConcept {
  id: number;
  en: string;
  zh: string;
  pos: string;
}

export interface IpaReferenceEntry {
  symbol: string;
  category: string;
  groupZh: string;
  groupEn: string;
  hintZh: string;
  hintEn: string;
  defaultSpelling: string;
}

export interface PhonologyStylePreset {
  id: string;
  nameZh: string;
  nameEn: string;
  descZh: string;
  descEn: string;
  consonants: string[];
  vowels: string[];
  syllableTemplates: string[];
  forbiddenSequences: string[];
  orthographyMap: Record<string, string>;
}

export interface ReferenceCatalog {
  swadesh100: CoreConcept[];
  ipaCatalog: IpaReferenceEntry[];
  stylePresets: PhonologyStylePreset[];
}

export interface WeightedUnit {
  segments: string[];
  weight: number;
}

export interface WeightedTemplate {
  pattern: string;
  weight: number;
}

export interface WordShapeRecipeV2 {
  enabled: boolean;
  recipeVersion: number;
  label: string;
  onsets: WeightedUnit[];
  nuclei: WeightedUnit[];
  codas: WeightedUnit[];
  fixedSyllableSequence: string[];
  templates: WeightedTemplate[];
  lengthWeights: Record<string, number>;
  forbiddenSegmentSequences: string[][];
  forbiddenSpellingSubstrings: string[];
}

export interface PhonologyProfile {
  consonants: string[];
  vowels: string[];
  syllableTemplates: string[];
  forbiddenSequences: string[];
  forbidIdenticalAdjacent: boolean;
  orthographyMap: Record<string, string>;
  segmentationMode: SegmentationMode;
  wordShapeV2?: WordShapeRecipeV2 | null;
}

export interface RootGenerationRequest {
  seed: number;
  count: number;
  minSyllables: number;
  maxSyllables: number;
  maxAttempts: number;
}

export interface GeneratedRootCandidate {
  spelling: string;
  ipaSegments: string[];
  ipaSpaced: string;
  templateBoundaries?: string[][];
}

export interface RootGenerationReport {
  seed: number;
  requested: number;
  status: RootGenerationStatus;
  attemptsUsed: number;
  maxAttempts: number;
  estimatedMaxSpace: number | null;
  candidates: GeneratedRootCandidate[];
  recipeVersion?: number;
  lengthDistribution?: Record<string, number>;
  rejectionSummary?: Record<string, number>;
}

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
  semanticNote: string | null;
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
  charStart: number | null;
  charEnd: number | null;
  spellingConfirmed: boolean;
  lexemeId: string | null;
  senseId: string | null;
  referentId: string | null;
  needsReview: boolean;
}

export interface PersistedRuleConfig {
  id: string;
  label: string;
  ruleSource: string;
  vowels: string[];
  active: boolean;
}

export interface PersistedTempCandidate {
  id: string;
  label: string;
  baseRevision: string;
  ruleSource: string;
  vowels: string[];
  paused: boolean;
  digest: string;
}

export interface AdoptCandidateRequest {
  operationId: string;
  expectedRevision: string;
  candidateId: string;
  candidateDigest: string;
  reviewedReportId?: string | null;
  acknowledgedCanonIds?: string[];
}

export interface PersistedCanonRule {
  id: string;
  occurrenceId: string;
  attribute: FormAttribute;
  expectedText: string;
}

export interface WatchedPassage {
  id: string;
  occurrenceId: string;
  label: string;
  watchSpelling: boolean;
  watchPronunciation: boolean;
  watchReferent: boolean;
  baselineSpelling: string;
  baselinePronunciation: string | null;
  baselineReferentId: string | null;
}

export interface WatchedPassageEval {
  watchId: string;
  occurrenceId: string;
  label: string;
  watchSpelling: boolean;
  watchPronunciation: boolean;
  watchReferent: boolean;
  missingOccurrence?: boolean;
  needsReview: boolean;
  currentSpelling: string;
  formalAPronunciation: string | null;
  tempBPronunciation: string | null;
  formalAEvalError?: string | null;
  tempBEvalError?: string | null;
  currentReferentId: string | null;
  spellingChanged: boolean;
  pronunciationChangedVsBaseline: boolean;
  pronunciationDiffersAVsB: boolean;
  referentChanged: boolean;
  anyWatchedAlert: boolean;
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
  sessionToken?: number;
  name: string;
  defaultLang: string;
  currentRevision: string;
  lexemes: Lexeme[];
  senses: Sense[];
  referents: Referent[];
  documents: Document[];
  blocks: DocumentBlock[];
  occurrences: Occurrence[];
  stageRules: PersistedRuleConfig[];
  canonRules: PersistedCanonRule[];
  watchedPassages: WatchedPassage[];
  phonology: PhonologyProfile;
  tempCandidate: PersistedTempCandidate | null;
  drafts: WorkingDraft[];
  editions: PublishedEdition[];
}

export type Mutation =
  | { op: 'upsert_lexeme'; data: Lexeme }
  | { op: 'upsert_sense'; data: Sense }
  | { op: 'upsert_referent'; data: Referent }
  | { op: 'upsert_document'; data: Document }
  | { op: 'upsert_block'; data: DocumentBlock }
  | { op: 'delete_block'; data: { id: string } }
  | { op: 'upsert_occurrence'; data: Occurrence }
  | { op: 'delete_occurrence'; data: { id: string } }
  | { op: 'upsert_stage_rule'; data: PersistedRuleConfig }
  | { op: 'upsert_canon_rule'; data: PersistedCanonRule }
  | { op: 'delete_canon_rule'; data: { id: string } }
  | { op: 'upsert_watched_passage'; data: WatchedPassage }
  | { op: 'delete_watched_passage'; data: { id: string } }
  | { op: 'upsert_phonology'; data: PhonologyProfile };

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

export interface UpdateBlockTextRequest {
  operationId: string;
  expectedRevision: string;
  blockId: string;
  newText: string;
}

export type OperationReceiptStatus =
  | { status: 'not_found' }
  | { status: 'committed_matched'; revisionId: string }
  | { status: 'committed_payload_mismatch'; revisionId: string };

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
  attribute: FormAttribute;
  status: 'pass' | 'deviation' | 'unknown';
  expected: FormValue;
  actual: FormValue | null;
}

export interface CanonCheckDetail {
  constraintId: string;
  occurrenceId: string;
  blockId: string | null;
  blockPosition: number | null;
  surface: string;
  attribute: FormAttribute;
  status: 'pass' | 'deviation' | 'unknown';
  expected: string;
  actual: string | null;
}

export interface CandidateRuleOverride {
  ruleSource: string;
  vowels: string[];
  paused: boolean;
}

export type FormationAnchor =
  | { kind: 'stage_start' }
  | { kind: 'before'; eventId: string }
  | { kind: 'after'; eventId: string }
  | { kind: 'stage_end' };

export interface CandidateChainStep {
  label: string;
  ruleSource: string;
  vowels: string[];
  paused: boolean;
  eventId?: string | null;
}

export interface CandidateChainOverride {
  steps: CandidateChainStep[];
  lexemeAnchors?: Record<string, FormationAnchor>;
}

export interface HomophonyMember {
  lexemeId: string;
  citationSpelling: string;
  shortGlossZh: string | null;
  shortGlossEn: string | null;
  formalAPronunciation: string | null;
}

export interface HomophonyGroupDiff {
  pronunciation: string;
  members: HomophonyMember[];
  newPairCount: number;
  baselineIncomplete: boolean;
}

export type ProjectEvolutionEntryStatus =
  | 'changed'
  | 'unchanged'
  | 'missing_ipa'
  | 'needs_anchor_review'
  | 'eval_error';

export type AnchorResolutionNote =
  | 'default_stage_start'
  | 'explicit_stage_start'
  | 'explicit_stage_end'
  | 'aligned_event_anchor'
  | 'paused_anchor_event'
  | 'anchor_event_only_in_candidate_b'
  | 'anchor_event_only_in_formal_a'
  | 'anchor_event_deleted_in_both';

export interface ProjectEvolutionRow {
  lexemeId: string;
  citationSpelling: string;
  shortGlossZh: string | null;
  shortGlossEn: string | null;
  underlyingSegments: string[];
  formalASegments: string[] | null;
  candidateBSegments: string[] | null;
  differsAVsB: boolean;
  status: ProjectEvolutionEntryStatus;
  changedIndicesB: number[];
  nonMatchReasonB: NonMatchReason | null;
  occurrenceCount: number;
  stepsA?: StepResult[];
  stepsB?: StepResult[];
  inNewHomophonyGroup?: boolean;
  anchorResolution?: AnchorResolutionNote;
  secondaryReasons?: string[];
}

export type V3AdoptionPlan =
  | { kind: 'insert_first_primary' }
  | { kind: 'update_sole_primary' }
  | { kind: 'single_step_trial_only'; reason: string };

export interface ProjectEvolutionReport {
  activeTotal: number;
  changedAVsB: number;
  unchangedAVsB: number;
  missingIpaCount: number;
  needsAnchorReviewCount?: number;
  missingIpaAnyCount?: number;
  evalErrorCount: number;
  retiredExcluded: number;
  formalARule: string | null;
  formalAActive: boolean;
  formalAError: string | null;
  candidateBRule: string | null;
  candidateBActive: boolean;
  candidateBError: string | null;
  hasCandidateB: boolean;
  isApaDemo: boolean;
  evaluatedFormalRevision?: string | null;
  evaluatedCandidateId?: string | null;
  evaluatedCandidateDigest?: string | null;
  reportId?: string | null;
  dependencyDigest?: string | null;
  evaluatedVowels?: string[];
  formalAChain?: string[];
  candidateBChain?: string[];
  newHomophonyGroupCount?: number;
  newHomophonyPairCount?: number;
  homophonyEvaluatedCount?: number;
  homophonyBaselineIncomplete?: boolean;
  homophonyGroups?: HomophonyGroupDiff[];
  watchedAlertCount?: number;
  watchedEvals?: WatchedPassageEval[];
  canonChecks?: CanonCheckOutcome[];
  canonDetails?: CanonCheckDetail[];
  canonDeviationCount?: number;
  canonUnknownCount?: number;
  v3AdoptionPlan?: V3AdoptionPlan;
  rows: ProjectEvolutionRow[];
}

export type ScratchpadInputMode = 'spelling' | 'ipa';

export interface ScratchpadPreviewReport {
  inputRaw: string;
  inputMode: ScratchpadInputMode;
  phonologyRev: string;
  inputSegments: string[];
  unregisteredSegments: string[];
  activeRuleSource: string | null;
  activeRuleChain: string[];
  ruleActive: boolean;
  ruleError: string | null;
  step: StepResult | null;
  steps: StepResult[];
  predictedFormalSegments: string[] | null;
}

export interface AutoSeedReport {
  snapshot: ProjectSnapshot;
  requested: number;
  added: number;
  skippedCovered: number;
  ungenerated: number;
  status: RootGenerationStatus;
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

export type WordFormationKind = 'prefix_derivation' | 'suffix_derivation' | 'compound';

export type MorphemeRole =
  | 'root'
  | 'stem'
  | 'prefix'
  | 'suffix'
  | 'circumfix_left'
  | 'circumfix_right'
  | 'compound_member'
  | 'whole_word_exception';

export interface MorphemeSpan {
  label: string;
  role: MorphemeRole;
  start: number;
  end: number;
  ruleId?: string | null;
}

export type CellStatus =
  | { kind: 'realized'; zero_marked: boolean }
  | { kind: 'missing_rule'; uncovered_features: string[] }
  | { kind: 'forbidden_cell'; reason: string }
  | { kind: 'pending_unknown_input'; reason: string }
  | { kind: 'priority_conflict'; rule_ids: string[] };

export interface ParadigmAxisValue {
  key: string;
  labelZh: string;
  labelEn: string;
}

export interface ParadigmAxis {
  featureKey: string;
  labelZh: string;
  labelEn: string;
  values: ParadigmAxisValue[];
}

export interface VariantRealization {
  variantTag: string | null;
  selectedStemId: string;
  selectedStemSpelling: string;
  affixNotation: string;
  segmentedSpelling: string;
  surfaceSpelling: string;
  underlyingSegments: string[] | null;
  evolvedSegments: string[] | null;
  morphemeSpans: MorphemeSpan[];
  appliedRuleIds: string[];
  historicalSteps: StepResult[];
}

export interface WordFormCell {
  cellKey: string;
  features: Record<string, string>;
  status: CellStatus;
  selectedStemId: string | null;
  selectedStemSpelling: string | null;
  affixNotation: string;
  segmentedSpelling: string | null;
  surfaceSpelling: string | null;
  underlyingSegments: string[] | null;
  evolvedSegments: string[] | null;
  morphemeSpans: MorphemeSpan[];
  appliedRuleIds: string[];
  historicalSteps: StepResult[];
  isException: boolean;
  exceptionNote: string | null;
  rulePredictedSpelling: string | null;
  rulePredictedSegments: string[] | null;
  alternateVariants: VariantRealization[];
  previewNewLexemeCount: number;
}

export interface InflectionParadigmPreview {
  schemeId: string;
  schemeLabelZh: string;
  schemeLabelEn: string;
  lexemeId: string;
  citationSpelling: string;
  pos: string;
  axes: ParadigmAxis[];
  cells: WordFormCell[];
  previewNewLexemeCount: number;
}

export type FormationAnchorDto = FormationAnchor;

export interface WordFormationRuleDto {
  id: string;
  kind: WordFormationKind;
  resultPos: string;
  affixSegments?: string[] | null;
  affixSpelling: string;
  glossTemplateZh: string;
  glossTemplateEn: string;
  formationAnchor?: FormationAnchorDto | null;
}

export interface PreviewWordFormationRequest {
  baseLexemeId: string;
  secondLexemeId?: string | null;
  overrideBaseSpelling?: string | null;
  overrideBaseIpa?: string | null;
  overrideSecondSpelling?: string | null;
  overrideSecondIpa?: string | null;
  rule: WordFormationRuleDto;
  applyProjectSoundChanges: boolean;
}

export interface WordFormationPreview {
  status: CellStatus;
  kind: WordFormationKind;
  sourceLexemeIds: string[];
  resultPos: string;
  derivedSpelling: string;
  segmentedSpelling: string;
  glossZh: string;
  glossEn: string;
  underlyingSegments: string[] | null;
  evolvedSegments: string[] | null;
  morphemeSpans: MorphemeSpan[];
  formationAnchor: FormationAnchorDto;
  historicalSteps: StepResult[];
  previewNewLexemeCount: number;
}

export interface WholeWordExceptionDto {
  featureBundle: Record<string, string>;
  stageId?: string | null;
  segments?: string[] | null;
  spelling: string;
  note?: string | null;
  variantTag?: string | null;
}

export interface ForbiddenCellSpecDto {
  featureBundle: Record<string, string>;
  reason: string;
}

export interface PreviewInflectionParadigmRequest {
  presetId?: string | null;
  lexemeId?: string | null;
  customAltStemSpelling?: string | null;
  customAltStemIpa?: string | null;
  exceptions?: WholeWordExceptionDto[];
  forbiddenCells?: ForbiddenCellSpecDto[];
  applyProjectSoundChanges: boolean;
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

export async function pickProjectsDirectory(title: string): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const chosen = await open({
    title,
    directory: true,
    multiple: false,
  });
  return typeof chosen === 'string' ? chosen : null;
}

export const ipc = {
  engineInfo: () => invoke<EngineInfo>('engine_info'),
  getReferenceCatalog: () => invoke<ReferenceCatalog>('get_reference_catalog'),
  defaultProjectsDir: () => invoke<string>('default_projects_dir'),
  createProject: (path: string, name: string, defaultLang: string) =>
    invoke<ProjectSnapshot>('create_project', { path, name, defaultLang }),
  seedApaDemo: (uiLocale: UiLocale) => invoke<ProjectSnapshot>('seed_apa_demo', { uiLocale }),
  seedLongReachDemo: (uiLocale: UiLocale) =>
    invoke<ProjectSnapshot>('seed_long_reach_demo', { uiLocale }),
  openProject: (path: string) => invoke<ProjectSnapshot>('open_project', { path }),
  getSnapshot: () => invoke<ProjectSnapshot>('get_snapshot'),
  saveDraft: (
    projectId: string,
    sessionToken: number,
    clientSeq: number,
    key: string,
    content: string,
  ) => invoke<WorkingDraft>('save_draft', { projectId, sessionToken, clientSeq, key, content }),
  commitForgeRoot: (req: CommitRequest) => invoke<CommitReceipt>('commit_forge_root', { req }),
  commitOperation: (req: CommitRequest) => invoke<CommitReceipt>('commit_operation', { req }),
  checkCommitReceipt: (req: CommitRequest) =>
    invoke<OperationReceiptStatus>('check_commit_receipt', { req }),
  undoFormal: () => invoke<string>('undo_formal'),
  redoFormal: () => invoke<string>('redo_formal'),
  publishEdition: (editionId: string, label: string) =>
    invoke<PublishedEdition>('publish_edition', { editionId, label }),
  exportBackup: (dest: string) => invoke<ProjectSummary>('export_backup', { dest }),
  closeProject: () => invoke<void>('close_project'),
  splitBlock: (blockId: string, splitChar: number) =>
    invoke<ProjectSnapshot>('split_block', { blockId, splitChar }),
  duplicateBlock: (blockId: string) => invoke<ProjectSnapshot>('duplicate_block', { blockId }),
  moveBlock: (blockId: string, moveUp: boolean) =>
    invoke<ProjectSnapshot>('move_block', { blockId, moveUp }),
  updateBlockText: (req: UpdateBlockTextRequest) =>
    invoke<CommitReceipt>('update_block_text', { req }),
  checkUpdateBlockReceipt: (req: UpdateBlockTextRequest) =>
    invoke<OperationReceiptStatus>('check_update_block_receipt', { req }),
  retireSense: (senseId: string) => invoke<ProjectSnapshot>('retire_sense', { senseId }),
  splitSense: (
    senseId: string,
    firstGlosses: Record<string, string>,
    secondGlosses: Record<string, string>,
  ) => invoke<ProjectSnapshot>('split_sense', { senseId, firstGlosses, secondGlosses }),
  mergeSenses: (sourceSenseId: string, targetSenseId: string) =>
    invoke<ProjectSnapshot>('merge_senses', { sourceSenseId, targetSenseId }),
  startTempCandidate: (label: string, ruleSource: string, vowels: string[], paused: boolean) =>
    invoke<ProjectSnapshot>('start_temp_candidate', { label, ruleSource, vowels, paused }),
  discardTempCandidate: () => invoke<ProjectSnapshot>('discard_temp_candidate'),
  adoptTempCandidate: (req: AdoptCandidateRequest) =>
    invoke<CommitReceipt>('adopt_temp_candidate', { req }),
  evaluateWatchedPassages: () => invoke<WatchedPassageEval[]>('evaluate_watched_passages'),
  evaluateProjectEvolution: (candidateOverride: CandidateRuleOverride | null = null) =>
    invoke<ProjectEvolutionReport>('evaluate_project_evolution', { candidateOverride }),
  evaluateProjectChainEvolution: (candidateChain: CandidateChainOverride | null = null) =>
    invoke<ProjectEvolutionReport>('evaluate_project_chain_evolution', { candidateChain }),
  previewScratchpadWord: (input: string, mode: ScratchpadInputMode) =>
    invoke<ScratchpadPreviewReport>('preview_scratchpad_word', { input, mode }),
  updatePhonology: (profile: PhonologyProfile) =>
    invoke<ProjectSnapshot>('update_phonology', { profile }),
  generateRootCandidates: (req: RootGenerationRequest) =>
    invoke<RootGenerationReport>('generate_root_candidates', { req }),
  autoSeedCoreLexicon: (
    seed: number,
    count: number,
    minSyllables: number,
    maxSyllables: number,
  ) =>
    invoke<ProjectSnapshot>('auto_seed_core_lexicon', {
      seed,
      count,
      minSyllables,
      maxSyllables,
    }),
  autoSeedCoreLexiconDetailed: (
    seed: number,
    count: number,
    minSyllables: number,
    maxSyllables: number,
  ) =>
    invoke<AutoSeedReport>('auto_seed_core_lexicon_detailed', {
      seed,
      count,
      minSyllables,
      maxSyllables,
    }),
  searchLexicon: (mode: LexiconSearchMode, query: string) =>
    invoke<string[]>('search_lexicon', { mode, query }),
  guessIpaFromSpelling: (spelling: string) =>
    invoke<string[]>('guess_ipa_from_spelling', { spelling }),
  previewWordFormation: (req: PreviewWordFormationRequest) =>
    invoke<WordFormationPreview>('preview_word_formation', { req }),
  previewInflectionParadigm: (req: PreviewInflectionParadigmRequest) =>
    invoke<InflectionParadigmPreview>('preview_inflection_paradigm', { req }),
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
  setUiZoom: (zoomPercent: number) => invoke<void>('set_ui_zoom', { zoomPercent }),
};
