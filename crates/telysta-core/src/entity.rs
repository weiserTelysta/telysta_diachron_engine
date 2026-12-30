//! Authoritative entities preserving raw Unicode (NFC/NFD untouched) and
//! separating spelling, pronunciation, meaning, referent, and textual occurrence.

use crate::choices::FormAttribute;
use crate::id::{
    BlockId, CandidateId, ConstraintId, DocumentId, EditionId, LexemeId, OccurrenceId, ProjectId,
    ReferentId, RevisionId, RuleId, SenseId, WatchId,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferentKind {
    Person,
    Place,
    Polity,
    Era,
    Artifact,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Referent {
    pub id: ReferentId,
    pub kind: ReferentKind,
    /// Display labels keyed by BCP 47 language tag (e.g. "zh-CN", "en").
    pub labels: BTreeMap<String, String>,
    pub private_note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sense {
    pub id: SenseId,
    pub lexeme_id: LexemeId,
    /// Glosses keyed by BCP 47 language tag. Missing tags remain explicitly absent.
    pub glosses: BTreeMap<String, String>,
    pub register: Option<String>,
    /// Author's semantic shift / usage evolution note (`B02`).
    #[serde(default)]
    pub semantic_note: Option<String>,
    pub retired: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lexeme {
    pub id: LexemeId,
    /// Raw orthographic form as authored (exact Unicode codepoints preserved).
    pub citation_spelling: String,
    /// Optional underlying phonemic representation (may remain unknown / None).
    pub underlying_ipa: Option<String>,
    pub pos: Option<String>,
    pub retired: bool,
    pub private_note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockKind {
    Paragraph,
    GazetteerRow,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentBlock {
    pub id: BlockId,
    pub document_id: DocumentId,
    pub position: u32,
    pub kind: BlockKind,
    /// Exact Unicode text preserved verbatim without silent normalization.
    pub raw_text: String,
    pub lang_tag: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    pub id: DocumentId,
    pub titles: BTreeMap<String, String>,
    pub default_lang: String,
}

/// A textual occurrence whose spelling may be confirmed while pronunciation,
/// lexeme, sense, or referent remain independently undecided.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Occurrence {
    pub id: OccurrenceId,
    pub block_id: BlockId,
    pub surface: String,
    /// Optional exact Unicode scalar offset span `[char_start, char_end)` inside `block.raw_text` (`A04` / `C08`).
    #[serde(default)]
    pub char_start: Option<u32>,
    #[serde(default)]
    pub char_end: Option<u32>,
    pub spelling_confirmed: bool,
    pub lexeme_id: Option<LexemeId>,
    pub sense_id: Option<SenseId>,
    pub referent_id: Option<ReferentId>,
    pub needs_review: bool,
}

/// Persisted formal sound-change rule configuration (`A06`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedRuleConfig {
    pub id: RuleId,
    pub label: String,
    pub rule_source: String,
    pub vowels: Vec<String>,
    pub active: bool,
}

/// Persisted exploratory temporary candidate B pinned to a specific formal revision (`A03` / `A06`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedTempCandidate {
    pub id: CandidateId,
    pub label: String,
    pub base_revision: RevisionId,
    pub rule_source: String,
    pub vowels: Vec<String>,
    pub paused: bool,
    /// Deterministic SHA-256 content digest computed over `(id, base_revision, label, rule_source, vowels, paused)`
    /// so adoption strictly verifies the exact reviewed candidate (`C12`, `C16`).
    #[serde(default)]
    pub digest: String,
}

/// Persisted worldbuilding Canon constraint bound to a specific occurrence & attribute (`A05` / `C01`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedCanonRule {
    pub id: ConstraintId,
    pub occurrence_id: OccurrenceId,
    pub attribute: FormAttribute,
    pub expected_text: String,
}

/// Author-pinned regression watch monitoring only explicitly selected attributes (`A06` / `C23`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchedPassage {
    pub id: WatchId,
    pub occurrence_id: OccurrenceId,
    pub label: String,
    pub watch_spelling: bool,
    pub watch_pronunciation: bool,
    pub watch_referent: bool,
    pub baseline_spelling: String,
    pub baseline_pronunciation: Option<String>,
    pub baseline_referent_id: Option<ReferentId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkingDraft {
    pub key: String,
    pub content: String,
    pub updated_at_seq: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishedEdition {
    pub id: EditionId,
    pub label: String,
    pub pinned_revision: RevisionId,
    pub snapshot_json: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSummary {
    pub project_id: ProjectId,
    pub name: String,
    pub default_lang: String,
    pub current_revision: RevisionId,
    pub lexeme_count: usize,
    pub sense_count: usize,
    pub referent_count: usize,
    pub document_count: usize,
    pub block_count: usize,
    pub occurrence_count: usize,
    pub edition_count: usize,
}
