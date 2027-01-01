//! Project-scoped Formal A vs Candidate B chain evolution, $O(m \log k)$ homophony diff,
//! single-context watched passage & Canon checks, and adoption dependency digests.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use telysta_core::choices::{
    check_canon_constraints, evaluate_entry_in_stage, AuthorChoices, CanonCheckOutcome,
    CanonCheckStatus, CanonConstraint, FormAttribute, FormValue,
};
use telysta_core::diagnostic::{Diagnostic, DiagnosticCode};
use telysta_core::entity::{plan_v3_single_step_adoption, Lexeme, V3AdoptionPlan};
use telysta_core::history::{FormationAnchor, HistoricalStage};
use telysta_core::id::{
    BlockId, CandidateId, ConstraintId, EventId, LectId, LexemeId, OccurrenceId, ReferentId,
    RevisionId, RuleId, StageId, WatchId,
};
use telysta_core::phonology::RootGenerationStatus;
use telysta_core::sound_change::{NonMatchReason, SoundChangeRule, StepResult};
use telysta_core::variant::VariantRuleSet;
use telysta_storage::{Mutation, ProjectSnapshot};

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

pub(crate) fn find_char_span(
    haystack: &str,
    needle: &str,
    nth: usize,
) -> (Option<u32>, Option<u32>) {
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

pub(crate) fn compile_optional_variant_rule(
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
pub(crate) struct CompiledEvolutionContext {
    pub(crate) stage_a: HistoricalStage,
    pub(crate) variant_a: VariantRuleSet,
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

pub(crate) fn compile_evolution_context(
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
