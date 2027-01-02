<script lang="ts">
  import { onMount, tick } from 'svelte';
  import Button from './components/Button.svelte';
  import GlossaryModal from './components/GlossaryModal.svelte';
  import Icons, { type IconName } from './components/Icons.svelte';
  import LexemeEditPanel from './components/LexemeEditPanel.svelte';
  import MorphologyLabPanel from './components/MorphologyLabPanel.svelte';
  import OccurrenceGuardControls from './components/OccurrenceGuardControls.svelte';
  import PassageLocation from './components/PassageLocation.svelte';
  import { nextEdition } from './lib/editionFolio';
  import { backupName } from './lib/backup';
  import { passageRepairOptions } from './lib/inlineSpans';
  import RuleBuilder from './components/RuleBuilder.svelte';
  import SegmentedControl from './components/SegmentedControl.svelte';
  import StatusBadge from './components/StatusBadge.svelte';
  import WelcomeLauncher from './components/WelcomeLauncher.svelte';
  import EditionsView from './views/EditionsView.svelte';
  import LexiconView from './views/LexiconView.svelte';
  import PhonologyForgeView from './views/PhonologyForgeView.svelte';
  import WriterView from './views/WriterView.svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { formatDiagnostic, interpolate, t, type EngineInfo, type UiLocale } from './lib/i18n';
  import {
    createCandidateAdoptGuard,
    type CandidateAdoptOutcome,
  } from './lib/candidateAdopt';
  import {
    createDraftController,
    decodeRuleDraft,
    encodeRuleDraft,
    type DraftControllerStatus,
    type DraftSaveRequest,
  } from './lib/draftController';
  import { RULE_PRESETS } from './lib/ruleBuilder';
  import { createFrozenCommitGuard, type FrozenExecuteResult } from './lib/idempotentSubmit';
  import { buildUpdateSenseCommitRequest } from './lib/authoringControls';
  import {
    createLeaveGuardCoordinator,
    type LeaveGuardBlockState,
    type PendingKind,
    type PendingSource,
    type PendingWorkItem,
  } from './lib/leaveGuard';
  import {
    consumeCandidateById,
    isConceptCovered,
    computePhonologyDigest,
    createPhonologyDraft,
    isPhonologyDraftDirty,
    nextSelectedCandidateId,
    reconcileExternalPhonology,
    type ForgeCandidateItem,
    type ForgeReportMeta,
    type PhonologyDraftState,
    type ScratchpadAdoptionPayload,
  } from './lib/forgeHelpers';
  import type { LexemeDraftInput } from './lib/lexemeSubmit';
  import {
    resolveDefaultBlockLang,
    resolveSurfaceBindingPlan,
    type NewBlockDraft,
  } from './lib/formProvenance';
  import {
    computeTrappedFocusIndex,
    getFocusableElements,
    isImeEscapeComposing,
    type FocusLexemeRequest,
    type FocusOccurrenceRequest,
  } from './lib/navigationFocus';
  import {
    cycleUiZoom,
    loadUiZoom,
    matchZoomShortcut,
    saveUiZoom,
    stepUiZoom,
    type UiZoomTier,
  } from './lib/windowPreferences';
  import {
    generateId,
    ipc,
    isDiagnostic,
    isTauriRuntime,
    pickOpenProjectPath,
    pickSaveProjectPath,
    type CommitRequest,
    type CoreConcept,
    type DocumentBlock,
    type Lexeme,
    type LexiconSearchMode,
    type Mutation,
    type Occurrence,
    type PhonologyProfile,
    type ProjectSnapshot,
    type ReferenceCatalog,
    type ScratchpadInputMode,
    type Sense,
    type UpdateBlockTextRequest,
    type WatchedPassageEval,
  } from './lib/ipc';

  type SectionId = 'phonology' | 'lexicon' | 'rules' | 'story' | 'editions';

  function loadInitialSection(): SectionId {
    if (typeof localStorage !== 'undefined') {
      const saved = localStorage.getItem('telysta:lastSection');
      if (
        saved === 'phonology' ||
        saved === 'lexicon' ||
        saved === 'rules' ||
        saved === 'story' ||
        saved === 'editions'
      ) {
        return saved;
      }
    }
    return 'lexicon';
  }

  let locale = $state<UiLocale>('zh-CN');
  let activeSection = $state<SectionId>(loadInitialSection());
  let showInspector = $state(false);
  let lexInspectorTab = $state<'senses' | 'morphology'>('senses');
  let showGlossary = $state(false);
  let busy = $state(false);

  let info = $state<EngineInfo | null>(null);
  let catalog = $state<ReferenceCatalog>({ swadesh100: [], ipaCatalog: [], stylePresets: [] });
  let snapshot = $state<ProjectSnapshot | null>(null);
  let watchedEvals = $state<WatchedPassageEval[]>([]);
  let watchedEvalError = $state<string | null>(null);
  let adoptedRefreshLockRev = $state<string | null>(null);
  const candidateAdoptGuard = createCandidateAdoptGuard(() => generateId('op'));
  let diskConfirmed = $state(false);
  let notice = $state<{ tone: 'ok' | 'danger' | 'warn'; text: string } | null>(null);

  // Session-lived rule draft state & controller (`3B01` / `3B02`): survives tab switches,
  // preserves monotonic clientSeq, and drains latest edits before switching projects or closing window.
  let ruleDraftDsl = $state('p -> b / V _ V');
  let ruleDraftVowels = $state<string[]>([...RULE_PRESETS[0].config.vowels]);
  let ruleDraftPaused = $state(false);
  let recoverableRuleDraft = $state<{
    ruleSource: string;
    vowels: string[];
    paused: boolean;
  } | null>(null);
  let ruleDraftStatus = $state<DraftControllerStatus>({
    state: 'synced',
    lastError: null,
    pendingContent: null,
  });

  const ruleDraftController = createDraftController({
    draftKey: 'rule_draft',
    debounceMs: 2000,
    maxWaitMs: 15000,
    saveFn: (req) => handleSaveRuleDraft(req, true),
    onStatusChange: (status) => {
      ruleDraftStatus = status;
    },
  });

  function updateSessionRuleDraft(next: {
    ruleSource: string;
    vowels: string[];
    paused: boolean;
  }) {
    ruleDraftDsl = next.ruleSource;
    ruleDraftVowels = [...next.vowels];
    ruleDraftPaused = next.paused;
    ruleDraftController.markDirty(
      encodeRuleDraft({
        ruleSource: ruleDraftDsl,
        vowels: ruleDraftVowels,
        paused: ruleDraftPaused,
        order: 0,
      }),
    );
  }

  function handleRevertEditorToStagedB() {
    const cand = snapshot?.tempCandidate;
    if (!cand) return;
    recoverableRuleDraft = {
      ruleSource: ruleDraftDsl,
      vowels: [...ruleDraftVowels],
      paused: ruleDraftPaused,
    };
    updateSessionRuleDraft({
      ruleSource: cand.ruleSource,
      vowels: [...cand.vowels],
      paused: cand.paused,
    });
  }

  function handleRecoverPreRevertDraft() {
    if (!recoverableRuleDraft) return;
    const saved = recoverableRuleDraft;
    recoverableRuleDraft = null;
    updateSessionRuleDraft(saved);
  }

  async function handleManualSaveRuleDraft() {
    if (!snapshot) return;
    const encoded = encodeRuleDraft({
      ruleSource: ruleDraftDsl,
      vowels: ruleDraftVowels,
      paused: ruleDraftPaused,
      order: 0,
    });
    if (ruleDraftController.getLatestContent() !== encoded) {
      ruleDraftController.markDirty(encoded);
    }
    const res = await ruleDraftController.flush();
    if (res.ok) {
      notice = { tone: 'ok', text: copy.noticeDraftSaved };
    }
  }

  let leaveGuardBlock = $state<LeaveGuardBlockState | null>(null);
  let showCopyFallbackBox = $state(false);
  let leaveModalEl = $state<HTMLDivElement | null>(null);

  function hasNonEmptyLexDraft(): boolean {
    return Boolean(
      lexFormDraft.spelling.trim() ||
        lexFormDraft.ipa.trim() ||
        lexFormDraft.zh.trim() ||
        lexFormDraft.en.trim() ||
        lexFormDraft.register.trim() ||
        lexFormDraft.semanticNote.trim() ||
        lexFormDraft.privateNote.trim(),
    );
  }

  function formatLexDraftCopyable(): string {
    return [
      lexFormDraft.spelling.trim() ? `spelling=${lexFormDraft.spelling.trim()}` : '',
      lexFormDraft.ipa.trim() ? `ipa=/${lexFormDraft.ipa.trim()}/` : '',
      lexFormDraft.zh.trim() ? `zh=${lexFormDraft.zh.trim()}` : '',
      lexFormDraft.en.trim() ? `en=${lexFormDraft.en.trim()}` : '',
      lexFormDraft.register.trim() ? `register=${lexFormDraft.register.trim()}` : '',
      lexFormDraft.semanticNote.trim() ? `note=${lexFormDraft.semanticNote.trim()}` : '',
      lexFormDraft.privateNote.trim() ? `private=${lexFormDraft.privateNote.trim()}` : '',
    ]
      .filter(Boolean)
      .join(' | ');
  }

  function collectAllPendingWork(): PendingWorkItem[] {
    if (!snapshot) return [];
    const items: PendingWorkItem[] = [];

    // 1. Working rule draft
    const draftState = ruleDraftController.getStatus();
    if (draftState.state === 'saving') {
      items.push({
        id: 'rule_draft',
        source: 'rule_draft',
        kind: 'in_flight',
        detail: ruleDraftDsl,
        copyableText: ruleDraftController.getLatestContent(),
      });
    } else if (ruleDraftController.isDirtyOrFailed()) {
      items.push({
        id: 'rule_draft',
        source: 'rule_draft',
        kind: 'draft_unsaved',
        detail: ruleDraftDsl,
        copyableText: ruleDraftController.getLatestContent(),
      });
    }

    // 2. Lexicon new-word form & commit guard
    const lexState = lexCommitGuard.getState();
    const lexCopy = formatLexDraftCopyable();
    if (lexSubmitting || lexState.submitting || lexState.reconciling) {
      items.push({ id: 'lex_new', source: 'lexicon_new', kind: 'in_flight', detail: lexCopy, copyableText: lexCopy });
    } else if (lexOutcomeUncertain || lexState.outcomeUncertain) {
      items.push({ id: 'lex_new', source: 'lexicon_new', kind: 'uncertain', detail: lexCopy, copyableText: lexCopy });
    } else if (lexLockedRev) {
      items.push({ id: 'lex_new', source: 'lexicon_new', kind: 'refresh_locked', detail: lexLockedRev.slice(0, 12), copyableText: lexCopy });
    } else if (hasNonEmptyLexDraft()) {
      items.push({ id: 'lex_new', source: 'lexicon_new', kind: 'form_unsaved', detail: lexCopy, copyableText: lexCopy });
    }

    // 3. Writer new-block form & commit guard
    const nbState = newBlockCommitGuard.getState();
    const nbCopy = [newBlockDraft.rawText.trim(), newBlockDraft.surface.trim()].filter(Boolean).join(' / ');
    if (newBlockSubmitting || nbState.submitting || nbState.reconciling) {
      items.push({ id: 'writer_new', source: 'writer_new', kind: 'in_flight', detail: nbCopy, copyableText: nbCopy });
    } else if (newBlockOutcomeUncertain || nbState.outcomeUncertain) {
      items.push({ id: 'writer_new', source: 'writer_new', kind: 'uncertain', detail: nbCopy, copyableText: nbCopy });
    } else if (newBlockLockedRev) {
      items.push({ id: 'writer_new', source: 'writer_new', kind: 'refresh_locked', detail: newBlockLockedRev.slice(0, 12), copyableText: nbCopy });
    } else if (newBlockDraft.rawText.trim() || newBlockDraft.surface.trim()) {
      items.push({ id: 'writer_new', source: 'writer_new', kind: 'form_unsaved', detail: nbCopy, copyableText: nbCopy });
    }

    // 4. Writer inline block edit & commit guard
    const ebState = editBlockCommitGuard.getState();
    const savedEditedBlk = editBlockDraft.blockId
      ? snapshot.blocks.find((b) => b.id === editBlockDraft.blockId)
      : null;
    const editDirty = Boolean(
      editBlockDraft.blockId &&
        (editBlockDraft.text !== (savedEditedBlk?.rawText ?? '') || ebState.hasPinnedRequest),
    );
    if (editBlockSubmitting || ebState.submitting || ebState.reconciling) {
      items.push({ id: 'writer_edit', source: 'writer_edit', kind: 'in_flight', detail: editBlockDraft.text, copyableText: editBlockDraft.text });
    } else if (editBlockOutcomeUncertain || ebState.outcomeUncertain) {
      items.push({ id: 'writer_edit', source: 'writer_edit', kind: 'uncertain', detail: editBlockDraft.text, copyableText: editBlockDraft.text });
    } else if (editBlockLockedRev) {
      items.push({ id: 'writer_edit', source: 'writer_edit', kind: 'refresh_locked', detail: editBlockLockedRev.slice(0, 12), copyableText: editBlockDraft.text });
    } else if (editDirty) {
      items.push({ id: 'writer_edit', source: 'writer_edit', kind: 'form_unsaved', detail: editBlockDraft.text, copyableText: editBlockDraft.text });
    }

    // 5. Forge root adoption guard
    const frState = forgeRootCommitGuard.getState();
    const pendingCand = forgePendingCandidateId
      ? forgeCandidates.find((c) => c.id === forgePendingCandidateId)?.candidate.spelling ?? ''
      : '';
    if (forgeRootSubmitting || frState.submitting || frState.reconciling) {
      items.push({ id: 'forge_root', source: 'forge_root', kind: 'in_flight', detail: pendingCand, copyableText: pendingCand });
    } else if (forgeRootOutcomeUncertain || frState.outcomeUncertain) {
      items.push({ id: 'forge_root', source: 'forge_root', kind: 'uncertain', detail: pendingCand, copyableText: pendingCand });
    } else if (forgeRootLockedRev) {
      items.push({ id: 'forge_root', source: 'forge_root', kind: 'refresh_locked', detail: forgeRootLockedRev.slice(0, 12) });
    }

    // 6. Scratchpad input & commit guard
    const scState = scratchCommitGuard.getState();
    const scCopy = scratchInput.trim();
    if (scratchSubmitting || scState.submitting || scState.reconciling) {
      items.push({ id: 'scratchpad', source: 'scratchpad', kind: 'in_flight', detail: scCopy, copyableText: scCopy });
    } else if (scratchOutcomeUncertain || scState.outcomeUncertain) {
      items.push({ id: 'scratchpad', source: 'scratchpad', kind: 'uncertain', detail: scCopy, copyableText: scCopy });
    } else if (scratchLockedRev) {
      items.push({ id: 'scratchpad', source: 'scratchpad', kind: 'refresh_locked', detail: scratchLockedRev.slice(0, 12), copyableText: scCopy });
    } else if (scCopy.length > 0) {
      items.push({ id: 'scratchpad', source: 'scratchpad', kind: 'form_unsaved', detail: scCopy, copyableText: scCopy });
    }

    // 7. Phonology unsaved draft (`3BR13` / `U06`)
    if (phonologyDraft && isPhonologyDraftDirty(phonologyDraft, snapshot.phonology)) {
      const phonSummary = `C=${phonologyDraft.consonants.join(' ')} | V=${phonologyDraft.vowels.join(' ')} | T=${phonologyDraft.templates.join(',')} | ban=${phonologyDraft.forbiddenRaw}`;
      items.push({
        id: 'phonology_draft',
        source: 'phonology_draft',
        kind: 'form_unsaved',
        detail: phonologyDraft.forbiddenRaw || phonologyDraft.templates.join(', '),
        copyableText: phonSummary,
      });
    }

    // 8. Candidate B adoption / refresh lock
    const caState = candidateAdoptGuard.getState();
    if (caState.adopting) {
      items.push({ id: 'cand_adopt', source: 'candidate_adopt', kind: 'in_flight', detail: ruleDraftDsl });
    } else if (adoptedRefreshLockRev) {
      items.push({ id: 'cand_adopt', source: 'candidate_adopt', kind: 'refresh_locked', detail: adoptedRefreshLockRev.slice(0, 12) });
    }

    return items;
  }

  const leaveGuard = createLeaveGuardCoordinator({
    collectPending: collectAllPendingWork,
    hasRuleDraftPending: () => Boolean(snapshot && ruleDraftController.isDirtyOrFailed()),
    flushRuleDraft: () => ruleDraftController.flush(),
    discardAllDiscardable: () => {
      ruleDraftController.discardDirty();
      resetSessionFormGuards(snapshot ? `${snapshot.projectId}:${snapshot.sessionToken ?? 0}:discarded` : 'discarded');
      adoptedRefreshLockRev = null;
      candidateAdoptGuard.reset();
    },
    onBlockStateChange: (block) => {
      leaveGuardBlock = block;
      showCopyFallbackBox = false;
      if (block) {
        void tick().then(() => {
          const focusables = getFocusableElements(leaveModalEl);
          focusables[0]?.focus();
        });
      }
    },
  });

  function captureActiveFocusRestore(): () => void {
    const prev = typeof document !== 'undefined' ? (document.activeElement as HTMLElement | null) : null;
    return () => {
      if (prev && typeof prev.focus === 'function' && prev.isConnected) {
        prev.focus();
      }
    };
  }

  async function runAfterDraftFlush(
    proceed: () => Promise<void>,
    trigger: 'close' | 'switch' = 'switch',
  ): Promise<boolean> {
    const res = await leaveGuard.attemptLeave(trigger, proceed, captureActiveFocusRestore);
    return res.action === 'proceeded';
  }

  function formatLeaveSource(source: PendingSource): string {
    switch (source) {
      case 'rule_draft':
        return copy.leaveSourceRuleDraft;
      case 'lexicon_new':
        return copy.leaveSourceLexiconNew;
      case 'writer_new':
        return copy.leaveSourceWriterNew;
      case 'writer_edit':
        return copy.leaveSourceWriterEdit;
      case 'forge_root':
        return copy.leaveSourceForgeRoot;
      case 'scratchpad':
        return copy.leaveSourceScratchpad;
      case 'phonology_draft':
        return copy.leaveSourcePhonologyDraft;
      case 'candidate_adopt':
        return copy.leaveSourceCandidateAdopt;
    }
  }

  function formatLeaveKind(kind: PendingKind): string {
    switch (kind) {
      case 'in_flight':
        return copy.leaveKindInFlight;
      case 'uncertain':
        return copy.leaveKindUncertain;
      case 'refresh_locked':
        return copy.leaveKindRefreshLocked;
      case 'draft_unsaved':
        return copy.leaveKindDraftUnsaved;
      case 'form_unsaved':
        return copy.leaveKindFormUnsaved;
    }
  }

  async function handleRetryBlockedTransition() {
    await leaveGuard.retryLeave();
  }

  async function handleCopyBlockedDraft() {
    if (!leaveGuardBlock) return;
    const text = leaveGuardBlock.copyableSummary || ruleDraftController.getLatestContent();
    try {
      await navigator.clipboard.writeText(text);
      notice = { tone: 'ok', text: copy.leaveGuardCopiedNotice };
    } catch {
      showCopyFallbackBox = true;
    }
  }

  async function handleDiscardBlockedTransition() {
    await leaveGuard.explicitDiscardAndProceed();
  }

  function handleCancelBlockedTransition() {
    leaveGuard.cancelLeave();
  }

  // Contextual inspector selection & editable binding / extra sense fields
  let selectedOccurrenceId = $state<string | null>(null);
  let selectedLexemeId = $state<string | null>(null);
  let bindLexemeId = $state('');
  let bindSenseId = $state('');
  let bindReferentId = $state('');
  let locationStart = $state<number | null>(null);
  let bindingSaving = $state(false);
  let bindingReload = $state(false);
  let extraSenseZh = $state('');
  let extraSenseEn = $state('');
  let extraSenseNote = $state('');

  // Inline edit / split / merge state (`Step 9` + `13A1`)
  let editingLexeme = $state(false);
  let editingSenseId = $state<string | null>(null);
  let editSenseZh = $state('');
  let editSenseEn = $state('');
  let editSenseReg = $state('');
  let editSenseNote = $state('');
  let splittingSenseId = $state<string | null>(null);
  let splitFirstText = $state('');
  let splitSecondText = $state('');
  let mergingSenseId = $state<string | null>(null);
  let mergeTargetSenseId = $state('');

  // Session-lived frozen-request commit guards & form drafts (`3B03` / `3B04` / `C16` / `C17`).
  // Survive tab switches so failed or in-flight inputs NEVER vanish and retries reuse identical entity IDs.
  const EMPTY_LEX_DRAFT: LexemeDraftInput = {
    spelling: '',
    ipa: '',
    pos: 'noun',
    zh: '',
    en: '',
    register: '',
    semanticNote: '',
    privateNote: '',
  };
  let lexFormDraft = $state<LexemeDraftInput>({ ...EMPTY_LEX_DRAFT });
  let lexShowAddDrawer = $state(false);
  let lexSubmitting = $state(false);
  let lexLockedRev = $state<string | null>(null);
  let lexOutcomeUncertain = $state(false);
  const lexCommitGuard = createFrozenCommitGuard<CommitRequest>();

  function makeEmptyNewBlockDraft(defaultLang = 'zh-CN'): NewBlockDraft {
    return {
      kind: 'paragraph',
      rawText: '',
      langTag: defaultLang,
      surface: '',
      selectedMatchIndex: null,
      referentMode: 'none',
      existingReferentId: '',
      newReferentKind: 'person',
    };
  }

  let newBlockDraft = $state<NewBlockDraft>(makeEmptyNewBlockDraft('zh-CN'));
  let newBlockSubmitting = $state(false);
  let newBlockLockedRev = $state<string | null>(null);
  let newBlockOutcomeUncertain = $state(false);
  const newBlockCommitGuard = createFrozenCommitGuard<CommitRequest>();

  let editBlockDraft = $state<{ blockId: string | null; text: string }>({
    blockId: null,
    text: '',
  });
  let editBlockSubmitting = $state(false);
  let editBlockLockedRev = $state<string | null>(null);
  let editBlockOutcomeUncertain = $state(false);
  const editBlockCommitGuard = createFrozenCommitGuard<UpdateBlockTextRequest>();

  // Session-lifted EvolutionDiffTable filter/page/expanded state (`U09`, `N04` — preserved across Lexicon/Story jumps!)
  let evoFilter = $state<'all' | 'changed' | 'missing_ipa' | 'needs_anchor_review'>('all');
  let evoExpandedLexemeId = $state<string | null>(null);
  let evoPage = $state(1);
  let evoPageSize = $state(25);
  let evoAutoFit = $state(true);

  // Session-lifted Phonology Draft, Root Forge & Instant Scratchpad state (`3BR05`, `3BR13` / `U06`)
  let phonologyDraft = $state<PhonologyDraftState | null>(null);
  let forgeSeedStr = $state('42');
  let forgeGenCountStr = $state('18');
  let forgeMinSyl = $state<number>(1);
  let forgeMaxSyl = $state<number>(2);
  let forgeReportMeta = $state<ForgeReportMeta | null>(null);
  let forgeCandidates = $state<ForgeCandidateItem[]>([]);
  let forgeSelectedCandidateId = $state<string | null>(null);
  let forgeSelectedConceptId = $state<number>(1);
  let forgeRootSubmitting = $state(false);
  let forgeRootLockedRev = $state<string | null>(null);
  let forgeRootOutcomeUncertain = $state(false);
  let forgePendingCandidateId = $state<string | null>(null);
  const forgeRootCommitGuard = createFrozenCommitGuard<CommitRequest>();

  let scratchInput = $state('');
  let scratchMode = $state<ScratchpadInputMode>('spelling');
  let scratchSubmitting = $state(false);
  let scratchLockedRev = $state<string | null>(null);
  let scratchOutcomeUncertain = $state(false);
  const scratchCommitGuard = createFrozenCommitGuard<CommitRequest>();

  function isDeterministicDomainRejection(err: unknown): boolean {
    if (!isDiagnostic(err)) return false;
    return (
      err.code === 'invalid_input' ||
      err.code === 'stale_revision_conflict' ||
      err.code === 'idempotent_key_payload_mismatch' ||
      err.code === 'project_locked_read_only'
    );
  }

  function resetSessionFormGuards(scopePrefix = 'unbound') {
    lexFormDraft = { ...EMPTY_LEX_DRAFT };
    lexShowAddDrawer = false;
    lexSubmitting = false;
    lexLockedRev = null;
    lexOutcomeUncertain = false;
    lexCommitGuard.bindScope(`${scopePrefix}:lex`);

    const defaultContentLang = snapshot
      ? resolveDefaultBlockLang(snapshot.documents, snapshot.defaultLang)
      : 'zh-CN';
    newBlockDraft = makeEmptyNewBlockDraft(defaultContentLang);
    newBlockSubmitting = false;
    newBlockLockedRev = null;
    newBlockOutcomeUncertain = false;
    newBlockCommitGuard.bindScope(`${scopePrefix}:new_block`);

    editBlockDraft = { blockId: null, text: '' };
    editBlockSubmitting = false;
    editBlockLockedRev = null;
    editBlockOutcomeUncertain = false;
    editBlockCommitGuard.bindScope(`${scopePrefix}:edit_block`);

    evoFilter = 'all';
    evoExpandedLexemeId = null;
    evoPage = 1;
    evoPageSize = 25;
    evoAutoFit = true;
    lexiconPage = 1;
    lexiconPageSize = 25;
    lexiconAutoFit = true;

    forgeSeedStr = '42';
    forgeGenCountStr = '18';
    forgeMinSyl = 1;
    forgeMaxSyl = 2;
    forgeReportMeta = null;
    forgeCandidates = [];
    forgeSelectedCandidateId = null;
    forgeSelectedConceptId = 1;
    forgeRootSubmitting = false;
    forgeRootLockedRev = null;
    forgeRootOutcomeUncertain = false;
    forgePendingCandidateId = null;
    forgeRootCommitGuard.bindScope(`${scopePrefix}:forge_root`);
    phonologyDraft = snapshot ? createPhonologyDraft(snapshot.phonology) : null;

    scratchInput = '';
    scratchMode = 'spelling';
    scratchSubmitting = false;
    scratchLockedRev = null;
    scratchOutcomeUncertain = false;
    scratchCommitGuard.bindScope(`${scopePrefix}:scratch`);
  }

  // Preserved Lexicon filter/pagination state for Lexicon <-> Texts sense back-reference roundtrip (`Step 8`)
  let lexiconQuery = $state('');
  let lexiconSearchMode = $state<LexiconSearchMode>('gloss_contains');
  let lexiconPage = $state(1);
  let lexiconPageSize = $state(25);
  let lexiconAutoFit = $state(true);
  let lexiconReturnContext = $state<{
    lexemeId: string;
    label: string;
  } | null>(null);

  // Monotonic jump focus requests (`3B10`) & narrow-viewport overlay inspector drawer (`3B11`)
  let jumpNonce = 0;
  let focusOccurrenceRequest = $state<FocusOccurrenceRequest | null>(null);
  let focusLexemeRequest = $state<FocusLexemeRequest | null>(null);
  let isNarrowViewport = $state(false);
  let inspectorEl = $state<HTMLElement | null>(null);
  let previousDrawerFocus: HTMLElement | null = null;
  let drawerWasOpen = false;
  let uiZoom = $state<UiZoomTier>(loadUiZoom());

  function applyUiZoom(next: UiZoomTier) {
    uiZoom = next;
    saveUiZoom(next);
    if (isTauriRuntime()) {
      void ipc.setUiZoom(next).catch(() => {
        // Fallback silently if webview zoom unavailable
      });
    } else if (typeof document !== 'undefined') {
      document.documentElement.style.setProperty('zoom', `${next / 100}`);
    }
  }

  const copy = $derived(t(locale));

  const selectedOccurrence = $derived(
    selectedOccurrenceId
      ? (snapshot?.occurrences.find((o) => o.id === selectedOccurrenceId) ?? null)
      : null,
  );
  const repairNeeded = $derived(Boolean(selectedOccurrence && (
    selectedOccurrence.needsReview || selectedOccurrence.charStart == null || selectedOccurrence.charEnd == null
  )));
  const locations = $derived.by(() => {
    const occ = selectedOccurrence;
    if (!occ || !snapshot || !repairNeeded) return [];
    const block = snapshot.blocks.find((b) => b.id === occ.blockId);
    return block ? passageRepairOptions(block.rawText, occ, snapshot.occurrences) : [];
  });
  const chosenLocation = $derived(locations.find((hit) => hit.start === locationStart));
  const invalidSense = $derived(Boolean(bindSenseId && !snapshot?.senses.some(
    (sense) => sense.id === bindSenseId && !sense.retired && sense.lexemeId === bindLexemeId,
  )));
  const selectedLexeme = $derived(
    selectedLexemeId
      ? (snapshot?.lexemes.find((l) => l.id === selectedLexemeId) ?? null)
      : null,
  );

  const inspectorTarget = $derived(
    activeSection === 'story' ? selectedOccurrence : activeSection === 'lexicon' ? selectedLexeme : null,
  );
  const inspectorVisible = $derived(Boolean(showInspector && inspectorTarget));
  const inspectorIsOverlayDrawer = $derived(Boolean(isNarrowViewport && inspectorVisible));

  $effect(() => {
    if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') return;
    // Dock inspector side-by-side at >= 1280px; switch to overlay drawer at 1080-1279px so main tables stay wide.
    const mq = window.matchMedia('(max-width: 1279px)');
    const sync = () => {
      isNarrowViewport = mq.matches;
    };
    sync();
    mq.addEventListener('change', sync);
    return () => mq.removeEventListener('change', sync);
  });

  $effect(() => {
    const tier = uiZoom;
    if (isTauriRuntime()) {
      void ipc.setUiZoom(tier).catch(() => {});
    } else if (typeof document !== 'undefined') {
      document.documentElement.style.setProperty('zoom', `${tier / 100}`);
    }
  });

  $effect(() => {
    if (inspectorIsOverlayDrawer && !drawerWasOpen) {
      drawerWasOpen = true;
      previousDrawerFocus =
        typeof document !== 'undefined' && document.activeElement instanceof HTMLElement
          ? document.activeElement
          : null;
      void tick().then(() => {
        const focusables = getFocusableElements(inspectorEl);
        focusables[0]?.focus();
      });
    } else if (!inspectorIsOverlayDrawer && drawerWasOpen) {
      drawerWasOpen = false;
      const restore = previousDrawerFocus;
      previousDrawerFocus = null;
      void tick().then(() => {
        restore?.focus();
      });
    }
  });

  function handleDrawerKeydown(e: KeyboardEvent) {
    const zoomAction = matchZoomShortcut(e);
    if (zoomAction) {
      e.preventDefault();
      applyUiZoom(stepUiZoom(uiZoom, zoomAction));
      return;
    }
    if (leaveGuardBlock && leaveModalEl) {
      if (e.key === 'Escape') {
        if (isImeEscapeComposing(e)) return;
        e.preventDefault();
        handleCancelBlockedTransition();
        return;
      }
      if (e.key === 'Tab') {
        const focusables = getFocusableElements(leaveModalEl);
        if (focusables.length === 0) return;
        const active = document.activeElement as HTMLElement | null;
        const currentIdx = active ? focusables.indexOf(active) : -1;
        const nextIdx = computeTrappedFocusIndex(currentIdx, focusables.length, e.shiftKey);
        if (nextIdx >= 0) {
          e.preventDefault();
          focusables[nextIdx].focus();
        }
        return;
      }
    }

    if (!inspectorIsOverlayDrawer || showGlossary) return;
    if (e.key === 'Escape') {
      if (isImeEscapeComposing(e)) return;
      e.preventDefault();
      closeInspector();
      return;
    }
    if (e.key === 'Tab') {
      const focusables = getFocusableElements(inspectorEl);
      if (focusables.length === 0) return;
      const active = document.activeElement as HTMLElement | null;
      const currentIdx = active ? focusables.indexOf(active) : -1;
      const nextIdx = computeTrappedFocusIndex(currentIdx, focusables.length, e.shiftKey);
      if (nextIdx >= 0) {
        e.preventDefault();
        focusables[nextIdx].focus();
      }
    }
  }

  const navItems = $derived<{ id: SectionId; label: string; icon: IconName; count?: number }[]>([
    { id: 'phonology', label: copy.navPhonology, icon: 'sliders' },
    { id: 'lexicon', label: copy.navLexicon, icon: 'dictionary', count: snapshot?.lexemes.length },
    { id: 'rules', label: copy.navRules, icon: 'wave' },
    { id: 'story', label: copy.navStory, icon: 'book', count: snapshot?.blocks.length },
    { id: 'editions', label: copy.navEditions, icon: 'bookmark', count: snapshot?.editions.length },
  ]);

  let reader = $state<EditionsView | undefined>();
  let outlineBlockId = $state<string | null>(null);

  function locateBlock(blockId: string) {
    const block = document.querySelector<HTMLElement>(`[data-block-id="${CSS.escape(blockId)}"]`);
    if (!block) return;
    outlineBlockId = blockId;
    block.focus({ preventScroll: true });
    block.scrollIntoView({ block: 'center' });
  }

  function selectSection(next: SectionId) {
    activeSection = next;
    if (typeof localStorage !== 'undefined') {
      localStorage.setItem('telysta:lastSection', next);
    }
    // Contextual inspector only stays open when viewing selected items in Texts or Lexicon
    if (next !== 'story' && next !== 'lexicon') {
      showInspector = false;
    }
  }

  function closeInspector() {
    showInspector = false;
    selectedOccurrenceId = null;
    selectedLexemeId = null;
  }

  function selectOccurrence(occ: Occurrence) {
    selectedOccurrenceId = occ.id;
    selectedLexemeId = null;
    locationStart = null;
    bindLexemeId = occ.lexemeId ?? '';
    bindSenseId = occ.senseId ?? '';
    bindReferentId = occ.referentId ?? '';
    showInspector = true;
  }

  function selectLexeme(lex: Lexeme) {
    selectedLexemeId = lex.id;
    selectedOccurrenceId = null;
    editingLexeme = false;
    editingSenseId = null;
    showInspector = true;
  }

  function findSensesForLexeme(lexemeId: string, includeRetired = false): Sense[] {
    return (
      snapshot?.senses.filter((s) => s.lexemeId === lexemeId && (includeRetired || !s.retired)) ??
      []
    );
  }

  function findRetiredSensesForLexeme(lexemeId: string): Sense[] {
    return snapshot?.senses.filter((s) => s.lexemeId === lexemeId && s.retired) ?? [];
  }

  function findOccurrencesForSense(senseId: string): Occurrence[] {
    return snapshot?.occurrences.filter((o) => o.senseId === senseId) ?? [];
  }

  function findUnscopedOccurrencesForLexeme(lexemeId: string): Occurrence[] {
    return snapshot?.occurrences.filter((o) => o.lexemeId === lexemeId && !o.senseId) ?? [];
  }

  function findBlockPreview(blockId: string): string {
    const blk = snapshot?.blocks.find((b) => b.id === blockId);
    if (!blk) return '';
    return blk.rawText.length > 26 ? `${blk.rawText.slice(0, 26)}…` : blk.rawText;
  }

  function formatSenseLabel(s: Sense): string {
    const zh = s.glosses['zh-CN']?.trim();
    const en = s.glosses.en?.trim();
    const text = locale === 'zh-CN' ? (zh || en || s.id.slice(0, 10)) : (en || zh || s.id.slice(0, 10));
    return s.retired ? `${text} (${copy.senseRetiredTag})` : text;
  }

  function jumpFromLexiconToOccurrence(lex: Lexeme, occ: Occurrence) {
    const filterNote = lexiconQuery.trim() ? `“${lexiconQuery.trim()}” · ` : '';
    lexiconReturnContext = {
      lexemeId: lex.id,
      label: `${filterNote}${lex.citationSpelling}`,
    };
    activeSection = 'story';
    selectedOccurrenceId = occ.id;
    selectedLexemeId = null;
    locationStart = null;
    bindLexemeId = occ.lexemeId ?? '';
    bindSenseId = occ.senseId ?? '';
    bindReferentId = occ.referentId ?? '';
    showInspector = !isNarrowViewport;
    focusOccurrenceRequest = { occurrenceId: occ.id, nonce: ++jumpNonce };
  }

  function handleReturnToLexicon() {
    const ctx = lexiconReturnContext;
    lexiconReturnContext = null;
    activeSection = 'lexicon';
    if (ctx && snapshot) {
      const found = snapshot.lexemes.find((l) => l.id === ctx.lexemeId);
      if (found) {
        selectedLexemeId = found.id;
        selectedOccurrenceId = null;
        showInspector = !isNarrowViewport;
        focusLexemeRequest = {
          lexemeId: found.id,
          nonce: ++jumpNonce,
          clearFilterIfHidden: false,
        };
      }
    }
  }

  function formatRegister(raw: string | null | undefined): string {
    if (!raw) return '';
    const map = copy.registerTags as Record<string, string>;
    return map[raw] ?? raw;
  }

  function findReferentLabel(refId: string | null): string | null {
    if (!refId || !snapshot) return null;
    const ref = snapshot.referents.find((r) => r.id === refId);
    if (!ref) return null;
    return ref.labels[locale] ?? ref.labels['zh-CN'] ?? ref.labels.en ?? null;
  }

  function showError(err: unknown) {
    diskConfirmed = false;
    if (isDiagnostic(err)) {
      notice = { tone: 'danger', text: formatDiagnostic(locale, err) };
    } else {
      notice = { tone: 'danger', text: String(err) };
    }
  }

  async function syncWatched() {
    if (!snapshot) {
      watchedEvals = [];
      watchedEvalError = null;
      return;
    }
    try {
      watchedEvals = await ipc.evaluateWatchedPassages();
      watchedEvalError = null;
    } catch (err) {
      // NEVER silently pretend zero alerts when evaluation fails (`C23`)!
      watchedEvalError = isDiagnostic(err) ? formatDiagnostic(locale, err) : String(err);
    }
  }

  function bindSessionRuleDraft(next: ProjectSnapshot) {
    const token = next.sessionToken ?? 0;
    const nextKey = `${next.projectId}:${token}`;
    if (ruleDraftController.getBoundSessionKey() === nextKey) {
      return;
    }
    const existing = next.drafts.find((d) => d.key === 'rule_draft');
    resetSessionFormGuards(nextKey);
    const fallbackVowels =
      next.stageRules[0]?.vowels.length
        ? next.stageRules[0].vowels
        : next.phonology.vowels.length
          ? next.phonology.vowels
          : [...RULE_PRESETS[0].config.vowels];
    const initialRaw =
      existing?.content ??
      (next.stageRules[0]
        ? encodeRuleDraft({
            ruleSource: next.stageRules[0].ruleSource,
            vowels: next.stageRules[0].vowels,
            paused: !next.stageRules[0].active,
            order: 0,
          })
        : null);
    const decoded = decodeRuleDraft(initialRaw, fallbackVowels);
    ruleDraftDsl = decoded.ruleSource;
    ruleDraftVowels = [...decoded.vowels];
    ruleDraftPaused = decoded.paused;
    recoverableRuleDraft = null;
    ruleDraftController.bindSession(
      next.projectId,
      token,
      encodeRuleDraft({
        ruleSource: ruleDraftDsl,
        vowels: ruleDraftVowels,
        paused: ruleDraftPaused,
        order: 0,
      }),
      existing?.updatedAtSeq ?? 0,
    );
  }

  async function applySnapshot(next: ProjectSnapshot) {
    const switchingProject =
      !snapshot ||
      snapshot.projectId !== next.projectId ||
      (snapshot.sessionToken ?? 0) !== (next.sessionToken ?? 0);
    if (switchingProject) outlineBlockId = null;
    if (switchingProject || next.currentRevision !== snapshot?.currentRevision) {
      locationStart = null;
      bindingReload = false;
      const occ = next.occurrences.find((o) => o.id === selectedOccurrenceId);
      if (occ) {
        const old = selectedOccurrence;
        if (old?.lexemeId !== occ.lexemeId || old?.senseId !== occ.senseId || old?.referentId !== occ.referentId) {
          bindLexemeId = occ.lexemeId ?? '';
          bindSenseId = occ.senseId ?? '';
          bindReferentId = occ.referentId ?? '';
        }
      }
    }
    snapshot = next;
    if (forgeReportMeta && !forgeRootOutcomeUncertain && !forgeRootSubmitting &&
        forgeReportMeta.lexiconRev !== next.currentRevision) {
      const used = new Set(next.lexemes.map((l) => l.citationSpelling.trim().toLowerCase()));
      forgeCandidates = forgeCandidates.filter((c) => !used.has(c.candidate.spelling.trim().toLowerCase()));
      forgeSelectedCandidateId = nextSelectedCandidateId(forgeCandidates, forgeSelectedCandidateId);
      if (!forgeCandidates.length && !forgeRootLockedRev) forgeReportMeta = null;
    }
    diskConfirmed = true;
    phonologyDraft = switchingProject
      ? createPhonologyDraft(next.phonology)
      : reconcileExternalPhonology(phonologyDraft, next.phonology);
    bindSessionRuleDraft(next);
    await syncWatched();
  }

  async function refreshSnapshot() {
    await applySnapshot(await ipc.getSnapshot());
  }

  async function handleCreateWithDialog(name: string) {
    await runAfterDraftFlush(async () => {
      try {
        busy = true;
        notice = null;
        const chosen = await pickSaveProjectPath(name, copy.welcomeNewTitle);
        if (!chosen) return;
        selectedOccurrenceId = null;
        selectedLexemeId = null;
        await applySnapshot(await ipc.createProject(chosen, name, locale));
      } catch (err) {
        showError(err);
      } finally {
        busy = false;
      }
    });
  }

  async function handleOpenWithDialog() {
    await runAfterDraftFlush(async () => {
      try {
        busy = true;
        notice = null;
        const chosen = await pickOpenProjectPath(copy.welcomeOpenTitle);
        if (!chosen) return;
        selectedOccurrenceId = null;
        selectedLexemeId = null;
        await applySnapshot(await ipc.openProject(chosen));
      } catch (err) {
        showError(err);
      } finally {
        busy = false;
      }
    });
  }

  async function handleCreateAtPath(path: string, name: string) {
    await runAfterDraftFlush(async () => {
      try {
        busy = true;
        notice = null;
        await applySnapshot(await ipc.createProject(path, name, locale));
      } catch (err) {
        showError(err);
      } finally {
        busy = false;
      }
    });
  }

  async function handleOpenAtPath(path: string) {
    await runAfterDraftFlush(async () => {
      try {
        busy = true;
        notice = null;
        await applySnapshot(await ipc.openProject(path));
      } catch (err) {
        showError(err);
      } finally {
        busy = false;
      }
    });
  }

  async function handleLoadDemo() {
    await runAfterDraftFlush(async () => {
      try {
        busy = true;
        notice = null;
        const snap = await ipc.seedLongReachDemo(locale);
        await applySnapshot(snap);
        if (snap.occurrences[0]) {
          selectOccurrence(snap.occurrences[0]);
        }
        notice = { tone: 'ok', text: copy.noticeDemoReady };
      } catch (err) {
        showError(err);
      } finally {
        busy = false;
      }
    });
  }

  async function handleCloseProject() {
    await runAfterDraftFlush(async () => {
      try {
        notice = null;
        await ipc.closeProject();
        ruleDraftController.dispose();
        recoverableRuleDraft = null;
        resetSessionFormGuards();
        snapshot = null;
        watchedEvals = [];
        watchedEvalError = null;
        adoptedRefreshLockRev = null;
        candidateAdoptGuard.reset();
        selectedOccurrenceId = null;
        selectedLexemeId = null;
        diskConfirmed = false;
      } catch (err) {
        showError(err);
      }
    });
  }

  async function handleCommitNewBlock(): Promise<boolean> {
    if (!snapshot || !newBlockDraft.rawText.trim()) return false;
    const snap = snapshot;
    const kind = newBlockDraft.kind;
    const rawText = newBlockDraft.rawText;
    const contentLang =
      newBlockDraft.langTag.trim() || resolveDefaultBlockLang(snap.documents, snap.defaultLang);
    const surface = newBlockDraft.surface.trim();
    const bindingPlan = resolveSurfaceBindingPlan(newBlockDraft);

    if (bindingPlan.status === 'needs_selection') {
      notice = { tone: 'warn', text: copy.surfaceNeedsSelectionNotice };
      return false;
    }

    const spanKey =
      bindingPlan.status === 'ready'
        ? `${bindingPlan.match.start}:${bindingPlan.match.end}:${bindingPlan.referentMode}:${bindingPlan.existingReferentId ?? ''}:${bindingPlan.newReferentKind ?? ''}`
        : bindingPlan.status;
    const fingerprint = `${snap.projectId}|${kind}|${contentLang}|${rawText}|${surface}|${spanKey}`;

    newBlockSubmitting = true;
    try {
      const outcome = await newBlockCommitGuard.submit(
        fingerprint,
        () => {
          const mutations: Mutation[] = [];
          let docId = snap.documents[0]?.id;
          if (!docId) {
            docId = generateId('doc');
            mutations.push({
              op: 'upsert_document',
              data: {
                id: docId,
                titles: { 'zh-CN': snap.name, en: snap.name },
                defaultLang: contentLang,
              },
            });
          }
          const blkId = generateId('blk');
          mutations.push({
            op: 'upsert_block',
            data: {
              id: blkId,
              documentId: docId,
              position: snap.blocks.length,
              kind,
              rawText,
              langTag: contentLang,
            },
          });

          // U05: ONLY create an occurrence when the exact surface match was found and selected;
          // NEVER fabricate a hardcoded `place` referent or unanchored confirmed occurrence!
          if (bindingPlan.status === 'ready') {
            let refId: string | null = null;
            if (bindingPlan.referentMode === 'existing' && bindingPlan.existingReferentId) {
              refId = bindingPlan.existingReferentId;
            } else if (bindingPlan.referentMode === 'new' && bindingPlan.newReferentKind) {
              refId = generateId('ref');
              mutations.push({
                op: 'upsert_referent',
                data: {
                  id: refId,
                  kind: bindingPlan.newReferentKind,
                  labels: { [contentLang]: surface },
                  privateNote: null,
                },
              });
            }
            mutations.push({
              op: 'upsert_occurrence',
              data: {
                id: generateId('occ'),
                blockId: blkId,
                surface,
                charStart: bindingPlan.match.start,
                charEnd: bindingPlan.match.end,
                spellingConfirmed: true,
                lexemeId: null,
                senseId: null,
                referentId: refId,
                needsReview: false,
              },
            });
          }
          return {
            operationId: generateId('op'),
            expectedRevision: snap.currentRevision,
            summary: 'add block',
            mutations,
          };
        },
        async (req) => {
          let committedRevision: string;
          try {
            notice = null;
            const receipt = await ipc.commitOperation(req);
            committedRevision = receipt.revisionId;
          } catch (err) {
            showError(err);
            return {
              status: 'commit_failed',
              error: err,
              outcomeUncertain: !isDeterministicDomainRejection(err),
            };
          }
          try {
            await refreshSnapshot();
            return { status: 'committed', revisionId: committedRevision };
          } catch (err) {
            showError(err);
            return { status: 'committed_refresh_failed', revisionId: committedRevision, error: err };
          }
        },
      );

      if (outcome.status === 'committed') {
        newBlockLockedRev = null;
        newBlockOutcomeUncertain = false;
        if (bindingPlan.status === 'not_found') {
          notice = { tone: 'warn', text: copy.surfaceNotFoundSavedNotice };
        }
        if (outcome.shouldClearForm) {
          newBlockDraft = {
            ...makeEmptyNewBlockDraft(contentLang),
            kind: newBlockDraft.kind,
          };
        }
        return true;
      }
      if (outcome.status === 'committed_refresh_failed') {
        newBlockLockedRev = outcome.revisionId;
        newBlockOutcomeUncertain = false;
      } else if (outcome.status === 'commit_failed') {
        newBlockOutcomeUncertain = outcome.outcomeUncertain;
      }
      return false;
    } finally {
      newBlockSubmitting = false;
    }
  }

  async function handleRetryNewBlockRefresh() {
    const ok = await handleRetryRefreshSnapshot();
    if (ok) {
      const shouldClear = newBlockCommitGuard.markRefreshRecovered();
      newBlockLockedRev = null;
      newBlockOutcomeUncertain = false;
      if (shouldClear) {
        newBlockDraft = {
          ...makeEmptyNewBlockDraft(newBlockDraft.langTag || 'zh-CN'),
          kind: newBlockDraft.kind,
        };
      }
    }
  }

  async function handleReloadCheckNewBlock() {
    const res = await newBlockCommitGuard.reconcile(
      (req) => ipc.checkCommitReceipt(req),
      () => refreshSnapshot(),
    );
    if (res.status === 'reconciled_committed') {
      newBlockLockedRev = null;
      newBlockOutcomeUncertain = false;
      if (res.shouldClearForm) {
        newBlockDraft = {
          ...makeEmptyNewBlockDraft(newBlockDraft.langTag || 'zh-CN'),
          kind: newBlockDraft.kind,
        };
      }
      notice = {
        tone: 'ok',
        text: interpolate(copy.submitReconcileCommitted, { rev: res.revisionId.slice(0, 12) }),
      };
    } else if (res.status === 'committed_refresh_failed') {
      newBlockLockedRev = res.revisionId;
      newBlockOutcomeUncertain = false;
      showError(res.error);
    } else if (res.status === 'not_found_keep_frozen') {
      newBlockOutcomeUncertain = true;
      notice = { tone: 'warn', text: copy.submitReconcileNotFound };
    } else if (res.status === 'payload_mismatch') {
      newBlockOutcomeUncertain = true;
      notice = {
        tone: 'danger',
        text: interpolate(copy.submitReconcileMismatch, { rev: res.revisionId.slice(0, 12) }),
      };
    } else if (res.status === 'in_flight') {
      notice = { tone: 'warn', text: copy.submitReconcileInFlight };
    } else if (res.status === 'check_failed') {
      newBlockOutcomeUncertain = true;
      showError(res.error);
    }
  }

  async function handleSaveBlockEdit(): Promise<boolean> {
    if (!snapshot || editBlockSubmitting || editBlockLockedRev ||
        !editBlockDraft.blockId || !editBlockDraft.text.trim()) return false;
    const snap = snapshot;
    const blockId = editBlockDraft.blockId;
    const newText = editBlockDraft.text;
    const fingerprint = `${snap.projectId}|${blockId}|${newText}`;

    editBlockSubmitting = true;
    try {
      const outcome = await editBlockCommitGuard.submit(
        fingerprint,
        () => ({
          operationId: generateId('op'),
          expectedRevision: snap.currentRevision,
          blockId,
          newText,
        }),
        async (req) => {
          let committedRevision: string;
          try {
            notice = null;
            const receipt = await ipc.updateBlockText(req);
            committedRevision = receipt.revisionId;
          } catch (err) {
            showError(err);
            return {
              status: 'commit_failed',
              error: err,
              outcomeUncertain: !isDeterministicDomainRejection(err),
            };
          }
          try {
            await refreshSnapshot();
            return { status: 'committed', revisionId: committedRevision };
          } catch (err) {
            showError(err);
            return {
              status: 'committed_refresh_failed',
              revisionId: committedRevision,
              error: err,
            };
          }
        },
      );

      if (outcome.status === 'committed') {
        editBlockLockedRev = null;
        editBlockOutcomeUncertain = false;
        if (outcome.shouldClearForm) {
          editBlockDraft = { blockId: null, text: '' };
        }
        return true;
      }
      if (outcome.status === 'committed_refresh_failed') {
        editBlockLockedRev = outcome.revisionId;
        editBlockOutcomeUncertain = false;
      } else if (outcome.status === 'commit_failed') {
        editBlockOutcomeUncertain = outcome.outcomeUncertain;
      }
      return false;
    } finally {
      editBlockSubmitting = false;
    }
  }

  async function handleRetryEditBlockRefresh() {
    const ok = await handleRetryRefreshSnapshot();
    if (ok) {
      const shouldClear = editBlockCommitGuard.markRefreshRecovered();
      editBlockLockedRev = null;
      editBlockOutcomeUncertain = false;
      if (shouldClear) {
        editBlockDraft = { blockId: null, text: '' };
      }
    }
  }

  async function handleReloadCheckEditBlock() {
    const res = await editBlockCommitGuard.reconcile(
      (req) => ipc.checkUpdateBlockReceipt(req),
      () => refreshSnapshot(),
    );
    if (res.status === 'reconciled_committed') {
      editBlockLockedRev = null;
      editBlockOutcomeUncertain = false;
      if (res.shouldClearForm) {
        editBlockDraft = { blockId: null, text: '' };
      }
      notice = {
        tone: 'ok',
        text: interpolate(copy.submitReconcileCommitted, { rev: res.revisionId.slice(0, 12) }),
      };
    } else if (res.status === 'committed_refresh_failed') {
      editBlockLockedRev = res.revisionId;
      editBlockOutcomeUncertain = false;
      showError(res.error);
    } else if (res.status === 'not_found_keep_frozen') {
      editBlockOutcomeUncertain = true;
      notice = { tone: 'warn', text: copy.submitReconcileNotFound };
    } else if (res.status === 'payload_mismatch') {
      editBlockOutcomeUncertain = true;
      notice = {
        tone: 'danger',
        text: interpolate(copy.submitReconcileMismatch, { rev: res.revisionId.slice(0, 12) }),
      };
    } else if (res.status === 'in_flight') {
      notice = { tone: 'warn', text: copy.submitReconcileInFlight };
    } else if (res.status === 'check_failed') {
      editBlockOutcomeUncertain = true;
      showError(res.error);
    }
  }

  async function handleSplitBlock(blk: DocumentBlock) {
    try {
      notice = null;
      const chars = Array.from(blk.rawText);
      const mid = Math.max(1, Math.floor(chars.length / 2));
      await applySnapshot(await ipc.splitBlock(blk.id, mid));
    } catch (err) {
      showError(err);
    }
  }

  async function handleDuplicateBlock(blockId: string) {
    try {
      notice = null;
      await applySnapshot(await ipc.duplicateBlock(blockId));
    } catch (err) {
      showError(err);
    }
  }

  async function handleMoveBlock(blockId: string, moveUp: boolean) {
    try {
      notice = null;
      await applySnapshot(await ipc.moveBlock(blockId, moveUp));
    } catch (err) {
      showError(err);
    }
  }

  async function handleSaveBinding() {
    if (!snapshot || !selectedOccurrence || bindingSaving || invalidSense || bindingReload) return;
    if (repairNeeded && !chosenLocation) return;
    const session = snapshot.sessionToken;
    const projectId = snapshot.projectId;
    const current = () => snapshot?.sessionToken === session && snapshot?.projectId === projectId;
    const confirmed: Occurrence = {
      ...selectedOccurrence,
      ...(chosenLocation && {
        charStart: chosenLocation.start, charEnd: chosenLocation.end, spellingConfirmed: true,
      }),
      lexemeId: bindLexemeId || null,
      senseId: bindSenseId || null,
      referentId: bindReferentId || null,
      needsReview: false,
    };
    bindingSaving = true;
    notice = null;
    try {
      await ipc.commitOperation({
        operationId: generateId('op'),
        expectedRevision: snapshot.currentRevision,
        summary: `update binding ${confirmed.surface}`,
        mutations: [{ op: 'upsert_occurrence', data: confirmed }],
      });
      if (!current()) return;
      bindingReload = true;
      const refreshed = await ipc.getSnapshot();
      if (!current()) return;
      await applySnapshot(refreshed);
      if (current()) notice = { tone: 'ok', text: copy.bindSaved };
    } catch (err) {
      if (!current()) return;
      if (bindingReload) notice = { tone: 'warn', text: copy.bindReload };
      else showError(err);
    } finally {
      bindingSaving = false;
    }
  }

  async function handleRetireSense(senseId: string) {
    try {
      notice = null;
      await applySnapshot(await ipc.retireSense(senseId));
      notice = { tone: 'ok', text: copy.senseRetiredNotice };
    } catch (err) {
      showError(err);
    }
  }

  function beginEditSense(sense: Sense) {
    splittingSenseId = null;
    mergingSenseId = null;
    if (editingSenseId === sense.id) {
      editingSenseId = null;
      return;
    }
    editingSenseId = sense.id;
    editSenseZh = sense.glosses['zh-CN'] ?? '';
    editSenseEn = sense.glosses.en ?? '';
    editSenseReg = sense.register ?? '';
    editSenseNote = sense.semanticNote ?? '';
  }

  async function confirmEditSense(sense: Sense) {
    if (!snapshot) return;
    const req = buildUpdateSenseCommitRequest({
      operationId: generateId('op'),
      expectedRevision: snapshot.currentRevision,
      existing: sense,
      edits: {
        zh: editSenseZh,
        en: editSenseEn,
        register: editSenseReg,
        semanticNote: editSenseNote,
      },
    });
    if (!req) return;
    try {
      notice = null;
      await ipc.commitOperation(req);
      await refreshSnapshot();
      editingSenseId = null;
      notice = { tone: 'ok', text: copy.senseEditSavedNotice };
    } catch (err) {
      showError(err);
    }
  }

  function beginSplitSense(sense: Sense) {
    editingSenseId = null;
    mergingSenseId = null;
    splittingSenseId = splittingSenseId === sense.id ? null : sense.id;
    splitFirstText = sense.glosses[locale] ?? sense.glosses['zh-CN'] ?? sense.glosses.en ?? '';
    splitSecondText = '';
  }

  async function confirmSplitSense(senseId: string) {
    if (!splitFirstText.trim() || !splitSecondText.trim()) return;
    try {
      notice = null;
      await applySnapshot(
        await ipc.splitSense(
          senseId,
          { [locale]: splitFirstText.trim() },
          { [locale]: splitSecondText.trim() },
        ),
      );
      splittingSenseId = null;
      splitFirstText = '';
      splitSecondText = '';
      notice = { tone: 'ok', text: copy.senseSplitNotice };
    } catch (err) {
      showError(err);
    }
  }

  function beginMergeSense(sense: Sense, siblings: Sense[]) {
    editingSenseId = null;
    splittingSenseId = null;
    if (mergingSenseId === sense.id) {
      mergingSenseId = null;
      return;
    }
    mergingSenseId = sense.id;
    const other = siblings.find((s) => s.id !== sense.id);
    mergeTargetSenseId = other?.id ?? '';
  }

  async function confirmMergeSense(sourceId: string) {
    if (!mergeTargetSenseId || mergeTargetSenseId === sourceId) return;
    try {
      notice = null;
      await applySnapshot(await ipc.mergeSenses(sourceId, mergeTargetSenseId));
      mergingSenseId = null;
      mergeTargetSenseId = '';
      notice = { tone: 'ok', text: copy.senseMergeNotice };
    } catch (err) {
      showError(err);
    }
  }

  async function handleCommitLexemeDraft(): Promise<boolean> {
    if (!snapshot || !lexFormDraft.spelling.trim()) return false;
    const snap = snapshot;
    const payload = { ...lexFormDraft };
    const fingerprint = [
      snap.projectId,
      payload.spelling.trim(),
      payload.ipa.trim(),
      (payload.pos ?? 'noun').trim(),
      payload.zh.trim(),
      payload.en.trim(),
      payload.register.trim(),
      payload.semanticNote.trim(),
      payload.privateNote.trim(),
    ].join('|');

    lexSubmitting = true;
    try {
      const outcome = await lexCommitGuard.submit(
        fingerprint,
        () => {
          const lexId = generateId('lex');
          const snsId = generateId('sns');
          const glosses: Record<string, string> = {};
          if (payload.zh.trim()) glosses['zh-CN'] = payload.zh.trim();
          if (payload.en.trim()) glosses.en = payload.en.trim();
          return {
            operationId: generateId('op'),
            expectedRevision: snap.currentRevision,
            summary: `add lexeme ${payload.spelling.trim()}`,
            mutations: [
              {
                op: 'upsert_lexeme',
                data: {
                  id: lexId,
                  citationSpelling: payload.spelling.trim(),
                  underlyingIpa: payload.ipa.trim() ? payload.ipa.trim() : null,
                  pos: (payload.pos ?? 'noun').trim() || 'noun',
                  retired: false,
                  privateNote: payload.privateNote.trim() ? payload.privateNote.trim() : null,
                },
              },
              {
                op: 'upsert_sense',
                data: {
                  id: snsId,
                  lexemeId: lexId,
                  glosses,
                  register: payload.register.trim() ? payload.register.trim() : null,
                  semanticNote: payload.semanticNote.trim() ? payload.semanticNote.trim() : null,
                  retired: false,
                },
              },
            ],
          };
        },
        async (req) => {
          let committedRevision: string;
          try {
            notice = null;
            const receipt = await ipc.commitOperation(req);
            committedRevision = receipt.revisionId;
          } catch (err) {
            showError(err);
            return {
              status: 'commit_failed',
              error: err,
              outcomeUncertain: !isDeterministicDomainRejection(err),
            };
          }
          try {
            await refreshSnapshot();
            return { status: 'committed', revisionId: committedRevision };
          } catch (err) {
            showError(err);
            return { status: 'committed_refresh_failed', revisionId: committedRevision, error: err };
          }
        },
      );

      if (outcome.status === 'committed') {
        lexLockedRev = null;
        lexOutcomeUncertain = false;
        if (outcome.shouldClearForm) {
          lexFormDraft = { ...EMPTY_LEX_DRAFT };
        }
        return true;
      }
      if (outcome.status === 'committed_refresh_failed') {
        lexLockedRev = outcome.revisionId;
        lexOutcomeUncertain = false;
      } else if (outcome.status === 'commit_failed') {
        lexOutcomeUncertain = outcome.outcomeUncertain;
      }
      return false;
    } finally {
      lexSubmitting = false;
    }
  }

  async function handleRetryLexRefresh() {
    const ok = await handleRetryRefreshSnapshot();
    if (ok) {
      const shouldClear = lexCommitGuard.markRefreshRecovered();
      lexLockedRev = null;
      lexOutcomeUncertain = false;
      if (shouldClear) {
        lexFormDraft = { ...EMPTY_LEX_DRAFT };
      }
    }
  }

  async function handleReloadCheckLex() {
    const res = await lexCommitGuard.reconcile(
      (req) => ipc.checkCommitReceipt(req),
      () => refreshSnapshot(),
    );
    if (res.status === 'reconciled_committed') {
      lexLockedRev = null;
      lexOutcomeUncertain = false;
      if (res.shouldClearForm) {
        lexFormDraft = { ...EMPTY_LEX_DRAFT };
      }
      notice = {
        tone: 'ok',
        text: interpolate(copy.submitReconcileCommitted, { rev: res.revisionId.slice(0, 12) }),
      };
    } else if (res.status === 'committed_refresh_failed') {
      lexLockedRev = res.revisionId;
      lexOutcomeUncertain = false;
      showError(res.error);
    } else if (res.status === 'not_found_keep_frozen') {
      lexOutcomeUncertain = true;
      notice = { tone: 'warn', text: copy.submitReconcileNotFound };
    } else if (res.status === 'payload_mismatch') {
      lexOutcomeUncertain = true;
      notice = {
        tone: 'danger',
        text: interpolate(copy.submitReconcileMismatch, { rev: res.revisionId.slice(0, 12) }),
      };
    } else if (res.status === 'in_flight') {
      notice = { tone: 'warn', text: copy.submitReconcileInFlight };
    } else if (res.status === 'check_failed') {
      lexOutcomeUncertain = true;
      showError(res.error);
    }
  }

  async function handleRetryRefreshSnapshot(): Promise<boolean> {
    try {
      notice = null;
      await refreshSnapshot();
      return true;
    } catch (err) {
      showError(err);
      return false;
    }
  }

  async function handleAddExtraSense() {
    if (!snapshot || !selectedLexeme) return;
    const glosses: Record<string, string> = {};
    if (extraSenseZh.trim()) glosses['zh-CN'] = extraSenseZh.trim();
    if (extraSenseEn.trim()) glosses.en = extraSenseEn.trim();
    if (Object.keys(glosses).length === 0) return;

    try {
      notice = null;
      await ipc.commitOperation({
        operationId: generateId('op'),
        expectedRevision: snapshot.currentRevision,
        summary: `add extra sense to ${selectedLexeme.citationSpelling}`,
        mutations: [
          {
            op: 'upsert_sense',
            data: {
              id: generateId('sns'),
              lexemeId: selectedLexeme.id,
              glosses,
              register: null,
              semanticNote: extraSenseNote.trim() ? extraSenseNote.trim() : null,
              retired: false,
            },
          },
        ],
      });
      extraSenseZh = '';
      extraSenseEn = '';
      extraSenseNote = '';
      await refreshSnapshot();
    } catch (err) {
      showError(err);
    }
  }

  async function handleSavePhonology(profile: PhonologyProfile): Promise<boolean> {
    try {
      notice = null;
      const updated = await ipc.updatePhonology(profile);
      phonologyDraft = createPhonologyDraft(updated.phonology);
      await applySnapshot(updated);
      notice = { tone: 'ok', text: copy.phonSavedNotice };
      return true;
    } catch (err) {
      showError(err);
      return false;
    }
  }

  async function handleAutoSeedCore(seed: number, count: number, minSyl: number, maxSyl: number) {
    try {
      notice = null;
      const res = await ipc.autoSeedCoreLexiconDetailed(seed, count, minSyl, maxSyl);
      await applySnapshot(res.snapshot);
      if (res.added > 0) {
        notice = {
          tone: res.ungenerated > 0 ? 'warn' : 'ok',
          text: copy.forgeAutoSeedDetailAdded
            .replace('{req}', String(res.requested))
            .replace('{added}', String(res.added))
            .replace('{skipped}', String(res.skippedCovered))
            .replace('{ungenerated}', String(res.ungenerated)),
        };
      } else {
        notice = {
          tone: 'warn',
          text: copy.forgeAutoSeedDetailZero
            .replace('{skipped}', String(res.skippedCovered))
            .replace('{ungenerated}', String(res.ungenerated)),
        };
      }
    } catch (err) {
      showError(err);
    }
  }

  function consumeConfirmedForgeCandidate(candidateId: string | null) {
    if (!candidateId) return;
    const remaining = consumeCandidateById(forgeCandidates, candidateId);
    forgeCandidates = remaining;
    forgeSelectedCandidateId = nextSelectedCandidateId(remaining, forgeSelectedCandidateId);
    if (forgePendingCandidateId === candidateId) {
      forgePendingCandidateId = null;
    }
  }

  function buildLexemeAdoptRequest(
    snap: ProjectSnapshot,
    spelling: string,
    ipa: string | null,
    zh: string,
    en: string,
    pos: string,
    summaryPrefix: string,
  ): CommitRequest {
    const lexId = generateId('lex');
    const glosses: Record<string, string> = {};
    if (zh) glosses['zh-CN'] = zh;
    if (en) glosses.en = en;
    return {
      operationId: generateId('op'),
      expectedRevision: snap.currentRevision,
      summary: `${summaryPrefix} ${spelling}`,
      mutations: [
        {
          op: 'upsert_lexeme',
          data: {
            id: lexId,
            citationSpelling: spelling,
            underlyingIpa: ipa,
            pos,
            retired: false,
            privateNote: null,
          },
        },
        {
          op: 'upsert_sense',
          data: {
            id: generateId('sns'),
            lexemeId: lexId,
            glosses,
            register: null,
            semanticNote: null,
            retired: false,
          },
        },
      ],
    };
  }

  async function handleAdoptForgeRoot(
    item: ForgeCandidateItem,
    concept: CoreConcept | null,
  ): Promise<boolean> {
    if (!snapshot || forgeRootSubmitting || forgeRootLockedRev || forgeRootOutcomeUncertain) return false;
    if (!forgeReportMeta || !phonologyDraft ||
        forgeReportMeta.phonologyDigest !== computePhonologyDigest(snapshot.phonology) ||
        isPhonologyDraftDirty(phonologyDraft, snapshot.phonology) ||
        !forgeCandidates.some((candidate) => candidate.id === item.id) ||
        (concept && isConceptCovered(concept, snapshot.senses))) return false;
    const snap = snapshot;
    const cleanSpelling = item.candidate.spelling.trim();
    if (!cleanSpelling) return false;
    const cleanIpa = item.candidate.ipaSpaced.trim() ? item.candidate.ipaSpaced.trim() : null;
    const cleanZh = concept?.zh.trim() ?? '';
    const cleanEn = concept?.en.trim() ?? '';
    const pos = concept?.pos ?? 'noun';
    const fingerprint = `${snap.projectId}|root|${item.id}|${cleanSpelling}|${cleanIpa ?? ''}|${concept?.id ?? 0}`;

    return submitForgeRoot(item.id, {
      fingerprint,
      build: () => buildLexemeAdoptRequest(snap, cleanSpelling, cleanIpa, cleanZh, cleanEn, pos, 'adopt root'),
    });
  }

  async function retryPendingForgeRoot() {
    if (!snapshot || !forgePendingCandidateId || !forgeRootOutcomeUncertain) return;
    await submitForgeRoot(forgePendingCandidateId);
  }

  async function submitForgeRoot(
    candidateId: string,
    fresh?: { fingerprint: string; build: () => CommitRequest },
  ): Promise<boolean> {
    if (forgeRootSubmitting || forgeRootLockedRev) return false;
    const guardState = forgeRootCommitGuard.getState();
    if (guardState.submitting || guardState.reconciling) return false;
    const execute = async (req: CommitRequest): Promise<FrozenExecuteResult> => {
      let committedRevision: string;
      try {
        notice = null;
        const receipt = await ipc.commitForgeRoot(req);
        committedRevision = receipt.revisionId;
      } catch (err) {
        showError(err);
        return {
          status: 'commit_failed',
          error: err,
          outcomeUncertain: !isDeterministicDomainRejection(err),
        };
      }
      try {
        await refreshSnapshot();
        return { status: 'committed', revisionId: committedRevision };
      } catch (err) {
        // Committed on disk, only list refresh failed (`3BR05`, `W3`) — NEVER claim "unsaved"!
        notice = {
          tone: 'warn',
          text: interpolate(copy.forgeRefreshFailedBanner, { rev: committedRevision.slice(0, 12) }),
        };
        return { status: 'committed_refresh_failed', revisionId: committedRevision, error: err };
      }
    };

    forgeRootSubmitting = true;
    try {
      if (fresh) forgePendingCandidateId = candidateId;
      const outcome = fresh
        ? await forgeRootCommitGuard.submit(fresh.fingerprint, fresh.build, execute)
        : await forgeRootCommitGuard.retryPending(execute);
      if (!outcome) return false;

      if (outcome.status === 'committed') {
        forgeRootLockedRev = null;
        forgeRootOutcomeUncertain = false;
        consumeConfirmedForgeCandidate(candidateId);
        return true;
      }
      if (outcome.status === 'committed_refresh_failed') {
        forgeRootLockedRev = outcome.revisionId;
        forgeRootOutcomeUncertain = false;
        consumeConfirmedForgeCandidate(candidateId);
        return false;
      }
      if (outcome.status === 'commit_failed') {
        forgeRootOutcomeUncertain = outcome.outcomeUncertain;
        if (!outcome.outcomeUncertain) {
          forgePendingCandidateId = null;
        }
      }
      return false;
    } finally {
      forgeRootSubmitting = false;
    }
  }

  async function handleRetryForgeRootRefresh() {
    const ok = await handleRetryRefreshSnapshot();
    if (ok) {
      forgeRootCommitGuard.markRefreshRecovered();
      forgeRootLockedRev = null;
      forgeRootOutcomeUncertain = false;
      forgePendingCandidateId = null;
    }
  }

  async function handleReloadCheckForgeRoot() {
    const targetCandidateId = forgePendingCandidateId;
    const res = await forgeRootCommitGuard.reconcile(
      (req) => ipc.checkCommitReceipt(req),
      () => refreshSnapshot(),
    );
    if (res.status === 'reconciled_committed') {
      forgeRootLockedRev = null;
      forgeRootOutcomeUncertain = false;
      consumeConfirmedForgeCandidate(targetCandidateId);
      notice = {
        tone: 'ok',
        text: interpolate(copy.submitReconcileCommitted, { rev: res.revisionId.slice(0, 12) }),
      };
    } else if (res.status === 'committed_refresh_failed') {
      forgeRootLockedRev = res.revisionId;
      forgeRootOutcomeUncertain = false;
      consumeConfirmedForgeCandidate(targetCandidateId);
      notice = {
        tone: 'warn',
        text: interpolate(copy.forgeRefreshFailedBanner, { rev: res.revisionId.slice(0, 12) }),
      };
    } else if (res.status === 'not_found_keep_frozen') {
      forgeRootOutcomeUncertain = true;
      notice = { tone: 'warn', text: copy.submitReconcileNotFound };
    } else if (res.status === 'payload_mismatch') {
      forgeRootOutcomeUncertain = true;
      notice = {
        tone: 'danger',
        text: interpolate(copy.submitReconcileMismatch, { rev: res.revisionId.slice(0, 12) }),
      };
    } else if (res.status === 'in_flight') {
      notice = { tone: 'warn', text: copy.submitReconcileInFlight };
    } else if (res.status === 'check_failed') {
      forgeRootOutcomeUncertain = true;
      showError(res.error);
    }
  }

  async function handleAdoptScratchpad(payload: ScratchpadAdoptionPayload): Promise<boolean> {
    if (!snapshot) return false;
    const snap = snapshot;
    const cleanSpelling = payload.spelling.trim();
    if (!cleanSpelling) return false;
    const cleanIpa = payload.ipa && payload.ipa.trim() ? payload.ipa.trim() : null;
    const fingerprint = `${snap.projectId}|scratch|${cleanSpelling}|${cleanIpa ?? '__spelling_only__'}`;

    scratchSubmitting = true;
    try {
      const outcome = await scratchCommitGuard.submit(
        fingerprint,
        () => buildLexemeAdoptRequest(snap, cleanSpelling, cleanIpa, '', '', 'noun', 'adopt scratchpad'),
        async (req) => {
          let committedRevision: string;
          try {
            notice = null;
            const receipt = await ipc.commitOperation(req);
            committedRevision = receipt.revisionId;
          } catch (err) {
            showError(err);
            return {
              status: 'commit_failed',
              error: err,
              outcomeUncertain: !isDeterministicDomainRejection(err),
            };
          }
          try {
            await refreshSnapshot();
            return { status: 'committed', revisionId: committedRevision };
          } catch (err) {
            // Committed on disk, only list refresh failed (`3BR05`, `W3`) — NEVER claim "unsaved"!
            notice = {
              tone: 'warn',
              text: interpolate(copy.scratchRefreshFailedBanner, { rev: committedRevision.slice(0, 12) }),
            };
            return { status: 'committed_refresh_failed', revisionId: committedRevision, error: err };
          }
        },
      );

      if (outcome.status === 'committed') {
        scratchLockedRev = null;
        scratchOutcomeUncertain = false;
        if (outcome.shouldClearForm) {
          scratchInput = '';
        }
        return true;
      }
      if (outcome.status === 'committed_refresh_failed') {
        scratchLockedRev = outcome.revisionId;
        scratchOutcomeUncertain = false;
        return false;
      }
      if (outcome.status === 'commit_failed') {
        scratchOutcomeUncertain = outcome.outcomeUncertain;
      }
      return false;
    } finally {
      scratchSubmitting = false;
    }
  }

  async function handleRetryScratchRefresh() {
    const ok = await handleRetryRefreshSnapshot();
    if (ok) {
      scratchCommitGuard.markRefreshRecovered();
      scratchLockedRev = null;
      scratchOutcomeUncertain = false;
    }
  }

  async function handleReloadCheckScratch() {
    const res = await scratchCommitGuard.reconcile(
      (req) => ipc.checkCommitReceipt(req),
      () => refreshSnapshot(),
    );
    if (res.status === 'reconciled_committed') {
      scratchLockedRev = null;
      scratchOutcomeUncertain = false;
      notice = {
        tone: 'ok',
        text: interpolate(copy.submitReconcileCommitted, { rev: res.revisionId.slice(0, 12) }),
      };
    } else if (res.status === 'committed_refresh_failed') {
      scratchLockedRev = res.revisionId;
      scratchOutcomeUncertain = false;
      notice = {
        tone: 'warn',
        text: interpolate(copy.scratchRefreshFailedBanner, { rev: res.revisionId.slice(0, 12) }),
      };
    } else if (res.status === 'not_found_keep_frozen') {
      scratchOutcomeUncertain = true;
      notice = { tone: 'warn', text: copy.submitReconcileNotFound };
    } else if (res.status === 'payload_mismatch') {
      scratchOutcomeUncertain = true;
      notice = {
        tone: 'danger',
        text: interpolate(copy.submitReconcileMismatch, { rev: res.revisionId.slice(0, 12) }),
      };
    } else if (res.status === 'in_flight') {
      notice = { tone: 'warn', text: copy.submitReconcileInFlight };
    } else if (res.status === 'check_failed') {
      scratchOutcomeUncertain = true;
      showError(res.error);
    }
  }

  async function handleSaveRuleDraft(req: DraftSaveRequest, silent = false) {
    if (!snapshot) {
      throw new Error('no_open_project');
    }
    try {
      if (!silent) notice = null;
      const saved = await ipc.saveDraft(
        req.projectId,
        req.sessionToken,
        req.clientSeq,
        req.key,
        req.content,
      );
      // Update only the persisted draft slot in place when the same session is still open;
      // NEVER clobber newer local edits or trigger redundant full snapshot resets (`3B01`).
      if (
        snapshot &&
        snapshot.projectId === req.projectId &&
        (snapshot.sessionToken ?? 0) === req.sessionToken
      ) {
        const rest = snapshot.drafts.filter((d) => d.key !== saved.key);
        snapshot = { ...snapshot, drafts: [...rest, saved] };
        diskConfirmed = true;
      }
      if (!silent) notice = { tone: 'ok', text: copy.noticeDraftSaved };
    } catch (err) {
      showError(err);
      throw err;
    }
  }

  async function handleStartTempB(
    label: string,
    ruleSource: string,
    vowels: string[],
    paused: boolean,
  ) {
    try {
      notice = null;
      await applySnapshot(await ipc.startTempCandidate(label, ruleSource, vowels, paused));
      notice = { tone: 'ok', text: copy.noticeCandidateStarted };
    } catch (err) {
      showError(err);
    }
  }

  async function handleDiscardTempB() {
    try {
      notice = null;
      await applySnapshot(await ipc.discardTempCandidate());
      notice = { tone: 'ok', text: copy.noticeCandidateDiscarded };
    } catch (err) {
      showError(err);
    }
  }

  async function handleAdoptTempB(
    expectedCandidateId?: string,
    expectedCandidateDigest?: string,
    reviewedReportId?: string | null,
    acknowledgedCanonIds: string[] = [],
  ): Promise<CandidateAdoptOutcome | null> {
    if (!snapshot?.tempCandidate) return null;
    const cand = snapshot.tempCandidate;
    if (
      (expectedCandidateId && cand.id !== expectedCandidateId) ||
      (expectedCandidateDigest && cand.digest !== expectedCandidateDigest)
    ) {
      notice = { tone: 'warn', text: copy.candidateStale };
      return null;
    }
    notice = null;
    const result = await candidateAdoptGuard.adopt(
      {
        expectedRevision: cand.baseRevision,
        candidateId: cand.id,
        candidateDigest: cand.digest,
        reviewedReportId: reviewedReportId ?? null,
        acknowledgedCanonIds,
      },
      async (req) => {
        let receipt;
        try {
          receipt = await ipc.adoptTempCandidate(req);
        } catch (err) {
          showError(err);
          return { status: 'adopt_failed', error: err };
        }
        try {
          await refreshSnapshot();
          adoptedRefreshLockRev = null;
          notice = { tone: 'ok', text: copy.noticeCandidateAdopted };
          return {
            status: 'adopted',
            revisionId: receipt.revisionId,
            replayed: receipt.replayed,
          };
        } catch (err) {
          adoptedRefreshLockRev = receipt.revisionId;
          showError(err);
          return {
            status: 'adopted_refresh_failed',
            revisionId: receipt.revisionId,
            replayed: receipt.replayed,
            error: err,
          };
        }
      },
    );
    if (result.status === 'blocked_locked') {
      adoptedRefreshLockRev = result.revisionId;
      return null;
    }
    return result;
  }

  async function handleRetryAdoptRefresh() {
    const ok = await handleRetryRefreshSnapshot();
    if (ok) {
      candidateAdoptGuard.markRefreshRecovered();
      adoptedRefreshLockRev = null;
      notice = { tone: 'ok', text: copy.noticeCandidateAdopted };
    }
  }

  async function handleUndo() {
    try {
      notice = null;
      await ipc.undoFormal();
      await refreshSnapshot();
    } catch (err) {
      showError(err);
    }
  }

  async function handleRedo() {
    try {
      notice = null;
      await ipc.redoFormal();
      await refreshSnapshot();
    } catch (err) {
      showError(err);
    }
  }

  const upcomingEdition = $derived(nextEdition(snapshot?.editions ?? []));
  let publishing = $state(false);

  async function handlePublishEdition() {
    if (!snapshot || publishing) return;
    const { projectId, sessionToken } = snapshot;
    const { id, label } = upcomingEdition;
    publishing = true;
    try {
      notice = null;
      const published = await ipc.publishEdition(id, label);
      if (snapshot?.projectId !== projectId || snapshot.sessionToken !== sessionToken) return;
      // Publication only appends a frozen edition. Use the committed row directly
      // instead of fetching all previously published bodies a second time.
      if (!snapshot.editions.some((ed) => ed.id === published.id)) {
        snapshot.editions.push(published);
      }
      notice = { tone: 'ok', text: interpolate(copy.noticePublishedOk, { label: published.label }) };
    } catch (err) {
      if (snapshot?.projectId === projectId && snapshot.sessionToken === sessionToken) showError(err);
    } finally {
      publishing = false;
    }
  }

  let backupBusy = $state(false);

  async function handleExportBackup() {
    if (!snapshot || backupBusy) return;
    const { projectId, sessionToken, name } = snapshot;
    const current = () => snapshot?.projectId === projectId && snapshot?.sessionToken === sessionToken;
    backupBusy = true;
    try {
      const dest = await pickSaveProjectPath(backupName(name), copy.topbarBackup);
      if (!dest || !current()) return;
      notice = null;
      const summary = await ipc.exportBackup(dest);
      if (!current() || summary.projectId !== projectId) return;
      notice = {
        tone: 'ok',
        text: interpolate(copy.noticeBackupOk, {
          lex: summary.lexemeCount,
          blk: summary.blockCount,
        }),
      };
    } catch (err) {
      // A failed export does not change the original project's save status.
      if (current()) notice = {
        tone: 'danger',
        text: isDiagnostic(err) && err.params.detail?.startsWith('backup_')
          ? formatDiagnostic(locale, err) : copy.ruleDetails.backup_failed,
      };
    } finally {
      backupBusy = false;
    }
  }

  onMount(() => {
    let unlistenClose: (() => void) | null = null;
    void (async () => {
      try {
        const [eng, refCat] = await Promise.all([ipc.engineInfo(), ipc.getReferenceCatalog()]);
        info = eng;
        catalog = refCat;
      } catch {
        info = { version: '0.2.0-dev', storageFormat: 3, bundledManifestCount: 3 };
      }

      if (isTauriRuntime()) {
        try {
          const win = getCurrentWindow();
          unlistenClose = await win.onCloseRequested(async (event) => {
            if (!leaveGuard.hasAnyPending() && !leaveGuard.isBusy()) {
              return;
            }
            event.preventDefault();
            await runAfterDraftFlush(async () => {
              try {
                await ipc.closeProject();
              } catch {
                // Best-effort close before destroying window
              }
              await win.destroy();
            }, 'close');
          });
        } catch {
          // Non-desktop runtime fallback
        }
      }
    })();

    return () => {
      unlistenClose?.();
      ruleDraftController.dispose();
    };
  });
</script>

<svelte:window onkeydown={handleDrawerKeydown} />

<div class="studio-root">
  <!-- Unified Camellia Topbar (48px) -->
  <header class={['topbar', !snapshot && 'topbar-welcome']}>
    <div class="topbar-left">
      {#if snapshot}
        <button
          type="button"
          class="emblem-home-btn"
          onclick={handleCloseProject}
          title={copy.topbarBackHomeTooltip}
          aria-label={copy.topbarBackHomeTooltip}
        >
          <img src="/brand/Emblem.svg" alt="Telysta" width="24" height="24" />
        </button>
        <span class="topbar-sep" aria-hidden="true">/</span>
        <span class="project-pill">{snapshot.name}</span>

        {#if !isTauriRuntime()}
          <StatusBadge tone="warn" label={copy.statusWebPreview} />
        {:else if diskConfirmed}
          <StatusBadge tone="ok" label={copy.statusSavedDisk} />
        {:else}
          <StatusBadge tone="warn" label={copy.statusUnsaved} />
        {/if}
      {:else}
        <span class="offline-subtle">{copy.offlineBadge}</span>
      {/if}
    </div>

    <div class="topbar-right">
      {#if snapshot}
        <Button variant="ghost" size="sm" onclick={handleUndo} title={copy.topbarUndo}>
          <Icons name="undo" size={15} />
          <span>{copy.topbarUndo}</span>
        </Button>
        <Button variant="ghost" size="sm" onclick={handleRedo} title={copy.topbarRedo}>
          <Icons name="redo" size={15} />
          <span>{copy.topbarRedo}</span>
        </Button>
        {#if inspectorTarget}
          <Button
            variant="ghost"
            size="sm"
            onclick={() => (showInspector = !showInspector)}
            title={copy.toggleInspector}
          >
            <Icons name="panel" size={15} />
          </Button>
        {/if}
      {/if}

      <Button
        variant="ghost"
        size="sm"
        onclick={() => applyUiZoom(cycleUiZoom(uiZoom))}
        title={copy.topbarZoomTooltip}
      >
        <span class="zoom-pill-txt">{uiZoom}%</span>
      </Button>

      <Button variant="ghost" size="sm" onclick={() => (showGlossary = true)}>
        <span>? {copy.topbarGlossaryBtn}</span>
      </Button>

      <Button
        variant="secondary"
        size="sm"
        onclick={() => (locale = locale === 'zh-CN' ? 'en' : 'zh-CN')}
      >
        <Icons name="globe" size={14} />
        <span>{copy.localeToggle}</span>
      </Button>
    </div>
  </header>

  {#if leaveGuardBlock}
    <div class="leave-backdrop" role="presentation" onclick={handleCancelBlockedTransition}></div>
    <div
      bind:this={leaveModalEl}
      class="leave-modal"
      role="dialog"
      aria-modal="true"
      aria-label={leaveGuardBlock.trigger === 'close' ? copy.leaveGuardTitleClose : copy.leaveGuardTitleSwitch}
    >
      <div class="leave-modal-head">
        <h2 class="serif-title">
          {leaveGuardBlock.trigger === 'close' ? copy.leaveGuardTitleClose : copy.leaveGuardTitleSwitch}
        </h2>
        <p class="leave-modal-sub">{copy.leaveGuardSubtitle}</p>
      </div>

      <ul class="leave-item-list">
        {#each leaveGuardBlock.items as item (item.id)}
          <li class="leave-item-row">
            <span class="leave-item-source">{formatLeaveSource(item.source)}</span>
            <StatusBadge
              tone={item.kind === 'in_flight' || item.kind === 'uncertain' ? 'danger' : 'warn'}
              label={formatLeaveKind(item.kind)}
            />
          </li>
        {/each}
      </ul>

      {#if !leaveGuardBlock.canDiscard}
        <p class="leave-blocked-hint" role="alert">{copy.leaveGuardDiscardBlockedHint}</p>
      {/if}

      {#if showCopyFallbackBox && leaveGuardBlock.copyableSummary}
        <label class="leave-copy-box">
          <span>{copy.leaveGuardCopyFallbackLabel}</span>
          <textarea readonly rows={4} value={leaveGuardBlock.copyableSummary}></textarea>
        </label>
      {/if}

      <div class="leave-modal-actions">
        <Button variant="primary" size="sm" onclick={handleCancelBlockedTransition}>
          {copy.leaveGuardCancelBtn}
        </Button>
        <Button variant="secondary" size="sm" onclick={() => void handleRetryBlockedTransition()}>
          {copy.leaveGuardRetryBtn}
        </Button>
        {#if leaveGuardBlock.copyableSummary}
          <Button variant="secondary" size="sm" onclick={() => void handleCopyBlockedDraft()}>
            {copy.leaveGuardCopyBtn}
          </Button>
        {/if}
        <Button
          variant="danger"
          size="sm"
          disabled={!leaveGuardBlock.canDiscard}
          onclick={() => void handleDiscardBlockedTransition()}
        >
          {copy.leaveGuardDiscardBtn}
        </Button>
      </div>
    </div>
  {/if}

  {#if notice}
    <div class="toast-float" role={notice.tone === 'danger' ? 'alert' : 'status'}>
      <span class={['notice-text', notice.tone]}>{notice.text}</span>
      <button type="button" class="toast-close" onclick={() => (notice = null)} aria-label={copy.dismissNotice}>
        <Icons name="close" size={14} />
      </button>
    </div>
  {/if}

  {#if !snapshot}
    <WelcomeLauncher
      {locale}
      {busy}
      onCreateWithDialog={handleCreateWithDialog}
      onOpenWithDialog={handleOpenWithDialog}
      onLoadDemo={handleLoadDemo}
      onCreateAtPath={handleCreateAtPath}
      onOpenAtPath={handleOpenAtPath}
    />
  {:else}
    <!-- Full-Width Adaptive 3-Pane Camellia Studio (Overlay Drawer on <= 960px, `3B11`) -->
    <div class={['studio-grid', (!inspectorVisible || isNarrowViewport) && 'no-inspector']}>
      <!-- Pane 1: Left Navigation & Live Entity Outline -->
      <aside class="sidebar" inert={inspectorIsOverlayDrawer}>
        <div class="nav-group">
          <div class="nav-heading">{copy.navSectionWorkspace}</div>
          {#each navItems as item}
            <button
              type="button"
              class={['nav-item', activeSection === item.id && 'active']}
              aria-current={activeSection === item.id ? "page" : undefined}
              onclick={() => selectSection(item.id)}
            >
              <Icons name={item.icon} size={16} />
              <span class="nav-label">{item.label}</span>
              {#if item.count !== undefined}
                <span class="nav-count">{item.count}</span>
              {/if}
            </button>
          {/each}
        </div>

        <div class="outline-group">
          {#if activeSection === 'story' && snapshot.blocks.length > 0}
            <div class="nav-heading">{copy.navOutlineBlocks}</div>
            {#each snapshot.blocks as blk, idx (blk.id)}
              <button type="button" class="outline-item" aria-current={outlineBlockId === blk.id ? 'location' : undefined}
                onclick={() => locateBlock(blk.id)}>
                <span class="outline-idx">#{idx + 1}</span>
                <span class="outline-text">{blk.rawText.slice(0, 60)}</span>
              </button>
            {/each}
          {:else if activeSection === 'editions' && snapshot.editions.length > 0}
            <div class="nav-heading">{copy.navOutlineEditions}</div>
            {#each snapshot.editions as ed}
              <button type="button" class="outline-item edition-link" onclick={() => reader?.openEdition(ed.id)}>
                <bdi title={ed.label}>{ed.label}</bdi>
                <code title={ed.pinnedRevision}>{ed.pinnedRevision.slice(0, 10)}</code>
              </button>
            {/each}
          {/if}
        </div>

        <div class="sidebar-footer">
          {#if info}
            <div class="engine-meta">
              {copy.engineVersion} {info.version} · v{info.storageFormat}
            </div>
          {/if}
        </div>
      </aside>

      <!-- Pane 2: Fluid Center Canvas with Container Queries -->
      <main class="center-canvas" aria-label={navItems.find(item => item.id === activeSection)?.label} inert={inspectorIsOverlayDrawer}>
        {#if activeSection === 'story'}
          <WriterView
            {locale}
            {snapshot}
            {watchedEvals}
            {watchedEvalError}
            onRetryWatched={syncWatched}
            returnContextLabel={lexiconReturnContext?.label ?? null}
            onReturnToLexicon={handleReturnToLexicon}
            onDismissReturnBar={() => (lexiconReturnContext = null)}
            {focusOccurrenceRequest}
            {selectedOccurrenceId}
            bind:newBlockDraft
            {newBlockSubmitting}
            {newBlockLockedRev}
            {newBlockOutcomeUncertain}
            onNewBlockEdited={() => newBlockCommitGuard.noteEdited()}
            onSubmitNewBlock={() => void handleCommitNewBlock()}
            onRetryNewBlockRefresh={() => void handleRetryNewBlockRefresh()}
            onReloadCheckNewBlock={() => void handleReloadCheckNewBlock()}
            bind:editBlockDraft
            {editBlockSubmitting}
            {editBlockLockedRev}
            {editBlockOutcomeUncertain}
            onEditBlockEdited={() => editBlockCommitGuard.noteEdited()}
            onBeginEditBlock={(blk) => {
              if (editBlockSubmitting || editBlockOutcomeUncertain || editBlockLockedRev) {
                notice = { tone: 'warn', text: copy.submitUncertainBanner };
                return;
              }
              if (editBlockDraft.blockId === blk.id) return;
              if (editBlockDraft.blockId) {
                const saved = snapshot?.blocks.find((b) => b.id === editBlockDraft.blockId);
                if (editBlockDraft.text !== saved?.rawText || editBlockCommitGuard.getState().hasPinnedRequest) {
                  notice = { tone: 'warn', text: copy.blockPendingEdit };
                  return;
                }
              }
              editBlockDraft = { blockId: blk.id, text: blk.rawText };
              editBlockOutcomeUncertain = false;
              editBlockLockedRev = null;
              editBlockCommitGuard.bindScope(
                `${snapshot?.projectId ?? 'none'}:${snapshot?.sessionToken ?? 0}:edit_block`,
              );
            }}
            onCancelEditBlock={() => {
              if (editBlockSubmitting || editBlockOutcomeUncertain || editBlockLockedRev) {
                notice = { tone: 'warn', text: copy.submitUncertainBanner };
                return;
              }
              if (notice?.text === copy.blockPendingEdit) notice = null;
              editBlockDraft = { blockId: null, text: '' };
              editBlockOutcomeUncertain = false;
              editBlockLockedRev = null;
              editBlockCommitGuard.bindScope(
                `${snapshot?.projectId ?? 'none'}:${snapshot?.sessionToken ?? 0}:edit_block`,
              );
            }}
            onSaveEditBlock={() => void handleSaveBlockEdit()}
            onRetryEditBlockRefresh={() => void handleRetryEditBlockRefresh()}
            onReloadCheckEditBlock={() => void handleReloadCheckEditBlock()}
            onSelectOccurrence={selectOccurrence}
            onSplitBlock={handleSplitBlock}
            onDuplicateBlock={handleDuplicateBlock}
            onMoveBlock={handleMoveBlock}
          />
        {:else if activeSection === 'phonology' && phonologyDraft}
          <PhonologyForgeView
            {locale}
            {snapshot}
            {catalog}
            bind:phonologyDraft
            bind:seedStr={forgeSeedStr}
            bind:genCountStr={forgeGenCountStr}
            bind:minSyl={forgeMinSyl}
            bind:maxSyl={forgeMaxSyl}
            {forgeReportMeta}
            {forgeCandidates}
            bind:selectedCandidateId={forgeSelectedCandidateId}
            bind:selectedConceptId={forgeSelectedConceptId}
            {forgeRootSubmitting}
            {forgeRootLockedRev}
            {forgeRootOutcomeUncertain}
            bind:scratchInput
            bind:scratchMode
            {scratchSubmitting}
            {scratchLockedRev}
            {scratchOutcomeUncertain}
            onScratchEdited={() => scratchCommitGuard.noteEdited()}
            onGenerateCandidatesDone={(meta, items) => {
              forgeReportMeta = meta;
              forgeCandidates = items;
              forgeSelectedCandidateId = items[0]?.id ?? null;
            }}
            onSavePhonology={handleSavePhonology}
            onAutoSeedCore={handleAutoSeedCore}
            onAdoptForgeRoot={handleAdoptForgeRoot}
            onRetryPendingForgeRoot={() => void retryPendingForgeRoot()}
            onRetryForgeRootRefresh={() => void handleRetryForgeRootRefresh()}
            onReloadCheckForgeRoot={() => void handleReloadCheckForgeRoot()}
            onAdoptScratchpad={handleAdoptScratchpad}
            onRetryScratchRefresh={() => void handleRetryScratchRefresh()}
            onReloadCheckScratch={() => void handleReloadCheckScratch()}
          />
        {:else if activeSection === 'lexicon'}
          <LexiconView
            {locale}
            {snapshot}
            ipaCatalog={catalog.ipaCatalog}
            {selectedLexemeId}
            {focusLexemeRequest}
            bind:lexiconQuery
            bind:searchMode={lexiconSearchMode}
            bind:page={lexiconPage}
            bind:pageSize={lexiconPageSize}
            bind:autoFitPageSize={lexiconAutoFit}
            bind:showAddDrawer={lexShowAddDrawer}
            bind:draft={lexFormDraft}
            submitting={lexSubmitting}
            lockedRevisionId={lexLockedRev}
            outcomeUncertain={lexOutcomeUncertain}
            onDraftEdited={() => lexCommitGuard.noteEdited()}
            onSelectLexeme={selectLexeme}
            onSubmitLexeme={() => void handleCommitLexemeDraft()}
            onRetryRefresh={() => void handleRetryLexRefresh()}
            onReloadCheckUncertain={() => void handleReloadCheckLex()}
          />
        {:else if activeSection === 'rules'}
          <RuleBuilder
            {locale}
            projectId={snapshot.projectId}
            sessionToken={snapshot.sessionToken ?? 0}
            currentRevision={snapshot.currentRevision}
            projectPhonology={snapshot.phonology}
            ipaCatalog={catalog.ipaCatalog}
            ruleDsl={ruleDraftDsl}
            ruleVowels={ruleDraftVowels}
            rulePaused={ruleDraftPaused}
            draftStatus={ruleDraftStatus}
            hasRecoverableDraft={Boolean(recoverableRuleDraft)}
            tempCandidate={snapshot.tempCandidate}
            {adoptedRefreshLockRev}
            bind:evoFilter
            bind:evoExpandedLexemeId
            bind:evoPage
            bind:evoPageSize
            bind:evoAutoFit
            onDraftChange={updateSessionRuleDraft}
            onSaveDraftNow={() => void handleManualSaveRuleDraft()}
            onRetryDraftSave={() => void ruleDraftController.flush()}
            onRevertToStagedB={handleRevertEditorToStagedB}
            onRecoverPreRevertDraft={handleRecoverPreRevertDraft}
            onStartTempB={handleStartTempB}
            onDiscardTempB={handleDiscardTempB}
            onAdoptTempB={(candId, candDigest, reportId, ackIds) =>
              void handleAdoptTempB(candId, candDigest, reportId, ackIds)}
            onRetryAdoptRefresh={() => void handleRetryAdoptRefresh()}
            onJumpToLexeme={(id) => {
              const found = snapshot?.lexemes.find((l) => l.id === id);
              if (found) {
                activeSection = 'lexicon';
                selectedLexemeId = found.id;
                selectedOccurrenceId = null;
                showInspector = !isNarrowViewport;
                focusLexemeRequest = {
                  lexemeId: found.id,
                  nonce: ++jumpNonce,
                  clearFilterIfHidden: true,
                };
              }
            }}
            onGoToForge={() => selectSection('phonology')}
            onGoToLexicon={() => selectSection('lexicon')}
          />
        {:else}
          <EditionsView
            bind:this={reader}
            {locale}
            editions={snapshot.editions}
            nextLabel={upcomingEdition.label}
            {publishing}
            onPublish={handlePublishEdition}
            {backupBusy}
            onExportBackup={handleExportBackup}
          />
        {/if}
      </main>

      <!-- Pane 3: On-Demand Contextual Inspector (Overlay drawer at <= 960px, `3B11`) -->
      {#if inspectorVisible}
        {#if inspectorIsOverlayDrawer}
          <div class="drawer-backdrop" role="presentation" onclick={closeInspector}></div>
        {/if}
        <aside
          bind:this={inspectorEl}
          class={['inspector', inspectorIsOverlayDrawer && 'drawer-mode']}
          role={inspectorIsOverlayDrawer ? 'dialog' : undefined}
          aria-modal={inspectorIsOverlayDrawer ? 'true' : undefined}
          aria-label={copy.inspectorTitle}
        >
          <div class="inspector-header">
            <h2>{copy.inspectorTitle}</h2>
            <Button variant="ghost" size="sm" onclick={closeInspector} title={copy.blockCancelBtn}>
              <Icons name="close" size={14} />
            </Button>
          </div>

          {#if selectedOccurrence}
            <section class="insp-card highlight-card">
              <div class="insp-label">{copy.inspectorSelectedOccurrence}</div>
              <div class="insp-hero">{selectedOccurrence.surface}</div>
              <div class="insp-badges">
                {#if selectedOccurrence.spellingConfirmed}
                  <StatusBadge tone="brand" label={copy.spellingConfirmedTag} />
                {/if}
                {#if selectedOccurrence.needsReview}
                  <StatusBadge tone="warn" label={copy.needsReviewTag} />
                {/if}
                {#if !selectedOccurrence.lexemeId}
                  <StatusBadge tone="compare" label={copy.pronunciationUnknown} />
                {/if}
              </div>

              {#if repairNeeded}
                {#key selectedOccurrence.id}
                  <PassageLocation {locale} matches={locations} bind:start={locationStart} disabled={bindingSaving || bindingReload} />
                {/key}
              {/if}

              <label class="insp-field">
                <span>{copy.bindLexemeLabel}</span>
                <select
                  class="insp-select"
                  disabled={bindingSaving || bindingReload}
                  bind:value={bindLexemeId}
                  onchange={() => {
                    if (
                      !bindLexemeId ||
                      !snapshot?.senses.some((s) => s.id === bindSenseId && s.lexemeId === bindLexemeId)
                    ) {
                      bindSenseId = '';
                    }
                  }}
                >
                  <option value="">{copy.bindUnbound}</option>
                  {#each snapshot.lexemes as lex}
                    <option value={lex.id}>
                      {lex.citationSpelling} {lex.underlyingIpa ? `(/${lex.underlyingIpa}/)` : ''}
                    </option>
                  {/each}
                </select>
              </label>

              {#if bindLexemeId}
                <label class="insp-field">
                  <span>{copy.bindSenseLabel}</span>
                  <select class="insp-select" disabled={bindingSaving || bindingReload} bind:value={bindSenseId}>
                    <option value="">{copy.bindUnbound}</option>
                    {#each findSensesForLexeme(bindLexemeId, true) as sense}
                      {#if !sense.retired || sense.id === bindSenseId}
                        <option value={sense.id}>{formatSenseLabel(sense)}</option>
                      {/if}
                    {/each}
                  </select>
                </label>
              {/if}

              <label class="insp-field">
                <span>{copy.bindReferentLabel}</span>
                <select class="insp-select" disabled={bindingSaving || bindingReload} bind:value={bindReferentId}>
                  <option value="">{copy.bindUnbound}</option>
                  {#each snapshot.referents as ref}
                    <option value={ref.id}>{findReferentLabel(ref.id) ?? ref.id}</option>
                  {/each}
                </select>
              </label>

              {#if invalidSense}
                <div class="binding-hint" role="status">{copy.bindRetired}</div>
              {/if}
              {#if bindingReload && !bindingSaving}
                <Button variant="secondary" size="md" fullWidth onclick={() => refreshSnapshot().catch(showError)}>
                  {copy.lexRetryRefreshBtn}
                </Button>
              {:else}
                <Button variant="primary" size="md" fullWidth onclick={handleSaveBinding}
                  disabled={bindingSaving || invalidSense || (repairNeeded && !chosenLocation)}>
                  {bindingSaving ? copy.bindSaving : repairNeeded ? copy.bindConfirm : copy.bindSaveBtn}
                </Button>
              {/if}

              <OccurrenceGuardControls
                {locale}
                occurrence={selectedOccurrence}
                currentRevision={snapshot.currentRevision}
                watchedPassages={snapshot.watchedPassages}
                {watchedEvals}
                canonRules={snapshot.canonRules}
                boundLexemeUnderlyingIpa={
                  selectedOccurrence.lexemeId
                    ? (snapshot.lexemes.find((l) => l.id === selectedOccurrence.lexemeId)?.underlyingIpa ?? null)
                    : null
                }
                onCommitted={async (msg) => {
                  await refreshSnapshot();
                  notice = { tone: 'ok', text: msg };
                }}
                onError={showError}
              />

              <div class="insp-kv">
                <span>ID</span>
                <code>{selectedOccurrence.id.slice(0, 14)}</code>
              </div>
            </section>
          {:else if selectedLexeme}
            <section class="insp-card highlight-card">
              <div class="insp-head-row">
                <div class="insp-label">{copy.inspectorSelectedLexeme}</div>
                <button
                  type="button"
                  class="sense-action-link"
                  onclick={() => (editingLexeme = !editingLexeme)}
                >
                  {editingLexeme ? copy.blockCancelBtn : copy.lexEditBtn}
                </button>
              </div>
              <div class="insp-hero">{selectedLexeme.citationSpelling}</div>
              <div class="insp-kv">
                <span>IPA · {copy.posLabel}</span>
                <span class="ipa-text">
                  {selectedLexeme.underlyingIpa ? `/${selectedLexeme.underlyingIpa}/` : '—'}
                  {#if selectedLexeme.pos}
                    · {copy.posLabels[selectedLexeme.pos] ?? selectedLexeme.pos}
                  {/if}
                </span>
              </div>
              {#if editingLexeme}
                <LexemeEditPanel
                  {locale}
                  lexeme={selectedLexeme}
                  currentRevision={snapshot.currentRevision}
                  onCommitted={async (msg) => {
                    await refreshSnapshot();
                    notice = { tone: 'ok', text: msg };
                  }}
                  onError={showError}
                  onCancel={() => (editingLexeme = false)}
                />
              {/if}
              <SegmentedControl
                options={[
                  { value: 'senses' as const, label: copy.inspTabSenses },
                  { value: 'morphology' as const, label: copy.inspTabMorphology },
                ]}
                bind:value={lexInspectorTab}
                ariaLabel={copy.inspectorSelectedLexeme}
              />
              {#if lexInspectorTab === 'morphology'}
                <MorphologyLabPanel
                  {locale}
                  {selectedLexeme}
                  allLexemes={snapshot.lexemes}
                  revisionKey={snapshot.currentRevision}
                />
              {:else}
              {#each findSensesForLexeme(selectedLexeme.id) as sense, idx}
                <div class="sense-box">
                  <div class="sense-head">
                    <strong>#{idx + 1}</strong>
                    <div class="sense-head-actions">
                      {#if sense.register}
                        <StatusBadge
                          tone={sense.register === 'auto_generated' ? 'compare' : 'muted'}
                          label={formatRegister(sense.register)}
                        />
                      {/if}
                      <button
                        type="button"
                        class="sense-action-link"
                        onclick={() => beginEditSense(sense)}
                      >
                        {copy.senseEditBtn}
                      </button>
                      <button
                        type="button"
                        class="sense-action-link"
                        onclick={() => beginSplitSense(sense)}
                      >
                        {copy.senseSplitBtn}
                      </button>
                      {#if findSensesForLexeme(selectedLexeme.id).length > 1}
                        <button
                          type="button"
                          class="sense-action-link"
                          onclick={() =>
                            beginMergeSense(sense, findSensesForLexeme(selectedLexeme.id))}
                        >
                          {copy.senseMergeBtn}
                        </button>
                      {/if}
                      <button
                        type="button"
                        class="retire-link"
                        onclick={() => void handleRetireSense(sense.id)}
                      >
                        {copy.senseRetireBtn}
                      </button>
                    </div>
                  </div>
                  {#if editingSenseId === sense.id}
                    <div class="sense-inline-op">
                      <span class="refs-title">{copy.senseEditTitle}</span>
                      <input
                        type="text"
                        class="insp-input"
                        bind:value={editSenseZh}
                        placeholder={copy.glossZhPlaceholder}
                      />
                      <input
                        type="text"
                        class="insp-input"
                        bind:value={editSenseEn}
                        placeholder={copy.glossEnPlaceholder}
                      />
                      <input
                        type="text"
                        class="insp-input"
                        bind:value={editSenseReg}
                        placeholder={copy.registerPlaceholder}
                      />
                      <input
                        type="text"
                        class="insp-input"
                        bind:value={editSenseNote}
                        placeholder={copy.semanticNotePlaceholder}
                      />
                      <div class="sense-op-btns">
                        <Button variant="ghost" size="sm" onclick={() => (editingSenseId = null)}>
                          {copy.blockCancelBtn}
                        </Button>
                        <Button
                          variant="primary"
                          size="sm"
                          disabled={!editSenseZh.trim() && !editSenseEn.trim()}
                          onclick={() => void confirmEditSense(sense)}
                        >
                          {copy.senseEditSaveBtn}
                        </Button>
                      </div>
                    </div>
                  {/if}
                  {#if splittingSenseId === sense.id}
                    <div class="sense-inline-op">
                      <span class="refs-title">{copy.senseSplitTitle}</span>
                      <input
                        type="text"
                        class="insp-input"
                        bind:value={splitFirstText}
                        placeholder={copy.senseSplitFirstPlaceholder}
                      />
                      <input
                        type="text"
                        class="insp-input"
                        bind:value={splitSecondText}
                        placeholder={copy.senseSplitSecondPlaceholder}
                      />
                      <div class="sense-op-btns">
                        <Button variant="ghost" size="sm" onclick={() => (splittingSenseId = null)}>
                          {copy.blockCancelBtn}
                        </Button>
                        <Button
                          variant="primary"
                          size="sm"
                          disabled={!splitFirstText.trim() || !splitSecondText.trim()}
                          onclick={() => void confirmSplitSense(sense.id)}
                        >
                          {copy.senseSplitConfirmBtn}
                        </Button>
                      </div>
                    </div>
                  {/if}
                  {#if mergingSenseId === sense.id}
                    <div class="sense-inline-op">
                      <span class="refs-title">{copy.senseMergeTargetLabel}</span>
                      <select class="insp-select" bind:value={mergeTargetSenseId}>
                        {#each findSensesForLexeme(selectedLexeme.id).filter((s) => s.id !== sense.id) as sib}
                          <option value={sib.id}>{formatSenseLabel(sib)}</option>
                        {/each}
                      </select>
                      <div class="sense-op-btns">
                        <Button variant="ghost" size="sm" onclick={() => (mergingSenseId = null)}>
                          {copy.blockCancelBtn}
                        </Button>
                        <Button
                          variant="primary"
                          size="sm"
                          disabled={!mergeTargetSenseId}
                          onclick={() => void confirmMergeSense(sense.id)}
                        >
                          {copy.senseMergeConfirmBtn}
                        </Button>
                      </div>
                    </div>
                  {/if}
                  <div class="insp-kv">
                    <span>{copy.langLabelZh}</span>
                    <span>{sense.glosses['zh-CN'] ?? copy.missingTranslation}</span>
                  </div>
                  <div class="insp-kv">
                    <span>{copy.langLabelEn}</span>
                    <span>{sense.glosses.en ?? copy.missingTranslation}</span>
                  </div>
                  {#if sense.semanticNote}
                    <p class="sense-note">{sense.semanticNote}</p>
                  {/if}
                  {#if findOccurrencesForSense(sense.id).length > 0}
                    <div class="sense-refs">
                      <span class="refs-title">
                        {copy.senseRefsLabel} ({findOccurrencesForSense(sense.id).length})
                      </span>
                      {#each findOccurrencesForSense(sense.id) as occ}
                        <button
                          type="button"
                          class="ref-jump-btn"
                          onclick={() => jumpFromLexiconToOccurrence(selectedLexeme, occ)}
                        >
                          <span class="ref-snippet">“{findBlockPreview(occ.blockId)}”</span>
                          <span class="ref-cta">{copy.senseJumpTextBtn} →</span>
                        </button>
                      {/each}
                    </div>
                  {/if}
                </div>
              {/each}
              {#if findUnscopedOccurrencesForLexeme(selectedLexeme.id).length > 0}
                <div class="sense-refs">
                  <span class="refs-title">
                    {copy.lexemeUnscopedRefsLabel} ({findUnscopedOccurrencesForLexeme(selectedLexeme.id).length})
                  </span>
                  {#each findUnscopedOccurrencesForLexeme(selectedLexeme.id) as occ}
                    <button
                      type="button"
                      class="ref-jump-btn"
                      onclick={() => jumpFromLexiconToOccurrence(selectedLexeme, occ)}
                    >
                      <span class="ref-snippet">“{findBlockPreview(occ.blockId)}”</span>
                      <span class="ref-cta">{copy.senseJumpTextBtn} →</span>
                    </button>
                  {/each}
                </div>
              {/if}
              {#if findRetiredSensesForLexeme(selectedLexeme.id).length > 0}
                <div class="retired-senses-block">
                  <div class="insp-label">{copy.senseRetiredSection}</div>
                  {#each findRetiredSensesForLexeme(selectedLexeme.id) as rs}
                    <div class="sense-box retired-sense-box">
                      <div class="sense-head">
                        <span>{formatSenseLabel(rs)}</span>
                        <StatusBadge tone="muted" label={copy.senseRetiredTag} />
                      </div>
                      {#each findOccurrencesForSense(rs.id) as occ}
                        <button
                          type="button"
                          class="ref-jump-btn"
                          onclick={() => jumpFromLexiconToOccurrence(selectedLexeme, occ)}
                        >
                          <span class="ref-snippet">
                            {occ.needsReview ? `[${copy.needsReviewTag}] ` : ''}“{findBlockPreview(occ.blockId)}”
                          </span>
                          <span class="ref-cta">{copy.senseJumpTextBtn} →</span>
                        </button>
                      {/each}
                    </div>
                  {/each}
                </div>
              {/if}
              {#if selectedLexeme.privateNote}
                <div class="priv-box">{selectedLexeme.privateNote}</div>
              {/if}

              <div class="extra-sense-form">
                <div class="insp-label">{copy.extraSenseTitle}</div>
                <div class="sense-input-pair">
                  <label class="insp-field">
                    <span>{copy.langLabelZh}</span>
                    <input
                      type="text"
                      class="insp-input"
                      bind:value={extraSenseZh}
                      placeholder={copy.glossZhPlaceholder}
                    />
                  </label>
                  <label class="insp-field">
                    <span>{copy.langLabelEn}</span>
                    <input
                      type="text"
                      class="insp-input"
                      bind:value={extraSenseEn}
                      placeholder={copy.glossEnPlaceholder}
                    />
                  </label>
                </div>
                <label class="insp-field">
                  <span>{copy.semanticNoteLabel}</span>
                  <input
                    type="text"
                    class="insp-input"
                    bind:value={extraSenseNote}
                    placeholder={copy.semanticNotePlaceholder}
                  />
                </label>
                <Button
                  variant="tinted"
                  size="sm"
                  fullWidth
                  disabled={!extraSenseZh.trim() && !extraSenseEn.trim()}
                  onclick={handleAddExtraSense}
                >
                  {copy.addExtraSenseBtn}
                </Button>
              </div>
              {/if}
              <div class="insp-kv">
                <span>ID</span>
                <code>{selectedLexeme.id.slice(0, 14)}</code>
              </div>
            </section>
          {/if}
        </aside>
      {/if}
    </div>
  {/if}

  <GlossaryModal {locale} open={showGlossary} onClose={() => (showGlossary = false)} />
</div>

<style>
  .studio-root {
    height: 100vh;
    display: flex;
    flex-direction: column;
    background: var(--surface-canvas);
    color: var(--ink-primary);
  }

  .topbar {
    height: var(--topbar-height);
    flex-shrink: 0;
    padding: 0 18px;
    background: var(--surface-elevated);
    border-bottom: 1px solid var(--hairline-subtle);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    z-index: 10;
  }

  .topbar-welcome {
    background: transparent;
    border-bottom-color: transparent;
    box-shadow: none;
  }

  .topbar-left,
  .topbar-right {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .topbar-sep {
    color: var(--hairline-strong);
  }

  .project-pill {
    font-weight: 600;
    font-size: 13.5px;
    color: var(--ink-primary);
    max-width: 240px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .toast-float {
    position: fixed;
    right: 20px;
    bottom: 20px;
    z-index: 40;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 12px;
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-strong);
    border-radius: var(--radius-md);
    box-shadow: var(--shadow-md);
  }

  .notice-text {
    min-width: 0;
    max-width: min(44ch, calc(100vw - 116px));
    max-height: 34vh;
    overflow: auto;
    overflow-wrap: anywhere;
    font-size: 13px;
    padding-inline-start: 10px;
    border-inline-start: 3px solid var(--status-ok);
  }

  .notice-text.warn { border-color: var(--status-warn); }
  .notice-text.danger { border-color: var(--status-danger); }

  .toast-close {
    border: none;
    background: transparent;
    color: var(--ink-muted);
    cursor: pointer;
    padding: 4px;
    border-radius: var(--radius-sm);
    display: grid;
    place-items: center;
  }

  .toast-close:hover {
    background: var(--brand-tint);
    color: var(--brand-ink);
  }

  .studio-grid {
    --sidebar-width: 192px;
    --inspector-width: 360px;
    --surface-mat: var(--surface-panel);
    --radius-sm: 4px;
    --radius-md: 5px;
    --radius-lg: 6px;
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: var(--sidebar-width) minmax(0, 1fr) var(--inspector-width);
  }

  .studio-grid.no-inspector {
    grid-template-columns: var(--sidebar-width) minmax(0, 1fr);
  }

  .sidebar {
    height: 100%;
    min-height: 0;
    background: var(--surface-mat);
    border-right: 1px solid var(--hairline-subtle);
    padding: 14px 8px;
    display: flex;
    flex-direction: column;
    gap: 16px;
    overflow: hidden;
  }

  .nav-group {
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .outline-group {
    display: flex;
    flex-direction: column;
    gap: 3px;
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding-top: 10px;
    border-top: 1px solid var(--hairline-subtle);
  }

  .nav-heading {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--ink-muted);
    padding: 0 10px 4px;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 7px 10px;
    border-radius: 3px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--ink-secondary);
    font-family: var(--font-ui);
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    text-align: left;
    transition: var(--control-transition);
  }

  .nav-item:hover {
    background: var(--brand-tint);
    color: var(--brand-ink);
  }

  .nav-item.active {
    background: var(--brand-tint);
    color: var(--brand-ink);
    font-weight: 600;
    box-shadow: inset 3px 0 var(--brand-ink);
  }

  .nav-label {
    flex: 1;
  }

  .nav-count {
    font-size: 11px;
    font-variant-numeric: tabular-nums;
    color: var(--ink-muted);
  }

  .nav-item.active .nav-count {
    color: var(--brand-ink);
  }

  .outline-item:hover, .outline-item[aria-current] {
    background: var(--brand-tint);
    color: var(--brand-ink);
  }
  .outline-item {
    font-family: inherit;
    flex-shrink: 0;
    width: 100%;
    min-width: 0;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 6px 10px;
    border-radius: var(--radius-sm);
    font-size: 12px;
    color: var(--ink-secondary);
    border: 1px solid transparent;
    background: transparent;
    text-align: left;
  }

  .edition-link {
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    overflow-wrap: anywhere;
  }

  .edition-link bdi {
    color: var(--ink-primary);
    font-weight: 550;
    max-width: 100%;
  }

  .edition-link code { color: var(--ink-muted); font-size: 11px; }

  .outline-idx {
    color: var(--ink-muted);
    font-family: var(--font-mono);
    font-size: 11px;
  }

  .outline-text {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sidebar-footer {
    flex-shrink: 0;
    padding-top: 10px;
    border-top: 1px solid var(--hairline-subtle);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .engine-meta {
    font-size: 11px;
    color: var(--ink-muted);
    text-align: center;
    font-family: var(--font-mono);
  }

  .center-canvas {
    min-width: 0;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    container-type: inline-size;
    container-name: canvas;
    padding: 16px 22px 28px;
    background: var(--surface-elevated);
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .inspector {
    background: var(--surface-elevated);
    border-left: 1px solid var(--hairline-subtle);
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    overflow: auto;
  }

  .inspector-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .inspector-header h2 {
    margin: 0;
    font-family: var(--font-serif);
    font-size: 15px;
    font-weight: 600;
    color: var(--ink-primary);
  }

  .insp-card {
    padding: 14px;
    border-radius: var(--radius-md);
    border: 1px solid var(--hairline-subtle);
    background: var(--surface-canvas);
    display: flex;
    flex-direction: column;
    gap: 9px;
  }

  .highlight-card {
    border-color: var(--brand-border);
    background: var(--surface-raised);
  }

  .insp-head-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .insp-label {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--ink-muted);
  }

  .insp-hero {
    font-family: var(--font-serif);
    font-size: 20px;
    font-weight: 600;
    color: var(--brand-ink);
  }

  .insp-badges {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .binding-hint { color: var(--ink-secondary); font-size: 12px; }

  .insp-field {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 11.5px;
    color: var(--ink-secondary);
  }

  .insp-select,
  .insp-input {
    width: 100%;
    min-width: 0;
    height: var(--h-control-md);
    padding: 0 8px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--hairline-strong);
    background: var(--surface-elevated);
    color: var(--ink-primary);
    font-family: var(--font-ui);
    font-size: 12px;
  }

  .sense-box {
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    background: var(--surface-elevated);
    border: 1px solid var(--hairline-subtle);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .sense-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 11.5px;
    color: var(--brand-ink);
  }

  .sense-note {
    margin: 2px 0 0;
    font-size: 11.5px;
    color: var(--ink-muted);
    line-height: 1.5;
  }

  .priv-box {
    padding: 7px 9px;
    border-radius: var(--radius-sm);
    background: var(--status-warn-bg);
    border: 1px dashed var(--status-warn);
    color: var(--ink-secondary);
    font-size: 11.5px;
  }

  .extra-sense-form {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 10px;
    border-top: 1px solid var(--hairline-subtle);
  }

  .sense-input-pair {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }

  .insp-kv {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    font-size: 12.5px;
    color: var(--ink-secondary);
  }

  .emblem-home-btn {
    width: 34px;
    height: 34px;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    padding: 0;
    transition: background-color var(--dur-micro) ease, border-color var(--dur-micro) ease;
  }

  .emblem-home-btn:hover {
    background: var(--brand-wash);
    border-color: var(--brand-border);
  }

  .offline-subtle {
    font-size: 12px;
    color: var(--ink-muted);
  }

  .sense-head-actions {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }

  .sense-action-link {
    border: none;
    background: transparent;
    color: var(--ink-secondary);
    font-size: 11.5px;
    cursor: pointer;
    padding: 1px 4px;
    border-radius: var(--radius-sm);
  }

  .sense-action-link:hover {
    color: var(--brand-ink);
    background: var(--brand-wash);
  }

  .sense-inline-op {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px;
    border-radius: var(--radius-sm);
    background: var(--surface-canvas);
    border: 1px solid var(--brand-border);
  }

  .sense-op-btns {
    display: flex;
    justify-content: flex-end;
    gap: 6px;
  }

  .retire-link {
    border: none;
    background: transparent;
    color: var(--ink-muted);
    font-size: 11.5px;
    cursor: pointer;
    padding: 1px 4px;
    border-radius: var(--radius-sm);
  }

  .retire-link:hover {
    color: var(--status-danger);
    background: var(--status-danger-bg);
  }

  .sense-refs {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding-top: 6px;
    border-top: 1px dashed var(--hairline-subtle);
  }

  .refs-title {
    font-size: 11px;
    color: var(--ink-muted);
    font-weight: 600;
  }

  .ref-jump-btn {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    width: 100%;
    padding: 5px 8px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--hairline-subtle);
    background: var(--surface-canvas);
    color: var(--ink-secondary);
    font-size: 11.5px;
    cursor: pointer;
    text-align: left;
  }

  .ref-jump-btn:hover {
    border-color: var(--brand-border);
    background: var(--brand-wash);
    color: var(--brand-ink);
  }

  .ref-snippet {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex: 1;
  }

  .ref-cta {
    color: var(--brand-ink);
    font-weight: 500;
    flex-shrink: 0;
  }

  .retired-senses-block {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-top: 8px;
    border-top: 1px solid var(--hairline-subtle);
  }

  .retired-sense-box {
    opacity: 0.85;
    border-style: dashed;
  }

  .leave-backdrop {
    position: fixed;
    inset: 0;
    z-index: 60;
    background: var(--surface-backdrop);
  }

  .leave-modal {
    position: fixed;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    z-index: 61;
    width: min(540px, calc(100vw - 32px));
    max-height: calc(100vh - 48px);
    overflow-y: auto;
    padding: 20px 22px;
    border-radius: var(--radius-lg);
    background: var(--surface-elevated);
    border: 1px solid var(--brand-border);
    box-shadow: var(--shadow-md);
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .leave-modal-head h2 {
    margin: 0;
    font-size: 17px;
    color: var(--ink-primary);
  }

  .leave-modal-sub {
    margin: 6px 0 0;
    font-size: 12.5px;
    color: var(--ink-secondary);
    line-height: 1.5;
  }

  .leave-item-list {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .leave-item-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 8px 12px;
    border-radius: var(--radius-sm);
    background: var(--surface-canvas);
    border: 1px solid var(--hairline-subtle);
    font-size: 13px;
  }

  .leave-item-source {
    font-weight: 600;
    color: var(--ink-primary);
  }

  .leave-blocked-hint {
    margin: 0;
    padding: 9px 12px;
    border-radius: var(--radius-sm);
    background: var(--status-danger-bg);
    border: 1px solid color-mix(in srgb, var(--status-danger) 35%, transparent);
    font-size: 12.5px;
    color: var(--ink-primary);
  }

  .leave-copy-box {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12px;
    color: var(--ink-secondary);
  }

  .leave-copy-box textarea {
    width: 100%;
    padding: 8px 10px;
    border: 1px solid var(--hairline-strong);
    border-radius: var(--radius-sm);
    background: var(--surface-canvas);
    color: var(--ink-primary);
    font-family: var(--font-mono);
    font-size: 12px;
    resize: vertical;
  }

  .leave-modal-actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
    flex-wrap: wrap;
  }

  .zoom-pill-txt {
    font-family: var(--font-mono);
    font-size: 11.5px;
    min-width: 34px;
    text-align: center;
  }

  .drawer-backdrop {
    position: fixed;
    inset: var(--topbar-height) 0 0 0;
    z-index: 44;
    background: var(--surface-backdrop);
  }

  .inspector :global(.segmented) {
    flex-wrap: wrap;
    height: auto;
    overflow: visible;
  }

  .inspector :global(.seg-item) {
    min-height: 28px;
    height: auto;
    min-width: 0;
    padding: 4px 8px;
    white-space: normal;
    overflow-wrap: anywhere;
  }

  .inspector.drawer-mode {
    position: fixed;
    top: var(--topbar-height);
    right: 0;
    bottom: 0;
    width: min(360px, 88vw);
    z-index: 45;
    box-shadow: var(--shadow-md);
  }

  @media (max-width: 1279px) {
    .studio-grid {
      grid-template-columns: clamp(144px, 17vw, 184px) minmax(0, 1fr);
    }

    .studio-grid.no-inspector {
      grid-template-columns: clamp(144px, 17vw, 184px) minmax(0, 1fr);
    }

    .center-canvas {
      padding: 12px 16px 24px;
      gap: 16px;
    }
  }

  @media (min-width: 1680px) {
    .studio-grid {
      --inspector-width: 380px;
      grid-template-columns: 244px minmax(0, 1fr) var(--inspector-width);
    }

    .studio-grid.no-inspector {
      grid-template-columns: 244px minmax(0, 1fr);
    }

    .center-canvas {
      padding: 26px 36px 40px;
      gap: 22px;
    }
  }
</style>
