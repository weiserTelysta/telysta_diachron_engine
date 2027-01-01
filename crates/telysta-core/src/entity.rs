//! Authoritative entities preserving raw Unicode (NFC/NFD untouched) and
//! separating spelling, pronunciation, meaning, referent, and textual occurrence.

use crate::choices::FormAttribute;
use crate::id::{
    BlockId, CandidateId, ConstraintId, DocumentId, EditionId, EventId, LexemeId, OccurrenceId,
    ProjectId, ReferentId, RevisionId, RuleId, SenseId, WatchId,
};
use crate::phonology::PhonologyProfile;
use crate::sound_change::{apply_diachronic_chain, SoundChangeRule};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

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

/// Explicit v3 single-step adoption plan guaranteeing previewed Candidate B matches the exact
/// formal chain written on adoption (`3BR01`, `C04`, `C12`, `C21`).
///
/// In SQLite `v3`, `temp_candidates` persists one rule and `adopt_temp_candidate` writes
/// `rul_primary`. Therefore direct v3 adoption is lossless ONLY when Formal A is empty
/// (`InsertFirstPrimary`) or contains solely `rul_primary` (`UpdateSolePrimary`). Any multi-step
/// chain or non-primary sole rule is marked `SingleStepTrialOnly` so preview is clearly labeled
/// and direct adoption is rejected without mutating Formal A or dropping Candidate B.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum V3AdoptionPlan {
    InsertFirstPrimary,
    UpdateSolePrimary,
    SingleStepTrialOnly { reason: String },
}

impl Default for V3AdoptionPlan {
    fn default() -> Self {
        Self::InsertFirstPrimary
    }
}

pub fn plan_v3_single_step_adoption(stage_rules: &[PersistedRuleConfig]) -> V3AdoptionPlan {
    match stage_rules {
        [] => V3AdoptionPlan::InsertFirstPrimary,
        [sole] if sole.id.as_str() == "rul_primary" => V3AdoptionPlan::UpdateSolePrimary,
        [_] => V3AdoptionPlan::SingleStepTrialOnly {
            reason: "v3_non_primary_sole_rule".into(),
        },
        _ => V3AdoptionPlan::SingleStepTrialOnly {
            reason: "v3_multi_step_formal_chain".into(),
        },
    }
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

/// Format version tag for non-recursive frozen edition folios (`3B12`, `C10`, `C24`).
pub const EDITION_FOLIO_V1_VERSION: u32 = 1;

/// Deterministic status of the frozen formal pronunciation captured at publication time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FrozenPronStatus {
    /// Derived deterministically from active Formal A rules at publish time.
    Derived,
    /// No active Formal A rules at publish time; formal pronunciation equals underlying IPA.
    UnderlyingOnly,
    /// Lexeme intentionally had no underlying IPA at publish time (never fabricated).
    MissingIpa,
    /// Active Formal A rule failed to parse or exceeded budget at publish time.
    EvalError,
}

/// One frozen lexeme record inside `EditionFolioV1` keeping underlying IPA and frozen
/// formal pronunciation strictly separate so published volumes stay verifiable forever.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FrozenEditionLexeme {
    #[serde(flatten)]
    pub lexeme: Lexeme,
    pub frozen_formal_ipa: Option<String>,
    pub formal_pron_status: FrozenPronStatus,
    pub formal_pron_error: Option<String>,
}

/// Self-contained, non-recursive immutable published folio (`3B12`, `C10`, `C24`).
///
/// Explicitly excludes `editions`, `drafts`, and `temp_candidate` so repeated publications
/// remain O(1) in size (no recursive nesting) and exploratory work never leaks into folios.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditionFolioV1 {
    pub folio_version: u32,
    pub project_id: ProjectId,
    pub name: String,
    pub default_lang: String,
    pub pinned_revision: RevisionId,
    pub documents: Vec<Document>,
    pub blocks: Vec<DocumentBlock>,
    pub occurrences: Vec<Occurrence>,
    pub referents: Vec<Referent>,
    pub lexemes: Vec<FrozenEditionLexeme>,
    pub senses: Vec<Sense>,
    pub stage_rules: Vec<PersistedRuleConfig>,
    pub canon_rules: Vec<PersistedCanonRule>,
    pub phonology: PhonologyProfile,
}

/// Pure zero-IO builder freezing formal pronunciations for every lexeme at publication time.
#[allow(clippy::too_many_arguments)]
pub fn build_edition_folio_v1(
    project_id: ProjectId,
    name: String,
    default_lang: String,
    pinned_revision: RevisionId,
    documents: Vec<Document>,
    blocks: Vec<DocumentBlock>,
    occurrences: Vec<Occurrence>,
    referents: Vec<Referent>,
    lexemes: Vec<Lexeme>,
    senses: Vec<Sense>,
    stage_rules: Vec<PersistedRuleConfig>,
    canon_rules: Vec<PersistedCanonRule>,
    phonology: PhonologyProfile,
) -> EditionFolioV1 {
    let mut has_active_rules = false;
    let mut compiled_rules: Vec<SoundChangeRule> = Vec::new();
    let mut compile_error: Option<String> = None;

    for (idx, cfg) in stage_rules.iter().enumerate() {
        if !cfg.active {
            continue;
        }
        has_active_rules = true;
        let vowel_set: BTreeSet<String> = cfg
            .vowels
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        match SoundChangeRule::parse_minimal(
            RuleId::new(format!("rul_folio_{idx}")).unwrap(),
            EventId::new(format!("evt_folio_{idx}")).unwrap(),
            &cfg.rule_source,
            &vowel_set,
        ) {
            Ok(rule) => compiled_rules.push(rule),
            Err(diag) => {
                if compile_error.is_none() {
                    compile_error = Some(
                        diag.params
                            .get("detail")
                            .cloned()
                            .unwrap_or_else(|| "rule_parse_error".into()),
                    );
                }
            }
        }
    }

    let frozen_lexemes = lexemes
        .into_iter()
        .map(|lexeme| {
            let tokens = lexeme
                .underlying_ipa
                .as_deref()
                .map(|raw| phonology.segment_ipa(raw))
                .unwrap_or_default();
            if tokens.is_empty() {
                return FrozenEditionLexeme {
                    lexeme,
                    frozen_formal_ipa: None,
                    formal_pron_status: FrozenPronStatus::MissingIpa,
                    formal_pron_error: None,
                };
            }
            if !has_active_rules {
                return FrozenEditionLexeme {
                    lexeme,
                    frozen_formal_ipa: Some(tokens.join(" ")),
                    formal_pron_status: FrozenPronStatus::UnderlyingOnly,
                    formal_pron_error: None,
                };
            }
            if let Some(err) = compile_error.as_ref() {
                return FrozenEditionLexeme {
                    lexeme,
                    frozen_formal_ipa: None,
                    formal_pron_status: FrozenPronStatus::EvalError,
                    formal_pron_error: Some(err.clone()),
                };
            }
            let deriv = apply_diachronic_chain(&compiled_rules, &tokens);
            if deriv.truncated_by_budget {
                FrozenEditionLexeme {
                    lexeme,
                    frozen_formal_ipa: None,
                    formal_pron_status: FrozenPronStatus::EvalError,
                    formal_pron_error: Some("execution_budget_exceeded".into()),
                }
            } else {
                FrozenEditionLexeme {
                    lexeme,
                    frozen_formal_ipa: Some(deriv.final_output.join(" ")),
                    formal_pron_status: FrozenPronStatus::Derived,
                    formal_pron_error: None,
                }
            }
        })
        .collect();

    EditionFolioV1 {
        folio_version: EDITION_FOLIO_V1_VERSION,
        project_id,
        name,
        default_lang,
        pinned_revision,
        documents,
        blocks,
        occurrences,
        referents,
        lexemes: frozen_lexemes,
        senses,
        stage_rules,
        canon_rules,
        phonology,
    }
}
