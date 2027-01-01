//! Application service layer orchestrating project sessions, drafts, commits,
//! dual-scope undo, publishing, standalone backups, and pure zero-IO sound-change previews.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;
use std::sync::Mutex;
use telysta_core::choices::{
    check_canon_constraints, evaluate_entry_in_stage, AuthorChoices, CanonCheckOutcome,
    CanonCheckStatus, CanonConstraint, FormAttribute, FormValue,
};
use telysta_core::diagnostic::{Diagnostic, DiagnosticCode};
use telysta_core::entity::{
    plan_v3_single_step_adoption, BlockKind, Document, DocumentBlock, Lexeme, Occurrence,
    PersistedCanonRule, PersistedRuleConfig, ProjectSummary, PublishedEdition, Referent,
    ReferentKind, Sense, V3AdoptionPlan, WatchedPassage, WorkingDraft,
};
use telysta_core::history::{FormationAnchor, HistoricalStage};
use telysta_core::id::{
    BlockId, CandidateId, ConstraintId, DocumentId, EditionId, EventId, LectId, LexemeId,
    OccurrenceId, OperationId, ProjectId, ReferentId, RevisionId, RuleId, SenseId, StageId,
    WatchId,
};
use telysta_core::morphology::{
    builtin_paradigm_preset, evaluate_inflection_paradigm, evaluate_word_formation,
    ForbiddenCellSpec, InflectionParadigmPreview, InflectionParadigmSpec,
    MorphologyEvolutionContext, WholeWordException, WordFormationInput, WordFormationPreview,
    WordFormationRule,
};
use telysta_core::phonology::{
    generate_roots_checked, search_lexemes, validate_root_generation_request, LexiconSearchMode,
    PhonologyProfile, RootGenerationReport, RootGenerationRequest, RootGenerationStatus,
};
use telysta_core::sound_change::{
    apply_diachronic_chain, NonMatchReason, SoundChangeRule, StepResult,
};
use telysta_core::variant::VariantRuleSet;
use telysta_data::{CoreConcept, IpaReferenceEntry, PhonologyStylePreset};
pub use telysta_storage::{
    AdoptCandidateRequest, CommitReceipt, CommitRequest, Mutation, OperationReceiptStatus,
    ProjectSnapshot, ProjectStore, UpdateBlockTextRequest,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewWordFormationRequest {
    pub base_lexeme_id: LexemeId,
    #[serde(default)]
    pub second_lexeme_id: Option<LexemeId>,
    #[serde(default)]
    pub override_base_spelling: Option<String>,
    #[serde(default)]
    pub override_base_ipa: Option<String>,
    #[serde(default)]
    pub override_second_spelling: Option<String>,
    #[serde(default)]
    pub override_second_ipa: Option<String>,
    pub rule: WordFormationRule,
    #[serde(default)]
    pub apply_project_sound_changes: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewInflectionParadigmRequest {
    #[serde(default)]
    pub preset_id: Option<String>,
    #[serde(default)]
    pub lexeme_id: Option<LexemeId>,
    #[serde(default)]
    pub custom_alt_stem_spelling: Option<String>,
    #[serde(default)]
    pub custom_alt_stem_ipa: Option<String>,
    #[serde(default)]
    pub exceptions: Vec<WholeWordException>,
    #[serde(default)]
    pub forbidden_cells: Vec<ForbiddenCellSpec>,
    #[serde(default)]
    pub custom_spec: Option<InflectionParadigmSpec>,
    #[serde(default)]
    pub apply_project_sound_changes: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceCatalog {
    pub swadesh_100: Vec<CoreConcept>,
    pub ipa_catalog: Vec<IpaReferenceEntry>,
    pub style_presets: Vec<PhonologyStylePreset>,
}

pub fn reference_catalog() -> ReferenceCatalog {
    ReferenceCatalog {
        swadesh_100: telysta_data::swadesh_100(),
        ipa_catalog: telysta_data::ipa_reference_catalog(),
        style_presets: telysta_data::phonology_style_presets(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineInfo {
    pub version: String,
    pub storage_format: u32,
    pub bundled_manifest_count: usize,
}

pub fn engine_info() -> EngineInfo {
    EngineInfo {
        version: telysta_core::ENGINE_VERSION.to_owned(),
        storage_format: telysta_storage::SUPPORTED_SCHEMA_VERSION,
        bundled_manifest_count: telysta_data::bundled_manifests().len(),
    }
}

/// Pure, zero-IO sound-change preview across arbitrary tokenized test words.
/// NEVER writes to disk or mutates project state.
pub fn preview_sound_change_rule(
    rule_source: &str,
    vowels: &[String],
    sample_inputs: &[Vec<String>],
) -> Result<Vec<StepResult>, Diagnostic> {
    let vowel_set: BTreeSet<String> = vowels
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let rule = SoundChangeRule::parse_minimal(
        RuleId::new("rul_preview")
            .map_err(|d| Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", d))?,
        EventId::new("evt_preview")
            .map_err(|d| Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", d))?,
        rule_source,
        &vowel_set,
    )?;
    Ok(sample_inputs.iter().map(|w| rule.apply(w)).collect())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApaEntryComparison {
    pub case_id: String,
    pub anchor_kind: String,
    pub spelling: String,
    pub underlying_ipa: Vec<String>,
    pub formal_a_ipa: Vec<String>,
    pub temp_b_ipa: Vec<String>,
    pub changed_indices_a: Vec<usize>,
    pub differs_between_a_and_b: bool,
    pub step_a: Option<StepResult>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApaSandboxReport {
    pub rule_source: String,
    pub vowels: Vec<String>,
    pub pause_in_temp_b: bool,
    pub entries: Vec<ApaEntryComparison>,
    pub city_canon_checks: Vec<CanonCheckOutcome>,
    pub counterexamples: Vec<StepResult>,
}

/// Pure zero-IO evaluation of the `Apa` historical contract comparing Formal A vs Temp B
/// along with independent counterexamples (`/upu/`, `/pa/`, `/ap/`) and city Canon checks.
pub fn evaluate_apa_sandbox(
    rule_source: &str,
    vowels: &[String],
    pause_in_temp_b: bool,
    extra_pron_canon: bool,
) -> Result<ApaSandboxReport, Diagnostic> {
    let vowel_set: BTreeSet<String> = vowels
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let lect_id = LectId::new("lct_apa_main").unwrap();
    let stage_id = StageId::new("stg_modern").unwrap();
    let evt_r = EventId::new("R_intervocalic_voicing").unwrap();
    let rule_id = RuleId::new("rul_apa_main").unwrap();

    let rule = SoundChangeRule::parse_minimal(rule_id, evt_r.clone(), rule_source, &vowel_set)?;
    let mut stage = HistoricalStage::new(stage_id, lect_id, "Modern");
    stage.push_event(evt_r.clone());

    let formal_a = VariantRuleSet {
        rules: vec![rule.clone()],
        paused_events: BTreeSet::new(),
    };
    let mut paused = BTreeSet::new();
    if pause_in_temp_b {
        paused.insert(evt_r.clone());
    }
    let temp_b = VariantRuleSet {
        rules: vec![rule.clone()],
        paused_events: paused,
    };

    let choices = AuthorChoices::default();
    let apa_ipa = vec!["a".into(), "p".into(), "a".into()];

    let lex_ancient = LexemeId::new("lex_apa_ancient").unwrap();
    let ancient_a = evaluate_entry_in_stage(
        &lex_ancient,
        "apa",
        Some(&apa_ipa),
        &FormationAnchor::Before(evt_r.clone()),
        &stage,
        &formal_a,
        &choices,
    )?;
    let ancient_b = evaluate_entry_in_stage(
        &lex_ancient,
        "apa",
        Some(&apa_ipa),
        &FormationAnchor::Before(evt_r.clone()),
        &stage,
        &temp_b,
        &choices,
    )?;

    let lex_person = LexemeId::new("lex_apa_person").unwrap();
    let person_a = evaluate_entry_in_stage(
        &lex_person,
        "Apa",
        Some(&apa_ipa),
        &FormationAnchor::After(evt_r.clone()),
        &stage,
        &formal_a,
        &choices,
    )?;
    let person_b = evaluate_entry_in_stage(
        &lex_person,
        "Apa",
        Some(&apa_ipa),
        &FormationAnchor::After(evt_r),
        &stage,
        &temp_b,
        &choices,
    )?;

    let ancient_a_ipa = ancient_a
        .predicted_pronunciation
        .clone()
        .unwrap_or_default();
    let ancient_b_ipa = ancient_b
        .predicted_pronunciation
        .clone()
        .unwrap_or_default();
    let person_a_ipa = person_a.predicted_pronunciation.clone().unwrap_or_default();
    let person_b_ipa = person_b.predicted_pronunciation.clone().unwrap_or_default();

    let mut constraints = vec![CanonConstraint {
        id: ConstraintId::new("cst_city_spelling").unwrap(),
        target_label: "Apa".into(),
        expected: FormValue::Spelling("Apa".into()),
    }];
    if extra_pron_canon {
        constraints.push(CanonConstraint {
            id: ConstraintId::new("cst_city_pronunciation").unwrap(),
            target_label: "Apa".into(),
            expected: FormValue::Pronunciation(apa_ipa.clone()),
        });
    }
    let city_canon_checks =
        check_canon_constraints(&constraints, Some("Apa"), Some(&ancient_a_ipa));

    let counter_inputs: Vec<Vec<String>> = vec![
        vec!["u".into(), "p".into(), "u".into()],
        vec!["p".into(), "a".into()],
        vec!["a".into(), "p".into()],
    ];
    let counterexamples = counter_inputs.iter().map(|w| rule.apply(w)).collect();

    Ok(ApaSandboxReport {
        rule_source: rule_source.trim().to_string(),
        vowels: vowel_set.into_iter().collect(),
        pause_in_temp_b,
        entries: vec![
            ApaEntryComparison {
                case_id: "apa_ancient_word".into(),
                anchor_kind: "before_rule".into(),
                spelling: ancient_a.spelling,
                underlying_ipa: apa_ipa.clone(),
                differs_between_a_and_b: ancient_a_ipa != ancient_b_ipa,
                formal_a_ipa: ancient_a_ipa,
                temp_b_ipa: ancient_b_ipa,
                changed_indices_a: ancient_a.changed_indices_summary,
                step_a: ancient_a.steps.into_iter().next(),
            },
            ApaEntryComparison {
                case_id: "apa_late_borrowing_person".into(),
                anchor_kind: "after_rule".into(),
                spelling: person_a.spelling,
                underlying_ipa: apa_ipa,
                differs_between_a_and_b: person_a_ipa != person_b_ipa,
                formal_a_ipa: person_a_ipa,
                temp_b_ipa: person_b_ipa,
                changed_indices_a: person_a.changed_indices_summary,
                step_a: person_a.steps.into_iter().next(),
            },
        ],
        city_canon_checks,
        counterexamples,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchedPassageEval {
    pub watch_id: WatchId,
    pub occurrence_id: OccurrenceId,
    pub label: String,
    pub watch_spelling: bool,
    pub watch_pronunciation: bool,
    pub watch_referent: bool,
    #[serde(default)]
    pub missing_occurrence: bool,
    pub needs_review: bool,
    pub current_spelling: String,
    pub formal_a_pronunciation: Option<String>,
    pub temp_b_pronunciation: Option<String>,
    #[serde(default)]
    pub formal_a_eval_error: Option<String>,
    #[serde(default)]
    pub temp_b_eval_error: Option<String>,
    pub current_referent_id: Option<ReferentId>,
    pub spelling_changed: bool,
    pub pronunciation_changed_vs_baseline: bool,
    pub pronunciation_differs_a_vs_b: bool,
    pub referent_changed: bool,
    pub any_watched_alert: bool,
}

fn find_char_span(haystack: &str, needle: &str, nth: usize) -> (Option<u32>, Option<u32>) {
    let h: Vec<char> = haystack.chars().collect();
    let n: Vec<char> = needle.chars().collect();
    if n.is_empty() || n.len() > h.len() {
        return (None, None);
    }
    let mut seen = 0usize;
    let mut i = 0usize;
    while i + n.len() <= h.len() {
        if h[i..i + n.len()] == n[..] {
            if seen == nth {
                return (Some(i as u32), Some((i + n.len()) as u32));
            }
            seen += 1;
            i += n.len();
            continue;
        }
        i += 1;
    }
    (None, None)
}

fn canonical_vowels(vowels: &[String]) -> Vec<String> {
    let set: BTreeSet<String> = vowels
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    set.into_iter().collect()
}

fn fnv1a_64_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("live:{hash:016x}")
}

fn compute_live_chain_digest(rev: &RevisionId, chain: &CandidateChainOverride) -> String {
    let payload = serde_json::json!({
        "rev": rev.as_str(),
        "steps": chain.steps.iter().map(|s| {
            serde_json::json!({
                "label": s.label,
                "ruleSource": s.rule_source.trim(),
                "vowels": canonical_vowels(&s.vowels),
                "paused": s.paused,
                "eventId": s.event_id.as_ref().map(|e| e.as_str()),
            })
        }).collect::<Vec<_>>(),
        "anchors": chain.lexeme_anchors,
    });
    let serialized = serde_json::to_vec(&payload).unwrap_or_default();
    fnv1a_64_hex(&serialized)
}

/// Optional live candidate override supplied by the Evolution workspace before staging B.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateRuleOverride {
    pub rule_source: String,
    pub vowels: Vec<String>,
    pub paused: bool,
}

/// One ordered rule step in a multi-step Candidate B chain (`Step 11`, `A06`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateChainStep {
    pub label: String,
    pub rule_source: String,
    pub vowels: Vec<String>,
    pub paused: bool,
    #[serde(default)]
    pub event_id: Option<EventId>,
}

/// Multi-step Candidate B override with optional per-lexeme historical formation anchors (`Step 11`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateChainOverride {
    pub steps: Vec<CandidateChainStep>,
    #[serde(default)]
    pub lexeme_anchors: BTreeMap<LexemeId, FormationAnchor>,
}

/// One active lexeme participating in a Candidate B homophony collision group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomophonyMember {
    pub lexeme_id: LexemeId,
    pub citation_spelling: String,
    pub short_gloss_zh: Option<String>,
    pub short_gloss_en: Option<String>,
    pub formal_a_pronunciation: Option<String>,
}

/// Strictly new-pair homophony collision group introduced by Formal A -> Candidate B (`Step 11`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomophonyGroupDiff {
    pub pronunciation: String,
    pub members: Vec<HomophonyMember>,
    /// Number of unordered lexeme pairs in this B group that did NOT share a pronunciation in Formal A (`P01`).
    pub new_pair_count: u64,
    /// True if at least one member lacked a complete Formal A baseline pronunciation.
    pub baseline_incomplete: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectEvolutionEntryStatus {
    Changed,
    Unchanged,
    MissingIpa,
    NeedsAnchorReview,
    EvalError,
}

/// Exact bilateral anchor resolution classification across Formal A and Candidate B (`3B09`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnchorResolutionNote {
    #[default]
    DefaultStageStart,
    ExplicitStageStart,
    ExplicitStageEnd,
    AlignedEventAnchor,
    PausedAnchorEvent,
    AnchorEventOnlyInCandidateB,
    AnchorEventOnlyInFormalA,
    AnchorEventDeletedInBoth,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectEvolutionRow {
    pub lexeme_id: LexemeId,
    pub citation_spelling: String,
    pub short_gloss_zh: Option<String>,
    pub short_gloss_en: Option<String>,
    pub underlying_segments: Vec<String>,
    pub formal_a_segments: Option<Vec<String>>,
    pub candidate_b_segments: Option<Vec<String>>,
    pub differs_a_vs_b: bool,
    pub status: ProjectEvolutionEntryStatus,
    pub changed_indices_b: Vec<usize>,
    pub non_match_reason_b: Option<NonMatchReason>,
    pub occurrence_count: usize,
    /// Per-step derivation trace in Formal A (ordered matching Formal A active chain, `U07`).
    #[serde(default)]
    pub steps_a: Vec<StepResult>,
    /// Per-step derivation trace in Candidate B (ordered matching Candidate B active chain).
    #[serde(default)]
    pub steps_b: Vec<StepResult>,
    /// True when this lexeme participates in at least one strictly new A -> B homophony pair.
    #[serde(default)]
    pub in_new_homophony_group: bool,
    /// Exact bilateral anchor classification for this lexeme (`3B09`).
    #[serde(default)]
    pub anchor_resolution: AnchorResolutionNote,
    /// Secondary reasons preserved when a higher-priority status (e.g. `NeedsAnchorReview`) takes precedence.
    #[serde(default)]
    pub secondary_reasons: Vec<String>,
}

/// Displayable per-constraint Canon check detail with target, attribute, expected/actual values,
/// and source block location (`3BR07`, `R07`, `C22`, `C23`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonCheckDetail {
    pub constraint_id: ConstraintId,
    pub occurrence_id: OccurrenceId,
    pub block_id: Option<BlockId>,
    pub block_position: Option<u32>,
    pub surface: String,
    pub attribute: FormAttribute,
    pub status: CanonCheckStatus,
    pub expected: String,
    pub actual: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectEvolutionReport {
    pub active_total: usize,
    pub changed_a_vs_b: usize,
    pub unchanged_a_vs_b: usize,
    pub missing_ipa_count: usize,
    #[serde(default)]
    pub needs_anchor_review_count: usize,
    #[serde(default)]
    pub missing_ipa_any_count: usize,
    pub eval_error_count: usize,
    pub retired_excluded: usize,
    pub formal_a_rule: Option<String>,
    pub formal_a_active: bool,
    pub formal_a_error: Option<String>,
    pub candidate_b_rule: Option<String>,
    pub candidate_b_active: bool,
    pub candidate_b_error: Option<String>,
    pub has_candidate_b: bool,
    pub is_apa_demo: bool,
    #[serde(default)]
    pub evaluated_formal_revision: Option<RevisionId>,
    #[serde(default)]
    pub evaluated_candidate_id: Option<CandidateId>,
    #[serde(default)]
    pub evaluated_candidate_digest: Option<String>,
    /// Immutable session-scoped report ID registered by `AppSession` for full-scope reviews (`3BR02`).
    #[serde(default)]
    pub report_id: Option<String>,
    /// Deterministic SHA-256 over semantic adoption dependencies (`3BR02`, `ADR 4.2`).
    #[serde(default)]
    pub dependency_digest: Option<String>,
    #[serde(default)]
    pub evaluated_vowels: Vec<String>,
    #[serde(default)]
    pub formal_a_chain: Vec<String>,
    #[serde(default)]
    pub candidate_b_chain: Vec<String>,
    #[serde(default)]
    pub new_homophony_group_count: usize,
    #[serde(default)]
    pub new_homophony_pair_count: u64,
    #[serde(default)]
    pub homophony_evaluated_count: usize,
    #[serde(default)]
    pub homophony_baseline_incomplete: bool,
    #[serde(default)]
    pub homophony_groups: Vec<HomophonyGroupDiff>,
    #[serde(default)]
    pub watched_alert_count: usize,
    #[serde(default)]
    pub watched_evals: Vec<WatchedPassageEval>,
    #[serde(default)]
    pub canon_checks: Vec<CanonCheckOutcome>,
    #[serde(default)]
    pub canon_details: Vec<CanonCheckDetail>,
    #[serde(default)]
    pub canon_deviation_count: usize,
    #[serde(default)]
    pub canon_unknown_count: usize,
    #[serde(default)]
    pub v3_adoption_plan: V3AdoptionPlan,
    pub rows: Vec<ProjectEvolutionRow>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScratchpadInputMode {
    Spelling,
    Ipa,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScratchpadPreviewReport {
    pub input_raw: String,
    pub input_mode: ScratchpadInputMode,
    pub phonology_rev: RevisionId,
    pub input_segments: Vec<String>,
    #[serde(default)]
    pub unregistered_segments: Vec<String>,
    pub active_rule_source: Option<String>,
    #[serde(default)]
    pub active_rule_chain: Vec<String>,
    pub rule_active: bool,
    pub rule_error: Option<String>,
    pub step: Option<StepResult>,
    #[serde(default)]
    pub steps: Vec<StepResult>,
    #[serde(default)]
    pub predicted_formal_segments: Option<Vec<String>>,
}

/// Honest outcome of auto-seeding starter core concepts (`3B06`, `B01B`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoSeedReport {
    pub snapshot: ProjectSnapshot,
    pub requested: usize,
    pub added: usize,
    pub skipped_covered: usize,
    pub ungenerated: usize,
    pub status: RootGenerationStatus,
}

fn compile_optional_variant_rule(
    rule_id: &str,
    event_id: &str,
    rule_source: Option<&str>,
    vowels: &[String],
    active: bool,
) -> (Option<SoundChangeRule>, Option<String>) {
    let Some(src) = rule_source.map(str::trim).filter(|s| !s.is_empty()) else {
        return (None, None);
    };
    if !active {
        return (None, None);
    }
    let vowel_set: BTreeSet<String> = vowels
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    match SoundChangeRule::parse_minimal(
        RuleId::new(rule_id).unwrap(),
        EventId::new(event_id).unwrap(),
        src,
        &vowel_set,
    ) {
        Ok(rule) => (Some(rule), None),
        Err(diag) => (
            None,
            Some(
                diag.params
                    .get("detail")
                    .cloned()
                    .unwrap_or_else(|| "rule_parse_error".into()),
            ),
        ),
    }
}

fn detect_apa_demo_structure(snap: &ProjectSnapshot) -> bool {
    let has_demo_doc = snap
        .documents
        .iter()
        .any(|d| d.titles.get("en").map(String::as_str) == Some("Volume I · The Ford of Apa"));
    let has_primary_rule = snap
        .stage_rules
        .iter()
        .any(|r| r.id.as_str() == "rul_primary");
    has_demo_doc && has_primary_rule
}

/// Unified, zero-IO project-scoped Formal A vs Candidate B single-rule evaluator (`Step 5`, `A06`).
/// Delegates to `evaluate_project_chain_evolution_on_snapshot` so single-rule and multi-step chains
/// share one exact semantic kernel.
pub fn evaluate_project_evolution_on_snapshot(
    snap: &ProjectSnapshot,
    candidate_override: Option<&CandidateRuleOverride>,
) -> ProjectEvolutionReport {
    let chain = candidate_override.map(|ov| CandidateChainOverride {
        steps: vec![CandidateChainStep {
            label: "Candidate B".into(),
            rule_source: ov.rule_source.clone(),
            vowels: ov.vowels.clone(),
            paused: ov.paused,
            event_id: None,
        }],
        lexeme_anchors: BTreeMap::new(),
    });
    evaluate_project_chain_evolution_on_snapshot(snap, chain.as_ref())
}

/// Compiled single-context pair of Formal A and Candidate B stages (`3B07`, `3B09`).
/// Shared across lexicon row evaluation, watched passages, homophony diff, and Canon checks
/// so every surface observes the EXACT same rules, anchors, and error states.
struct CompiledEvolutionContext {
    stage_a: HistoricalStage,
    variant_a: VariantRuleSet,
    formal_a_rule: Option<String>,
    formal_a_active: bool,
    formal_a_chain: Vec<String>,
    formal_a_error: Option<String>,
    stage_b: HistoricalStage,
    variant_b: VariantRuleSet,
    candidate_b_rule: Option<String>,
    candidate_b_active: bool,
    candidate_b_chain: Vec<String>,
    candidate_b_error: Option<String>,
    has_candidate_b: bool,
    evaluated_candidate_id: Option<CandidateId>,
    evaluated_candidate_digest: Option<String>,
    evaluated_vowels: Vec<String>,
}

fn compile_evolution_context(
    snap: &ProjectSnapshot,
    candidate_chain: Option<&CandidateChainOverride>,
) -> CompiledEvolutionContext {
    let lect = LectId::new("lct_project_main").unwrap();

    // 1. Compile Formal A chain from ALL `snap.stage_rules` in order.
    let mut stage_a = HistoricalStage::new(
        StageId::new("stg_formal_a").unwrap(),
        lect.clone(),
        "Formal A",
    );
    let mut variant_a_rules = Vec::new();
    let mut variant_a_paused = BTreeSet::new();
    let mut formal_a_chain = Vec::new();
    let mut formal_a_error: Option<String> = None;

    for (idx, cfg) in snap.stage_rules.iter().enumerate() {
        let evt = EventId::new(format!("evt_formal_a_{idx}")).unwrap();
        stage_a.push_event(evt.clone());
        if !cfg.active {
            variant_a_paused.insert(evt);
            continue;
        }
        formal_a_chain.push(cfg.rule_source.clone());
        let (compiled, err) = compile_optional_variant_rule(
            &format!("rul_formal_a_{idx}"),
            evt.as_str(),
            Some(&cfg.rule_source),
            &cfg.vowels,
            true,
        );
        if let Some(rule) = compiled {
            variant_a_rules.push(rule);
        }
        if let Some(e) = err {
            if formal_a_error.is_none() {
                formal_a_error = Some(e);
            }
        }
    }
    let variant_a = VariantRuleSet {
        rules: variant_a_rules,
        paused_events: variant_a_paused,
    };
    let formal_cfg = snap.stage_rules.first();
    let formal_a_rule = formal_cfg.map(|r| r.rule_source.clone());
    let formal_a_active = snap.stage_rules.iter().any(|r| r.active);

    // 2. Compile Candidate B chain from explicit override OR persisted `snap.temp_candidate`,
    //    and bind exact `(evaluated_candidate_id, evaluated_candidate_digest)` identity (`3B07`/`3B08`).
    let (owned_steps, evaluated_candidate_id, evaluated_candidate_digest): (
        Option<Vec<CandidateChainStep>>,
        Option<CandidateId>,
        Option<String>,
    ) = if let Some(chain) = candidate_chain {
        let matched_staged = snap.temp_candidate.as_ref().and_then(|temp| {
            if chain.steps.len() == 1 && chain.lexeme_anchors.is_empty() {
                let s0 = &chain.steps[0];
                if s0.event_id.is_none()
                    && s0.rule_source.trim() == temp.rule_source.trim()
                    && s0.paused == temp.paused
                    && canonical_vowels(&s0.vowels) == canonical_vowels(&temp.vowels)
                {
                    return Some((temp.id.clone(), temp.digest.clone()));
                }
            }
            None
        });
        match matched_staged {
            Some((cid, dig)) => (Some(chain.steps.clone()), Some(cid), Some(dig)),
            None => (
                Some(chain.steps.clone()),
                None,
                Some(compute_live_chain_digest(&snap.current_revision, chain)),
            ),
        }
    } else if let Some(temp) = snap.temp_candidate.as_ref() {
        (
            Some(vec![CandidateChainStep {
                label: temp.label.clone(),
                rule_source: temp.rule_source.clone(),
                vowels: temp.vowels.clone(),
                paused: temp.paused,
                event_id: None,
            }]),
            Some(temp.id.clone()),
            Some(temp.digest.clone()),
        )
    } else {
        (None, None, None)
    };
    let has_candidate_b = owned_steps.is_some();

    let mut stage_b =
        HistoricalStage::new(StageId::new("stg_cand_b").unwrap(), lect, "Candidate B");
    let mut variant_b_rules = Vec::new();
    let mut variant_b_paused = BTreeSet::new();
    let mut candidate_b_chain = Vec::new();
    let mut candidate_b_error: Option<String> = None;
    let mut candidate_b_rule: Option<String> = None;
    let mut candidate_b_active = false;
    let mut evaluated_vowels_set: BTreeSet<String> = BTreeSet::new();

    if let Some(steps) = owned_steps.as_ref() {
        candidate_b_rule = steps.first().map(|s| s.rule_source.clone());
        candidate_b_active = steps.iter().any(|s| !s.paused);
        for (idx, step) in steps.iter().enumerate() {
            for v in canonical_vowels(&step.vowels) {
                evaluated_vowels_set.insert(v);
            }
            let evt = step
                .event_id
                .clone()
                .unwrap_or_else(|| EventId::new(format!("evt_cand_b_{idx}")).unwrap());
            stage_b.push_event(evt.clone());
            if step.paused {
                variant_b_paused.insert(evt);
                continue;
            }
            candidate_b_chain.push(step.rule_source.clone());
            let (compiled, err) = compile_optional_variant_rule(
                &format!("rul_cand_b_{idx}"),
                evt.as_str(),
                Some(&step.rule_source),
                &step.vowels,
                true,
            );
            if let Some(rule) = compiled {
                variant_b_rules.push(rule);
            }
            if let Some(e) = err {
                if candidate_b_error.is_none() {
                    candidate_b_error = Some(e);
                }
            }
        }
    } else if let Some(first_a) = snap.stage_rules.first() {
        for v in canonical_vowels(&first_a.vowels) {
            evaluated_vowels_set.insert(v);
        }
    }
    let variant_b = VariantRuleSet {
        rules: variant_b_rules,
        paused_events: variant_b_paused,
    };

    CompiledEvolutionContext {
        stage_a,
        variant_a,
        formal_a_rule,
        formal_a_active,
        formal_a_chain,
        formal_a_error,
        stage_b,
        variant_b,
        candidate_b_rule,
        candidate_b_active,
        candidate_b_chain,
        candidate_b_error,
        has_candidate_b,
        evaluated_candidate_id,
        evaluated_candidate_digest,
        evaluated_vowels: evaluated_vowels_set.into_iter().collect(),
    }
}

fn classify_bilateral_anchor(
    raw_anchor: Option<&FormationAnchor>,
    ctx: &CompiledEvolutionContext,
) -> AnchorResolutionNote {
    match raw_anchor {
        None => AnchorResolutionNote::DefaultStageStart,
        Some(FormationAnchor::StageStart) => AnchorResolutionNote::ExplicitStageStart,
        Some(FormationAnchor::StageEnd) => AnchorResolutionNote::ExplicitStageEnd,
        Some(FormationAnchor::Before(evt)) | Some(FormationAnchor::After(evt)) => {
            let in_a = ctx.stage_a.event_order.contains(evt);
            let in_b = if ctx.has_candidate_b {
                ctx.stage_b.event_order.contains(evt)
            } else {
                in_a
            };
            match (in_a, in_b) {
                (true, true) => {
                    let paused_a = ctx.variant_a.paused_events.contains(evt);
                    let paused_b = ctx.has_candidate_b && ctx.variant_b.paused_events.contains(evt);
                    if paused_a || paused_b {
                        AnchorResolutionNote::PausedAnchorEvent
                    } else {
                        AnchorResolutionNote::AlignedEventAnchor
                    }
                }
                (false, true) => AnchorResolutionNote::AnchorEventOnlyInCandidateB,
                (true, false) => AnchorResolutionNote::AnchorEventOnlyInFormalA,
                (false, false) => AnchorResolutionNote::AnchorEventDeletedInBoth,
            }
        }
    }
}

fn is_anchor_broken(note: AnchorResolutionNote) -> bool {
    matches!(
        note,
        AnchorResolutionNote::AnchorEventOnlyInCandidateB
            | AnchorResolutionNote::AnchorEventOnlyInFormalA
            | AnchorResolutionNote::AnchorEventDeletedInBoth
    )
}

#[derive(Debug, Clone)]
struct LexemeContextPron {
    formal_a_segs: Option<Vec<String>>,
    formal_a_err: Option<String>,
    cand_b_segs: Option<Vec<String>>,
    cand_b_err: Option<String>,
}

fn eval_single_lexeme_pron_in_context(
    snap: &ProjectSnapshot,
    lex: &Lexeme,
    raw_anchor: Option<&FormationAnchor>,
    ctx: &CompiledEvolutionContext,
    choices: &AuthorChoices,
) -> LexemeContextPron {
    let underlying = lex
        .underlying_ipa
        .as_deref()
        .map(|raw| snap.phonology.segment_ipa(raw))
        .unwrap_or_default();
    let anchor_note = classify_bilateral_anchor(raw_anchor, ctx);
    let anchor = raw_anchor.cloned().unwrap_or(FormationAnchor::StageStart);

    if underlying.is_empty() {
        return LexemeContextPron {
            formal_a_segs: None,
            formal_a_err: is_anchor_broken(anchor_note).then(|| "anchor_needs_reanchor".into()),
            cand_b_segs: None,
            cand_b_err: (ctx.has_candidate_b && is_anchor_broken(anchor_note))
                .then(|| "anchor_needs_reanchor".into()),
        };
    }

    let (formal_a_segs, formal_a_err) = if let Some(err) = ctx.formal_a_error.as_ref() {
        (None, Some(err.clone()))
    } else if matches!(
        anchor_note,
        AnchorResolutionNote::AnchorEventOnlyInCandidateB
            | AnchorResolutionNote::AnchorEventDeletedInBoth
    ) {
        (None, Some("anchor_needs_reanchor".into()))
    } else {
        match evaluate_entry_in_stage(
            &lex.id,
            &lex.citation_spelling,
            Some(&underlying),
            &anchor,
            &ctx.stage_a,
            &ctx.variant_a,
            choices,
        ) {
            Ok(res) => (res.predicted_pronunciation, None),
            Err(diag) => (
                None,
                Some(
                    diag.params
                        .get("detail")
                        .cloned()
                        .unwrap_or_else(|| "eval_error".into()),
                ),
            ),
        }
    };

    let (cand_b_segs, cand_b_err) = if !ctx.has_candidate_b {
        (None, None)
    } else if let Some(err) = ctx.candidate_b_error.as_ref() {
        (None, Some(err.clone()))
    } else if matches!(
        anchor_note,
        AnchorResolutionNote::AnchorEventOnlyInFormalA
            | AnchorResolutionNote::AnchorEventDeletedInBoth
    ) {
        (None, Some("anchor_needs_reanchor".into()))
    } else {
        match evaluate_entry_in_stage(
            &lex.id,
            &lex.citation_spelling,
            Some(&underlying),
            &anchor,
            &ctx.stage_b,
            &ctx.variant_b,
            choices,
        ) {
            Ok(res) => (res.predicted_pronunciation, None),
            Err(diag) => (
                None,
                Some(
                    diag.params
                        .get("detail")
                        .cloned()
                        .unwrap_or_else(|| "eval_error".into()),
                ),
            ),
        }
    };

    LexemeContextPron {
        formal_a_segs,
        formal_a_err,
        cand_b_segs,
        cand_b_err,
    }
}

fn evaluate_watched_passages_in_context(
    snap: &ProjectSnapshot,
    ctx: &CompiledEvolutionContext,
    lexeme_anchors: &BTreeMap<LexemeId, FormationAnchor>,
    precomputed: &BTreeMap<LexemeId, LexemeContextPron>,
    choices: &AuthorChoices,
) -> Vec<WatchedPassageEval> {
    snap.watched_passages
        .iter()
        .map(|w| {
            let Some(occ) = snap.occurrences.iter().find(|o| o.id == w.occurrence_id) else {
                // `3B07`: NEVER silently drop a watched passage whose occurrence was deleted!
                return WatchedPassageEval {
                    watch_id: w.id.clone(),
                    occurrence_id: w.occurrence_id.clone(),
                    label: w.label.clone(),
                    watch_spelling: w.watch_spelling,
                    watch_pronunciation: w.watch_pronunciation,
                    watch_referent: w.watch_referent,
                    missing_occurrence: true,
                    needs_review: true,
                    current_spelling: String::new(),
                    formal_a_pronunciation: None,
                    temp_b_pronunciation: None,
                    formal_a_eval_error: None,
                    temp_b_eval_error: None,
                    current_referent_id: None,
                    spelling_changed: w.watch_spelling,
                    pronunciation_changed_vs_baseline: w.watch_pronunciation,
                    pronunciation_differs_a_vs_b: false,
                    referent_changed: w.watch_referent,
                    any_watched_alert: true,
                };
            };

            let pron = match occ.lexeme_id.as_ref() {
                None => LexemeContextPron {
                    formal_a_segs: None,
                    formal_a_err: None,
                    cand_b_segs: None,
                    cand_b_err: None,
                },
                Some(lid) => {
                    if let Some(hit) = precomputed.get(lid) {
                        hit.clone()
                    } else if let Some(lex) = snap.lexemes.iter().find(|l| &l.id == lid) {
                        eval_single_lexeme_pron_in_context(
                            snap,
                            lex,
                            lexeme_anchors.get(lid),
                            ctx,
                            choices,
                        )
                    } else {
                        LexemeContextPron {
                            formal_a_segs: None,
                            formal_a_err: None,
                            cand_b_segs: None,
                            cand_b_err: None,
                        }
                    }
                }
            };

            let formal_a_pron = pron.formal_a_segs.as_ref().map(|s| s.join(" "));
            let temp_b_pron = pron.cand_b_segs.as_ref().map(|s| s.join(" "));

            let spelling_changed = w.watch_spelling && occ.surface != w.baseline_spelling;
            let pron_eval_failed =
                w.watch_pronunciation && (pron.formal_a_err.is_some() || pron.cand_b_err.is_some());
            let pronunciation_changed_vs_baseline = w.watch_pronunciation
                && pron.formal_a_err.is_none()
                && formal_a_pron != w.baseline_pronunciation;
            let pronunciation_differs_a_vs_b = w.watch_pronunciation
                && pron.formal_a_err.is_none()
                && pron.cand_b_err.is_none()
                && ctx.has_candidate_b
                && pron.cand_b_segs.is_some()
                && temp_b_pron != formal_a_pron;
            let referent_changed = w.watch_referent && occ.referent_id != w.baseline_referent_id;
            let any_watched_alert = occ.needs_review
                || spelling_changed
                || pron_eval_failed
                || pronunciation_changed_vs_baseline
                || pronunciation_differs_a_vs_b
                || referent_changed;

            WatchedPassageEval {
                watch_id: w.id.clone(),
                occurrence_id: w.occurrence_id.clone(),
                label: w.label.clone(),
                watch_spelling: w.watch_spelling,
                watch_pronunciation: w.watch_pronunciation,
                watch_referent: w.watch_referent,
                missing_occurrence: false,
                needs_review: occ.needs_review,
                current_spelling: occ.surface.clone(),
                formal_a_pronunciation: formal_a_pron,
                temp_b_pronunciation: temp_b_pron,
                formal_a_eval_error: pron.formal_a_err,
                temp_b_eval_error: pron.cand_b_err,
                current_referent_id: occ.referent_id.clone(),
                spelling_changed,
                pronunciation_changed_vs_baseline,
                pronunciation_differs_a_vs_b,
                referent_changed,
                any_watched_alert,
            }
        })
        .collect()
}

fn evaluate_canon_checks_in_context(
    snap: &ProjectSnapshot,
    ctx: &CompiledEvolutionContext,
    lexeme_anchors: &BTreeMap<LexemeId, FormationAnchor>,
    precomputed: &BTreeMap<LexemeId, LexemeContextPron>,
    choices: &AuthorChoices,
) -> (Vec<CanonCheckOutcome>, Vec<CanonCheckDetail>) {
    let mut outcomes_all = Vec::new();
    let mut details_all = Vec::new();
    for rule in &snap.canon_rules {
        let occ = snap.occurrences.iter().find(|o| o.id == rule.occurrence_id);
        let blk = occ.and_then(|o| snap.blocks.iter().find(|b| b.id == o.block_id));
        // Keep the historic label for navigation, never treat it as current evidence.
        let surface = occ.map_or("", |o| o.surface.as_str());
        let verified = occ.filter(|o| {
            let (Some(block), Some(start), Some(end)) = (blk, o.char_start, o.char_end) else {
                return false;
            };
            !o.needs_review
                && o.spelling_confirmed
                && start < end
                && (end - start) as usize == surface.chars().count()
                && block
                    .raw_text
                    .chars()
                    .skip(start as usize)
                    .take((end - start) as usize)
                    .eq(surface.chars())
        });
        let actual_spelling = verified.map(|o| o.surface.as_str());
        let actual_pron: Option<Vec<String>> = verified.and_then(|o| {
            let lid = o.lexeme_id.as_ref()?;
            let pron = if let Some(hit) = precomputed.get(lid) {
                hit.clone()
            } else {
                let lex = snap.lexemes.iter().find(|l| &l.id == lid)?;
                eval_single_lexeme_pron_in_context(snap, lex, lexeme_anchors.get(lid), ctx, choices)
            };
            if ctx.has_candidate_b {
                if pron.cand_b_err.is_some() {
                    None
                } else {
                    pron.cand_b_segs
                }
            } else if pron.formal_a_err.is_some() {
                None
            } else {
                pron.formal_a_segs
            }
        });

        let (expected, expected_display, actual_display) = match rule.attribute {
            FormAttribute::Spelling => (
                FormValue::Spelling(rule.expected_text.clone()),
                rule.expected_text.clone(),
                actual_spelling.map(ToOwned::to_owned),
            ),
            FormAttribute::Pronunciation => {
                let exp_segs = snap.phonology.segment_ipa(&rule.expected_text);
                let exp_str = exp_segs.join(" ");
                let act_str = actual_pron.as_ref().map(|s| s.join(" "));
                (FormValue::Pronunciation(exp_segs), exp_str, act_str)
            }
        };
        let constraint = CanonConstraint {
            id: rule.id.clone(),
            target_label: surface.to_string(),
            expected,
        };
        let outcomes =
            check_canon_constraints(&[constraint], actual_spelling, actual_pron.as_deref());
        for outcome in outcomes {
            details_all.push(CanonCheckDetail {
                constraint_id: rule.id.clone(),
                occurrence_id: rule.occurrence_id.clone(),
                block_id: blk.map(|b| b.id.clone()),
                block_position: blk.map(|b| b.position),
                surface: surface.to_string(),
                attribute: rule.attribute,
                status: outcome.status.clone(),
                expected: expected_display.clone(),
                actual: actual_display.clone(),
            });
            outcomes_all.push(outcome);
        }
    }
    (outcomes_all, details_all)
}

/// Unified, zero-IO multi-step project-scoped Formal A vs Candidate B chain evaluator with
/// strictly new-pair homophony detection, single-context watched passages & Canon checks,
/// and strict 8-case bilateral anchor semantics (`Step 11`, `3B07`, `3B08`, `3B09`).
pub fn evaluate_project_chain_evolution_on_snapshot(
    snap: &ProjectSnapshot,
    candidate_chain: Option<&CandidateChainOverride>,
) -> ProjectEvolutionReport {
    let ctx = compile_evolution_context(snap, candidate_chain);
    let empty_anchors: BTreeMap<LexemeId, FormationAnchor> = BTreeMap::new();
    let lexeme_anchors = candidate_chain
        .map(|c| &c.lexeme_anchors)
        .unwrap_or(&empty_anchors);

    let mut first_gloss_zh: BTreeMap<&str, String> = BTreeMap::new();
    let mut first_gloss_en: BTreeMap<&str, String> = BTreeMap::new();
    for sense in snap.senses.iter().filter(|s| !s.retired) {
        let lid = sense.lexeme_id.as_str();
        if !first_gloss_zh.contains_key(lid) {
            if let Some(zh) = sense
                .glosses
                .get("zh-CN")
                .map(String::as_str)
                .map(str::trim)
            {
                if !zh.is_empty() {
                    first_gloss_zh.insert(lid, zh.to_string());
                }
            }
        }
        if !first_gloss_en.contains_key(lid) {
            if let Some(en) = sense.glosses.get("en").map(String::as_str).map(str::trim) {
                if !en.is_empty() {
                    first_gloss_en.insert(lid, en.to_string());
                }
            }
        }
    }

    let mut occ_counts: BTreeMap<&str, usize> = BTreeMap::new();
    for occ in &snap.occurrences {
        if let Some(lid) = occ.lexeme_id.as_ref() {
            *occ_counts.entry(lid.as_str()).or_insert(0) += 1;
        }
    }

    let choices = AuthorChoices::default();
    let mut rows = Vec::new();
    let mut precomputed_prons: BTreeMap<LexemeId, LexemeContextPron> = BTreeMap::new();
    let mut changed_a_vs_b = 0usize;
    let mut unchanged_a_vs_b = 0usize;
    let mut missing_ipa_count = 0usize;
    let mut needs_anchor_review_count = 0usize;
    let mut missing_ipa_any_count = 0usize;
    let mut eval_error_count = 0usize;
    let mut retired_excluded = 0usize;

    for lex in &snap.lexemes {
        if lex.retired {
            retired_excluded += 1;
            continue;
        }

        let short_gloss_zh = first_gloss_zh.get(lex.id.as_str()).cloned();
        let short_gloss_en = first_gloss_en.get(lex.id.as_str()).cloned();
        let occurrence_count = occ_counts.get(lex.id.as_str()).copied().unwrap_or(0);

        let underlying_segments = lex
            .underlying_ipa
            .as_deref()
            .map(|raw| snap.phonology.segment_ipa(raw))
            .unwrap_or_default();

        let raw_anchor = lexeme_anchors.get(&lex.id);
        let anchor_note = classify_bilateral_anchor(raw_anchor, &ctx);
        let anchor_broken = is_anchor_broken(anchor_note);
        let anchor = raw_anchor.cloned().unwrap_or(FormationAnchor::StageStart);

        // `3B09` Case 5/6/7/8: Bilateral anchor anomaly ALWAYS takes precedence over `MissingIpa`
        // (and NEVER falls back silently to `StageStart` on the missing side!).
        if anchor_broken {
            needs_anchor_review_count += 1;
            let mut secondary_reasons = Vec::new();
            let (formal_a_segments, formal_a_err, candidate_b_segments, cand_b_err, steps_b) =
                if underlying_segments.is_empty() {
                    missing_ipa_any_count += 1;
                    secondary_reasons.push("missing_ipa".into());
                    (
                        None,
                        Some("anchor_needs_reanchor".into()),
                        None,
                        ctx.has_candidate_b.then(|| "anchor_needs_reanchor".into()),
                        Vec::new(),
                    )
                } else {
                    let (a_segs, a_err) = if let Some(err) = ctx.formal_a_error.as_ref() {
                        (None, Some(err.clone()))
                    } else if matches!(anchor_note, AnchorResolutionNote::AnchorEventOnlyInFormalA)
                    {
                        match evaluate_entry_in_stage(
                            &lex.id,
                            &lex.citation_spelling,
                            Some(&underlying_segments),
                            &anchor,
                            &ctx.stage_a,
                            &ctx.variant_a,
                            &choices,
                        ) {
                            Ok(res) => (res.predicted_pronunciation, None),
                            Err(_) => (None, Some("eval_error".into())),
                        }
                    } else {
                        (None, Some("anchor_needs_reanchor".into()))
                    };

                    let (b_segs, b_err, b_steps) = if !ctx.has_candidate_b {
                        (None, None, Vec::new())
                    } else if let Some(err) = ctx.candidate_b_error.as_ref() {
                        (None, Some(err.clone()), Vec::new())
                    } else if matches!(
                        anchor_note,
                        AnchorResolutionNote::AnchorEventOnlyInCandidateB
                    ) {
                        match evaluate_entry_in_stage(
                            &lex.id,
                            &lex.citation_spelling,
                            Some(&underlying_segments),
                            &anchor,
                            &ctx.stage_b,
                            &ctx.variant_b,
                            &choices,
                        ) {
                            Ok(res) => (res.predicted_pronunciation, None, res.steps),
                            Err(_) => (None, Some("eval_error".into()), Vec::new()),
                        }
                    } else {
                        (None, Some("anchor_needs_reanchor".into()), Vec::new())
                    };
                    (a_segs, a_err, b_segs, b_err, b_steps)
                };

            precomputed_prons.insert(
                lex.id.clone(),
                LexemeContextPron {
                    formal_a_segs: formal_a_segments.clone(),
                    formal_a_err,
                    cand_b_segs: candidate_b_segments.clone(),
                    cand_b_err,
                },
            );

            rows.push(ProjectEvolutionRow {
                lexeme_id: lex.id.clone(),
                citation_spelling: lex.citation_spelling.clone(),
                short_gloss_zh,
                short_gloss_en,
                underlying_segments,
                formal_a_segments,
                candidate_b_segments,
                differs_a_vs_b: false,
                status: ProjectEvolutionEntryStatus::NeedsAnchorReview,
                changed_indices_b: Vec::new(),
                non_match_reason_b: None,
                occurrence_count,
                steps_a: Vec::new(),
                steps_b,
                in_new_homophony_group: false,
                anchor_resolution: anchor_note,
                secondary_reasons,
            });
            continue;
        }

        if underlying_segments.is_empty() {
            missing_ipa_count += 1;
            missing_ipa_any_count += 1;
            precomputed_prons.insert(
                lex.id.clone(),
                LexemeContextPron {
                    formal_a_segs: None,
                    formal_a_err: None,
                    cand_b_segs: None,
                    cand_b_err: None,
                },
            );
            rows.push(ProjectEvolutionRow {
                lexeme_id: lex.id.clone(),
                citation_spelling: lex.citation_spelling.clone(),
                short_gloss_zh,
                short_gloss_en,
                underlying_segments,
                formal_a_segments: None,
                candidate_b_segments: None,
                differs_a_vs_b: false,
                status: ProjectEvolutionEntryStatus::MissingIpa,
                changed_indices_b: Vec::new(),
                non_match_reason_b: None,
                occurrence_count,
                steps_a: Vec::new(),
                steps_b: Vec::new(),
                in_new_homophony_group: false,
                anchor_resolution: anchor_note,
                secondary_reasons: Vec::new(),
            });
            continue;
        }

        // Formal A evaluation using the exact resolved bilateral anchor.
        let (formal_a_segments, steps_a, formal_a_entry_err) =
            if let Some(err) = ctx.formal_a_error.as_ref() {
                (None, Vec::new(), Some(err.clone()))
            } else {
                match evaluate_entry_in_stage(
                    &lex.id,
                    &lex.citation_spelling,
                    Some(&underlying_segments),
                    &anchor,
                    &ctx.stage_a,
                    &ctx.variant_a,
                    &choices,
                ) {
                    Ok(res) => (res.predicted_pronunciation, res.steps, None),
                    Err(diag) => (
                        None,
                        Vec::new(),
                        Some(
                            diag.params
                                .get("detail")
                                .cloned()
                                .unwrap_or_else(|| "eval_error".into()),
                        ),
                    ),
                }
            };

        // Candidate B evaluation (honoring FormationAnchor, step traces, and execution budget).
        let (
            candidate_b_segments,
            changed_indices_b,
            non_match_reason_b,
            steps_b,
            cand_b_entry_err,
            watch_cand_b_segs,
            watch_cand_b_err,
        ) = if !ctx.has_candidate_b {
            (
                formal_a_segments.clone(),
                Vec::new(),
                None,
                Vec::new(),
                formal_a_entry_err.clone(),
                None,
                None,
            )
        } else if let Some(err) = ctx.candidate_b_error.as_ref() {
            (
                None,
                Vec::new(),
                Some(NonMatchReason::PausedByBrokenDraft),
                Vec::new(),
                Some(err.clone()),
                None,
                Some(err.clone()),
            )
        } else {
            match evaluate_entry_in_stage(
                &lex.id,
                &lex.citation_spelling,
                Some(&underlying_segments),
                &anchor,
                &ctx.stage_b,
                &ctx.variant_b,
                &choices,
            ) {
                Ok(res) => {
                    let reason = res
                        .steps
                        .iter()
                        .rev()
                        .find_map(|s| s.non_match_reason.clone());
                    let b_pron = res.predicted_pronunciation.clone();
                    (
                        res.predicted_pronunciation,
                        res.changed_indices_summary,
                        reason,
                        res.steps,
                        None,
                        b_pron,
                        None,
                    )
                }
                Err(diag) => {
                    let detail = diag
                        .params
                        .get("detail")
                        .cloned()
                        .unwrap_or_else(|| "eval_error".into());
                    (
                        None,
                        Vec::new(),
                        Some(NonMatchReason::PausedByBrokenDraft),
                        Vec::new(),
                        Some(detail.clone()),
                        None,
                        Some(detail),
                    )
                }
            }
        };

        precomputed_prons.insert(
            lex.id.clone(),
            LexemeContextPron {
                formal_a_segs: formal_a_segments.clone(),
                formal_a_err: formal_a_entry_err.clone(),
                cand_b_segs: watch_cand_b_segs,
                cand_b_err: watch_cand_b_err,
            },
        );

        let (status, differs_a_vs_b) = if ctx.formal_a_error.is_some()
            || formal_a_entry_err.is_some()
            || (ctx.has_candidate_b
                && (ctx.candidate_b_error.is_some() || cand_b_entry_err.is_some()))
        {
            eval_error_count += 1;
            (ProjectEvolutionEntryStatus::EvalError, false)
        } else if ctx.has_candidate_b && formal_a_segments != candidate_b_segments {
            changed_a_vs_b += 1;
            (ProjectEvolutionEntryStatus::Changed, true)
        } else {
            unchanged_a_vs_b += 1;
            (ProjectEvolutionEntryStatus::Unchanged, false)
        };

        rows.push(ProjectEvolutionRow {
            lexeme_id: lex.id.clone(),
            citation_spelling: lex.citation_spelling.clone(),
            short_gloss_zh,
            short_gloss_en,
            underlying_segments,
            formal_a_segments,
            candidate_b_segments,
            differs_a_vs_b,
            status,
            changed_indices_b,
            non_match_reason_b,
            occurrence_count,
            steps_a,
            steps_b,
            in_new_homophony_group: false,
            anchor_resolution: anchor_note,
            secondary_reasons: Vec::new(),
        });
    }

    // 3. Strictly new-pair homophony calculation (A -> B).
    //    - Counts each active non-retired LexemeId ONCE (polysemy never self-collides).
    //    - Excludes MissingIpa, NeedsAnchorReview, and EvalError from homophony buckets.
    //    - Intentional MissingIpa is disclosed via `homophony_evaluated_count / active_total`
    //      (never forces fabricating IPA); broken rules or broken anchors flag
    //      `homophony_baseline_incomplete = true` to block adoption.
    let mut homophony_baseline_incomplete = ctx.formal_a_error.is_some()
        || ctx.candidate_b_error.is_some()
        || eval_error_count > 0
        || needs_anchor_review_count > 0;
    let mut homophony_groups: Vec<HomophonyGroupDiff> = Vec::new();
    let mut new_homophony_lexemes: BTreeSet<LexemeId> = BTreeSet::new();
    let mut homophony_evaluated_count = 0usize;

    for row in &rows {
        if matches!(
            row.status,
            ProjectEvolutionEntryStatus::Changed | ProjectEvolutionEntryStatus::Unchanged
        ) {
            let has_a = row
                .formal_a_segments
                .as_ref()
                .is_some_and(|s| !s.is_empty());
            let has_b = !ctx.has_candidate_b
                || row
                    .candidate_b_segments
                    .as_ref()
                    .is_some_and(|s| !s.is_empty());
            if has_a && has_b {
                homophony_evaluated_count += 1;
            }
        }
    }

    if ctx.has_candidate_b && ctx.candidate_b_error.is_none() {
        let mut by_b_pron: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (idx, row) in rows.iter().enumerate() {
            if matches!(
                row.status,
                ProjectEvolutionEntryStatus::MissingIpa
                    | ProjectEvolutionEntryStatus::NeedsAnchorReview
                    | ProjectEvolutionEntryStatus::EvalError
            ) {
                continue;
            }
            if let Some(b_segs) = row.candidate_b_segments.as_ref().filter(|s| !s.is_empty()) {
                by_b_pron.entry(b_segs.join(" ")).or_default().push(idx);
            }
        }

        for (pron, indices) in by_b_pron {
            if indices.len() < 2 {
                continue;
            }
            // O(m log k) exact new-pair counting (`P01`): for each known Formal A reading,
            // it forms `known - same_a` new pairs with previously seen known readings.
            let mut new_pair_count: u64 = 0;
            let mut group_incomplete = false;
            let mut known: u64 = 0;
            let mut by_a: BTreeMap<String, u64> = BTreeMap::new();
            for &idx in &indices {
                if let Some(a) = rows[idx]
                    .formal_a_segments
                    .as_ref()
                    .filter(|s| !s.is_empty())
                {
                    let seen = by_a.entry(a.join(" ")).or_default();
                    new_pair_count = new_pair_count.saturating_add(known - *seen);
                    *seen += 1;
                    known += 1;
                } else {
                    group_incomplete = true;
                    homophony_baseline_incomplete = true;
                }
            }
            if new_pair_count > 0 || group_incomplete {
                let members: Vec<HomophonyMember> = indices
                    .iter()
                    .map(|&idx| {
                        let r = &rows[idx];
                        if new_pair_count > 0 {
                            new_homophony_lexemes.insert(r.lexeme_id.clone());
                        }
                        HomophonyMember {
                            lexeme_id: r.lexeme_id.clone(),
                            citation_spelling: r.citation_spelling.clone(),
                            short_gloss_zh: r.short_gloss_zh.clone(),
                            short_gloss_en: r.short_gloss_en.clone(),
                            formal_a_pronunciation: r
                                .formal_a_segments
                                .as_ref()
                                .filter(|s| !s.is_empty())
                                .map(|s| s.join(" ")),
                        }
                    })
                    .collect();
                homophony_groups.push(HomophonyGroupDiff {
                    pronunciation: pron,
                    members,
                    new_pair_count,
                    baseline_incomplete: group_incomplete,
                });
            }
        }
    }

    homophony_groups.sort_by(|a, b| {
        b.new_pair_count
            .cmp(&a.new_pair_count)
            .then_with(|| a.pronunciation.cmp(&b.pronunciation))
    });
    for row in &mut rows {
        if new_homophony_lexemes.contains(&row.lexeme_id) {
            row.in_new_homophony_group = true;
        }
    }

    let new_homophony_group_count = homophony_groups
        .iter()
        .filter(|g| g.new_pair_count > 0)
        .count();
    let new_homophony_pair_count: u64 = homophony_groups
        .iter()
        .fold(0u64, |acc, g| acc.saturating_add(g.new_pair_count));

    // 4. Single-context watched passages & Canon constraint checks (`3B07`):
    //    guaranteed to evaluate the EXACT SAME Candidate B override / staged candidate!
    let watched_evals = evaluate_watched_passages_in_context(
        snap,
        &ctx,
        lexeme_anchors,
        &precomputed_prons,
        &choices,
    );
    let watched_alert_count = watched_evals.iter().filter(|w| w.any_watched_alert).count();
    let (canon_checks, canon_details) =
        evaluate_canon_checks_in_context(snap, &ctx, lexeme_anchors, &precomputed_prons, &choices);
    let canon_deviation_count = canon_checks
        .iter()
        .filter(|c| c.status == CanonCheckStatus::Deviation)
        .count();
    let canon_unknown_count = canon_checks
        .iter()
        .filter(|c| c.status == CanonCheckStatus::Unknown)
        .count();

    let active_total = rows.len();
    ProjectEvolutionReport {
        active_total,
        changed_a_vs_b,
        unchanged_a_vs_b,
        missing_ipa_count,
        needs_anchor_review_count,
        missing_ipa_any_count,
        eval_error_count,
        retired_excluded,
        formal_a_rule: ctx.formal_a_rule,
        formal_a_active: ctx.formal_a_active,
        formal_a_error: ctx.formal_a_error,
        candidate_b_rule: ctx.candidate_b_rule,
        candidate_b_active: ctx.candidate_b_active,
        candidate_b_error: ctx.candidate_b_error,
        has_candidate_b: ctx.has_candidate_b,
        is_apa_demo: detect_apa_demo_structure(snap),
        evaluated_formal_revision: Some(snap.current_revision.clone()),
        evaluated_candidate_id: ctx.evaluated_candidate_id,
        evaluated_candidate_digest: ctx.evaluated_candidate_digest,
        report_id: None,
        dependency_digest: None,
        evaluated_vowels: ctx.evaluated_vowels,
        formal_a_chain: ctx.formal_a_chain,
        candidate_b_chain: ctx.candidate_b_chain,
        new_homophony_group_count,
        new_homophony_pair_count,
        homophony_evaluated_count,
        homophony_baseline_incomplete,
        homophony_groups,
        watched_alert_count,
        watched_evals,
        canon_checks,
        canon_details,
        canon_deviation_count,
        canon_unknown_count,
        v3_adoption_plan: plan_v3_single_step_adoption(&snap.stage_rules),
        rows,
    }
}

/// Evaluate all `WatchedPassage` entries strictly against their checked attributes (`A06`, `C23`, `3B07`).
/// Delegates to the exact same single-context compiler as `evaluate_project_chain_evolution_on_snapshot`.
pub fn evaluate_watched_passages_on_snapshot(snap: &ProjectSnapshot) -> Vec<WatchedPassageEval> {
    let ctx = compile_evolution_context(snap, None);
    let empty_anchors = BTreeMap::new();
    let empty_precomputed = BTreeMap::new();
    let choices = AuthorChoices::default();
    evaluate_watched_passages_in_context(snap, &ctx, &empty_anchors, &empty_precomputed, &choices)
}

/// Guard for desktop generic IPC `commit_operation` (`3BR02`, `ADR 4.2`):
/// formal stage rules MUST go through the reviewed candidate-adoption pipeline rather than raw mutations.
pub fn validate_desktop_commit_mutations(mutations: &[Mutation]) -> Result<(), Diagnostic> {
    for mutation in mutations {
        if matches!(mutation, Mutation::UpsertStageRule(_)) {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "stage_rule_requires_adopt_flow"));
        }
    }
    Ok(())
}

/// Deterministic SHA-256 dependency digest binding an evolution report to the exact semantic
/// inputs that affect formal adoption (`3BR02`, `ADR 4.2`). Excludes path, clock, and UI locale.
pub fn compute_adoption_dependency_digest(
    snap: &ProjectSnapshot,
    cand: &telysta_core::entity::PersistedTempCandidate,
) -> String {
    let mut lexemes_sig: Vec<serde_json::Value> = snap
        .lexemes
        .iter()
        .map(|l| {
            serde_json::json!({
                "id": l.id.as_str(),
                "spelling": l.citation_spelling,
                "ipa": l.underlying_ipa,
                "retired": l.retired,
            })
        })
        .collect();
    lexemes_sig.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));

    let mut occs_sig: Vec<serde_json::Value> = snap
        .occurrences
        .iter()
        .map(|o| {
            serde_json::json!({
                "id": o.id.as_str(),
                "surface": o.surface,
                "lexemeId": o.lexeme_id.as_ref().map(|x| x.as_str()),
                "referentId": o.referent_id.as_ref().map(|x| x.as_str()),
                "needsReview": o.needs_review,
            })
        })
        .collect();
    occs_sig.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));

    let mut canon_sig: Vec<serde_json::Value> = snap
        .canon_rules
        .iter()
        .map(|c| {
            serde_json::json!({
                "id": c.id.as_str(),
                "occId": c.occurrence_id.as_str(),
                "attr": c.attribute,
                "expected": c.expected_text,
            })
        })
        .collect();
    canon_sig.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));

    let mut watch_sig: Vec<serde_json::Value> = snap
        .watched_passages
        .iter()
        .map(|w| {
            serde_json::json!({
                "id": w.id.as_str(),
                "occId": w.occurrence_id.as_str(),
                "watchSpelling": w.watch_spelling,
                "watchPronunciation": w.watch_pronunciation,
                "watchReferent": w.watch_referent,
                "baselineSpelling": w.baseline_spelling,
                "baselinePronunciation": w.baseline_pronunciation,
                "baselineReferentId": w.baseline_referent_id.as_ref().map(|r| r.as_str()),
            })
        })
        .collect();
    watch_sig.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));

    let payload = serde_json::json!({
        "schema": "telysta_adopt_dep_v1",
        "projectId": snap.project_id.as_str(),
        "currentRevision": snap.current_revision.as_str(),
        "stageRules": snap.stage_rules,
        "phonology": snap.phonology,
        "lexemes": lexemes_sig,
        "occurrences": occs_sig,
        "canonRules": canon_sig,
        "watchedPassages": watch_sig,
        "candidate": {
            "id": cand.id.as_str(),
            "baseRevision": cand.base_revision.as_str(),
            "label": cand.label,
            "ruleSource": cand.rule_source.trim(),
            "vowels": canonical_vowels(&cand.vowels),
            "paused": cand.paused,
            "digest": cand.digest,
        },
    });
    let bytes = serde_json::to_vec(&payload).unwrap_or_default();
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

#[derive(Debug, Clone)]
struct RegisteredEvolutionReport {
    project_id: ProjectId,
    session_token: u64,
    base_revision: RevisionId,
    candidate_id: CandidateId,
    candidate_digest: String,
    dependency_digest: String,
    full_scope: bool,
    v3_adoption_plan: V3AdoptionPlan,
    formal_a_error: Option<String>,
    candidate_b_error: Option<String>,
    eval_error_count: usize,
    needs_anchor_review_count: usize,
    homophony_baseline_incomplete: bool,
    required_canon_ack_ids: BTreeSet<ConstraintId>,
}

#[derive(Default)]
struct ReportRegistry {
    next_seq: u64,
    order: VecDeque<String>,
    reports: BTreeMap<String, RegisteredEvolutionReport>,
}

impl ReportRegistry {
    const MAX_ENTRIES: usize = 64;

    fn clear(&mut self) {
        self.order.clear();
        self.reports.clear();
    }

    fn register(&mut self, entry: RegisteredEvolutionReport) -> String {
        self.next_seq = self.next_seq.saturating_add(1);
        let id = format!("rep_s{}_{}", entry.session_token, self.next_seq);
        while self.reports.len() >= Self::MAX_ENTRIES {
            if let Some(oldest) = self.order.pop_front() {
                self.reports.remove(&oldest);
            } else {
                break;
            }
        }
        self.order.push_back(id.clone());
        self.reports.insert(id.clone(), entry);
        id
    }

    fn get(&self, id: &str) -> Option<RegisteredEvolutionReport> {
        self.reports.get(id).cloned()
    }
}

#[derive(Default)]
pub struct AppSession {
    active: Option<ProjectStore>,
    active_project_id: Option<ProjectId>,
    session_token: u64,
    last_draft_client_seq: BTreeMap<String, u64>,
    report_registry: Mutex<ReportRegistry>,
}

impl AppSession {
    fn activate_store(&mut self, store: ProjectStore) -> Result<ProjectSnapshot, Diagnostic> {
        let mut snap = store.snapshot()?;
        self.session_token = self.session_token.saturating_add(1).max(1);
        self.active_project_id = Some(snap.project_id.clone());
        self.last_draft_client_seq.clear();
        if let Ok(mut reg) = self.report_registry.lock() {
            reg.clear();
        }
        snap.session_token = self.session_token;
        self.active = Some(store);
        Ok(snap)
    }

    pub fn create_project(
        &mut self,
        path: impl AsRef<Path>,
        name: impl Into<String>,
        default_lang: impl Into<String>,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        self.close_project()?;
        let store = ProjectStore::create(path, name, default_lang)?;
        self.activate_store(store)
    }

    /// Create a fresh `.telysta` project pre-seeded with the localized `Apa` bilingual demo
    /// (story paragraph, gazetteer row, undecided city `Apa`, ancient word `apa`, late borrowing `Apa`,
    /// bilingual senses, and initial rule working draft).
    pub fn seed_apa_demo(
        &mut self,
        path: impl AsRef<Path>,
        ui_locale: &str,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        self.close_project()?;
        let path_ref = path.as_ref();
        if path_ref.exists() {
            std::fs::remove_file(path_ref)
                .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        }

        let is_en = ui_locale.starts_with("en");
        let default_lang = if is_en { "en" } else { "zh-CN" };
        let project_name = if is_en {
            "Apa Chronicle (Demo)"
        } else {
            "阿帕编年（Apa 示例）"
        };

        let mut store = ProjectStore::create(path_ref, project_name, default_lang)?;
        let rev0 = store.current_revision()?;

        let doc_id = DocumentId::generate();
        let blk_story = BlockId::generate();
        let blk_gaz = BlockId::generate();
        let ref_city = ReferentId::generate();
        let ref_person = ReferentId::generate();
        let lex_ancient = LexemeId::generate();
        let lex_person = LexemeId::generate();

        let mut doc_titles = BTreeMap::new();
        doc_titles.insert("zh-CN".into(), "第一卷 · 阿帕渡口".into());
        doc_titles.insert("en".into(), "Volume I · The Ford of Apa".into());

        let story_text = if is_en {
            "Setting out from Apa, Apa met the gatekeeper. On the stele, apa meant 'ford' (a\u{0301} / t\u{0361}ʃ)."
        } else {
            "从 Apa 出发，Apa 遇见了守门人。石碑上的 apa 意为渡口（a\u{0301} / t\u{0361}ʃ）。"
        };
        let gaz_text = if is_en {
            "Apa — River crossing citadel (spelling fixed on map; etymology & pronunciation pending)"
        } else {
            "Apa — 河口要塞城名（地图拼写已定，词源与读音待考）"
        };

        let mut city_labels = BTreeMap::new();
        city_labels.insert("zh-CN".into(), "阿帕城（地名）".into());
        city_labels.insert("en".into(), "City of Apa (Place)".into());

        let mut person_labels = BTreeMap::new();
        person_labels.insert("zh-CN".into(), "阿帕（旅人）".into());
        person_labels.insert("en".into(), "Apa (Traveler)".into());

        let mut gloss_ford = BTreeMap::new();
        gloss_ford.insert("zh-CN".into(), "渡口".into());
        gloss_ford.insert("en".into(), "ford, river crossing".into());

        let mut gloss_name = BTreeMap::new();
        gloss_name.insert("zh-CN".into(), "（晚借人名）阿帕".into());
        gloss_name.insert("en".into(), "(late-borrowed name) Apa".into());

        let occ_city_story = OccurrenceId::generate();
        let occ_person_story = OccurrenceId::generate();
        let occ_ancient_story = OccurrenceId::generate();
        let occ_city_gaz = OccurrenceId::generate();

        let (city_s, city_e) = find_char_span(story_text, "Apa", 0);
        let (person_s, person_e) = find_char_span(story_text, "Apa", 1);
        let (anc_s, anc_e) = find_char_span(story_text, "apa", 0);
        let (gaz_s, gaz_e) = find_char_span(gaz_text, "Apa", 0);

        store.commit_operation(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: rev0,
            summary: "seed bilingual Apa demo".into(),
            mutations: vec![
                Mutation::UpsertDocument(Document {
                    id: doc_id.clone(),
                    titles: doc_titles,
                    default_lang: default_lang.into(),
                }),
                Mutation::UpsertBlock(DocumentBlock {
                    id: blk_story.clone(),
                    document_id: doc_id.clone(),
                    position: 0,
                    kind: BlockKind::Paragraph,
                    raw_text: story_text.into(),
                    lang_tag: default_lang.into(),
                }),
                Mutation::UpsertBlock(DocumentBlock {
                    id: blk_gaz.clone(),
                    document_id: doc_id,
                    position: 1,
                    kind: BlockKind::GazetteerRow,
                    raw_text: gaz_text.into(),
                    lang_tag: default_lang.into(),
                }),
                Mutation::UpsertReferent(Referent {
                    id: ref_city.clone(),
                    kind: ReferentKind::Place,
                    labels: city_labels,
                    private_note: None,
                }),
                Mutation::UpsertReferent(Referent {
                    id: ref_person.clone(),
                    kind: ReferentKind::Person,
                    labels: person_labels,
                    private_note: None,
                }),
                Mutation::UpsertLexeme(Lexeme {
                    id: lex_ancient.clone(),
                    citation_spelling: "apa".into(),
                    underlying_ipa: Some("a p a".into()),
                    pos: Some("noun".into()),
                    retired: false,
                    private_note: None,
                }),
                Mutation::UpsertSense(Sense {
                    id: SenseId::generate(),
                    lexeme_id: lex_ancient.clone(),
                    glosses: gloss_ford,
                    register: Some("archaic".into()),
                    semantic_note: Some(
                        "古义指河流浅滩，后引申为要塞渡口 / Old river shoal -> fortified ford"
                            .into(),
                    ),
                    retired: false,
                }),
                Mutation::UpsertLexeme(Lexeme {
                    id: lex_person.clone(),
                    citation_spelling: "Apa".into(),
                    underlying_ipa: Some("a p a".into()),
                    pos: Some("proper_noun".into()),
                    retired: false,
                    private_note: None,
                }),
                Mutation::UpsertSense(Sense {
                    id: SenseId::generate(),
                    lexeme_id: lex_person.clone(),
                    glosses: gloss_name,
                    register: Some("loan".into()),
                    semantic_note: None,
                    retired: false,
                }),
                Mutation::UpsertOccurrence(Occurrence {
                    id: occ_city_story.clone(),
                    block_id: blk_story.clone(),
                    surface: "Apa".into(),
                    char_start: city_s,
                    char_end: city_e,
                    spelling_confirmed: true,
                    lexeme_id: None,
                    sense_id: None,
                    referent_id: Some(ref_city.clone()),
                    needs_review: false,
                }),
                Mutation::UpsertOccurrence(Occurrence {
                    id: occ_person_story.clone(),
                    block_id: blk_story.clone(),
                    surface: "Apa".into(),
                    char_start: person_s,
                    char_end: person_e,
                    spelling_confirmed: true,
                    lexeme_id: Some(lex_person),
                    sense_id: None,
                    referent_id: Some(ref_person.clone()),
                    needs_review: false,
                }),
                Mutation::UpsertOccurrence(Occurrence {
                    id: occ_ancient_story.clone(),
                    block_id: blk_story,
                    surface: "apa".into(),
                    char_start: anc_s,
                    char_end: anc_e,
                    spelling_confirmed: true,
                    lexeme_id: Some(lex_ancient),
                    sense_id: None,
                    referent_id: None,
                    needs_review: false,
                }),
                Mutation::UpsertOccurrence(Occurrence {
                    id: occ_city_gaz,
                    block_id: blk_gaz,
                    surface: "Apa".into(),
                    char_start: gaz_s,
                    char_end: gaz_e,
                    spelling_confirmed: true,
                    lexeme_id: None,
                    sense_id: None,
                    referent_id: Some(ref_city),
                    needs_review: false,
                }),
                Mutation::UpsertStageRule(PersistedRuleConfig {
                    id: RuleId::new("rul_primary").unwrap(),
                    label: if is_en {
                        "Intervocalic Voicing (R)".into()
                    } else {
                        "元音间清塞音浊化 (R)".into()
                    },
                    rule_source: "p -> b / V _ V".into(),
                    vowels: vec!["a".into(), "u".into()],
                    active: true,
                }),
                Mutation::UpsertCanonRule(PersistedCanonRule {
                    id: ConstraintId::generate(),
                    occurrence_id: occ_city_story.clone(),
                    attribute: FormAttribute::Spelling,
                    expected_text: "Apa".into(),
                }),
                Mutation::UpsertWatchedPassage(WatchedPassage {
                    id: WatchId::generate(),
                    occurrence_id: occ_city_story,
                    label: if is_en {
                        "City ⟨Apa⟩ spelling".into()
                    } else {
                        "城名 ⟨Apa⟩ 拼写".into()
                    },
                    watch_spelling: true,
                    watch_pronunciation: false,
                    watch_referent: false,
                    baseline_spelling: "Apa".into(),
                    baseline_pronunciation: None,
                    baseline_referent_id: None,
                }),
                Mutation::UpsertWatchedPassage(WatchedPassage {
                    id: WatchId::generate(),
                    occurrence_id: occ_person_story,
                    label: if is_en {
                        "Traveler Apa referent".into()
                    } else {
                        "旅人 Apa 所指".into()
                    },
                    watch_spelling: false,
                    watch_pronunciation: false,
                    watch_referent: true,
                    baseline_spelling: "Apa".into(),
                    baseline_pronunciation: None,
                    baseline_referent_id: Some(ref_person),
                }),
                Mutation::UpsertWatchedPassage(WatchedPassage {
                    id: WatchId::generate(),
                    occurrence_id: occ_ancient_story,
                    label: if is_en {
                        "Ancient apa pronunciation".into()
                    } else {
                        "古词 apa 读音".into()
                    },
                    watch_spelling: false,
                    watch_pronunciation: true,
                    watch_referent: false,
                    baseline_spelling: "apa".into(),
                    baseline_pronunciation: Some("a b a".into()),
                    baseline_referent_id: None,
                }),
            ],
        })?;
        store.save_draft("rule_draft", "p -> b / V _ V")?;

        self.activate_store(store)
    }

    pub fn open_project(&mut self, path: impl AsRef<Path>) -> Result<ProjectSnapshot, Diagnostic> {
        self.close_project()?;
        let store = ProjectStore::open(path)?;
        self.activate_store(store)
    }

    pub fn snapshot(&self) -> Result<ProjectSnapshot, Diagnostic> {
        let mut snap = self.store()?.snapshot()?;
        snap.session_token = self.session_token;
        Ok(snap)
    }

    /// Saves a working draft strictly scoped to `(expected_project_id, expected_session_token, client_seq)`.
    /// Rejects delayed saves from a previously closed/switched project or superseded client sequence (`C17`, `C34`).
    pub fn save_draft_checked(
        &mut self,
        expected_project_id: &ProjectId,
        expected_session_token: u64,
        client_seq: u64,
        key: &str,
        content: &str,
    ) -> Result<WorkingDraft, Diagnostic> {
        let current_proj = self.active_project_id.as_ref().ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                .with_param("detail", "no_active_project_session")
        })?;
        if current_proj != expected_project_id
            || expected_session_token == 0
            || self.session_token != expected_session_token
        {
            return Err(Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                .with_param("detail", "stale_session_draft")
                .with_param("expectedProject", expected_project_id.as_str())
                .with_param("activeProject", current_proj.as_str()));
        }
        if client_seq > 0 {
            let last_seq = self.last_draft_client_seq.get(key).copied().unwrap_or(0);
            if client_seq <= last_seq {
                return Err(Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                    .with_param("detail", "stale_draft_seq"));
            }
        }
        let saved = self.store_mut()?.save_draft(key, content)?;
        if client_seq > 0 {
            self.last_draft_client_seq
                .insert(key.to_owned(), client_seq);
        }
        Ok(saved)
    }

    pub fn save_draft(&mut self, key: &str, content: &str) -> Result<WorkingDraft, Diagnostic> {
        let project_id = self.active_project_id.clone().ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", "no open project")
        })?;
        let token = self.session_token;
        self.save_draft_checked(&project_id, token, 0, key, content)
    }

    pub fn commit(&mut self, req: CommitRequest) -> Result<CommitReceipt, Diagnostic> {
        self.store_mut()?.commit_operation(req)
    }

    /// Only generated roots require novelty. Manual dictionary edits permit homographs.
    /// The desktop holds the session mutex across the check and the revision-checked write.
    pub fn commit_forge_root(&mut self, req: CommitRequest) -> Result<CommitReceipt, Diagnostic> {
        if self.check_commit_receipt(&req)? != OperationReceiptStatus::NotFound {
            return self.commit(req);
        }
        let invalid = || {
            Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "forge_candidate_conflict")
        };
        let [Mutation::UpsertLexeme(lex), Mutation::UpsertSense(sense)] = req.mutations.as_slice()
        else {
            return Err(invalid());
        };
        let snap = self.snapshot()?;
        let key = lex.citation_spelling.trim().to_lowercase();
        if lex.id != sense.lexeme_id
            || lex.retired
            || sense.retired
            || key.is_empty()
            || snap
                .lexemes
                .iter()
                .any(|l| l.id == lex.id || l.citation_spelling.trim().to_lowercase() == key)
            || snap.senses.iter().any(|s| s.id == sense.id)
        {
            return Err(invalid());
        }
        for lang in ["zh-CN", "en"] {
            let Some(gloss) = sense
                .glosses
                .get(lang)
                .map(|v| v.trim())
                .filter(|v| !v.is_empty())
            else {
                continue;
            };
            let normalize = |s: &str| {
                if lang == "en" {
                    s.trim().to_lowercase()
                } else {
                    s.trim().to_owned()
                }
            };
            let target = normalize(gloss);
            if snap
                .senses
                .iter()
                .filter(|s| !s.retired)
                .filter_map(|s| s.glosses.get(lang))
                .any(|g| normalize(g) == target)
            {
                return Err(invalid());
            }
        }
        self.commit(req)
    }

    pub fn check_commit_receipt(
        &self,
        req: &CommitRequest,
    ) -> Result<OperationReceiptStatus, Diagnostic> {
        self.store()?.lookup_commit_receipt(req)
    }

    pub fn undo(&mut self) -> Result<RevisionId, Diagnostic> {
        self.store_mut()?.undo_formal()
    }

    pub fn redo(&mut self) -> Result<RevisionId, Diagnostic> {
        self.store_mut()?.redo_formal()
    }

    pub fn publish_edition(
        &mut self,
        edition_id: EditionId,
        label: impl Into<String>,
    ) -> Result<PublishedEdition, Diagnostic> {
        self.store_mut()?.publish_edition(edition_id, label)
    }

    pub fn export_backup(&self, dest: impl AsRef<Path>) -> Result<ProjectSummary, Diagnostic> {
        self.store()?.export_standalone_backup(dest)
    }

    pub fn split_block(
        &mut self,
        block_id: &BlockId,
        split_char: usize,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        self.store_mut()?.split_block(block_id, split_char)?;
        self.snapshot()
    }

    pub fn duplicate_block(&mut self, block_id: &BlockId) -> Result<ProjectSnapshot, Diagnostic> {
        self.store_mut()?.duplicate_block(block_id)?;
        self.snapshot()
    }

    pub fn move_block(
        &mut self,
        block_id: &BlockId,
        move_up: bool,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        self.store_mut()?.move_block(block_id, move_up)?;
        self.snapshot()
    }

    pub fn update_block_text_idempotent(
        &mut self,
        req: UpdateBlockTextRequest,
    ) -> Result<CommitReceipt, Diagnostic> {
        self.store_mut()?.update_block_text_idempotent(req)
    }

    pub fn check_update_block_receipt(
        &self,
        req: &UpdateBlockTextRequest,
    ) -> Result<OperationReceiptStatus, Diagnostic> {
        self.store()?.lookup_update_block_receipt(req)
    }

    pub fn update_block_text(
        &mut self,
        block_id: &BlockId,
        new_text: String,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        self.store_mut()?.update_block_text(block_id, new_text)?;
        self.snapshot()
    }

    pub fn retire_sense(&mut self, sense_id: &SenseId) -> Result<ProjectSnapshot, Diagnostic> {
        self.store_mut()?.retire_sense(sense_id)?;
        self.snapshot()
    }

    pub fn split_sense(
        &mut self,
        sense_id: &SenseId,
        first_glosses: BTreeMap<String, String>,
        second_glosses: BTreeMap<String, String>,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        self.store_mut()?
            .split_sense(sense_id, first_glosses, second_glosses)?;
        self.snapshot()
    }

    pub fn merge_senses(
        &mut self,
        source_sense_id: &SenseId,
        target_sense_id: &SenseId,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        self.store_mut()?
            .merge_senses(source_sense_id, target_sense_id)?;
        self.snapshot()
    }

    pub fn start_temp_candidate(
        &mut self,
        label: String,
        rule_source: String,
        vowels: Vec<String>,
        paused: bool,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        self.store_mut()?
            .start_temp_candidate(label, rule_source, vowels, paused)?;
        self.snapshot()
    }

    pub fn discard_temp_candidate(&mut self) -> Result<ProjectSnapshot, Diagnostic> {
        self.store_mut()?.discard_temp_candidate()?;
        self.snapshot()
    }

    /// Server-verified, idempotent adoption of Temporary Candidate B (`3BR01`, `3BR02`, `ADR 4.2`).
    ///
    /// Strict ordering:
    /// 1) Check `operation_receipts` FIRST (BEFORE candidate/report lookup) so lost-receipt retries
    ///    always replay original `CommitReceipt` even after B is consumed or session reopened.
    /// 2) Validate active candidate identity/digest, base revision, `V3AdoptionPlan`, AND live
    ///    full-scope evaluation (rejecting syntax/budget errors & broken anchors with zero writes).
    /// 3) Require a valid, full-scope, session-registered `reviewed_report_id` whose semantic
    ///    `dependency_digest` matches the live project state (rejecting missing/forged/partial/stale).
    /// 4) Commit atomically inside `ProjectStore::adopt_temp_candidate`'s `BEGIN IMMEDIATE` tx.
    pub fn adopt_temp_candidate(
        &mut self,
        req: AdoptCandidateRequest,
    ) -> Result<CommitReceipt, Diagnostic> {
        // 1. Idempotent replay BEFORE candidate lookup (`ADR 4.2` #4, `3BR02`).
        if let Some(replayed) = self.store()?.lookup_adopt_receipt(&req)? {
            return Ok(replayed);
        }

        // 2. Read live snapshot outside write lock and verify candidate identity/revision.
        let snap = self.snapshot()?;
        let cand = snap.temp_candidate.as_ref().ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "no_temp_candidate")
        })?;
        if cand.id != req.candidate_id || cand.digest != req.candidate_digest {
            return Err(Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                .with_param("detail", "candidate_changed")
                .with_param("expectedCandidate", req.candidate_id.as_str())
                .with_param("actualCandidate", cand.id.as_str()));
        }
        if snap.current_revision != req.expected_revision
            || cand.base_revision != snap.current_revision
        {
            return Err(Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                .with_param("candidateBase", cand.base_revision.as_str())
                .with_param("currentFormal", snap.current_revision.as_str()));
        }

        // 3. Recompute full-scope server evaluation on live snapshot (NEVER trust client counts!).
        let live_report = evaluate_project_evolution_on_snapshot(&snap, None);
        if let V3AdoptionPlan::SingleStepTrialOnly { reason } = &live_report.v3_adoption_plan {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", reason.clone()));
        }
        if live_report.formal_a_error.is_some()
            || live_report.candidate_b_error.is_some()
            || live_report.eval_error_count > 0
            || live_report.homophony_baseline_incomplete
        {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "adoption_eval_error_blocked"));
        }
        if live_report.needs_anchor_review_count > 0 {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "adoption_anchor_review_blocked"));
        }

        // 4. Verify session-registered, full-scope `reviewed_report_id` and live dependency digest.
        let report_id = req.reviewed_report_id.as_deref().ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                .with_param("detail", "missing_reviewed_report")
        })?;
        let registered = self
            .report_registry
            .lock()
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?
            .get(report_id)
            .ok_or_else(|| {
                Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                    .with_param("detail", "unknown_or_cross_session_report")
            })?;
        if registered.project_id != snap.project_id
            || registered.session_token != self.session_token
        {
            return Err(Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                .with_param("detail", "unknown_or_cross_session_report"));
        }
        if !registered.full_scope {
            return Err(Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                .with_param("detail", "partial_report_cannot_adopt"));
        }
        let live_dep_digest = compute_adoption_dependency_digest(&snap, cand);
        if registered.base_revision != snap.current_revision
            || registered.candidate_id != cand.id
            || registered.candidate_digest != cand.digest
            || registered.dependency_digest != live_dep_digest
        {
            return Err(Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                .with_param("detail", "report_dependencies_changed"));
        }
        if matches!(
            registered.v3_adoption_plan,
            V3AdoptionPlan::SingleStepTrialOnly { .. }
        ) || registered.formal_a_error.is_some()
            || registered.candidate_b_error.is_some()
            || registered.eval_error_count > 0
            || registered.needs_anchor_review_count > 0
            || registered.homophony_baseline_incomplete
        {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "adoption_eval_error_blocked"));
        }

        // 4b. Report-bound Canon Deviation / Unknown acknowledgment (`3BR07`, `R07`, `C22`, `C23`):
        //     Every Canon Deviation or Unknown constraint in the reviewed report MUST be explicitly
        //     acknowledged by ID (without mutating the Canon constraint or occurrence!).
        //     Watched-only alerts and spelling-only Canon under pronunciation change NEVER block.
        let live_required_canon_acks: BTreeSet<ConstraintId> = live_report
            .canon_checks
            .iter()
            .filter(|c| {
                matches!(
                    c.status,
                    CanonCheckStatus::Deviation | CanonCheckStatus::Unknown
                )
            })
            .map(|c| c.constraint_id.clone())
            .collect();
        if registered.required_canon_ack_ids != live_required_canon_acks {
            return Err(Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                .with_param("detail", "report_dependencies_changed"));
        }
        if !live_required_canon_acks.is_empty() {
            let provided_acks: BTreeSet<&ConstraintId> =
                req.acknowledged_canon_ids.iter().collect();
            let missing_ack = live_required_canon_acks
                .iter()
                .any(|cid| !provided_acks.contains(cid));
            if missing_ack {
                return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "canon_acknowledgment_required"));
            }
        }

        // 5. Commit inside storage transaction (re-verifies receipt, base revision, candidate, plan, budget).
        self.store_mut()?.adopt_temp_candidate(req)
    }

    pub fn evaluate_watched_passages(&self) -> Result<Vec<WatchedPassageEval>, Diagnostic> {
        let snap = self.snapshot()?;
        Ok(evaluate_watched_passages_on_snapshot(&snap))
    }

    /// Unified project-scoped Formal A vs Candidate B comparison (`Step 5` / `Step 6` / `3BR02`).
    /// Registers an immutable full-scope `report_id` whenever the evaluated target aligns with the
    /// persisted Temporary Candidate B.
    pub fn evaluate_project_evolution(
        &self,
        candidate_override: Option<&CandidateRuleOverride>,
    ) -> Result<ProjectEvolutionReport, Diagnostic> {
        let snap = self.snapshot()?;
        let mut report = evaluate_project_evolution_on_snapshot(&snap, candidate_override);
        if let Some(temp) = snap.temp_candidate.as_ref() {
            if report.evaluated_candidate_id.as_ref() == Some(&temp.id)
                && report.evaluated_candidate_digest.as_deref() == Some(temp.digest.as_str())
            {
                let dep_digest = compute_adoption_dependency_digest(&snap, temp);
                let entry = RegisteredEvolutionReport {
                    project_id: snap.project_id.clone(),
                    session_token: self.session_token,
                    base_revision: snap.current_revision.clone(),
                    candidate_id: temp.id.clone(),
                    candidate_digest: temp.digest.clone(),
                    dependency_digest: dep_digest.clone(),
                    full_scope: true,
                    v3_adoption_plan: report.v3_adoption_plan.clone(),
                    formal_a_error: report.formal_a_error.clone(),
                    candidate_b_error: report.candidate_b_error.clone(),
                    eval_error_count: report.eval_error_count,
                    needs_anchor_review_count: report.needs_anchor_review_count,
                    homophony_baseline_incomplete: report.homophony_baseline_incomplete,
                    required_canon_ack_ids: report
                        .canon_checks
                        .iter()
                        .filter(|c| {
                            matches!(
                                c.status,
                                CanonCheckStatus::Deviation | CanonCheckStatus::Unknown
                            )
                        })
                        .map(|c| c.constraint_id.clone())
                        .collect(),
                };
                if let Ok(mut reg) = self.report_registry.lock() {
                    report.report_id = Some(reg.register(entry));
                    report.dependency_digest = Some(dep_digest);
                }
            }
        }
        Ok(report)
    }

    /// Subset/partial-scope preview (`3BR02`): registers a report explicitly flagged
    /// `full_scope = false` so `adopt_temp_candidate` strictly refuses partial-scope adoption.
    pub fn evaluate_project_evolution_subset(
        &self,
        candidate_override: Option<&CandidateRuleOverride>,
        max_lexemes: usize,
    ) -> Result<ProjectEvolutionReport, Diagnostic> {
        let mut snap = self.snapshot()?;
        let full_active_count = snap.lexemes.iter().filter(|l| !l.retired).count();
        let is_partial = max_lexemes < full_active_count;
        if is_partial {
            let mut kept = 0usize;
            snap.lexemes.retain(|l| {
                if l.retired {
                    return true;
                }
                if kept < max_lexemes {
                    kept += 1;
                    true
                } else {
                    false
                }
            });
        }
        let mut report = evaluate_project_evolution_on_snapshot(&snap, candidate_override);
        if let Some(temp) = snap.temp_candidate.as_ref() {
            if report.evaluated_candidate_id.as_ref() == Some(&temp.id)
                && report.evaluated_candidate_digest.as_deref() == Some(temp.digest.as_str())
            {
                let dep_digest = compute_adoption_dependency_digest(&snap, temp);
                let entry = RegisteredEvolutionReport {
                    project_id: snap.project_id.clone(),
                    session_token: self.session_token,
                    base_revision: snap.current_revision.clone(),
                    candidate_id: temp.id.clone(),
                    candidate_digest: temp.digest.clone(),
                    dependency_digest: dep_digest.clone(),
                    full_scope: !is_partial,
                    v3_adoption_plan: report.v3_adoption_plan.clone(),
                    formal_a_error: report.formal_a_error.clone(),
                    candidate_b_error: report.candidate_b_error.clone(),
                    eval_error_count: report.eval_error_count,
                    needs_anchor_review_count: report.needs_anchor_review_count,
                    homophony_baseline_incomplete: report.homophony_baseline_incomplete,
                    required_canon_ack_ids: report
                        .canon_checks
                        .iter()
                        .filter(|c| {
                            matches!(
                                c.status,
                                CanonCheckStatus::Deviation | CanonCheckStatus::Unknown
                            )
                        })
                        .map(|c| c.constraint_id.clone())
                        .collect(),
                };
                if let Ok(mut reg) = self.report_registry.lock() {
                    report.report_id = Some(reg.register(entry));
                    report.dependency_digest = Some(dep_digest);
                }
            }
        }
        Ok(report)
    }

    /// Unified multi-step project-scoped Formal A vs Candidate B chain comparison with
    /// strictly new-pair homophony detection (`Step 11`, `A06`).
    pub fn evaluate_project_chain_evolution(
        &self,
        candidate_chain: Option<&CandidateChainOverride>,
    ) -> Result<ProjectEvolutionReport, Diagnostic> {
        let snap = self.snapshot()?;
        Ok(evaluate_project_chain_evolution_on_snapshot(
            &snap,
            candidate_chain,
        ))
    }

    /// Unified scratchpad preview (`B03B`, `Step 5`, `3B05`, `3B06`): explicitly respects
    /// `ScratchpadInputMode` (`Spelling` vs `Ipa`), project `PhonologyProfile::segment_ipa`,
    /// unregistered-segment warnings, and executes the FULL active Formal A multi-step rule chain!
    pub fn preview_scratchpad_word(
        &self,
        input: &str,
        mode: ScratchpadInputMode,
    ) -> Result<ScratchpadPreviewReport, Diagnostic> {
        let snap = self.snapshot()?;
        let trimmed = input.trim();
        let input_segments = if trimmed.is_empty() {
            Vec::new()
        } else {
            match mode {
                ScratchpadInputMode::Spelling => snap.phonology.guess_ipa_from_spelling(trimmed),
                ScratchpadInputMode::Ipa => snap.phonology.segment_ipa(trimmed),
            }
        };
        let unregistered_segments = snap.phonology.unregistered_segments(&input_segments);

        let active_rules: Vec<&PersistedRuleConfig> =
            snap.stage_rules.iter().filter(|r| r.active).collect();
        let active_rule_chain: Vec<String> =
            active_rules.iter().map(|r| r.rule_source.clone()).collect();
        let active_rule_source = snap.stage_rules.first().map(|r| r.rule_source.clone());
        let rule_active = !active_rules.is_empty();

        if input_segments.is_empty() || !rule_active {
            return Ok(ScratchpadPreviewReport {
                input_raw: trimmed.to_string(),
                input_mode: mode,
                phonology_rev: snap.current_revision,
                predicted_formal_segments: (!input_segments.is_empty())
                    .then(|| input_segments.clone()),
                input_segments,
                unregistered_segments,
                active_rule_source,
                active_rule_chain,
                rule_active,
                rule_error: None,
                step: None,
                steps: Vec::new(),
            });
        }

        let mut compiled = Vec::new();
        let mut rule_error: Option<String> = None;
        for (idx, cfg) in active_rules.iter().enumerate() {
            let (maybe_rule, err) = compile_optional_variant_rule(
                &format!("rul_scratch_{idx}"),
                &format!("evt_scratch_{idx}"),
                Some(&cfg.rule_source),
                &cfg.vowels,
                true,
            );
            if let Some(r) = maybe_rule {
                compiled.push(r);
            }
            if let Some(e) = err {
                if rule_error.is_none() {
                    rule_error = Some(e);
                }
            }
        }

        if rule_error.is_some() {
            return Ok(ScratchpadPreviewReport {
                input_raw: trimmed.to_string(),
                input_mode: mode,
                phonology_rev: snap.current_revision,
                input_segments,
                unregistered_segments,
                active_rule_source,
                active_rule_chain,
                rule_active,
                rule_error,
                step: None,
                steps: Vec::new(),
                predicted_formal_segments: None,
            });
        }

        let deriv = apply_diachronic_chain(&compiled, &input_segments);
        if deriv.truncated_by_budget {
            return Ok(ScratchpadPreviewReport {
                input_raw: trimmed.to_string(),
                input_mode: mode,
                phonology_rev: snap.current_revision,
                input_segments,
                unregistered_segments,
                active_rule_source,
                active_rule_chain,
                rule_active,
                rule_error: Some("execution_budget_exceeded".into()),
                step: deriv.steps.last().cloned(),
                steps: deriv.steps,
                predicted_formal_segments: None,
            });
        }

        let last_step = deriv.steps.last().cloned();
        Ok(ScratchpadPreviewReport {
            input_raw: trimmed.to_string(),
            input_mode: mode,
            phonology_rev: snap.current_revision,
            input_segments,
            unregistered_segments,
            active_rule_source,
            active_rule_chain,
            rule_active,
            rule_error: None,
            step: last_step,
            steps: deriv.steps,
            predicted_formal_segments: Some(deriv.final_output),
        })
    }

    pub fn update_phonology(
        &mut self,
        profile: PhonologyProfile,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        let rev = self.store()?.current_revision()?;
        self.store_mut()?.commit_operation(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: rev,
            summary: "update phonology profile".into(),
            mutations: vec![Mutation::UpsertPhonology(profile)],
        })?;
        self.snapshot()
    }

    /// Pure zero-IO deterministic root candidate generator (`B01B`, `C34`).
    pub fn generate_root_candidates(
        &self,
        req: &RootGenerationRequest,
    ) -> Result<RootGenerationReport, Diagnostic> {
        let snap = self.snapshot()?;
        let existing: BTreeSet<String> = snap
            .lexemes
            .iter()
            .map(|l| l.citation_spelling.clone())
            .collect();
        generate_roots_checked(&snap.phonology, &existing, req)
    }

    /// One-click starter dictionary fill returning honest requested/added/skipped/ungenerated
    /// accounting (`3B06`, `B01B`) and matching BOTH Chinese and English glosses!
    pub fn auto_seed_core_lexicon_detailed(
        &mut self,
        seed: u64,
        count: usize,
        min_syllables: usize,
        max_syllables: usize,
    ) -> Result<AutoSeedReport, Diagnostic> {
        let snap = self.snapshot()?;
        let concepts = telysta_data::swadesh_100();
        let requested = count.clamp(1, 100);

        let covered_en: BTreeSet<String> = snap
            .senses
            .iter()
            .filter(|s| !s.retired)
            .filter_map(|s| s.glosses.get("en"))
            .map(|g| g.trim().to_lowercase())
            .filter(|g| !g.is_empty())
            .collect();
        let covered_zh: BTreeSet<String> = snap
            .senses
            .iter()
            .filter(|s| !s.retired)
            .filter_map(|s| s.glosses.get("zh-CN"))
            .map(|g| g.trim().to_string())
            .filter(|g| !g.is_empty())
            .collect();

        let mut skipped_covered = 0usize;
        let mut uncovered: Vec<&CoreConcept> = Vec::new();
        for c in &concepts {
            let en_hit = covered_en.contains(&c.en.trim().to_lowercase());
            let zh_hit = covered_zh.contains(c.zh.trim());
            if en_hit || zh_hit {
                skipped_covered += 1;
            } else {
                uncovered.push(c);
            }
        }

        let missing: Vec<&CoreConcept> = uncovered.into_iter().take(requested).collect();
        if missing.is_empty() {
            return Ok(AutoSeedReport {
                snapshot: snap,
                requested,
                added: 0,
                skipped_covered,
                ungenerated: 0,
                status: RootGenerationStatus::Completed,
            });
        }

        let existing: BTreeSet<String> = snap
            .lexemes
            .iter()
            .map(|l| l.citation_spelling.clone())
            .collect();
        let gen_req = RootGenerationRequest {
            seed,
            count: missing.len(),
            min_syllables,
            max_syllables,
            max_attempts: (missing.len() as u64).saturating_mul(60).max(500),
        };
        validate_root_generation_request(&snap.phonology, &gen_req)?;
        let report = generate_roots_checked(&snap.phonology, &existing, &gen_req)?;

        let target_count = missing.len();
        let mut mutations = Vec::new();
        for (concept, cand) in missing.into_iter().zip(report.candidates.into_iter()) {
            let lex_id = LexemeId::generate();
            let mut glosses = BTreeMap::new();
            glosses.insert("zh-CN".into(), concept.zh.clone());
            glosses.insert("en".into(), concept.en.clone());

            mutations.push(Mutation::UpsertLexeme(Lexeme {
                id: lex_id.clone(),
                citation_spelling: cand.spelling,
                underlying_ipa: Some(cand.ipa_spaced),
                pos: Some(concept.pos.clone()),
                retired: false,
                private_note: None,
            }));
            mutations.push(Mutation::UpsertSense(Sense {
                id: SenseId::generate(),
                lexeme_id: lex_id,
                glosses,
                register: Some("auto_generated".into()),
                semantic_note: None,
                retired: false,
            }));
        }

        let added = mutations.len() / 2;
        let ungenerated = target_count.saturating_sub(added);
        if !mutations.is_empty() {
            self.store_mut()?.commit_operation(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: snap.current_revision,
                summary: format!("auto-seed {added} core lexicon roots"),
                mutations,
            })?;
        }
        let after = self.snapshot()?;
        Ok(AutoSeedReport {
            snapshot: after,
            requested,
            added,
            skipped_covered,
            ungenerated,
            status: report.status,
        })
    }

    /// Backward-compatible wrapper returning updated `ProjectSnapshot`.
    pub fn auto_seed_core_lexicon(
        &mut self,
        seed: u64,
        count: usize,
        min_syllables: usize,
        max_syllables: usize,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        Ok(self
            .auto_seed_core_lexicon_detailed(seed, count, min_syllables, max_syllables)?
            .snapshot)
    }

    pub fn search_lexicon(
        &self,
        mode: LexiconSearchMode,
        query: &str,
    ) -> Result<Vec<LexemeId>, Diagnostic> {
        let snap = self.snapshot()?;
        Ok(
            search_lexemes(&snap.lexemes, &snap.senses, &snap.phonology, mode, query)
                .into_iter()
                .map(|l| l.id.clone())
                .collect(),
        )
    }

    pub fn guess_ipa_from_spelling(&self, spelling: &str) -> Result<Vec<String>, Diagnostic> {
        let snap = self.snapshot()?;
        Ok(snap.phonology.guess_ipa_from_spelling(spelling))
    }

    /// Pure read-only derivation & compounding preview (`W3-Preview`).
    /// Never writes to SQLite (`preview_new_lexeme_count == 0`).
    pub fn preview_word_formation(
        &self,
        req: &PreviewWordFormationRequest,
    ) -> Result<WordFormationPreview, Diagnostic> {
        let snap = self.snapshot()?;
        // An explicit sample stem is independent of the current dictionary entry.
        let sample = req
            .override_base_spelling
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty());
        let sample_second = req
            .override_second_spelling
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty());
        let base_lex = snap
            .lexemes
            .iter()
            .find(|l| !sample && l.id == req.base_lexeme_id);
        let base_spelling = req
            .override_base_spelling
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .or_else(|| base_lex.map(|l| l.citation_spelling.clone()))
            .ok_or_else(|| {
                Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "unknown_base_lexeme")
            })?;
        let base_segments = if let Some(raw) = req.override_base_ipa.as_deref() {
            let segs = snap.phonology.segment_ipa(raw);
            if segs.is_empty() {
                None
            } else {
                Some(segs)
            }
        } else if let Some(lex) = base_lex {
            lex.underlying_ipa
                .as_deref()
                .map(|raw| snap.phonology.segment_ipa(raw))
                .filter(|s| !s.is_empty())
        } else {
            None
        };
        let base_pos = base_lex
            .and_then(|l| l.pos.clone())
            .unwrap_or_else(|| "noun".to_string());
        let first_base_sense = snap
            .senses
            .iter()
            .find(|s| !sample && !s.retired && s.lexeme_id == req.base_lexeme_id);
        let base_gloss_zh = first_base_sense
            .and_then(|s| s.glosses.get("zh-CN"))
            .cloned();
        let base_gloss_en = first_base_sense.and_then(|s| s.glosses.get("en")).cloned();

        let second_lex = req
            .second_lexeme_id
            .as_ref()
            .filter(|_| !sample_second)
            .and_then(|sid| snap.lexemes.iter().find(|l| &l.id == sid));
        let second_spelling = req
            .override_second_spelling
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .or_else(|| second_lex.map(|l| l.citation_spelling.clone()));
        let second_segments = if let Some(raw) = req.override_second_ipa.as_deref() {
            let segs = snap.phonology.segment_ipa(raw);
            if segs.is_empty() {
                None
            } else {
                Some(segs)
            }
        } else if let Some(lex) = second_lex {
            lex.underlying_ipa
                .as_deref()
                .map(|raw| snap.phonology.segment_ipa(raw))
                .filter(|s| !s.is_empty())
        } else {
            None
        };
        let first_sec_sense = second_lex.map(|l| &l.id).and_then(|sid| {
            snap.senses
                .iter()
                .find(|s| !s.retired && &s.lexeme_id == sid)
        });
        let second_gloss_zh = first_sec_sense
            .and_then(|s| s.glosses.get("zh-CN"))
            .cloned();
        let second_gloss_en = first_sec_sense.and_then(|s| s.glosses.get("en")).cloned();

        let input = WordFormationInput {
            base_lexeme_id: req.base_lexeme_id.clone(),
            base_spelling,
            base_segments,
            base_pos,
            base_gloss_zh,
            base_gloss_en,
            second_lexeme_id: second_lex.map(|l| l.id.clone()),
            second_spelling,
            second_segments,
            second_gloss_zh,
            second_gloss_en,
            rule: req.rule.clone(),
        };

        let mut result = if req.apply_project_sound_changes {
            let ctx = compile_evolution_context(&snap, None);
            let choices = AuthorChoices::default();
            let evo = MorphologyEvolutionContext {
                stage: &ctx.stage_a,
                variant: &ctx.variant_a,
                choices: &choices,
            };
            evaluate_word_formation(&input, Some(&evo))
        } else {
            evaluate_word_formation(&input, None)
        }?;
        if sample {
            result
                .source_lexeme_ids
                .retain(|id| id != &req.base_lexeme_id);
        }
        Ok(result)
    }

    /// Pure read-only inflection paradigm preview (`W3-Preview`).
    /// Matrix and Slot views consume the exact same `InflectionParadigmPreview` output,
    /// with `preview_new_lexeme_count == 0` and zero DB writes.
    pub fn preview_inflection_paradigm(
        &self,
        req: &PreviewInflectionParadigmRequest,
    ) -> Result<InflectionParadigmPreview, Diagnostic> {
        let snap = self.snapshot()?;
        let mut spec = if let Some(custom) = req.custom_spec.clone() {
            custom
        } else {
            let preset_id = req.preset_id.as_deref().unwrap_or("agglutinative");
            let is_verb_preset = preset_id.starts_with("verb_");
            let (lex_id, spelling, segments, pos) = if let Some(lid) = req.lexeme_id.as_ref() {
                let lex = snap.lexemes.iter().find(|l| &l.id == lid).ok_or_else(|| {
                    Diagnostic::error(DiagnosticCode::InvalidInput)
                        .with_param("detail", "unknown_lexeme")
                })?;
                let segs = lex
                    .underlying_ipa
                    .as_deref()
                    .map(|raw| snap.phonology.segment_ipa(raw))
                    .filter(|s| !s.is_empty());
                let pos = if is_verb_preset {
                    "verb".to_string()
                } else {
                    lex.pos.clone().unwrap_or_else(|| "noun".to_string())
                };
                (lex.id.clone(), lex.citation_spelling.clone(), segs, pos)
            } else if is_verb_preset {
                (
                    LexemeId::new("lex_sample_mir").expect("valid id"),
                    "mir".to_string(),
                    Some(vec!["m".to_string(), "i".to_string(), "r".to_string()]),
                    "verb".to_string(),
                )
            } else {
                (
                    LexemeId::new("lex_sample_talen").expect("valid id"),
                    "talen".to_string(),
                    Some(vec![
                        "t".to_string(),
                        "a".to_string(),
                        "l".to_string(),
                        "e".to_string(),
                        "n".to_string(),
                    ]),
                    "noun".to_string(),
                )
            };

            let mut built = builtin_paradigm_preset(preset_id, lex_id, &spelling, segments, &pos)
                .ok_or_else(|| {
                Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "unknown_paradigm_preset")
            })?;

            // Optional user-supplied alternating stem override for hybrid mode.
            if let Some(alt_sp) = req
                .custom_alt_stem_spelling
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                if let Some(pl_stem) = built.stems.iter_mut().find(|s| s.id == "stem_pl") {
                    pl_stem.spelling = alt_sp.to_string();
                    if let Some(raw_ipa) = req.custom_alt_stem_ipa.as_deref() {
                        let segs = snap.phonology.segment_ipa(raw_ipa);
                        pl_stem.segments = if segs.is_empty() { None } else { Some(segs) };
                    }
                }
            }
            built
        };

        if !req.exceptions.is_empty() {
            spec.exceptions.extend(req.exceptions.iter().cloned());
        }
        if !req.forbidden_cells.is_empty() {
            spec.forbidden_cells
                .extend(req.forbidden_cells.iter().cloned());
        }

        if req.apply_project_sound_changes {
            let ctx = compile_evolution_context(&snap, None);
            let choices = AuthorChoices::default();
            let evo = MorphologyEvolutionContext {
                stage: &ctx.stage_a,
                variant: &ctx.variant_a,
                choices: &choices,
            };
            evaluate_inflection_paradigm(&spec, Some(&evo))
        } else {
            evaluate_inflection_paradigm(&spec, None)
        }
    }

    pub fn close_project(&mut self) -> Result<(), Diagnostic> {
        self.active_project_id = None;
        self.last_draft_client_seq.clear();
        if let Ok(mut reg) = self.report_registry.lock() {
            reg.clear();
        }
        // Bump token on close so any late async save from the closed session is permanently rejected.
        self.session_token = self.session_token.saturating_add(1);
        if let Some(store) = self.active.take() {
            store.close()?;
        }
        Ok(())
    }

    fn store(&self) -> Result<&ProjectStore, Diagnostic> {
        self.active.as_ref().ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", "no open project")
        })
    }

    fn store_mut(&mut self) -> Result<&mut ProjectStore, Diagnostic> {
        self.active.as_mut().ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", "no open project")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use telysta_core::choices::CanonCheckStatus;

    #[test]
    fn engine_info_reports_workspace_metadata() {
        let info = engine_info();
        assert!(!info.version.is_empty());
        assert_eq!(info.storage_format, 3);
        assert_eq!(info.bundled_manifest_count, 3);
    }

    #[test]
    fn b01b_auto_seed_core_lexicon_populates_and_undoes_atomically() {
        let dir = std::env::temp_dir().join(format!(
            "telysta_seed_{}",
            telysta_core::id::OperationId::generate()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("forge.telysta");
        let mut session = AppSession::default();
        session.create_project(&path, "Forge", "zh-CN").unwrap();

        let seeded = session.auto_seed_core_lexicon(42, 15, 1, 2).unwrap();
        assert_eq!(seeded.lexemes.len(), 15);
        assert_eq!(seeded.senses.len(), 15);
        assert!(seeded
            .senses
            .iter()
            .all(|s| s.register.as_deref() == Some("auto_generated")));

        // One Formal Undo cleanly reverts the entire starter batch!
        session.undo().unwrap();
        assert_eq!(session.snapshot().unwrap().lexemes.len(), 0);

        session.close_project().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn c23_watched_passages_only_alert_on_selected_attributes() {
        let dir = std::env::temp_dir().join(format!(
            "telysta_watch_c23_{}",
            telysta_core::id::OperationId::generate()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("watch.telysta");
        let mut session = AppSession::default();
        session.seed_apa_demo(&path, "zh-CN").unwrap();

        // Initially all 3 watched passages match baseline cleanly
        let initial = session.evaluate_watched_passages().unwrap();
        assert_eq!(initial.len(), 3);
        assert!(initial.iter().all(|w| !w.any_watched_alert));

        // Start Temp Candidate B pausing rule R -> ONLY the pronunciation-watched passage alerts!
        session
            .start_temp_candidate(
                "Pause R".into(),
                "p -> b / V _ V".into(),
                vec!["a".into(), "u".into()],
                true,
            )
            .unwrap();
        let with_b = session.evaluate_watched_passages().unwrap();
        let pron_watch = with_b.iter().find(|w| w.watch_pronunciation).unwrap();
        let sp_watch = with_b.iter().find(|w| w.watch_spelling).unwrap();
        let ref_watch = with_b.iter().find(|w| w.watch_referent).unwrap();

        assert!(pron_watch.pronunciation_differs_a_vs_b);
        assert!(pron_watch.any_watched_alert);
        assert!(!sp_watch.any_watched_alert);
        assert!(!ref_watch.any_watched_alert);

        // Staging a BROKEN Temp B rule MUST surface an explicit temp_b_eval_error instead of
        // silently falling back to original IPA, while keeping Formal A intact (`C10`, `C23`)!
        let snap_bad = session
            .start_temp_candidate(
                "Broken B".into(),
                "p,t,k -> b,d / V _ V".into(),
                vec!["a".into(), "u".into()],
                false,
            )
            .unwrap();
        let with_broken = session.evaluate_watched_passages().unwrap();
        let broken_pron = with_broken.iter().find(|w| w.watch_pronunciation).unwrap();
        assert_eq!(broken_pron.formal_a_pronunciation.as_deref(), Some("a b a"));
        assert!(broken_pron.temp_b_pronunciation.is_none());
        assert!(broken_pron.temp_b_eval_error.is_some());
        assert!(broken_pron.any_watched_alert);

        // Attempting to adopt the broken candidate via AppSession MUST fail without advancing revision
        let bad_cand = snap_bad.temp_candidate.unwrap();
        let adopt_err = session
            .adopt_temp_candidate(AdoptCandidateRequest {
                operation_id: OperationId::generate(),
                expected_revision: bad_cand.base_revision,
                candidate_id: bad_cand.id,
                candidate_digest: bad_cand.digest,
                reviewed_report_id: None,
                acknowledged_canon_ids: Vec::new(),
            })
            .unwrap_err();
        assert_eq!(adopt_err.code, DiagnosticCode::InvalidInput);

        session.close_project().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn apa_sandbox_evaluates_formal_a_vs_temp_b_and_counterexamples() {
        let report =
            evaluate_apa_sandbox("p -> b / V _ V", &["a".into(), "u".into()], true, false).unwrap();
        assert_eq!(report.entries[0].formal_a_ipa, vec!["a", "b", "a"]);
        assert_eq!(report.entries[0].temp_b_ipa, vec!["a", "p", "a"]);
        assert!(report.entries[0].differs_between_a_and_b);
        assert_eq!(report.entries[1].formal_a_ipa, vec!["a", "p", "a"]);
        assert!(!report.entries[1].differs_between_a_and_b);
        assert_eq!(report.city_canon_checks.len(), 1);
        assert_eq!(report.city_canon_checks[0].status, CanonCheckStatus::Pass);
        assert_eq!(report.counterexamples[0].output, vec!["u", "b", "u"]);
        assert_eq!(report.counterexamples[1].output, vec!["p", "a"]);
        assert_eq!(report.counterexamples[2].output, vec!["a", "p"]);
    }

    #[test]
    fn step2_cross_project_and_stale_seq_drafts_are_rejected() {
        let dir = std::env::temp_dir().join(format!(
            "telysta_step2_draft_{}",
            telysta_core::id::OperationId::generate()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path_a = dir.join("proj_a.telysta");
        let path_b = dir.join("proj_b.telysta");

        let mut session = AppSession::default();
        let snap_a = session.create_project(&path_a, "Alpha", "zh-CN").unwrap();
        assert!(snap_a.session_token >= 1);

        // Save seq 2 to Project A
        session
            .save_draft_checked(
                &snap_a.project_id,
                snap_a.session_token,
                2,
                "rule_draft",
                "p -> d / V _ V",
            )
            .unwrap();

        // Out-of-order delayed seq 1 to Project A MUST be rejected
        let stale_seq_err = session
            .save_draft_checked(
                &snap_a.project_id,
                snap_a.session_token,
                1,
                "rule_draft",
                "p -> b / V _ V",
            )
            .unwrap_err();
        assert_eq!(stale_seq_err.code, DiagnosticCode::StalePreviewRejected);

        // Switch quickly to Project B
        let snap_b = session.create_project(&path_b, "Beta", "zh-CN").unwrap();
        assert_ne!(snap_b.project_id, snap_a.project_id);
        assert!(snap_b.session_token > snap_a.session_token);

        // Delayed save carrying Project A's (project_id, session_token) MUST NOT pollute Project B!
        let cross_err = session
            .save_draft_checked(
                &snap_a.project_id,
                snap_a.session_token,
                3,
                "rule_draft",
                "p -> d / V _ V",
            )
            .unwrap_err();
        assert_eq!(cross_err.code, DiagnosticCode::StalePreviewRejected);
        assert!(session.snapshot().unwrap().drafts.is_empty());

        // Even guessing Project B's ID with Project A's old session token MUST be rejected!
        let bad_tok_err = session
            .save_draft_checked(
                &snap_b.project_id,
                snap_a.session_token,
                1,
                "rule_draft",
                "p -> d / V _ V",
            )
            .unwrap_err();
        assert_eq!(bad_tok_err.code, DiagnosticCode::StalePreviewRejected);

        // Valid save to Project B succeeds
        session
            .save_draft_checked(
                &snap_b.project_id,
                snap_b.session_token,
                1,
                "rule_draft",
                "k -> g / V _ V",
            )
            .unwrap();
        let final_b = session.snapshot().unwrap();
        assert_eq!(final_b.drafts.len(), 1);
        assert_eq!(final_b.drafts[0].content, "k -> g / V _ V");

        session.close_project().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn step5_unified_segmentation_handles_affricate_and_long_vowel_across_all_paths() {
        let dir = std::env::temp_dir().join(format!(
            "telysta_step5_seg_{}",
            telysta_core::id::OperationId::generate()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("seg.telysta");
        let mut session = AppSession::default();
        let init = session.create_project(&path, "SegTest", "zh-CN").unwrap();

        let mut profile = init.phonology.clone();
        profile.consonants.push("t\u{0361}ʃ".into());
        profile.vowels.push("aː".into());
        let after_phon = session.update_phonology(profile).unwrap();

        let doc_id = DocumentId::generate();
        let blk_id = BlockId::generate();
        let lex_id = LexemeId::generate();
        let occ_id = OccurrenceId::generate();
        let mut titles = BTreeMap::new();
        titles.insert("zh-CN".into(), "卷一".into());

        // Store continuous unspaced IPA `at͡ʃaː` verbatim (no whitespace!)
        session
            .commit(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: after_phon.current_revision,
                summary: "add continuous affricate word + rule".into(),
                mutations: vec![
                    Mutation::UpsertDocument(Document {
                        id: doc_id.clone(),
                        titles,
                        default_lang: "zh-CN".into(),
                    }),
                    Mutation::UpsertBlock(DocumentBlock {
                        id: blk_id.clone(),
                        document_id: doc_id,
                        position: 0,
                        kind: BlockKind::Paragraph,
                        raw_text: "acha".into(),
                        lang_tag: "zh-CN".into(),
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_id.clone(),
                        citation_spelling: "acha".into(),
                        underlying_ipa: Some("at\u{0361}ʃaː".into()),
                        pos: Some("noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertOccurrence(Occurrence {
                        id: occ_id.clone(),
                        block_id: blk_id,
                        surface: "acha".into(),
                        char_start: Some(0),
                        char_end: Some(4),
                        spelling_confirmed: true,
                        lexeme_id: Some(lex_id.clone()),
                        sense_id: None,
                        referent_id: None,
                        needs_review: false,
                    }),
                    Mutation::UpsertStageRule(PersistedRuleConfig {
                        id: RuleId::new("rul_deaffric").unwrap(),
                        label: "Deaffrication".into(),
                        rule_source: "t\u{0361}ʃ -> ʃ / * _ *".into(),
                        vowels: vec!["a".into(), "aː".into()],
                        active: true,
                    }),
                    Mutation::UpsertWatchedPassage(WatchedPassage {
                        id: WatchId::generate(),
                        occurrence_id: occ_id,
                        label: "acha pron".into(),
                        watch_spelling: false,
                        watch_pronunciation: true,
                        watch_referent: false,
                        baseline_spelling: "acha".into(),
                        baseline_pronunciation: Some("a ʃ aː".into()),
                        baseline_referent_id: None,
                    }),
                ],
            })
            .unwrap();

        let found = session
            .search_lexicon(LexiconSearchMode::PhonemeSequence, "t\u{0361}ʃ")
            .unwrap();
        assert_eq!(found, vec![lex_id.clone()]);

        let scratch = session
            .preview_scratchpad_word("at\u{0361}ʃaː", ScratchpadInputMode::Ipa)
            .unwrap();
        assert_eq!(scratch.input_segments, vec!["a", "t\u{0361}ʃ", "aː"]);
        assert_eq!(scratch.step.unwrap().output, vec!["a", "ʃ", "aː"]);

        let watches = session.evaluate_watched_passages().unwrap();
        assert_eq!(watches[0].formal_a_pronunciation.as_deref(), Some("a ʃ aː"));
        assert!(!watches[0].any_watched_alert);

        let evo = session.evaluate_project_evolution(None).unwrap();
        assert_eq!(
            evo.rows[0].underlying_segments,
            vec!["a", "t\u{0361}ʃ", "aː"]
        );
        assert_eq!(
            evo.rows[0].formal_a_segments,
            Some(vec!["a".into(), "ʃ".into(), "aː".into()])
        );
        assert!(!evo.is_apa_demo);

        session.close_project().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn step5_project_evolution_counts_a_to_b_reversion_missing_ipa_and_retired_honestly() {
        let dir = std::env::temp_dir().join(format!(
            "telysta_step5_evo_{}",
            telysta_core::id::OperationId::generate()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("evo.telysta");
        let mut session = AppSession::default();
        let init = session
            .create_project(&path, "龙冠枯荣模拟", "zh-CN")
            .unwrap();

        let lex_apa = LexemeId::generate();
        let lex_neve = LexemeId::generate();
        let lex_retired = LexemeId::generate();
        session
            .commit(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: init.current_revision,
                summary: "seed 3 lexemes + voicing".into(),
                mutations: vec![
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_apa.clone(),
                        citation_spelling: "apa".into(),
                        underlying_ipa: Some("a p a".into()),
                        pos: Some("noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_neve.clone(),
                        citation_spelling: "Neve".into(),
                        underlying_ipa: None,
                        pos: Some("proper_noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_retired,
                        citation_spelling: "old".into(),
                        underlying_ipa: Some("o p o".into()),
                        pos: Some("noun".into()),
                        retired: true,
                        private_note: None,
                    }),
                    Mutation::UpsertStageRule(PersistedRuleConfig {
                        id: RuleId::new("rul_v").unwrap(),
                        label: "Voicing".into(),
                        rule_source: "p -> b / V _ V".into(),
                        vowels: vec!["a".into(), "u".into()],
                        active: true,
                    }),
                ],
            })
            .unwrap();

        let report = session
            .evaluate_project_evolution(Some(&CandidateRuleOverride {
                rule_source: "p -> b / V _ V".into(),
                vowels: vec!["a".into(), "u".into()],
                paused: true,
            }))
            .unwrap();
        assert_eq!(report.active_total, 2);
        assert_eq!(report.retired_excluded, 1);
        assert_eq!(report.changed_a_vs_b, 1);
        assert_eq!(report.unchanged_a_vs_b, 0);
        assert_eq!(report.missing_ipa_count, 1);
        assert_eq!(report.eval_error_count, 0);
        assert_eq!(
            report.changed_a_vs_b
                + report.unchanged_a_vs_b
                + report.missing_ipa_count
                + report.eval_error_count,
            report.active_total
        );
        let apa_row = report.rows.iter().find(|r| r.lexeme_id == lex_apa).unwrap();
        assert!(apa_row.differs_a_vs_b);
        assert_eq!(
            apa_row.formal_a_segments,
            Some(vec!["a".into(), "b".into(), "a".into()])
        );
        assert_eq!(
            apa_row.candidate_b_segments,
            Some(vec!["a".into(), "p".into(), "a".into()])
        );
        let neve_row = report
            .rows
            .iter()
            .find(|r| r.lexeme_id == lex_neve)
            .unwrap();
        assert_eq!(neve_row.status, ProjectEvolutionEntryStatus::MissingIpa);
        assert!(neve_row.formal_a_segments.is_none());
        assert!(neve_row.candidate_b_segments.is_none());

        session.close_project().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn step11_homophony_diff_counts_strictly_new_pairs_ignores_polysemy_and_flags_incomplete_baseline(
    ) {
        let dir = std::env::temp_dir().join(format!(
            "telysta_step11_homophony_{}",
            OperationId::generate().as_str()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("homophony.telysta");
        let mut session = AppSession::default();
        let initial = session
            .create_project(&path, "HomophonyTest", "zh-CN")
            .unwrap();

        let lex_jia = LexemeId::generate();
        let lex_yi = LexemeId::generate();
        let lex_bing = LexemeId::generate();
        let lex_neve = LexemeId::generate();

        let mut g_jia_1 = BTreeMap::new();
        g_jia_1.insert("zh-CN".into(), "甲·本义".into());
        let mut g_jia_2 = BTreeMap::new();
        g_jia_2.insert("zh-CN".into(), "甲·引申义".into());
        let mut g_jia_3 = BTreeMap::new();
        g_jia_3.insert("zh-CN".into(), "甲·古义".into());
        let mut g_yi = BTreeMap::new();
        g_yi.insert("zh-CN".into(), "乙".into());
        let mut g_bing = BTreeMap::new();
        g_bing.insert("zh-CN".into(), "丙".into());

        // Formal A has no rules:
        // - jia (/a b a/) and yi (/a b a/) ALREADY collide in Formal A (pre-existing homophony!)
        // - jia also has 3 senses (polysemy MUST NOT self-collide!)
        // - bing (/a p a/) is distinct in Formal A
        // - neve (missing IPA) MUST be excluded
        session
            .commit(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: initial.current_revision,
                summary: "seed pre-existing pair {jia, yi} plus bing and polysemy".into(),
                mutations: vec![
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_jia.clone(),
                        citation_spelling: "aba1".into(),
                        underlying_ipa: Some("a b a".into()),
                        pos: Some("noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertSense(Sense {
                        id: SenseId::generate(),
                        lexeme_id: lex_jia.clone(),
                        glosses: g_jia_1,
                        register: None,
                        semantic_note: None,
                        retired: false,
                    }),
                    Mutation::UpsertSense(Sense {
                        id: SenseId::generate(),
                        lexeme_id: lex_jia.clone(),
                        glosses: g_jia_2,
                        register: None,
                        semantic_note: None,
                        retired: false,
                    }),
                    Mutation::UpsertSense(Sense {
                        id: SenseId::generate(),
                        lexeme_id: lex_jia.clone(),
                        glosses: g_jia_3,
                        register: None,
                        semantic_note: None,
                        retired: false,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_yi.clone(),
                        citation_spelling: "aba2".into(),
                        underlying_ipa: Some("a b a".into()),
                        pos: Some("noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertSense(Sense {
                        id: SenseId::generate(),
                        lexeme_id: lex_yi.clone(),
                        glosses: g_yi,
                        register: None,
                        semantic_note: None,
                        retired: false,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_bing.clone(),
                        citation_spelling: "apa".into(),
                        underlying_ipa: Some("a p a".into()),
                        pos: Some("noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertSense(Sense {
                        id: SenseId::generate(),
                        lexeme_id: lex_bing.clone(),
                        glosses: g_bing,
                        register: None,
                        semantic_note: None,
                        retired: false,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_neve,
                        citation_spelling: "Neve".into(),
                        underlying_ipa: None,
                        pos: Some("proper_noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                ],
            })
            .unwrap();

        // Case 1: Candidate B does NOT change anything -> pre-existing {jia, yi} produces 0 NEW pairs!
        let unchanged = session
            .evaluate_project_chain_evolution(Some(&CandidateChainOverride {
                steps: vec![CandidateChainStep {
                    label: "No-op".into(),
                    rule_source: "k -> g / V _ V".into(),
                    vowels: vec!["a".into()],
                    paused: false,
                    event_id: None,
                }],
                lexeme_anchors: BTreeMap::new(),
            }))
            .unwrap();
        assert_eq!(unchanged.new_homophony_group_count, 0);
        assert_eq!(unchanged.new_homophony_pair_count, 0);
        assert!(!unchanged.homophony_baseline_incomplete);

        // Case 2: Candidate B voices p -> b / V _ V -> {jia, yi} expands to {jia, yi, bing}!
        // Strictly new pairs = {jia, bing} and {yi, bing} -> new_pair_count == 2 (NOT 3!).
        let expanded = session
            .evaluate_project_chain_evolution(Some(&CandidateChainOverride {
                steps: vec![CandidateChainStep {
                    label: "Voicing".into(),
                    rule_source: "p -> b / V _ V".into(),
                    vowels: vec!["a".into()],
                    paused: false,
                    event_id: None,
                }],
                lexeme_anchors: BTreeMap::new(),
            }))
            .unwrap();
        assert_eq!(expanded.new_homophony_group_count, 1);
        assert_eq!(expanded.new_homophony_pair_count, 2);
        assert!(!expanded.homophony_baseline_incomplete);
        assert_eq!(expanded.homophony_groups[0].pronunciation, "a b a");
        assert_eq!(expanded.homophony_groups[0].members.len(), 3);
        assert_eq!(expanded.homophony_groups[0].new_pair_count, 2);
        assert!(
            expanded
                .rows
                .iter()
                .find(|r| r.lexeme_id == lex_bing)
                .unwrap()
                .in_new_homophony_group
        );

        // Case 3: Broken candidate rule MUST flag homophony_baseline_incomplete == true!
        let broken = session
            .evaluate_project_chain_evolution(Some(&CandidateChainOverride {
                steps: vec![CandidateChainStep {
                    label: "Broken".into(),
                    rule_source: "p,p -> b,d / * _ *".into(),
                    vowels: vec!["a".into()],
                    paused: false,
                    event_id: None,
                }],
                lexeme_anchors: BTreeMap::new(),
            }))
            .unwrap();
        assert!(broken.candidate_b_error.is_some());
        assert!(broken.homophony_baseline_incomplete);
        assert_eq!(broken.eval_error_count, 3);

        session.close_project().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn step3b05_3b06_scratchpad_multistep_unregistered_and_honest_auto_seed_zh() {
        let dir = std::env::temp_dir().join(format!(
            "telysta_3b05_06_{}",
            OperationId::generate().as_str()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("forge.telysta");
        let mut session = AppSession::default();
        let initial = session.create_project(&path, "Forge3B", "zh-CN").unwrap();

        // 1. Seed two active formal rules (multi-step chain: k -> g / V _ V, then g -> d͡ʒ / _ i)
        //    plus a Chinese-only lexeme for Swadesh #1 ("我") and restrict phonology to a tiny 2-root space.
        let tiny_phon = PhonologyProfile {
            consonants: vec!["p".into(), "t".into()],
            vowels: vec!["a".into()],
            syllable_templates: vec!["CV".into()],
            forbidden_sequences: Vec::new(),
            ..Default::default()
        };

        let lex_wo = LexemeId::generate();
        let mut gloss_wo = BTreeMap::new();
        gloss_wo.insert("zh-CN".into(), "我".into());

        session
            .commit(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: initial.current_revision,
                summary: "setup multi-step rules + zh-only 我 + tiny 2-root phonology".into(),
                mutations: vec![
                    Mutation::UpsertPhonology(tiny_phon),
                    Mutation::UpsertStageRule(PersistedRuleConfig {
                        id: RuleId::new("rul_step1_voice").unwrap(),
                        label: "Voicing".into(),
                        rule_source: "k -> g / V _ V".into(),
                        vowels: vec!["a".into(), "i".into()],
                        active: true,
                    }),
                    Mutation::UpsertStageRule(PersistedRuleConfig {
                        id: RuleId::new("rul_step2_pal").unwrap(),
                        label: "Palatalize".into(),
                        rule_source: "g -> d͡ʒ / _ i".into(),
                        vowels: vec!["a".into(), "i".into()],
                        active: true,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_wo.clone(),
                        citation_spelling: "zz".into(),
                        underlying_ipa: None,
                        pos: Some("pronoun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertSense(Sense {
                        id: SenseId::generate(),
                        lexeme_id: lex_wo,
                        glosses: gloss_wo,
                        register: None,
                        semantic_note: None,
                        retired: false,
                    }),
                ],
            })
            .unwrap();

        // 2. Scratchpad MUST execute the FULL 2-step Formal A chain (/a k i/ -> /a g i/ -> /a d͡ʒ i/)
        //    and flag unregistered segments (`k`, `i`) while preserving tie-bars in IPA mode (`t͡ʃi`).
        let multi = session
            .preview_scratchpad_word("a k i", ScratchpadInputMode::Ipa)
            .unwrap();
        assert_eq!(multi.input_raw, "a k i");
        assert_eq!(multi.input_mode, ScratchpadInputMode::Ipa);
        assert_eq!(multi.active_rule_chain.len(), 2);
        assert_eq!(multi.steps.len(), 2);
        assert_eq!(
            multi.predicted_formal_segments,
            Some(vec!["a".into(), "d͡ʒ".into(), "i".into()])
        );
        assert!(multi.unregistered_segments.contains(&"k".to_string()));
        assert!(multi.unregistered_segments.contains(&"i".to_string()));

        let affricate = session
            .preview_scratchpad_word("t͡ʃa", ScratchpadInputMode::Ipa)
            .unwrap();
        assert_eq!(affricate.input_segments, vec!["t͡ʃ", "a"]);
        assert_eq!(affricate.unregistered_segments, vec!["t͡ʃ"]);

        // 3. Honest auto-seed in tiny 2-root space ({pa, ta}) with seed 0:
        //    - Chinese-only "我" MUST be recognized as covered (skipped_covered >= 1, NOT duplicated!)
        //    - First call adds exactly 2 roots ("pa", "ta") and honestly reports ungenerated == 3, SpaceExhausted.
        //    - Second call adds 0 roots and honestly reports added == 0, SpaceExhausted.
        let seed_first = session.auto_seed_core_lexicon_detailed(0, 5, 1, 1).unwrap();
        assert_eq!(seed_first.requested, 5);
        assert_eq!(seed_first.added, 2);
        assert_eq!(seed_first.skipped_covered, 1);
        assert_eq!(seed_first.ungenerated, 3);
        assert_eq!(seed_first.status, RootGenerationStatus::SpaceExhausted);
        let wo_count = seed_first
            .snapshot
            .senses
            .iter()
            .filter(|s| !s.retired && s.glosses.get("zh-CN").map(String::as_str) == Some("我"))
            .count();
        assert_eq!(wo_count, 1, "Chinese-only '我' must not be duplicated");

        let seed_second = session.auto_seed_core_lexicon_detailed(0, 5, 1, 1).unwrap();
        assert_eq!(seed_second.added, 0);
        assert_eq!(seed_second.skipped_covered, 3);
        assert_eq!(seed_second.ungenerated, 5);
        assert_eq!(seed_second.status, RootGenerationStatus::SpaceExhausted);

        session.close_project().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn step3b07_3b08_single_context_watched_eval_missing_occ_and_v_swap_adopt_guard() {
        let dir = std::env::temp_dir().join(format!(
            "telysta_3b07_08_{}",
            OperationId::generate().as_str()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("single_ctx.telysta");
        let mut session = AppSession::default();
        let initial = session.create_project(&path, "SingleCtx", "zh-CN").unwrap();

        let doc_id = DocumentId::generate();
        let blk_id = BlockId::generate();
        let lex_aki = LexemeId::generate();
        let occ_aki = OccurrenceId::generate();
        let occ_deleted = OccurrenceId::generate();

        session
            .commit(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: initial.current_revision,
                summary: "seed aki + watched passage + orphan watch + voicing A".into(),
                mutations: vec![
                    Mutation::UpsertDocument(Document {
                        id: doc_id.clone(),
                        titles: BTreeMap::from([("zh-CN".into(), "卷一".into())]),
                        default_lang: "zh-CN".into(),
                    }),
                    Mutation::UpsertBlock(DocumentBlock {
                        id: blk_id.clone(),
                        document_id: doc_id,
                        position: 0,
                        kind: BlockKind::Paragraph,
                        raw_text: "薄雾漫过 aki。".into(),
                        lang_tag: "zh-CN".into(),
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_aki.clone(),
                        citation_spelling: "aki".into(),
                        underlying_ipa: Some("a k i".into()),
                        pos: Some("noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertOccurrence(Occurrence {
                        id: occ_aki.clone(),
                        block_id: blk_id,
                        surface: "aki".into(),
                        char_start: Some(5),
                        char_end: Some(8),
                        spelling_confirmed: true,
                        lexeme_id: Some(lex_aki),
                        sense_id: None,
                        referent_id: None,
                        needs_review: false,
                    }),
                    Mutation::UpsertStageRule(PersistedRuleConfig {
                        id: RuleId::new("rul_primary").unwrap(),
                        label: "Voicing".into(),
                        rule_source: "k -> g / V _ V".into(),
                        vowels: vec!["a".into(), "u".into(), "i".into()],
                        active: true,
                    }),
                    Mutation::UpsertWatchedPassage(WatchedPassage {
                        id: WatchId::generate(),
                        occurrence_id: occ_aki,
                        label: "aki 读音".into(),
                        watch_spelling: false,
                        watch_pronunciation: true,
                        watch_referent: false,
                        baseline_spelling: "aki".into(),
                        baseline_pronunciation: Some("a g i".into()),
                        baseline_referent_id: None,
                    }),
                ],
            })
            .unwrap();

        // 1. Live preview `k -> d / V _ V` BEFORE staging B:
        //    - MUST alert on `aki` immediately (1) without needing B to be staged!
        //    - `evaluated_candidate_id` is None (not staged yet).
        let live_ov = CandidateRuleOverride {
            rule_source: "k -> d / V _ V".into(),
            vowels: vec!["a".into(), "u".into(), "i".into()],
            paused: false,
        };
        let live_rep = session.evaluate_project_evolution(Some(&live_ov)).unwrap();
        assert_eq!(live_rep.watched_evals.len(), 1);
        assert_eq!(live_rep.watched_alert_count, 1);
        assert!(live_rep.evaluated_candidate_id.is_none());
        let aki_live_w = &live_rep.watched_evals[0];
        assert_eq!(aki_live_w.formal_a_pronunciation.as_deref(), Some("a g i"));
        assert_eq!(aki_live_w.temp_b_pronunciation.as_deref(), Some("a d i"));
        assert!(aki_live_w.pronunciation_differs_a_vs_b);
        assert!(!aki_live_w.missing_occurrence);

        // 1b. Pure snapshot with a watch referencing a missing/deleted occurrence MUST surface
        //     `missing_occurrence: true` + `any_watched_alert: true` instead of vanishing!
        let mut orphan_snap = session.snapshot().unwrap();
        orphan_snap.watched_passages.push(WatchedPassage {
            id: WatchId::generate(),
            occurrence_id: occ_deleted,
            label: "已删除句子的关注".into(),
            watch_spelling: true,
            watch_pronunciation: false,
            watch_referent: false,
            baseline_spelling: "old".into(),
            baseline_pronunciation: None,
            baseline_referent_id: None,
        });
        let orphan_rep = evaluate_project_evolution_on_snapshot(&orphan_snap, Some(&live_ov));
        assert_eq!(orphan_rep.watched_evals.len(), 2);
        assert_eq!(orphan_rep.watched_alert_count, 2);
        let orphan_w = orphan_rep
            .watched_evals
            .iter()
            .find(|w| w.missing_occurrence)
            .unwrap();
        assert!(orphan_w.needs_review);
        assert!(orphan_w.any_watched_alert);

        // 2. Stage EXACT same rule (`k -> d / V _ V`, V={a,u,i}) as Temp B:
        //    - Watched alert count MUST stay IDENTICAL (1 == 1, NEVER jumping 0 -> 1!)
        //    - `evaluated_candidate_id` & `evaluated_candidate_digest` MUST match staged B!
        let staged_snap = session
            .start_temp_candidate(
                "k -> d".into(),
                "k -> d / V _ V".into(),
                vec!["a".into(), "u".into(), "i".into()],
                false,
            )
            .unwrap();
        let cand_b1 = staged_snap.temp_candidate.clone().unwrap();
        let staged_rep = session.evaluate_project_evolution(Some(&live_ov)).unwrap();
        assert_eq!(staged_rep.watched_alert_count, live_rep.watched_alert_count);
        assert_eq!(staged_rep.evaluated_candidate_id, Some(cand_b1.id.clone()));
        assert_eq!(
            staged_rep.evaluated_candidate_digest,
            Some(cand_b1.digest.clone())
        );
        assert_eq!(staged_rep.evaluated_vowels, vec!["a", "i", "u"]);

        // 3. `3B08`: Replacing B1 with B2 differing ONLY in `V` (`{a, u}` without `i`):
        //    adopting B1's `(id, digest)` MUST fail with `StalePreviewRejected`!
        let staged_b2_snap = session
            .start_temp_candidate(
                "k -> d (no i)".into(),
                "k -> d / V _ V".into(),
                vec!["a".into(), "u".into()],
                false,
            )
            .unwrap();
        let cand_b2 = staged_b2_snap.temp_candidate.clone().unwrap();
        assert_ne!(cand_b1.digest, cand_b2.digest);
        let stale_err = session
            .adopt_temp_candidate(AdoptCandidateRequest {
                operation_id: OperationId::generate(),
                expected_revision: cand_b1.base_revision.clone(),
                candidate_id: cand_b1.id,
                candidate_digest: cand_b1.digest,
                reviewed_report_id: staged_rep.report_id.clone(),
                acknowledged_canon_ids: Vec::new(),
            })
            .unwrap_err();
        assert_eq!(stale_err.code, DiagnosticCode::StalePreviewRejected);

        // 4. Adopting B2 with its reviewed report & identical `operation_id` twice replays cleanly.
        let b2_rep = session.evaluate_project_evolution(None).unwrap();
        let op_adopt = OperationId::generate();
        let r1 = session
            .adopt_temp_candidate(AdoptCandidateRequest {
                operation_id: op_adopt.clone(),
                expected_revision: cand_b2.base_revision.clone(),
                candidate_id: cand_b2.id.clone(),
                candidate_digest: cand_b2.digest.clone(),
                reviewed_report_id: b2_rep.report_id.clone(),
                acknowledged_canon_ids: Vec::new(),
            })
            .unwrap();
        assert!(!r1.replayed);
        let r2 = session
            .adopt_temp_candidate(AdoptCandidateRequest {
                operation_id: op_adopt,
                expected_revision: cand_b2.base_revision,
                candidate_id: cand_b2.id,
                candidate_digest: cand_b2.digest,
                reviewed_report_id: b2_rep.report_id,
                acknowledged_canon_ids: Vec::new(),
            })
            .unwrap();
        assert!(r2.replayed);
        assert_eq!(r1.revision_id, r2.revision_id);

        session.close_project().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn step3b09_all_eight_bilateral_anchor_cases_without_silent_stage_start_fallback() {
        let dir = std::env::temp_dir().join(format!(
            "telysta_3b09_anchors_{}",
            OperationId::generate().as_str()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("anchors.telysta");
        let mut session = AppSession::default();
        let initial = session
            .create_project(&path, "Anchors3B09", "zh-CN")
            .unwrap();

        let lex_default = LexemeId::generate();
        let lex_start = LexemeId::generate();
        let lex_end = LexemeId::generate();
        let lex_aligned = LexemeId::generate();
        let lex_paused = LexemeId::generate();
        let lex_only_b = LexemeId::generate();
        let lex_only_a = LexemeId::generate();
        let lex_deleted = LexemeId::generate();
        let lex_missing_broken = LexemeId::generate();
        let lex_missing_clean = LexemeId::generate();

        let vowels = vec!["a".into(), "i".into(), "e".into()];
        session
            .commit(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: initial.current_revision,
                summary: "seed 10 lexemes + 2 formal rules for bilateral anchor matrix".into(),
                mutations: vec![
                    Mutation::UpsertStageRule(PersistedRuleConfig {
                        id: RuleId::new("rul_a0").unwrap(),
                        label: "Voicing".into(),
                        rule_source: "k -> g / V _ V".into(),
                        vowels: vowels.clone(),
                        active: true,
                    }),
                    Mutation::UpsertStageRule(PersistedRuleConfig {
                        id: RuleId::new("rul_a1").unwrap(),
                        label: "Palatal".into(),
                        rule_source: "g -> d͡ʒ / _ i".into(),
                        vowels: vowels.clone(),
                        active: true,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_default.clone(),
                        citation_spelling: "w_default".into(),
                        underlying_ipa: Some("a k i".into()),
                        pos: Some("noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_start.clone(),
                        citation_spelling: "w_start".into(),
                        underlying_ipa: Some("a k i".into()),
                        pos: Some("noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_end.clone(),
                        citation_spelling: "w_end".into(),
                        underlying_ipa: Some("a k i".into()),
                        pos: Some("noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_aligned.clone(),
                        citation_spelling: "w_aligned".into(),
                        underlying_ipa: Some("a k i".into()),
                        pos: Some("noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_paused.clone(),
                        citation_spelling: "w_paused".into(),
                        underlying_ipa: Some("a k i".into()),
                        pos: Some("noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_only_b.clone(),
                        citation_spelling: "w_only_b".into(),
                        underlying_ipa: Some("a k i".into()),
                        pos: Some("noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_only_a.clone(),
                        citation_spelling: "w_only_a".into(),
                        underlying_ipa: Some("a k i".into()),
                        pos: Some("noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_deleted.clone(),
                        citation_spelling: "w_deleted".into(),
                        underlying_ipa: Some("a k i".into()),
                        pos: Some("noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_missing_broken.clone(),
                        citation_spelling: "NeveBroken".into(),
                        underlying_ipa: None,
                        pos: Some("proper_noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_missing_clean.clone(),
                        citation_spelling: "NeveClean".into(),
                        underlying_ipa: None,
                        pos: Some("proper_noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                ],
            })
            .unwrap();

        let evt_a0 = EventId::new("evt_formal_a_0").unwrap();
        let evt_a1 = EventId::new("evt_formal_a_1").unwrap();
        let evt_b_new = EventId::new("evt_only_in_b").unwrap();
        let evt_gone = EventId::new("evt_deleted_both").unwrap();

        let mut anchors = BTreeMap::new();
        // 1. DefaultStageStart -> omitted from `anchors`
        // 2. ExplicitStageStart
        anchors.insert(lex_start.clone(), FormationAnchor::StageStart);
        // 3. ExplicitStageEnd
        anchors.insert(lex_end.clone(), FormationAnchor::StageEnd);
        // 4. AlignedEventAnchor (evt_a0 exists in both A and B, reordered after evt_b_new in B)
        anchors.insert(lex_aligned.clone(), FormationAnchor::After(evt_a0.clone()));
        // 5. PausedAnchorEvent (evt_a0 is paused in B, still deterministically evaluable!)
        anchors.insert(lex_paused.clone(), FormationAnchor::Before(evt_a0.clone()));
        // 6. AnchorEventOnlyInCandidateB (evt_b_new ONLY in B -> NeedsAnchorReview, NEVER fallback A to StageStart!)
        anchors.insert(
            lex_only_b.clone(),
            FormationAnchor::After(evt_b_new.clone()),
        );
        // 7. AnchorEventOnlyInFormalA (evt_a1 dropped in B -> NeedsAnchorReview!)
        anchors.insert(lex_only_a.clone(), FormationAnchor::After(evt_a1));
        // 8. AnchorEventDeletedInBoth
        anchors.insert(
            lex_deleted.clone(),
            FormationAnchor::After(evt_gone.clone()),
        );
        // 9. Missing IPA + broken anchor -> primary NeedsAnchorReview + secondary ["missing_ipa"]!
        anchors.insert(lex_missing_broken.clone(), FormationAnchor::After(evt_gone));

        let report = session
            .evaluate_project_chain_evolution(Some(&CandidateChainOverride {
                steps: vec![
                    CandidateChainStep {
                        label: "New B event".into(),
                        rule_source: "k -> d / V _ V".into(),
                        vowels: vowels.clone(),
                        paused: false,
                        event_id: Some(evt_b_new),
                    },
                    CandidateChainStep {
                        label: "Paused voicing".into(),
                        rule_source: "k -> g / V _ V".into(),
                        vowels,
                        paused: true,
                        event_id: Some(evt_a0),
                    },
                ],
                lexeme_anchors: anchors,
            }))
            .unwrap();

        // Exact 5-bucket mutually exclusive partition invariant:
        assert_eq!(report.active_total, 10);
        assert_eq!(
            report.changed_a_vs_b
                + report.unchanged_a_vs_b
                + report.missing_ipa_count
                + report.needs_anchor_review_count
                + report.eval_error_count,
            report.active_total
        );
        assert_eq!(report.needs_anchor_review_count, 4);
        assert_eq!(report.missing_ipa_count, 1);
        assert_eq!(report.missing_ipa_any_count, 2);
        assert_eq!(report.eval_error_count, 0);
        assert!(report.homophony_baseline_incomplete);

        let row = |id: &LexemeId| report.rows.iter().find(|r| &r.lexeme_id == id).unwrap();

        assert_eq!(
            row(&lex_default).anchor_resolution,
            AnchorResolutionNote::DefaultStageStart
        );
        assert_eq!(
            row(&lex_start).anchor_resolution,
            AnchorResolutionNote::ExplicitStageStart
        );
        assert_eq!(
            row(&lex_end).anchor_resolution,
            AnchorResolutionNote::ExplicitStageEnd
        );
        assert_eq!(row(&lex_end).status, ProjectEvolutionEntryStatus::Unchanged);
        assert_eq!(
            row(&lex_aligned).anchor_resolution,
            AnchorResolutionNote::PausedAnchorEvent
        );
        assert_eq!(
            row(&lex_paused).anchor_resolution,
            AnchorResolutionNote::PausedAnchorEvent
        );
        // `lex_only_b`: MUST be NeedsAnchorReview and formal_a_segments MUST be None (NO silent StageStart fallback!)
        assert_eq!(
            row(&lex_only_b).anchor_resolution,
            AnchorResolutionNote::AnchorEventOnlyInCandidateB
        );
        assert_eq!(
            row(&lex_only_b).status,
            ProjectEvolutionEntryStatus::NeedsAnchorReview
        );
        assert!(row(&lex_only_b).formal_a_segments.is_none());
        assert!(!row(&lex_only_b).differs_a_vs_b);

        // `lex_only_a`: MUST be NeedsAnchorReview and candidate_b_segments MUST be None
        assert_eq!(
            row(&lex_only_a).anchor_resolution,
            AnchorResolutionNote::AnchorEventOnlyInFormalA
        );
        assert_eq!(
            row(&lex_only_a).status,
            ProjectEvolutionEntryStatus::NeedsAnchorReview
        );
        assert!(row(&lex_only_a).candidate_b_segments.is_none());

        // `lex_deleted`: MUST be NeedsAnchorReview with both sides None
        assert_eq!(
            row(&lex_deleted).anchor_resolution,
            AnchorResolutionNote::AnchorEventDeletedInBoth
        );
        assert_eq!(
            row(&lex_deleted).status,
            ProjectEvolutionEntryStatus::NeedsAnchorReview
        );
        assert!(row(&lex_deleted).formal_a_segments.is_none());
        assert!(row(&lex_deleted).candidate_b_segments.is_none());

        // `lex_missing_broken`: broken anchor NEVER hidden by MissingIpa!
        assert_eq!(
            row(&lex_missing_broken).status,
            ProjectEvolutionEntryStatus::NeedsAnchorReview
        );
        assert_eq!(
            row(&lex_missing_broken).secondary_reasons,
            vec!["missing_ipa".to_string()]
        );

        // `lex_missing_clean`: intentional MissingIpa stays clean
        assert_eq!(
            row(&lex_missing_clean).status,
            ProjectEvolutionEntryStatus::MissingIpa
        );

        session.close_project().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
