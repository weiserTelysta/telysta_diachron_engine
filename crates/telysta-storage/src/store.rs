//! Authoritative SQLite WAL project store supporting idempotent commits,
//! working-draft separation, bounded dual-scope formal undo, and standalone backups.

use crate::lock::SingleWriterLock;
use crate::schema::{
    check_or_init_schema, configure_connection, probe_sqlite_user_version_readonly,
    SUPPORTED_SCHEMA_VERSION,
};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use telysta_core::choices::FormAttribute;
use telysta_core::diagnostic::{Diagnostic, DiagnosticCode};
use telysta_core::entity::{
    build_edition_folio_v1, plan_v3_single_step_adoption, BlockKind, Document, DocumentBlock,
    Lexeme, Occurrence, PersistedCanonRule, PersistedRuleConfig, PersistedTempCandidate,
    ProjectSummary, PublishedEdition, Referent, ReferentKind, Sense, V3AdoptionPlan,
    WatchedPassage, WorkingDraft,
};
use telysta_core::id::{
    BlockId, CandidateId, ConstraintId, DocumentId, EditionId, EventId, LexemeId, OccurrenceId,
    OperationId, ProjectId, ReferentId, RevisionId, RuleId, SenseId, WatchId,
};
use telysta_core::phonology::PhonologyProfile;
use telysta_core::sound_change::{apply_diachronic_chain, SoundChangeRule, MAX_OUTPUT_SEGMENTS};

use unicode_segmentation::UnicodeSegmentation;

/// Scalar offsets, like Occurrence. Keep explicit subword selections, but never
/// turn an old word boundary into the middle of a word or combining sequence.
fn word_boundaries(text: &str) -> Vec<bool> {
    let mut boundaries = vec![true];
    for chunk in text.split_word_bounds() {
        boundaries.extend(chunk.chars().map(|_| false));
        *boundaries.last_mut().unwrap() = true;
    }
    boundaries
}

fn relocated_span(
    occ: &Occurrence,
    old: &[char],
    new: &[char],
    before: &[bool],
    after: &[bool],
) -> Option<(u32, u32)> {
    let (start, end) = (occ.char_start? as usize, occ.char_end? as usize);
    let surface = old.get(start..end)?;
    if occ.needs_review || surface.is_empty() || !surface.iter().copied().eq(occ.surface.chars()) {
        return None;
    }
    let compatible =
        |pos: usize| (!before[start] || after[pos]) && (!before[end] || after[pos + surface.len()]);
    if new.get(start..end) == Some(surface) && compatible(start) {
        return Some((start as u32, end as u32));
    }
    // One new match is insufficient if multiple old occurrences could claim it.
    if old
        .windows(surface.len())
        .filter(|w| *w == surface)
        .nth(1)
        .is_some()
    {
        return None;
    }
    let mut hits = new
        .windows(surface.len())
        .enumerate()
        .filter(|(i, w)| *w == surface && compatible(*i));
    let (pos, _) = hits.next()?;
    if hits.next().is_some() {
        return None;
    }
    Some((pos.try_into().ok()?, (pos + surface.len()).try_into().ok()?))
}

pub const MAX_SESSION_UNDO: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", content = "data", rename_all = "snake_case")]
pub enum Mutation {
    UpsertLexeme(Lexeme),
    UpsertSense(Sense),
    UpsertReferent(Referent),
    UpsertDocument(Document),
    UpsertBlock(DocumentBlock),
    DeleteBlock { id: BlockId },
    UpsertOccurrence(Occurrence),
    DeleteOccurrence { id: OccurrenceId },
    UpsertStageRule(PersistedRuleConfig),
    UpsertCanonRule(PersistedCanonRule),
    DeleteCanonRule { id: ConstraintId },
    UpsertWatchedPassage(WatchedPassage),
    DeleteWatchedPassage { id: WatchId },
    UpsertPhonology(PhonologyProfile),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitRequest {
    pub operation_id: OperationId,
    pub expected_revision: RevisionId,
    pub summary: String,
    pub mutations: Vec<Mutation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitReceipt {
    pub operation_id: OperationId,
    pub revision_id: RevisionId,
    pub replayed: bool,
}

/// Frozen idempotent inline block text edit request (`3BR04`, `R04`, `C08`, `C16`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBlockTextRequest {
    pub operation_id: OperationId,
    pub expected_revision: RevisionId,
    pub block_id: BlockId,
    pub new_text: String,
}

/// Read-only reconciliation outcome for an idempotent operation key (`3BR03`, `3BR04`, `C16`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum OperationReceiptStatus {
    NotFound,
    CommittedMatched {
        #[serde(rename = "revisionId")]
        revision_id: RevisionId,
    },
    CommittedPayloadMismatch {
        #[serde(rename = "revisionId")]
        revision_id: RevisionId,
    },
}

/// Strictly bound candidate adoption request (`C04`, `C12`, `C16`, `3BR02`, `3BR07`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdoptCandidateRequest {
    pub operation_id: OperationId,
    pub expected_revision: RevisionId,
    pub candidate_id: CandidateId,
    pub candidate_digest: String,
    /// Session-registered full-scope evolution report ID reviewed prior to adoption (`3BR02`).
    #[serde(default)]
    pub reviewed_report_id: Option<String>,
    /// Canon constraint IDs explicitly acknowledged against `reviewed_report_id` (`3BR07`).
    #[serde(default)]
    pub acknowledged_canon_ids: Vec<ConstraintId>,
}

/// Validates that a formal stage sound-change rule parses cleanly with non-empty vowel class
/// whenever `V` is referenced. Broken rules may live in drafts/temp candidates but MUST NEVER
/// enter formal authoritative revisions (`C04`, `C10`, `C12`).
pub fn validate_formal_stage_rule(rule_source: &str, vowels: &[String]) -> Result<(), Diagnostic> {
    let vowel_set: BTreeSet<String> = vowels
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let rule_id = RuleId::new("rul_validate")
        .map_err(|d| Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", d))?;
    let event_id = EventId::new("evt_validate")
        .map_err(|d| Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", d))?;
    let _ = SoundChangeRule::parse_minimal(rule_id, event_id, rule_source, &vowel_set)?;
    Ok(())
}

/// Deterministic content digest of a temporary candidate (`C12`, `C16`).
pub fn compute_candidate_digest(
    id: &CandidateId,
    base_revision: &RevisionId,
    label: &str,
    rule_source: &str,
    vowels: &[String],
    paused: bool,
) -> Result<String, Diagnostic> {
    #[derive(Serialize)]
    struct CanonicalCandidate<'a> {
        id: &'a str,
        base_revision: &'a str,
        label: &'a str,
        rule_source: &'a str,
        vowels: &'a [String],
        paused: bool,
    }
    let payload = CanonicalCandidate {
        id: id.as_str(),
        base_revision: base_revision.as_str(),
        label,
        rule_source,
        vowels,
        paused,
    };
    let bytes = serde_json::to_vec(&payload)
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    Ok(format!("{:x}", hasher.finalize()))
}

fn is_zero_u64(v: &u64) -> bool {
    *v == 0
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSnapshot {
    pub project_id: ProjectId,
    /// Monotonic runtime session token stamped by `AppSession` to prevent cross-project
    /// stale draft writes (`C17`, `C34`). Always omitted from immutable `E1` snapshots.
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub session_token: u64,
    pub name: String,
    pub default_lang: String,
    pub current_revision: RevisionId,
    pub lexemes: Vec<Lexeme>,
    pub senses: Vec<Sense>,
    pub referents: Vec<Referent>,
    pub documents: Vec<Document>,
    pub blocks: Vec<DocumentBlock>,
    pub occurrences: Vec<Occurrence>,
    #[serde(default)]
    pub stage_rules: Vec<PersistedRuleConfig>,
    #[serde(default)]
    pub canon_rules: Vec<PersistedCanonRule>,
    #[serde(default)]
    pub watched_passages: Vec<WatchedPassage>,
    #[serde(default)]
    pub phonology: PhonologyProfile,
    #[serde(default)]
    pub temp_candidate: Option<PersistedTempCandidate>,
    pub drafts: Vec<WorkingDraft>,
    pub editions: Vec<PublishedEdition>,
}

#[derive(Debug, Clone)]
struct UndoEntry {
    before_revision: RevisionId,
    after_revision: RevisionId,
    before_state: AuthoritativeState,
    after_state: AuthoritativeState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AuthoritativeState {
    lexemes: Vec<Lexeme>,
    senses: Vec<Sense>,
    referents: Vec<Referent>,
    documents: Vec<Document>,
    blocks: Vec<DocumentBlock>,
    occurrences: Vec<Occurrence>,
    stage_rules: Vec<PersistedRuleConfig>,
    canon_rules: Vec<PersistedCanonRule>,
    watched_passages: Vec<WatchedPassage>,
    phonology: PhonologyProfile,
}

/// An explicit repair must point to the confirmed spelling in the current text.
/// The author may choose a subword, but may not silently claim another binding.
fn validate_repaired_locations(
    before: &AuthoritativeState,
    after: &AuthoritativeState,
    changes: &[Mutation],
) -> Result<(), Diagnostic> {
    if !changes
        .iter()
        .any(|m| matches!(m,Mutation::UpsertOccurrence(o) if !o.needs_review))
    {
        return Ok(());
    }
    let pending: BTreeMap<_, _> = before
        .occurrences
        .iter()
        .filter(|o| o.needs_review || o.char_start.is_none() || o.char_end.is_none())
        .map(|o| (&o.id, o))
        .collect();
    if pending.is_empty() {
        return Ok(());
    }
    for o in after.occurrences.iter().filter(|o| !o.needs_review) {
        let Some(original) = pending.get(&o.id) else {
            continue;
        };
        if *original == o {
            continue;
        }
        let invalid = || {
            Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "invalid_passage_location")
        };
        let (Some(start), Some(end)) = (o.char_start, o.char_end) else {
            return Err(invalid());
        };
        let block = after
            .blocks
            .iter()
            .find(|b| b.id == o.block_id)
            .ok_or_else(invalid)?;
        if o.surface != original.surface
            || o.block_id != original.block_id
            || !o.spelling_confirmed
            || start >= end
            || (end - start) as usize != o.surface.chars().count()
            || !block
                .raw_text
                .chars()
                .skip(start as usize)
                .take((end - start) as usize)
                .eq(o.surface.chars()) || after.occurrences.iter().any(|other| {
            other.id != o.id
                && other.block_id == o.block_id
                && matches!((other.char_start,other.char_end),(Some(a),Some(b)) if a<end && b>start)
        }) || o.sense_id.as_ref().is_some_and(|id| {
            !after
                .senses
                .iter()
                .any(|s| &s.id == id && !s.retired && Some(&s.lexeme_id) == o.lexeme_id.as_ref())
        }) {
            return Err(invalid());
        }
    }
    Ok(())
}

pub struct ProjectStore {
    path: PathBuf,
    conn: Connection,
    _lock: SingleWriterLock,
    undo_stack: Vec<UndoEntry>,
    redo_stack: Vec<UndoEntry>,
}

impl ProjectStore {
    pub fn create(
        path: impl AsRef<Path>,
        name: impl Into<String>,
        default_lang: impl Into<String>,
    ) -> Result<Self, Diagnostic> {
        let path = path.as_ref().to_path_buf();
        if path.exists() {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "project file already exists"));
        }
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            }
        }
        let lock = SingleWriterLock::acquire(&path)?;
        let mut conn = Connection::open(&path)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        configure_connection(&conn)?;
        check_or_init_schema(&conn, true)?;

        let project_id = ProjectId::generate();
        let initial_rev = RevisionId::generate();
        let init_op = OperationId::generate();
        let name = name.into();
        let default_lang = default_lang.into();

        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.execute(
            "INSERT INTO project_meta (singleton, project_id, name, default_lang, current_revision, draft_seq)
             VALUES (1, ?1, ?2, ?3, ?4, 0)",
            params![project_id.as_str(), name, default_lang, initial_rev.as_str()],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.execute(
            "INSERT INTO revisions (revision_id, parent_revision_id, operation_id, summary)
             VALUES (?1, NULL, ?2, 'initial')",
            params![initial_rev.as_str(), init_op.as_str()],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.commit()
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;

        Ok(Self {
            path,
            conn,
            _lock: lock,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        })
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self, Diagnostic> {
        let path = path.as_ref().to_path_buf();
        if !path.exists() {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "project file not found"));
        }

        // 1. Pure OS read-only probe BEFORE acquiring locks or calling SQLite (`C19`).
        //    Prevents WAL journal promotion or `-shm`/`.lock` sidecar creation on future v99 files,
        //    even inside read-only directories.
        let pre_version = probe_sqlite_user_version_readonly(&path)?;
        if pre_version > SUPPORTED_SCHEMA_VERSION {
            return Err(Diagnostic::error(DiagnosticCode::UnknownNewerFormat)
                .with_param("found", pre_version.to_string())
                .with_param("supported", SUPPORTED_SCHEMA_VERSION.to_string()));
        }
        if pre_version == 0 {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "uninitialized project file"));
        }

        // 2. Acquire single-writer lock, then re-probe before entering SQLite WAL write mode.
        let lock = SingleWriterLock::acquire(&path)?;
        let locked_version = probe_sqlite_user_version_readonly(&path)?;
        if locked_version > SUPPORTED_SCHEMA_VERSION {
            return Err(Diagnostic::error(DiagnosticCode::UnknownNewerFormat)
                .with_param("found", locked_version.to_string())
                .with_param("supported", SUPPORTED_SCHEMA_VERSION.to_string()));
        }

        let conn = Connection::open(&path)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        configure_connection(&conn)?;
        check_or_init_schema(&conn, false)?;

        Ok(Self {
            path,
            conn,
            _lock: lock,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn current_revision(&self) -> Result<RevisionId, Diagnostic> {
        let raw: String = self
            .conn
            .query_row(
                "SELECT current_revision FROM project_meta WHERE singleton = 1",
                [],
                |row| row.get(0),
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        RevisionId::new(raw)
            .map_err(|e| Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e))
    }

    /// Saves a working draft without advancing formal revision or mutating undo stack (`C10`, `C17`).
    pub fn save_draft(
        &mut self,
        draft_key: &str,
        content: &str,
    ) -> Result<WorkingDraft, Diagnostic> {
        if draft_key.trim().is_empty() {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "empty draft key"));
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.execute(
            "UPDATE project_meta SET draft_seq = draft_seq + 1 WHERE singleton = 1",
            [],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        let seq: u64 = tx
            .query_row(
                "SELECT draft_seq FROM project_meta WHERE singleton = 1",
                [],
                |row| row.get(0),
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.execute(
            "INSERT INTO working_drafts (draft_key, content, updated_at_seq)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(draft_key) DO UPDATE SET content = excluded.content, updated_at_seq = excluded.updated_at_seq",
            params![draft_key, content, seq],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.commit()
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        self.passive_checkpoint();

        Ok(WorkingDraft {
            key: draft_key.to_owned(),
            content: content.to_owned(),
            updated_at_seq: seq,
        })
    }

    /// Read-only lookup of `operation_receipts` for `req` (`3BR03`, `C16`).
    /// Matches both current `v2` digest (`expected_revision + mutations`) and legacy `v1` (`mutations` only).
    pub fn lookup_commit_receipt(
        &self,
        req: &CommitRequest,
    ) -> Result<OperationReceiptStatus, Diagnostic> {
        lookup_commit_receipt_on_conn(&self.conn, req)
    }

    /// Atomically commits mutations with idempotency, formal rule validation, and expected-revision CAS (`C04`, `C10`, `C16`, `C18`).
    pub fn commit_operation(&mut self, req: CommitRequest) -> Result<CommitReceipt, Diagnostic> {
        // 0. Validate formal stage rules BEFORE touching receipts or database state (`C04`, `C10`).
        for mutation in &req.mutations {
            if let Mutation::UpsertStageRule(rule) = mutation {
                validate_formal_stage_rule(&rule.rule_source, &rule.vowels)?;
            }
        }

        let digest = compute_commit_digest_v2(&req)?;

        // 1. Check idempotency receipt BEFORE CAS so lost-receipt retries return original receipt.
        match lookup_commit_receipt_on_conn(&self.conn, &req)? {
            OperationReceiptStatus::NotFound => {}
            OperationReceiptStatus::CommittedMatched { revision_id } => {
                return Ok(CommitReceipt {
                    operation_id: req.operation_id,
                    revision_id,
                    replayed: true,
                });
            }
            OperationReceiptStatus::CommittedPayloadMismatch { .. } => {
                return Err(Diagnostic::error(
                    DiagnosticCode::IdempotentKeyPayloadMismatch,
                ));
            }
        }

        // 2. CAS check against current revision.
        let current_rev = self.current_revision()?;
        if current_rev != req.expected_revision {
            return Err(Diagnostic::error(DiagnosticCode::StaleRevisionConflict)
                .with_param("expected", req.expected_revision.as_str())
                .with_param("actual", current_rev.as_str()));
        }

        // Replay valid historical receipts first. Do not prevent undo of older data.
        for mutation in &req.mutations {
            if let Mutation::UpsertPhonology(profile) = mutation {
                telysta_core::phonology::validate_word_shape(profile)?;
            }
        }
        let before_state = read_authoritative_state(&self.conn)?;
        let new_rev = RevisionId::generate();

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;

        for mutation in &req.mutations {
            apply_mutation(&tx, mutation)?;
        }

        tx.execute(
            "INSERT INTO revisions (revision_id, parent_revision_id, operation_id, summary)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                new_rev.as_str(),
                current_rev.as_str(),
                req.operation_id.as_str(),
                req.summary
            ],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.execute(
            "UPDATE project_meta SET current_revision = ?1 WHERE singleton = 1",
            params![new_rev.as_str()],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.execute(
            "INSERT INTO operation_receipts (operation_id, input_digest, resulting_revision)
             VALUES (?1, ?2, ?3)",
            params![req.operation_id.as_str(), digest, new_rev.as_str()],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;

        let after_state = read_authoritative_state(&tx)?;
        validate_repaired_locations(&before_state, &after_state, &req.mutations)?;
        tx.commit()
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        self.passive_checkpoint();

        self.undo_stack.push(UndoEntry {
            before_revision: current_rev,
            after_revision: new_rev.clone(),
            before_state,
            after_state,
        });
        if self.undo_stack.len() > MAX_SESSION_UNDO {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();

        Ok(CommitReceipt {
            operation_id: req.operation_id,
            revision_id: new_rev,
            replayed: false,
        })
    }

    /// Pins the current revision as an immutable, non-recursive `EditionFolioV1` (`3B12`, `C10`, `C18`, `C24`).
    /// Reads authoritative state, freezes exact formal pronunciations, and writes `published_editions`
    /// atomically inside a single `BEGIN IMMEDIATE` transaction while excluding `editions`, `drafts`,
    /// and `temp_candidate`.
    pub fn publish_edition(
        &mut self,
        edition_id: EditionId,
        label: impl Into<String>,
    ) -> Result<PublishedEdition, Diagnostic> {
        let label = label.into();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        let (project_id, name, default_lang, pinned_revision) = read_meta(&tx)?;
        let auth = read_authoritative_state(&tx)?;
        let folio = build_edition_folio_v1(
            project_id,
            name,
            default_lang,
            pinned_revision.clone(),
            auth.documents,
            auth.blocks,
            auth.occurrences,
            auth.referents,
            auth.lexemes,
            auth.senses,
            auth.stage_rules,
            auth.canon_rules,
            auth.phonology,
        );
        let snapshot_json = serde_json::to_string(&folio)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.execute(
            "INSERT INTO published_editions (id, label, pinned_revision, snapshot_json)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                edition_id.as_str(),
                label,
                pinned_revision.as_str(),
                snapshot_json
            ],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.commit()
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        self.passive_checkpoint();

        Ok(PublishedEdition {
            id: edition_id,
            label,
            pinned_revision,
            snapshot_json,
        })
    }

    /// Undoes the latest formal session operation unless referenced by a published edition (`C18`, `C34`).
    pub fn undo_formal(&mut self) -> Result<RevisionId, Diagnostic> {
        let entry = self
            .undo_stack
            .last()
            .cloned()
            .ok_or_else(|| Diagnostic::error(DiagnosticCode::NothingToUndo))?;

        let referenced: i64 = self
            .conn
            .query_row(
                "SELECT COUNT(1) FROM published_editions WHERE pinned_revision = ?1",
                params![entry.after_revision.as_str()],
                |row| row.get(0),
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        if referenced > 0 {
            return Err(Diagnostic::error(
                DiagnosticCode::CannotErasePublishedRevision,
            ));
        }

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        replace_authoritative_state(&tx, &entry.before_state)?;
        tx.execute(
            "UPDATE project_meta SET current_revision = ?1 WHERE singleton = 1",
            params![entry.before_revision.as_str()],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.commit()
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        self.passive_checkpoint();

        let popped = self.undo_stack.pop().expect("checked non-empty");
        let rev = popped.before_revision.clone();
        self.redo_stack.push(popped);
        Ok(rev)
    }

    pub fn redo_formal(&mut self) -> Result<RevisionId, Diagnostic> {
        let entry = self
            .redo_stack
            .pop()
            .ok_or_else(|| Diagnostic::error(DiagnosticCode::NothingToRedo))?;

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        replace_authoritative_state(&tx, &entry.after_state)?;
        tx.execute(
            "UPDATE project_meta SET current_revision = ?1 WHERE singleton = 1",
            params![entry.after_revision.as_str()],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.commit()
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        self.passive_checkpoint();

        let rev = entry.after_revision.clone();
        self.undo_stack.push(entry);
        Ok(rev)
    }

    /// Exports a verified, self-contained single-file `.telysta` snapshot via
    /// `VACUUM INTO <temp>` -> integrity & summary check -> atomic replace (`C13`, `C19`).
    pub fn export_standalone_backup(
        &self,
        dest: impl AsRef<Path>,
    ) -> Result<ProjectSummary, Diagnostic> {
        let dest = dest.as_ref();
        if let Some(parent) = dest.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            }
        }
        let mut temp_os = dest.as_os_str().to_os_string();
        temp_os.push(".tmp");
        let temp_path = PathBuf::from(temp_os);
        if temp_path.exists() {
            let _ = std::fs::remove_file(&temp_path);
        }

        let live_summary = self.summary()?;
        let temp_str = temp_path.to_str().ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", "non-utf8 path")
        })?;
        let escaped = temp_str.replace('\'', "''");
        self.conn
            .execute_batch(&format!("VACUUM INTO '{escaped}';"))
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;

        // Independently open and verify integrity + business summary, then close handle before rename.
        {
            let check_conn = Connection::open(&temp_path)
                .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            let integrity: String = check_conn
                .pragma_query_value(None, "integrity_check", |row| row.get(0))
                .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            if integrity != "ok" {
                let _ = std::fs::remove_file(&temp_path);
                return Err(Diagnostic::error(DiagnosticCode::StorageIoError));
            }
            let backup_summary = read_summary(&check_conn)?;
            if backup_summary != live_summary {
                let _ = std::fs::remove_file(&temp_path);
                return Err(Diagnostic::error(DiagnosticCode::StorageIoError));
            }
        }

        if dest.exists() {
            std::fs::remove_file(dest)
                .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        }
        std::fs::rename(&temp_path, dest)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        Ok(live_summary)
    }

    pub fn summary(&self) -> Result<ProjectSummary, Diagnostic> {
        read_summary(&self.conn)
    }

    pub fn snapshot(&self) -> Result<ProjectSnapshot, Diagnostic> {
        let (project_id, name, default_lang, current_revision) = read_meta(&self.conn)?;
        let auth = read_authoritative_state(&self.conn)?;
        let temp_candidate = read_temp_candidate(&self.conn)?;
        let drafts = read_drafts(&self.conn)?;
        let editions = read_editions(&self.conn)?;
        Ok(ProjectSnapshot {
            project_id,
            session_token: 0,
            name,
            default_lang,
            current_revision,
            lexemes: auth.lexemes,
            senses: auth.senses,
            referents: auth.referents,
            documents: auth.documents,
            blocks: auth.blocks,
            occurrences: auth.occurrences,
            stage_rules: auth.stage_rules,
            canon_rules: auth.canon_rules,
            watched_passages: auth.watched_passages,
            phonology: auth.phonology,
            temp_candidate,
            drafts,
            editions,
        })
    }

    /// Create or replace the single isolated Temporary Candidate B pinned to `current_revision` (`A06`, `C04`).
    pub fn start_temp_candidate(
        &mut self,
        label: impl Into<String>,
        rule_source: impl Into<String>,
        vowels: Vec<String>,
        paused: bool,
    ) -> Result<PersistedTempCandidate, Diagnostic> {
        let base_revision = self.current_revision()?;
        let id = CandidateId::generate();
        let label = label.into();
        let rule_source = rule_source.into();
        let digest =
            compute_candidate_digest(&id, &base_revision, &label, &rule_source, &vowels, paused)?;
        let candidate = PersistedTempCandidate {
            id,
            label,
            base_revision,
            rule_source,
            vowels,
            paused,
            digest,
        };
        let vowels_json = serde_json::to_string(&candidate.vowels)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.execute(
            "INSERT INTO temp_candidates (singleton, id, label, base_revision, rule_source, vowels_json, paused)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(singleton) DO UPDATE SET
               id = excluded.id,
               label = excluded.label,
               base_revision = excluded.base_revision,
               rule_source = excluded.rule_source,
               vowels_json = excluded.vowels_json,
               paused = excluded.paused",
            params![
                candidate.id.as_str(),
                candidate.label,
                candidate.base_revision.as_str(),
                candidate.rule_source,
                vowels_json,
                i64::from(candidate.paused)
            ],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.commit()
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        self.passive_checkpoint();
        Ok(candidate)
    }

    /// Discard Temporary Candidate B without advancing formal revisions (`C04`).
    pub fn discard_temp_candidate(&mut self) -> Result<bool, Diagnostic> {
        let rows = self
            .conn
            .execute("DELETE FROM temp_candidates WHERE singleton = 1", [])
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        self.passive_checkpoint();
        Ok(rows > 0)
    }

    /// Check `operation_receipts` for an existing adoption receipt BEFORE inspecting `temp_candidates`
    /// or `current_revision` (`3BR02`, `ADR 4.2`). Supports both `v2` and legacy `v1` adopt digests.
    pub fn lookup_adopt_receipt(
        &self,
        req: &AdoptCandidateRequest,
    ) -> Result<Option<CommitReceipt>, Diagnostic> {
        lookup_adopt_receipt_on_conn(&self.conn, req)
    }

    /// Atomically and idempotently adopt Temporary Candidate B into Formal A (`C04`, `C10`, `C12`, `C16`, `3BR01`, `3BR02`).
    ///
    /// Executes in a SINGLE SQLite `BEGIN IMMEDIATE` transaction:
    /// 1) Checks `operation_receipts` FIRST so lost-receipt retries return the original `CommitReceipt`
    ///    even after `temp_candidates` has been consumed.
    /// 2) Verifies `(expected_revision, candidate_id, candidate_digest)` match the active candidate.
    /// 3) Validates formal rule syntax/completeness, lossless `V3AdoptionPlan`, AND full active-lexeme
    ///    execution budget so broken/overflowing rules can NEVER enter Formal A.
    /// 4) Writes `stage_rules`, `revisions`, `project_meta`, `operation_receipts`, and deletes the
    ///    exact adopted `candidate_id` atomically.
    pub fn adopt_temp_candidate(
        &mut self,
        req: AdoptCandidateRequest,
    ) -> Result<CommitReceipt, Diagnostic> {
        let receipt_digest = compute_adopt_receipt_digest(&req)?;

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;

        // 1. Check idempotency receipt BEFORE reading temp_candidates!
        if let Some(replayed) = lookup_adopt_receipt_on_conn(&tx, &req)? {
            return Ok(replayed);
        }

        // 2. Read current candidate & verify exact identity + content digest (prevents adopting swapped B2!)
        let candidate = read_temp_candidate(&tx)?.ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "no_temp_candidate")
        })?;
        if candidate.id != req.candidate_id || candidate.digest != req.candidate_digest {
            return Err(Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                .with_param("detail", "candidate_changed")
                .with_param("expectedCandidate", req.candidate_id.as_str())
                .with_param("actualCandidate", candidate.id.as_str()));
        }

        // 3. Verify formal base revision matches both expected_revision and candidate.base_revision
        let current_rev_raw: String = tx
            .query_row(
                "SELECT current_revision FROM project_meta WHERE singleton = 1",
                [],
                |row| row.get(0),
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        let current_rev = RevisionId::new(current_rev_raw)
            .map_err(|e| Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e))?;
        if current_rev != req.expected_revision || candidate.base_revision != current_rev {
            return Err(Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                .with_param("candidateBase", candidate.base_revision.as_str())
                .with_param("currentFormal", current_rev.as_str()));
        }

        // 4. Reject illegal/broken rules BEFORE mutating any authoritative table (`C04`, `C10`)
        validate_formal_stage_rule(&candidate.rule_source, &candidate.vowels)?;

        // 5. Snapshot before-state and verify v3 single-step adoption plan is lossless (`3BR01`, `R01`).
        //    Multi-step or non-primary formal chains MUST be rejected without mutating Formal A
        //    or consuming Candidate B so adopted pronunciation can never diverge from preview.
        let before_state = read_authoritative_state(&tx)?;
        if let V3AdoptionPlan::SingleStepTrialOnly { reason } =
            plan_v3_single_step_adoption(&before_state.stage_rules)
        {
            return Err(
                Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", reason)
            );
        }

        // 6. Transaction-level full active-lexeme evaluation budget check (`3BR02`, `R02`):
        //    even direct `ProjectStore::adopt_temp_candidate` calls can NEVER persist a rule that
        //    overflows `MAX_OUTPUT_SEGMENTS` (e.g. 129 `a`s doubled to 258 segments).
        if !candidate.paused {
            let vowel_set: BTreeSet<String> = candidate
                .vowels
                .iter()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            let parsed_rule = SoundChangeRule::parse_minimal(
                RuleId::new("rul_primary").unwrap(),
                EventId::new("evt_adopt_check").unwrap(),
                &candidate.rule_source,
                &vowel_set,
            )?;
            let rules_slice = [parsed_rule];
            for lex in before_state.lexemes.iter().filter(|l| !l.retired) {
                let Some(raw_ipa) = lex.underlying_ipa.as_deref() else {
                    continue;
                };
                let segs = before_state.phonology.segment_ipa(raw_ipa);
                if segs.is_empty() {
                    continue;
                }
                if segs.len() > MAX_OUTPUT_SEGMENTS {
                    return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                        .with_param("detail", "adoption_eval_error_blocked"));
                }
                let deriv = apply_diachronic_chain(&rules_slice, &segs);
                if deriv.truncated_by_budget {
                    return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                        .with_param("detail", "adoption_eval_error_blocked"));
                }
            }
        }
        let new_rev = RevisionId::generate();
        let rule_id = RuleId::new("rul_primary").unwrap();
        let mutation = Mutation::UpsertStageRule(PersistedRuleConfig {
            id: rule_id,
            label: candidate.label.clone(),
            rule_source: candidate.rule_source.clone(),
            vowels: candidate.vowels.clone(),
            active: !candidate.paused,
        });
        apply_mutation(&tx, &mutation)?;

        let summary = format!("adopt candidate {}", candidate.label);
        tx.execute(
            "INSERT INTO revisions (revision_id, parent_revision_id, operation_id, summary)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                new_rev.as_str(),
                current_rev.as_str(),
                req.operation_id.as_str(),
                summary
            ],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.execute(
            "UPDATE project_meta SET current_revision = ?1 WHERE singleton = 1",
            params![new_rev.as_str()],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.execute(
            "INSERT INTO operation_receipts (operation_id, input_digest, resulting_revision)
             VALUES (?1, ?2, ?3)",
            params![req.operation_id.as_str(), receipt_digest, new_rev.as_str()],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        let consumed = tx
            .execute(
                "DELETE FROM temp_candidates WHERE singleton = 1 AND id = ?1",
                params![candidate.id.as_str()],
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        if consumed != 1 {
            return Err(Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                .with_param("detail", "candidate_changed"));
        }

        let after_state = read_authoritative_state(&tx)?;
        tx.commit()
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        self.passive_checkpoint();

        self.undo_stack.push(UndoEntry {
            before_revision: current_rev,
            after_revision: new_rev.clone(),
            before_state,
            after_state,
        });
        if self.undo_stack.len() > MAX_SESSION_UNDO {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();

        Ok(CommitReceipt {
            operation_id: req.operation_id,
            revision_id: new_rev,
            replayed: false,
        })
    }

    /// Split a block at Unicode scalar offset `split_char` (`A04` / `C08`).
    /// Occurrences strictly before `split_char` stay on the original block; occurrences strictly after
    /// move to the new block preserving their exact `OccurrenceId`; any occurrence sliced across
    /// `split_char` stays with `needs_review = true`.
    pub fn split_block(
        &mut self,
        block_id: &BlockId,
        split_char: usize,
    ) -> Result<CommitReceipt, Diagnostic> {
        let snap = self.snapshot()?;
        let target = snap
            .blocks
            .iter()
            .find(|b| &b.id == block_id)
            .cloned()
            .ok_or_else(|| {
                Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "block_not_found")
            })?;
        let chars: Vec<char> = target.raw_text.chars().collect();
        if split_char == 0 || split_char >= chars.len() {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "split_offset_out_of_bounds"));
        }
        let left_text: String = chars[..split_char].iter().collect();
        let right_text: String = chars[split_char..].iter().collect();
        let new_block_id = BlockId::generate();

        let mut mutations: Vec<Mutation> = Vec::new();
        // Shift subsequent blocks in the same document down by 1.
        for blk in snap
            .blocks
            .iter()
            .filter(|b| b.document_id == target.document_id && b.position > target.position)
        {
            let mut shifted = blk.clone();
            shifted.position += 1;
            mutations.push(Mutation::UpsertBlock(shifted));
        }
        mutations.push(Mutation::UpsertBlock(DocumentBlock {
            raw_text: left_text,
            ..target.clone()
        }));
        mutations.push(Mutation::UpsertBlock(DocumentBlock {
            id: new_block_id.clone(),
            document_id: target.document_id,
            position: target.position + 1,
            kind: target.kind,
            raw_text: right_text,
            lang_tag: target.lang_tag,
        }));

        for occ in snap.occurrences.iter().filter(|o| &o.block_id == block_id) {
            let mut updated = occ.clone();
            match (occ.char_start, occ.char_end) {
                (Some(s), Some(e)) => {
                    let s_usize = s as usize;
                    let e_usize = e as usize;
                    if s_usize >= split_char {
                        updated.block_id = new_block_id.clone();
                        updated.char_start = Some((s_usize - split_char) as u32);
                        updated.char_end = Some((e_usize - split_char) as u32);
                    } else if e_usize > split_char {
                        updated.char_start = None;
                        updated.char_end = None;
                        updated.needs_review = true;
                    }
                }
                _ => {
                    updated.needs_review = true;
                }
            }
            mutations.push(Mutation::UpsertOccurrence(updated));
        }

        self.commit_operation(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: snap.current_revision,
            summary: "split block".into(),
            mutations,
        })
    }

    /// Duplicate a block and allocate brand-new `OccurrenceId`s (`A04` / `C08`).
    pub fn duplicate_block(&mut self, block_id: &BlockId) -> Result<CommitReceipt, Diagnostic> {
        let snap = self.snapshot()?;
        let target = snap
            .blocks
            .iter()
            .find(|b| &b.id == block_id)
            .cloned()
            .ok_or_else(|| {
                Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "block_not_found")
            })?;
        let copy_block_id = BlockId::generate();
        let mut mutations: Vec<Mutation> = Vec::new();
        for blk in snap
            .blocks
            .iter()
            .filter(|b| b.document_id == target.document_id && b.position > target.position)
        {
            let mut shifted = blk.clone();
            shifted.position += 1;
            mutations.push(Mutation::UpsertBlock(shifted));
        }
        mutations.push(Mutation::UpsertBlock(DocumentBlock {
            id: copy_block_id.clone(),
            position: target.position + 1,
            ..target
        }));
        for occ in snap.occurrences.iter().filter(|o| &o.block_id == block_id) {
            mutations.push(Mutation::UpsertOccurrence(Occurrence {
                id: OccurrenceId::generate(),
                block_id: copy_block_id.clone(),
                ..occ.clone()
            }));
        }
        self.commit_operation(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: snap.current_revision,
            summary: "duplicate block".into(),
            mutations,
        })
    }

    /// Move a block up or down within its document while preserving all `OccurrenceId`s (`A04` / `C08`).
    pub fn move_block(
        &mut self,
        block_id: &BlockId,
        move_up: bool,
    ) -> Result<CommitReceipt, Diagnostic> {
        let snap = self.snapshot()?;
        let target = snap
            .blocks
            .iter()
            .find(|b| &b.id == block_id)
            .cloned()
            .ok_or_else(|| {
                Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "block_not_found")
            })?;
        let mut doc_blocks: Vec<DocumentBlock> = snap
            .blocks
            .iter()
            .filter(|b| b.document_id == target.document_id)
            .cloned()
            .collect();
        doc_blocks.sort_by_key(|b| b.position);
        let idx = doc_blocks
            .iter()
            .position(|b| &b.id == block_id)
            .expect("exists");
        let swap_idx = if move_up {
            if idx == 0 {
                return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "already_first_block"));
            }
            idx - 1
        } else {
            if idx + 1 >= doc_blocks.len() {
                return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "already_last_block"));
            }
            idx + 1
        };

        let mut a = doc_blocks[idx].clone();
        let mut b = doc_blocks[swap_idx].clone();
        std::mem::swap(&mut a.position, &mut b.position);

        self.commit_operation(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: snap.current_revision,
            summary: "move block".into(),
            mutations: vec![Mutation::UpsertBlock(a), Mutation::UpsertBlock(b)],
        })
    }

    /// Read-only lookup of `operation_receipts` for an idempotent block text edit (`3BR04`, `C16`).
    pub fn lookup_update_block_receipt(
        &self,
        req: &UpdateBlockTextRequest,
    ) -> Result<OperationReceiptStatus, Diagnostic> {
        lookup_update_block_receipt_on_conn(&self.conn, req)
    }

    /// Idempotent block text update (`3BR04`, `R04`, `C08`, `C16`, `C18`):
    /// 1) Checks `operation_receipts` FIRST (BEFORE re-slicing occurrences, rebuilding mutations,
    ///    or checking CAS revision) so lost-receipt retries and late replays after newer edits
    ///    return the original `CommitReceipt` (`replayed = true`) without clobbering newer text.
    /// 2) Enforces `expected_revision` CAS (rejecting stale bases with different `operation_id`).
    /// 3) Honors `C08` anti-guessing rules: exact span stays; single unambiguous match re-anchors;
    ///    missing or ambiguous multiple matches preserve original bindings with `needs_review = true`.
    /// 4) Commits atomically with ONE formal revision and ONE undo entry.
    pub fn update_block_text_idempotent(
        &mut self,
        req: UpdateBlockTextRequest,
    ) -> Result<CommitReceipt, Diagnostic> {
        let receipt_digest = compute_update_block_digest_v1(&req)?;

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;

        // 1. Check receipt BEFORE re-slicing, rebuilding mutations, or CAS revision check!
        match lookup_update_block_receipt_on_conn(&tx, &req)? {
            OperationReceiptStatus::NotFound => {}
            OperationReceiptStatus::CommittedMatched { revision_id } => {
                return Ok(CommitReceipt {
                    operation_id: req.operation_id,
                    revision_id,
                    replayed: true,
                });
            }
            OperationReceiptStatus::CommittedPayloadMismatch { .. } => {
                return Err(Diagnostic::error(
                    DiagnosticCode::IdempotentKeyPayloadMismatch,
                ));
            }
        }

        // 2. CAS check against current revision.
        let current_rev_raw: String = tx
            .query_row(
                "SELECT current_revision FROM project_meta WHERE singleton = 1",
                [],
                |row| row.get(0),
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        let current_rev = RevisionId::new(current_rev_raw)
            .map_err(|e| Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e))?;
        if current_rev != req.expected_revision {
            return Err(Diagnostic::error(DiagnosticCode::StaleRevisionConflict)
                .with_param("expected", req.expected_revision.as_str())
                .with_param("actual", current_rev.as_str()));
        }

        // 3. Read authoritative state & re-anchor occurrences with `C08` anti-guessing rules.
        let before_state = read_authoritative_state(&tx)?;
        let target = before_state
            .blocks
            .iter()
            .find(|b| b.id == req.block_id)
            .cloned()
            .ok_or_else(|| {
                Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "block_not_found")
            })?;

        let old_chars: Vec<char> = target.raw_text.chars().collect();
        let new_chars: Vec<char> = req.new_text.chars().collect();
        let before = word_boundaries(&target.raw_text);
        let after = word_boundaries(&req.new_text);
        let mut mutations = vec![Mutation::UpsertBlock(DocumentBlock {
            raw_text: req.new_text.clone(),
            ..target
        })];
        for occ in before_state
            .occurrences
            .iter()
            .filter(|o| o.block_id == req.block_id)
        {
            let mut updated = occ.clone();
            match relocated_span(occ, &old_chars, &new_chars, &before, &after) {
                Some((start, end)) => {
                    updated.char_start = Some(start);
                    updated.char_end = Some(end);
                }
                None => {
                    updated.char_start = None;
                    updated.char_end = None;
                    updated.needs_review = true;
                }
            }
            if &updated != occ {
                mutations.push(Mutation::UpsertOccurrence(updated));
            }
        }

        let new_rev = RevisionId::generate();
        for mutation in &mutations {
            apply_mutation(&tx, mutation)?;
        }

        tx.execute(
            "INSERT INTO revisions (revision_id, parent_revision_id, operation_id, summary)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                new_rev.as_str(),
                current_rev.as_str(),
                req.operation_id.as_str(),
                "update block text"
            ],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.execute(
            "UPDATE project_meta SET current_revision = ?1 WHERE singleton = 1",
            params![new_rev.as_str()],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        tx.execute(
            "INSERT INTO operation_receipts (operation_id, input_digest, resulting_revision)
             VALUES (?1, ?2, ?3)",
            params![req.operation_id.as_str(), receipt_digest, new_rev.as_str()],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;

        let after_state = read_authoritative_state(&tx)?;
        tx.commit()
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        self.passive_checkpoint();

        self.undo_stack.push(UndoEntry {
            before_revision: current_rev,
            after_revision: new_rev.clone(),
            before_state,
            after_state,
        });
        if self.undo_stack.len() > MAX_SESSION_UNDO {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();

        Ok(CommitReceipt {
            operation_id: req.operation_id,
            revision_id: new_rev,
            replayed: false,
        })
    }

    /// Convenience non-idempotent wrapper for internal tests; desktop & service paths MUST use
    /// `update_block_text_idempotent` (`3BR04`).
    pub fn update_block_text(
        &mut self,
        block_id: &BlockId,
        new_text: String,
    ) -> Result<CommitReceipt, Diagnostic> {
        let expected_revision = self.current_revision()?;
        self.update_block_text_idempotent(UpdateBlockTextRequest {
            operation_id: OperationId::generate(),
            expected_revision,
            block_id: block_id.clone(),
            new_text,
        })
    }

    /// Retire an active sense without deleting or reusing its `SenseId` (`B02`, `C03`, `C26`).
    ///
    /// All working occurrences bound to `sense_id` retain their original `sense_id` evidence
    /// verbatim and are flagged `needs_review = true`. Published `E1` snapshots are untouched.
    pub fn retire_sense(&mut self, sense_id: &SenseId) -> Result<CommitReceipt, Diagnostic> {
        let snap = self.snapshot()?;
        let target = snap
            .senses
            .iter()
            .find(|s| &s.id == sense_id)
            .cloned()
            .ok_or_else(|| {
                Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "sense_not_found")
            })?;
        if target.retired {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "sense_already_retired"));
        }

        let mut retired = target;
        retired.retired = true;
        let mut mutations = vec![Mutation::UpsertSense(retired)];

        for occ in snap
            .occurrences
            .iter()
            .filter(|o| o.sense_id.as_ref() == Some(sense_id))
        {
            let mut flagged = occ.clone();
            flagged.needs_review = true;
            mutations.push(Mutation::UpsertOccurrence(flagged));
        }

        self.commit_operation(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: snap.current_revision,
            summary: format!("retire sense {}", sense_id.as_str()),
            mutations,
        })
    }

    /// Atomically split an active sense into two brand-new `SenseId`s (`B02`, `C03`, `C26`).
    ///
    /// Retires the original `sense_id` (NEVER deletes or reuses its ID), creates two new active
    /// senses on the same `lexeme_id`, and marks affected working occurrences `needs_review = true`
    /// while preserving original evidence. Published `E1` snapshots remain untouched.
    pub fn split_sense(
        &mut self,
        sense_id: &SenseId,
        first_glosses: BTreeMap<String, String>,
        second_glosses: BTreeMap<String, String>,
    ) -> Result<CommitReceipt, Diagnostic> {
        let has_non_empty =
            |map: &BTreeMap<String, String>| map.values().any(|v| !v.trim().is_empty());
        if !has_non_empty(&first_glosses) || !has_non_empty(&second_glosses) {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "split_sense_requires_non_empty_glosses"));
        }

        let snap = self.snapshot()?;
        let original = snap
            .senses
            .iter()
            .find(|s| &s.id == sense_id)
            .cloned()
            .ok_or_else(|| {
                Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "sense_not_found")
            })?;
        if original.retired {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "sense_already_retired"));
        }

        let mut retired_original = original.clone();
        retired_original.retired = true;

        let provenance = format!("split_from:{}", original.id.as_str());
        let first_sense = Sense {
            id: SenseId::generate(),
            lexeme_id: original.lexeme_id.clone(),
            glosses: first_glosses,
            register: original.register.clone(),
            semantic_note: Some(provenance.clone()),
            retired: false,
        };
        let second_sense = Sense {
            id: SenseId::generate(),
            lexeme_id: original.lexeme_id,
            glosses: second_glosses,
            register: original.register,
            semantic_note: Some(provenance),
            retired: false,
        };

        let mut mutations = vec![
            Mutation::UpsertSense(retired_original),
            Mutation::UpsertSense(first_sense),
            Mutation::UpsertSense(second_sense),
        ];

        for occ in snap
            .occurrences
            .iter()
            .filter(|o| o.sense_id.as_ref() == Some(sense_id))
        {
            let mut flagged = occ.clone();
            flagged.needs_review = true;
            mutations.push(Mutation::UpsertOccurrence(flagged));
        }

        self.commit_operation(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: snap.current_revision,
            summary: format!("split sense {}", sense_id.as_str()),
            mutations,
        })
    }

    /// Atomically merge `source_sense_id` into `target_sense_id` within the SAME lexeme (`B02`, `C03`, `C26`).
    ///
    /// Strictly refuses cross-lexeme merges even when spellings match. Retires `source_sense_id`
    /// (preserving its ID forever), appends provenance to `target_sense_id.semantic_note` without
    /// clobbering existing target glosses, and marks source-bound working occurrences `needs_review = true`.
    pub fn merge_senses(
        &mut self,
        source_sense_id: &SenseId,
        target_sense_id: &SenseId,
    ) -> Result<CommitReceipt, Diagnostic> {
        if source_sense_id == target_sense_id {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "cannot_merge_sense_into_itself"));
        }

        let snap = self.snapshot()?;
        let source = snap
            .senses
            .iter()
            .find(|s| &s.id == source_sense_id)
            .cloned()
            .ok_or_else(|| {
                Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "sense_not_found")
            })?;
        let target = snap
            .senses
            .iter()
            .find(|s| &s.id == target_sense_id)
            .cloned()
            .ok_or_else(|| {
                Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "sense_not_found")
            })?;
        if source.retired || target.retired {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "sense_already_retired"));
        }
        if source.lexeme_id != target.lexeme_id {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "cross_lexeme_merge_forbidden"));
        }

        let mut retired_source = source;
        retired_source.retired = true;

        let mut updated_target = target;
        let note_tag = format!("merged_from:{}", retired_source.id.as_str());
        updated_target.semantic_note = match updated_target.semantic_note.take() {
            Some(existing) if !existing.trim().is_empty() => {
                Some(format!("{existing} | {note_tag}"))
            }
            _ => Some(note_tag),
        };

        let mut mutations = vec![
            Mutation::UpsertSense(retired_source),
            Mutation::UpsertSense(updated_target),
        ];

        for occ in snap
            .occurrences
            .iter()
            .filter(|o| o.sense_id.as_ref() == Some(source_sense_id))
        {
            let mut flagged = occ.clone();
            flagged.needs_review = true;
            mutations.push(Mutation::UpsertOccurrence(flagged));
        }

        self.commit_operation(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: snap.current_revision,
            summary: format!(
                "merge sense {} into {}",
                source_sense_id.as_str(),
                target_sense_id.as_str()
            ),
            mutations,
        })
    }

    pub fn close(self) -> Result<(), Diagnostic> {
        // Attempt clean TRUNCATE checkpoint on explicit close when no other readers exist.
        let _ = self.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
        Ok(())
    }

    fn passive_checkpoint(&self) {
        let _ = self.conn.execute_batch("PRAGMA wal_checkpoint(PASSIVE);");
    }
}

fn compute_digest(mutations: &[Mutation]) -> Result<String, Diagnostic> {
    let bytes = serde_json::to_vec(mutations)
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    Ok(format!("{:x}", Sha256::digest(&bytes)))
}

fn compute_commit_digest_v2(req: &CommitRequest) -> Result<String, Diagnostic> {
    #[derive(Serialize)]
    struct CommitDigestV2<'a> {
        kind: &'a str,
        expected_revision: &'a str,
        mutations: &'a [Mutation],
    }
    let bytes = serde_json::to_vec(&CommitDigestV2 {
        kind: "commit_operation_v2",
        expected_revision: req.expected_revision.as_str(),
        mutations: &req.mutations,
    })
    .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    Ok(format!("{:x}", Sha256::digest(&bytes)))
}

fn lookup_commit_receipt_on_conn(
    conn: &Connection,
    req: &CommitRequest,
) -> Result<OperationReceiptStatus, Diagnostic> {
    let existing: Option<(String, String)> = conn
        .query_row(
            "SELECT input_digest, resulting_revision FROM operation_receipts WHERE operation_id = ?1",
            params![req.operation_id.as_str()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;

    let Some((stored_digest, stored_rev)) = existing else {
        return Ok(OperationReceiptStatus::NotFound);
    };
    let revision_id = RevisionId::new(stored_rev)
        .map_err(|e| Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e))?;
    let digest_v2 = compute_commit_digest_v2(req)?;
    let digest_v1_legacy = compute_digest(&req.mutations)?;
    if stored_digest == digest_v2 || stored_digest == digest_v1_legacy {
        Ok(OperationReceiptStatus::CommittedMatched { revision_id })
    } else {
        Ok(OperationReceiptStatus::CommittedPayloadMismatch { revision_id })
    }
}

fn read_meta(conn: &Connection) -> Result<(ProjectId, String, String, RevisionId), Diagnostic> {
    let (pid, name, lang, rev): (String, String, String, String) = conn
        .query_row(
            "SELECT project_id, name, default_lang, current_revision FROM project_meta WHERE singleton = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    Ok((
        ProjectId::new(pid)
            .map_err(|e| Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e))?,
        name,
        lang,
        RevisionId::new(rev)
            .map_err(|e| Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e))?,
    ))
}

fn read_summary(conn: &Connection) -> Result<ProjectSummary, Diagnostic> {
    let (project_id, name, default_lang, current_revision) = read_meta(conn)?;
    let count = |table: &str| -> Result<usize, Diagnostic> {
        let c: i64 = conn
            .query_row(&format!("SELECT COUNT(1) FROM {table}"), [], |row| {
                row.get(0)
            })
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        Ok(c as usize)
    };
    Ok(ProjectSummary {
        project_id,
        name,
        default_lang,
        current_revision,
        lexeme_count: count("lexemes")?,
        sense_count: count("senses")?,
        referent_count: count("referents")?,
        document_count: count("documents")?,
        block_count: count("document_blocks")?,
        occurrence_count: count("occurrences")?,
        edition_count: count("published_editions")?,
    })
}

fn read_localized(
    conn: &Connection,
    entity_kind: &str,
    entity_id: &str,
    field_name: &str,
) -> Result<BTreeMap<String, String>, Diagnostic> {
    let mut stmt = conn
        .prepare(
            "SELECT lang_tag, content FROM localized_texts
             WHERE entity_kind = ?1 AND entity_id = ?2 AND field_name = ?3
             ORDER BY lang_tag ASC",
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    let rows = stmt
        .query_map(params![entity_kind, entity_id, field_name], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    let mut out = BTreeMap::new();
    for row in rows {
        let (lang, text) = row.map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        out.insert(lang, text);
    }
    Ok(out)
}

fn write_localized(
    conn: &Connection,
    entity_kind: &str,
    entity_id: &str,
    field_name: &str,
    values: &BTreeMap<String, String>,
) -> Result<(), Diagnostic> {
    conn.execute(
        "DELETE FROM localized_texts WHERE entity_kind = ?1 AND entity_id = ?2 AND field_name = ?3",
        params![entity_kind, entity_id, field_name],
    )
    .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    for (lang, content) in values {
        conn.execute(
            "INSERT INTO localized_texts (entity_kind, entity_id, field_name, lang_tag, content)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![entity_kind, entity_id, field_name, lang, content],
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    }
    Ok(())
}

fn apply_mutation(conn: &Connection, mutation: &Mutation) -> Result<(), Diagnostic> {
    match mutation {
        Mutation::UpsertLexeme(lex) => {
            conn.execute(
                "INSERT INTO lexemes (id, citation_spelling, underlying_ipa, pos, retired, private_note)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(id) DO UPDATE SET
                   citation_spelling = excluded.citation_spelling,
                   underlying_ipa = excluded.underlying_ipa,
                   pos = excluded.pos,
                   retired = excluded.retired,
                   private_note = excluded.private_note",
                params![
                    lex.id.as_str(),
                    lex.citation_spelling,
                    lex.underlying_ipa,
                    lex.pos,
                    i64::from(lex.retired),
                    lex.private_note
                ],
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        }
        Mutation::UpsertSense(sense) => {
            conn.execute(
                "INSERT INTO senses (id, lexeme_id, register, semantic_note, retired)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(id) DO UPDATE SET
                   lexeme_id = excluded.lexeme_id,
                   register = excluded.register,
                   semantic_note = excluded.semantic_note,
                   retired = excluded.retired",
                params![
                    sense.id.as_str(),
                    sense.lexeme_id.as_str(),
                    sense.register,
                    sense.semantic_note,
                    i64::from(sense.retired)
                ],
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            write_localized(conn, "sense", sense.id.as_str(), "gloss", &sense.glosses)?;
        }
        Mutation::UpsertReferent(referent) => {
            let kind = serde_json::to_string(&referent.kind)
                .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            conn.execute(
                "INSERT INTO referents (id, kind, private_note)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(id) DO UPDATE SET kind = excluded.kind, private_note = excluded.private_note",
                params![referent.id.as_str(), kind, referent.private_note],
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            write_localized(
                conn,
                "referent",
                referent.id.as_str(),
                "label",
                &referent.labels,
            )?;
        }
        Mutation::UpsertDocument(doc) => {
            conn.execute(
                "INSERT INTO documents (id, default_lang) VALUES (?1, ?2)
                 ON CONFLICT(id) DO UPDATE SET default_lang = excluded.default_lang",
                params![doc.id.as_str(), doc.default_lang],
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            write_localized(conn, "document", doc.id.as_str(), "title", &doc.titles)?;
        }
        Mutation::UpsertBlock(block) => {
            let kind = serde_json::to_string(&block.kind)
                .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            conn.execute(
                "INSERT INTO document_blocks (id, document_id, position, kind, raw_text, lang_tag)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(id) DO UPDATE SET
                   document_id = excluded.document_id,
                   position = excluded.position,
                   kind = excluded.kind,
                   raw_text = excluded.raw_text,
                   lang_tag = excluded.lang_tag",
                params![
                    block.id.as_str(),
                    block.document_id.as_str(),
                    block.position,
                    kind,
                    block.raw_text,
                    block.lang_tag
                ],
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        }
        Mutation::UpsertOccurrence(occ) => {
            conn.execute(
                "INSERT INTO occurrences (id, block_id, surface, char_start, char_end, spelling_confirmed, lexeme_id, sense_id, referent_id, needs_review)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                 ON CONFLICT(id) DO UPDATE SET
                   block_id = excluded.block_id,
                   surface = excluded.surface,
                   char_start = excluded.char_start,
                   char_end = excluded.char_end,
                   spelling_confirmed = excluded.spelling_confirmed,
                   lexeme_id = excluded.lexeme_id,
                   sense_id = excluded.sense_id,
                   referent_id = excluded.referent_id,
                   needs_review = excluded.needs_review",
                params![
                    occ.id.as_str(),
                    occ.block_id.as_str(),
                    occ.surface,
                    occ.char_start,
                    occ.char_end,
                    i64::from(occ.spelling_confirmed),
                    occ.lexeme_id.as_ref().map(LexemeId::as_str),
                    occ.sense_id.as_ref().map(SenseId::as_str),
                    occ.referent_id.as_ref().map(ReferentId::as_str),
                    i64::from(occ.needs_review)
                ],
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        }
        Mutation::DeleteBlock { id } => {
            conn.execute(
                "DELETE FROM document_blocks WHERE id = ?1",
                params![id.as_str()],
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        }
        Mutation::DeleteOccurrence { id } => {
            conn.execute(
                "DELETE FROM occurrences WHERE id = ?1",
                params![id.as_str()],
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        }
        Mutation::UpsertStageRule(rule) => {
            let vowels_json = serde_json::to_string(&rule.vowels)
                .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            conn.execute(
                "INSERT INTO stage_rules (id, label, rule_source, vowels_json, active)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(id) DO UPDATE SET
                   label = excluded.label,
                   rule_source = excluded.rule_source,
                   vowels_json = excluded.vowels_json,
                   active = excluded.active",
                params![
                    rule.id.as_str(),
                    rule.label,
                    rule.rule_source,
                    vowels_json,
                    i64::from(rule.active)
                ],
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        }
        Mutation::UpsertCanonRule(canon) => {
            let attr = serde_json::to_string(&canon.attribute)
                .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            conn.execute(
                "INSERT INTO canon_constraints (id, occurrence_id, attribute, expected_text)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(id) DO UPDATE SET
                   occurrence_id = excluded.occurrence_id,
                   attribute = excluded.attribute,
                   expected_text = excluded.expected_text",
                params![
                    canon.id.as_str(),
                    canon.occurrence_id.as_str(),
                    attr,
                    canon.expected_text
                ],
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        }
        Mutation::DeleteCanonRule { id } => {
            conn.execute(
                "DELETE FROM canon_constraints WHERE id = ?1",
                params![id.as_str()],
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        }
        Mutation::UpsertWatchedPassage(watch) => {
            conn.execute(
                "INSERT INTO watched_passages (id, occurrence_id, label, watch_spelling, watch_pronunciation, watch_referent, baseline_spelling, baseline_pronunciation, baseline_referent_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                 ON CONFLICT(id) DO UPDATE SET
                   occurrence_id = excluded.occurrence_id,
                   label = excluded.label,
                   watch_spelling = excluded.watch_spelling,
                   watch_pronunciation = excluded.watch_pronunciation,
                   watch_referent = excluded.watch_referent,
                   baseline_spelling = excluded.baseline_spelling,
                   baseline_pronunciation = excluded.baseline_pronunciation,
                   baseline_referent_id = excluded.baseline_referent_id",
                params![
                    watch.id.as_str(),
                    watch.occurrence_id.as_str(),
                    watch.label,
                    i64::from(watch.watch_spelling),
                    i64::from(watch.watch_pronunciation),
                    i64::from(watch.watch_referent),
                    watch.baseline_spelling,
                    watch.baseline_pronunciation,
                    watch.baseline_referent_id.as_ref().map(ReferentId::as_str)
                ],
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        }
        Mutation::DeleteWatchedPassage { id } => {
            conn.execute(
                "DELETE FROM watched_passages WHERE id = ?1",
                params![id.as_str()],
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        }
        Mutation::UpsertPhonology(profile) => {
            let json = serde_json::to_string(profile)
                .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            conn.execute(
                "INSERT INTO phonology_profile (singleton, profile_json) VALUES (1, ?1)
                 ON CONFLICT(singleton) DO UPDATE SET profile_json = excluded.profile_json",
                params![json],
            )
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        }
    }
    Ok(())
}

fn replace_authoritative_state(
    conn: &Connection,
    state: &AuthoritativeState,
) -> Result<(), Diagnostic> {
    conn.execute_batch(
        "DELETE FROM phonology_profile;
         DELETE FROM watched_passages;
         DELETE FROM canon_constraints;
         DELETE FROM stage_rules;
         DELETE FROM occurrences;
         DELETE FROM document_blocks;
         DELETE FROM documents;
         DELETE FROM senses;
         DELETE FROM lexemes;
         DELETE FROM referents;
         DELETE FROM localized_texts;",
    )
    .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;

    for item in &state.lexemes {
        apply_mutation(conn, &Mutation::UpsertLexeme(item.clone()))?;
    }
    for item in &state.senses {
        apply_mutation(conn, &Mutation::UpsertSense(item.clone()))?;
    }
    for item in &state.referents {
        apply_mutation(conn, &Mutation::UpsertReferent(item.clone()))?;
    }
    for item in &state.documents {
        apply_mutation(conn, &Mutation::UpsertDocument(item.clone()))?;
    }
    for item in &state.blocks {
        apply_mutation(conn, &Mutation::UpsertBlock(item.clone()))?;
    }
    for item in &state.occurrences {
        apply_mutation(conn, &Mutation::UpsertOccurrence(item.clone()))?;
    }
    for item in &state.stage_rules {
        apply_mutation(conn, &Mutation::UpsertStageRule(item.clone()))?;
    }
    for item in &state.canon_rules {
        apply_mutation(conn, &Mutation::UpsertCanonRule(item.clone()))?;
    }
    for item in &state.watched_passages {
        apply_mutation(conn, &Mutation::UpsertWatchedPassage(item.clone()))?;
    }
    apply_mutation(conn, &Mutation::UpsertPhonology(state.phonology.clone()))?;
    Ok(())
}

fn read_authoritative_state(conn: &Connection) -> Result<AuthoritativeState, Diagnostic> {
    let mut lexemes = Vec::new();
    {
        let mut stmt = conn
            .prepare("SELECT id, citation_spelling, underlying_ipa, pos, retired, private_note FROM lexemes ORDER BY id ASC")
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, i64>(4)? != 0,
                    r.get::<_, Option<String>>(5)?,
                ))
            })
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        for row in rows {
            let (id, citation_spelling, underlying_ipa, pos, retired, private_note) =
                row.map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            lexemes.push(Lexeme {
                id: LexemeId::new(id).map_err(|e| {
                    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                })?,
                citation_spelling,
                underlying_ipa,
                pos,
                retired,
                private_note,
            });
        }
    }

    let mut senses = Vec::new();
    {
        let mut stmt = conn
            .prepare("SELECT id, lexeme_id, register, semantic_note, retired FROM senses ORDER BY id ASC")
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, i64>(4)? != 0,
                ))
            })
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        for row in rows {
            let (id, lexeme_id, register, semantic_note, retired) =
                row.map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            let glosses = read_localized(conn, "sense", &id, "gloss")?;
            senses.push(Sense {
                id: SenseId::new(id).map_err(|e| {
                    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                })?,
                lexeme_id: LexemeId::new(lexeme_id).map_err(|e| {
                    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                })?,
                glosses,
                register,
                semantic_note,
                retired,
            });
        }
    }

    let mut referents = Vec::new();
    {
        let mut stmt = conn
            .prepare("SELECT id, kind, private_note FROM referents ORDER BY id ASC")
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                ))
            })
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        for row in rows {
            let (id, kind_raw, private_note) =
                row.map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            let labels = read_localized(conn, "referent", &id, "label")?;
            let kind: ReferentKind = serde_json::from_str(&kind_raw)
                .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            referents.push(Referent {
                id: ReferentId::new(id).map_err(|e| {
                    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                })?,
                kind,
                labels,
                private_note,
            });
        }
    }

    let mut documents = Vec::new();
    {
        let mut stmt = conn
            .prepare("SELECT id, default_lang FROM documents ORDER BY id ASC")
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        for row in rows {
            let (id, default_lang) =
                row.map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            let titles = read_localized(conn, "document", &id, "title")?;
            documents.push(Document {
                id: DocumentId::new(id).map_err(|e| {
                    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                })?,
                titles,
                default_lang,
            });
        }
    }

    let mut blocks = Vec::new();
    {
        let mut stmt = conn
            .prepare("SELECT id, document_id, position, kind, raw_text, lang_tag FROM document_blocks ORDER BY document_id ASC, position ASC")
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, u32>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                ))
            })
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        for row in rows {
            let (id, doc_id, position, kind_raw, raw_text, lang_tag) =
                row.map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            let kind: BlockKind = serde_json::from_str(&kind_raw)
                .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            blocks.push(DocumentBlock {
                id: BlockId::new(id).map_err(|e| {
                    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                })?,
                document_id: DocumentId::new(doc_id).map_err(|e| {
                    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                })?,
                position,
                kind,
                raw_text,
                lang_tag,
            });
        }
    }

    let mut occurrences = Vec::new();
    {
        let mut stmt = conn
            .prepare("SELECT id, block_id, surface, char_start, char_end, spelling_confirmed, lexeme_id, sense_id, referent_id, needs_review FROM occurrences ORDER BY id ASC")
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Option<u32>>(3)?,
                    r.get::<_, Option<u32>>(4)?,
                    r.get::<_, i64>(5)? != 0,
                    r.get::<_, Option<String>>(6)?,
                    r.get::<_, Option<String>>(7)?,
                    r.get::<_, Option<String>>(8)?,
                    r.get::<_, i64>(9)? != 0,
                ))
            })
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        for row in rows {
            let (
                id,
                block_id,
                surface,
                char_start,
                char_end,
                spelling_confirmed,
                lexeme_id,
                sense_id,
                referent_id,
                needs_review,
            ) = row.map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            occurrences.push(Occurrence {
                id: OccurrenceId::new(id).map_err(|e| {
                    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                })?,
                block_id: BlockId::new(block_id).map_err(|e| {
                    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                })?,
                surface,
                char_start,
                char_end,
                spelling_confirmed,
                lexeme_id: lexeme_id.map(LexemeId::new).transpose().map_err(|e| {
                    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                })?,
                sense_id: sense_id.map(SenseId::new).transpose().map_err(|e| {
                    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                })?,
                referent_id: referent_id.map(ReferentId::new).transpose().map_err(|e| {
                    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                })?,
                needs_review,
            });
        }
    }

    let mut stage_rules = Vec::new();
    {
        let mut stmt = conn
            .prepare("SELECT id, label, rule_source, vowels_json, active FROM stage_rules ORDER BY id ASC")
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, i64>(4)? != 0,
                ))
            })
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        for row in rows {
            let (id, label, rule_source, vowels_json, active) =
                row.map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            let vowels: Vec<String> = serde_json::from_str(&vowels_json)
                .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            stage_rules.push(PersistedRuleConfig {
                id: RuleId::new(id).map_err(|e| {
                    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                })?,
                label,
                rule_source,
                vowels,
                active,
            });
        }
    }

    let mut canon_rules = Vec::new();
    {
        let mut stmt = conn
            .prepare("SELECT id, occurrence_id, attribute, expected_text FROM canon_constraints ORDER BY id ASC")
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        for row in rows {
            let (id, occ_id, attr_raw, expected_text) =
                row.map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            let attribute: FormAttribute = serde_json::from_str(&attr_raw)
                .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            canon_rules.push(PersistedCanonRule {
                id: ConstraintId::new(id).map_err(|e| {
                    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                })?,
                occurrence_id: OccurrenceId::new(occ_id).map_err(|e| {
                    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                })?,
                attribute,
                expected_text,
            });
        }
    }

    let mut watched_passages = Vec::new();
    {
        let mut stmt = conn
            .prepare("SELECT id, occurrence_id, label, watch_spelling, watch_pronunciation, watch_referent, baseline_spelling, baseline_pronunciation, baseline_referent_id FROM watched_passages ORDER BY id ASC")
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, i64>(3)? != 0,
                    r.get::<_, i64>(4)? != 0,
                    r.get::<_, i64>(5)? != 0,
                    r.get::<_, String>(6)?,
                    r.get::<_, Option<String>>(7)?,
                    r.get::<_, Option<String>>(8)?,
                ))
            })
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        for row in rows {
            let (
                id,
                occ_id,
                label,
                watch_spelling,
                watch_pronunciation,
                watch_referent,
                baseline_spelling,
                baseline_pronunciation,
                baseline_referent_id,
            ) = row.map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            watched_passages.push(WatchedPassage {
                id: WatchId::new(id).map_err(|e| {
                    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                })?,
                occurrence_id: OccurrenceId::new(occ_id).map_err(|e| {
                    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                })?,
                label,
                watch_spelling,
                watch_pronunciation,
                watch_referent,
                baseline_spelling,
                baseline_pronunciation,
                baseline_referent_id: baseline_referent_id
                    .map(ReferentId::new)
                    .transpose()
                    .map_err(|e| {
                        Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
                    })?,
            });
        }
    }

    let phonology: PhonologyProfile = conn
        .query_row(
            "SELECT profile_json FROM phonology_profile WHERE singleton = 1",
            [],
            |r| r.get::<_, String>(0),
        )
        .optional()
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?
        .map(|raw| {
            serde_json::from_str(&raw)
                .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))
        })
        .transpose()?
        .unwrap_or_default();

    Ok(AuthoritativeState {
        lexemes,
        senses,
        referents,
        documents,
        blocks,
        occurrences,
        stage_rules,
        canon_rules,
        watched_passages,
        phonology,
    })
}

fn compute_update_block_digest_v1(req: &UpdateBlockTextRequest) -> Result<String, Diagnostic> {
    #[derive(Serialize)]
    struct UpdateBlockDigestV1<'a> {
        kind: &'a str,
        expected_revision: &'a str,
        block_id: &'a str,
        new_text: &'a str,
    }
    let bytes = serde_json::to_vec(&UpdateBlockDigestV1 {
        kind: "update_block_text_v1",
        expected_revision: req.expected_revision.as_str(),
        block_id: req.block_id.as_str(),
        new_text: &req.new_text,
    })
    .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    Ok(format!("{:x}", Sha256::digest(&bytes)))
}

fn lookup_update_block_receipt_on_conn(
    conn: &Connection,
    req: &UpdateBlockTextRequest,
) -> Result<OperationReceiptStatus, Diagnostic> {
    let existing: Option<(String, String)> = conn
        .query_row(
            "SELECT input_digest, resulting_revision FROM operation_receipts WHERE operation_id = ?1",
            params![req.operation_id.as_str()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;

    let Some((stored_digest, stored_rev)) = existing else {
        return Ok(OperationReceiptStatus::NotFound);
    };
    let revision_id = RevisionId::new(stored_rev)
        .map_err(|e| Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e))?;
    let digest = compute_update_block_digest_v1(req)?;
    if stored_digest == digest {
        Ok(OperationReceiptStatus::CommittedMatched { revision_id })
    } else {
        Ok(OperationReceiptStatus::CommittedPayloadMismatch { revision_id })
    }
}

fn compute_adopt_receipt_digest_v1_legacy(
    req: &AdoptCandidateRequest,
) -> Result<String, Diagnostic> {
    #[derive(Serialize)]
    struct AdoptDigestPayloadV1<'a> {
        kind: &'a str,
        expected_revision: &'a str,
        candidate_id: &'a str,
        candidate_digest: &'a str,
    }
    let bytes = serde_json::to_vec(&AdoptDigestPayloadV1 {
        kind: "adopt_temp_candidate_v1",
        expected_revision: req.expected_revision.as_str(),
        candidate_id: req.candidate_id.as_str(),
        candidate_digest: &req.candidate_digest,
    })
    .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    Ok(format!("{:x}", hasher.finalize()))
}

fn compute_adopt_receipt_digest(req: &AdoptCandidateRequest) -> Result<String, Diagnostic> {
    let mut ack: Vec<&str> = req
        .acknowledged_canon_ids
        .iter()
        .map(ConstraintId::as_str)
        .collect();
    ack.sort_unstable();
    ack.dedup();
    #[derive(Serialize)]
    struct AdoptDigestPayloadV2<'a> {
        kind: &'a str,
        expected_revision: &'a str,
        candidate_id: &'a str,
        candidate_digest: &'a str,
        reviewed_report_id: Option<&'a str>,
        acknowledged_canon_ids: Vec<&'a str>,
    }
    let bytes = serde_json::to_vec(&AdoptDigestPayloadV2 {
        kind: "adopt_temp_candidate_v2",
        expected_revision: req.expected_revision.as_str(),
        candidate_id: req.candidate_id.as_str(),
        candidate_digest: &req.candidate_digest,
        reviewed_report_id: req.reviewed_report_id.as_deref(),
        acknowledged_canon_ids: ack,
    })
    .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    Ok(format!("{:x}", hasher.finalize()))
}

fn lookup_adopt_receipt_on_conn(
    conn: &Connection,
    req: &AdoptCandidateRequest,
) -> Result<Option<CommitReceipt>, Diagnostic> {
    let existing: Option<(String, String)> = conn
        .query_row(
            "SELECT input_digest, resulting_revision FROM operation_receipts WHERE operation_id = ?1",
            params![req.operation_id.as_str()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;

    let Some((stored_digest, stored_rev)) = existing else {
        return Ok(None);
    };
    let digest_v2 = compute_adopt_receipt_digest(req)?;
    let matches_v2 = stored_digest == digest_v2;
    let matches_legacy_v1 = req.reviewed_report_id.is_none()
        && req.acknowledged_canon_ids.is_empty()
        && stored_digest == compute_adopt_receipt_digest_v1_legacy(req)?;
    if !matches_v2 && !matches_legacy_v1 {
        return Err(Diagnostic::error(
            DiagnosticCode::IdempotentKeyPayloadMismatch,
        ));
    }
    let revision_id = RevisionId::new(stored_rev)
        .map_err(|e| Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e))?;
    Ok(Some(CommitReceipt {
        operation_id: req.operation_id.clone(),
        revision_id,
        replayed: true,
    }))
}

fn read_temp_candidate(conn: &Connection) -> Result<Option<PersistedTempCandidate>, Diagnostic> {
    let row = conn
        .query_row(
            "SELECT id, label, base_revision, rule_source, vowels_json, paused FROM temp_candidates WHERE singleton = 1",
            [],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, i64>(5)? != 0,
                ))
            },
        )
        .optional()
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;

    match row {
        None => Ok(None),
        Some((id, label, base_revision, rule_source, vowels_json, paused)) => {
            let vowels: Vec<String> = serde_json::from_str(&vowels_json)
                .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            let id = CandidateId::new(id).map_err(|e| {
                Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
            })?;
            let base_revision = RevisionId::new(base_revision).map_err(|e| {
                Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
            })?;
            let digest = compute_candidate_digest(
                &id,
                &base_revision,
                &label,
                &rule_source,
                &vowels,
                paused,
            )?;
            Ok(Some(PersistedTempCandidate {
                id,
                label,
                base_revision,
                rule_source,
                vowels,
                paused,
                digest,
            }))
        }
    }
}

fn read_drafts(conn: &Connection) -> Result<Vec<WorkingDraft>, Diagnostic> {
    let mut stmt = conn
        .prepare(
            "SELECT draft_key, content, updated_at_seq FROM working_drafts ORDER BY draft_key ASC",
        )
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    let rows = stmt
        .query_map([], |r| {
            Ok(WorkingDraft {
                key: r.get(0)?,
                content: r.get(1)?,
                updated_at_seq: r.get(2)?,
            })
        })
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?);
    }
    Ok(out)
}

fn read_editions(conn: &Connection) -> Result<Vec<PublishedEdition>, Diagnostic> {
    let mut stmt = conn
        .prepare("SELECT id, label, pinned_revision, snapshot_json FROM published_editions ORDER BY id ASC")
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    let mut out = Vec::new();
    for row in rows {
        let (id, label, pinned_revision, snapshot_json) =
            row.map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        out.push(PublishedEdition {
            id: EditionId::new(id).map_err(|e| {
                Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
            })?,
            label,
            pinned_revision: RevisionId::new(pinned_revision).map_err(|e| {
                Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", e)
            })?,
            snapshot_json,
        });
    }
    Ok(out)
}
