//! Zero-IO deterministic morphology, word-formation, and inflection paradigm evaluator (`W3-Preview`).
//!
//! Core architectural invariants (strictly aligned with `04-词根词缀与形态系统.md` & `C31`):
//! 1. Never lock a language to a single global `languageType` switch: agglutinative nouns,
//!    fusional verbs, stem-alternation hybrids, and whole-word exceptions coexist inside the
//!    same language model.
//! 2. Derivation/compounding (forming new candidate lexemes) and inflection (realizing cells of
//!    the same lexeme) are strictly separated. Read-only previews NEVER write to storage
//!    (`preview_new_lexeme_count == 0`).
//! 3. Morpheme boundaries are stored exclusively in `morpheme_spans` metadata — separator glyphs
//!    like `-` or `+` are NEVER injected into IPA segment slices passed to `evaluate_entry_in_stage`.
//! 4. Historical sound changes apply from each form's explicit `FormationAnchor` (`C31`).
//! 5. Missing IPA or indeterminate allomorph conditions NEVER fabricate pronunciation — they
//!    honestly report `CellStatus::PendingUnknownInput`.

use crate::choices::{evaluate_entry_in_stage, AuthorChoices};
use crate::diagnostic::{Diagnostic, DiagnosticCode};
use crate::history::{FormationAnchor, HistoricalStage};
use crate::id::{LexemeId, StageId};
use crate::sound_change::StepResult;
use crate::variant::VariantRuleSet;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Open key-value grammatical feature bundle (e.g. `{ "number": "pl", "case": "loc" }`).
/// Semantic keys are strictly decoupled from UI locale labels.
pub type MorphFeatureBundle = BTreeMap<String, String>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AffixPosition {
    Prefix,
    Suffix,
    Circumfix,
    StemSelect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MorphemeRole {
    Root,
    Stem,
    Prefix,
    Suffix,
    CircumfixLeft,
    CircumfixRight,
    CompoundMember,
    WholeWordException,
}

/// Segment-level morpheme provenance span kept strictly outside IPA segment strings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MorphemeSpan {
    pub label: String,
    pub role: MorphemeRole,
    pub start: usize,
    pub end: usize,
    #[serde(default)]
    pub rule_id: Option<String>,
}

/// Allomorph selection condition inspected purely from declared stem/lexeme metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AllomorphCondition {
    StemFinalSegmentIn {
        segments: Vec<String>,
    },
    StemLastVowelIn {
        vowel_inventory: Vec<String>,
        matching_vowels: Vec<String>,
    },
    PosIn {
        pos: Vec<String>,
    },
    ParadigmClassIn {
        classes: Vec<String>,
    },
}

/// Stem option belonging to a lexeme (separating citation form from inflecting stems).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StemSpec {
    pub id: String,
    pub spelling: String,
    #[serde(default)]
    pub segments: Option<Vec<String>>,
    /// Grammatical features inherently realized by selecting this stem (e.g. `telen` -> `{number: pl}`).
    #[serde(default)]
    pub realized_features: MorphFeatureBundle,
    #[serde(default)]
    pub priority: i32,
}

/// Single realization rule capable of expressing agglutinative slots, fusional cumulative exponence,
/// circumfixes, explicit zero realization (`segments: Some(vec![])`), and conditioned allomorphs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RealizationRule {
    pub id: String,
    #[serde(default)]
    pub pos_scope: Vec<String>,
    #[serde(default)]
    pub paradigm_class: Option<String>,
    /// One or more features realized jointly by this rule (cumulative exponence when len > 1).
    pub feature_set: MorphFeatureBundle,
    pub position: AffixPosition,
    /// Optional ordering rank among prefixes/suffixes (lower applies closer to slot index 0).
    #[serde(default)]
    pub slot_order: i32,
    /// Optional stem ID required/selected by this rule.
    #[serde(default)]
    pub stem_id: Option<String>,
    /// Affix IPA segments (`Some(vec![])` denotes explicit zero marking `∅`; `None` means unknown).
    #[serde(default)]
    pub segments: Option<Vec<String>>,
    /// Surface spelling piece (`""` with `segments: Some(vec![])` renders notation `∅`).
    #[serde(default)]
    pub spelling_piece: String,
    /// Optional right-half pieces for `AffixPosition::Circumfix`.
    #[serde(default)]
    pub right_segments: Option<Vec<String>>,
    #[serde(default)]
    pub right_spelling_piece: Option<String>,
    #[serde(default)]
    pub condition: Option<AllomorphCondition>,
    #[serde(default)]
    pub priority: i32,
    #[serde(default)]
    pub variant_tag: Option<String>,
}

/// Explicit whole-word exception taking precedence over productive realization rules while keeping
/// the rule prediction visible side-by-side for author comparison.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WholeWordException {
    pub feature_bundle: MorphFeatureBundle,
    #[serde(default)]
    pub stage_id: Option<StageId>,
    #[serde(default)]
    pub segments: Option<Vec<String>>,
    pub spelling: String,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub variant_tag: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CellStatus {
    Realized { zero_marked: bool },
    MissingRule { uncovered_features: Vec<String> },
    ForbiddenCell { reason: String },
    PendingUnknownInput { reason: String },
    PriorityConflict { rule_ids: Vec<String> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParadigmAxisValue {
    pub key: String,
    pub label_zh: String,
    pub label_en: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParadigmAxis {
    pub feature_key: String,
    pub label_zh: String,
    pub label_en: String,
    pub values: Vec<ParadigmAxisValue>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForbiddenCellSpec {
    pub feature_bundle: MorphFeatureBundle,
    pub reason: String,
}

/// Complete specification of a paradigm preview evaluation (zero DB writes).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InflectionParadigmSpec {
    pub scheme_id: String,
    pub scheme_label_zh: String,
    pub scheme_label_en: String,
    pub lexeme_id: LexemeId,
    pub citation_spelling: String,
    pub pos: String,
    #[serde(default)]
    pub paradigm_class: Option<String>,
    pub stems: Vec<StemSpec>,
    pub axes: Vec<ParadigmAxis>,
    pub rules: Vec<RealizationRule>,
    #[serde(default)]
    pub forbidden_cells: Vec<ForbiddenCellSpec>,
    #[serde(default)]
    pub exceptions: Vec<WholeWordException>,
    #[serde(default)]
    pub formation_anchor: Option<FormationAnchor>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VariantRealization {
    pub variant_tag: Option<String>,
    pub selected_stem_id: String,
    pub selected_stem_spelling: String,
    pub affix_notation: String,
    pub segmented_spelling: String,
    pub surface_spelling: String,
    pub underlying_segments: Option<Vec<String>>,
    pub evolved_segments: Option<Vec<String>>,
    pub morpheme_spans: Vec<MorphemeSpan>,
    pub applied_rule_ids: Vec<String>,
    pub historical_steps: Vec<StepResult>,
}

/// Single evaluated paradigm cell shared verbatim between Matrix view and Slot view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WordFormCell {
    pub cell_key: String,
    pub features: MorphFeatureBundle,
    pub status: CellStatus,
    pub selected_stem_id: Option<String>,
    pub selected_stem_spelling: Option<String>,
    pub affix_notation: String,
    pub segmented_spelling: Option<String>,
    pub surface_spelling: Option<String>,
    pub underlying_segments: Option<Vec<String>>,
    pub evolved_segments: Option<Vec<String>>,
    pub morpheme_spans: Vec<MorphemeSpan>,
    pub applied_rule_ids: Vec<String>,
    pub historical_steps: Vec<StepResult>,
    /// True when surface form comes from a `WholeWordException`.
    pub is_exception: bool,
    pub exception_note: Option<String>,
    /// Productive rule prediction preserved alongside `WholeWordException` for transparent diffing.
    pub rule_predicted_spelling: Option<String>,
    pub rule_predicted_segments: Option<Vec<String>>,
    /// Coexisting explicit variants (distinct `variant_tag`s at equal priority).
    pub alternate_variants: Vec<VariantRealization>,
    /// Always 0 in read-only preview mode (`W3-Preview`).
    pub preview_new_lexeme_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InflectionParadigmPreview {
    pub scheme_id: String,
    pub scheme_label_zh: String,
    pub scheme_label_en: String,
    pub lexeme_id: LexemeId,
    pub citation_spelling: String,
    pub pos: String,
    pub axes: Vec<ParadigmAxis>,
    pub cells: Vec<WordFormCell>,
    /// Strictly 0 for read-only previews.
    pub preview_new_lexeme_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WordFormationKind {
    PrefixDerivation,
    SuffixDerivation,
    Compound,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WordFormationRule {
    pub id: String,
    pub kind: WordFormationKind,
    pub result_pos: String,
    #[serde(default)]
    pub affix_segments: Option<Vec<String>>,
    #[serde(default)]
    pub affix_spelling: String,
    #[serde(default)]
    pub gloss_template_zh: String,
    #[serde(default)]
    pub gloss_template_en: String,
    #[serde(default)]
    pub formation_anchor: Option<FormationAnchor>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WordFormationInput {
    pub base_lexeme_id: LexemeId,
    pub base_spelling: String,
    #[serde(default)]
    pub base_segments: Option<Vec<String>>,
    pub base_pos: String,
    #[serde(default)]
    pub base_gloss_zh: Option<String>,
    #[serde(default)]
    pub base_gloss_en: Option<String>,
    #[serde(default)]
    pub second_lexeme_id: Option<LexemeId>,
    #[serde(default)]
    pub second_spelling: Option<String>,
    #[serde(default)]
    pub second_segments: Option<Vec<String>>,
    #[serde(default)]
    pub second_gloss_zh: Option<String>,
    #[serde(default)]
    pub second_gloss_en: Option<String>,
    pub rule: WordFormationRule,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WordFormationPreview {
    pub status: CellStatus,
    pub kind: WordFormationKind,
    pub source_lexeme_ids: Vec<LexemeId>,
    pub result_pos: String,
    pub derived_spelling: String,
    pub segmented_spelling: String,
    pub gloss_zh: String,
    pub gloss_en: String,
    pub underlying_segments: Option<Vec<String>>,
    pub evolved_segments: Option<Vec<String>>,
    pub morpheme_spans: Vec<MorphemeSpan>,
    pub formation_anchor: FormationAnchor,
    pub historical_steps: Vec<StepResult>,
    /// Strictly 0 for read-only previews.
    pub preview_new_lexeme_count: usize,
}

/// Optional historical evolution context wired directly into `choices::evaluate_entry_in_stage`.
pub struct MorphologyEvolutionContext<'a> {
    pub stage: &'a HistoricalStage,
    pub variant: &'a VariantRuleSet,
    pub choices: &'a AuthorChoices,
}

/// Validate that a derivation/compounding provenance graph is strictly acyclic (DAG).
/// Rejects self-loops (`A -> A`) and multi-hop cycles (`A -> B -> A`) while allowing convergent
/// homophony and diamond compounds (`A -> B, A -> C, B+C -> D`).
pub fn validate_derivation_dag(edges: &[(LexemeId, Vec<LexemeId>)]) -> Result<(), Diagnostic> {
    let mut parents_by_node: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (child, parents) in edges {
        let entry = parents_by_node.entry(child.as_str()).or_default();
        for parent in parents {
            if parent.as_str() == child.as_str() {
                return Err(Diagnostic::error(DiagnosticCode::TimelineCycleDetected)
                    .with_param("detail", "derivation_self_cycle")
                    .with_param("lexemeId", child.as_str()));
            }
            entry.insert(parent.as_str());
        }
    }

    // 0 = unvisited, 1 = visiting (active recursion stack), 2 = verified acyclic.
    let mut state: BTreeMap<&str, u8> = BTreeMap::new();
    let all_nodes: Vec<&str> = parents_by_node.keys().copied().collect();

    fn dfs<'a>(
        node: &'a str,
        graph: &BTreeMap<&'a str, BTreeSet<&'a str>>,
        state: &mut BTreeMap<&'a str, u8>,
    ) -> Result<(), String> {
        state.insert(node, 1);
        if let Some(parents) = graph.get(node) {
            for &parent in parents {
                match state.get(parent).copied().unwrap_or(0) {
                    1 => return Err(format!("{node}->{parent}")),
                    0 => dfs(parent, graph, state)?,
                    _ => {}
                }
            }
        }
        state.insert(node, 2);
        Ok(())
    }

    for node in all_nodes {
        if state.get(node).copied().unwrap_or(0) == 0 {
            if let Err(cycle_edge) = dfs(node, &parents_by_node, &mut state) {
                return Err(Diagnostic::error(DiagnosticCode::TimelineCycleDetected)
                    .with_param("detail", "derivation_cycle")
                    .with_param("edge", cycle_edge));
            }
        }
    }
    Ok(())
}

fn render_gloss_template(
    template: &str,
    base: &str,
    second: Option<&str>,
    fallback: &str,
) -> String {
    let trimmed = template.trim();
    if trimmed.is_empty() {
        return fallback.to_string();
    }
    let out = trimmed.replace("{base}", base);
    if let Some(sec) = second {
        out.replace("{second}", sec)
    } else {
        out
    }
}

/// Evaluate a pure read-only prefix derivation, suffix derivation, or compound (`W3-Preview`).
/// Never writes to storage (`preview_new_lexeme_count == 0`).
pub fn evaluate_word_formation(
    input: &WordFormationInput,
    evo: Option<&MorphologyEvolutionContext<'_>>,
) -> Result<WordFormationPreview, Diagnostic> {
    let anchor = input
        .rule
        .formation_anchor
        .clone()
        .unwrap_or(FormationAnchor::StageStart);

    let mut source_lexeme_ids = vec![input.base_lexeme_id.clone()];
    let mut morpheme_spans = Vec::new();
    let mut unknown_reason: Option<String> = None;

    let (derived_spelling, segmented_spelling, underlying_segments) = match input.rule.kind {
        WordFormationKind::PrefixDerivation => {
            let aff_sp = input.rule.affix_spelling.trim();
            let derived_sp = format!("{aff_sp}{}", input.base_spelling);
            let seg_sp = if aff_sp.is_empty() {
                input.base_spelling.clone()
            } else {
                format!("{aff_sp}-{}", input.base_spelling)
            };
            let segs = match (&input.rule.affix_segments, &input.base_segments) {
                (Some(aff), Some(base)) if !base.is_empty() => {
                    let mut out = Vec::with_capacity(aff.len() + base.len());
                    if !aff.is_empty() {
                        morpheme_spans.push(MorphemeSpan {
                            label: if aff_sp.is_empty() {
                                aff.join("")
                            } else {
                                format!("{aff_sp}-")
                            },
                            role: MorphemeRole::Prefix,
                            start: 0,
                            end: aff.len(),
                            rule_id: Some(input.rule.id.clone()),
                        });
                        out.extend(aff.iter().cloned());
                    }
                    let base_start = out.len();
                    out.extend(base.iter().cloned());
                    morpheme_spans.push(MorphemeSpan {
                        label: input.base_spelling.clone(),
                        role: MorphemeRole::Root,
                        start: base_start,
                        end: out.len(),
                        rule_id: None,
                    });
                    Some(out)
                }
                (_, None) => {
                    unknown_reason = Some("missing_base_ipa".to_string());
                    None
                }
                (_, Some(base)) if base.is_empty() => {
                    unknown_reason = Some("missing_base_ipa".to_string());
                    None
                }
                (None, _) => {
                    unknown_reason = Some("missing_affix_ipa".to_string());
                    None
                }
                (Some(_), Some(_)) => unreachable!("covered above"),
            };
            (derived_sp, seg_sp, segs)
        }
        WordFormationKind::SuffixDerivation => {
            let aff_sp = input.rule.affix_spelling.trim();
            let derived_sp = format!("{}{aff_sp}", input.base_spelling);
            let seg_sp = if aff_sp.is_empty() {
                input.base_spelling.clone()
            } else {
                format!("{}-{aff_sp}", input.base_spelling)
            };
            let segs = match (&input.base_segments, &input.rule.affix_segments) {
                (Some(base), Some(aff)) if !base.is_empty() => {
                    let mut out = Vec::with_capacity(base.len() + aff.len());
                    out.extend(base.iter().cloned());
                    morpheme_spans.push(MorphemeSpan {
                        label: input.base_spelling.clone(),
                        role: MorphemeRole::Root,
                        start: 0,
                        end: out.len(),
                        rule_id: None,
                    });
                    if !aff.is_empty() {
                        let aff_start = out.len();
                        out.extend(aff.iter().cloned());
                        morpheme_spans.push(MorphemeSpan {
                            label: if aff_sp.is_empty() {
                                aff.join("")
                            } else {
                                format!("-{aff_sp}")
                            },
                            role: MorphemeRole::Suffix,
                            start: aff_start,
                            end: out.len(),
                            rule_id: Some(input.rule.id.clone()),
                        });
                    }
                    Some(out)
                }
                (None, _) => {
                    unknown_reason = Some("missing_base_ipa".to_string());
                    None
                }
                (Some(base), _) if base.is_empty() => {
                    unknown_reason = Some("missing_base_ipa".to_string());
                    None
                }
                (_, None) => {
                    unknown_reason = Some("missing_affix_ipa".to_string());
                    None
                }
                (Some(_), Some(_)) => unreachable!("covered above"),
            };
            (derived_sp, seg_sp, segs)
        }
        WordFormationKind::Compound => {
            let sec_sp = input.second_spelling.as_deref().unwrap_or("").trim();
            if let Some(sec_id) = input.second_lexeme_id.as_ref() {
                source_lexeme_ids.push(sec_id.clone());
            }
            if sec_sp.is_empty() {
                return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "missing_compound_second_member"));
            }
            let derived_sp = format!("{}{sec_sp}", input.base_spelling);
            let seg_sp = format!("{}+{sec_sp}", input.base_spelling);
            let segs = match (&input.base_segments, &input.second_segments) {
                (Some(first), Some(second)) if !first.is_empty() && !second.is_empty() => {
                    let mut out = Vec::with_capacity(first.len() + second.len());
                    out.extend(first.iter().cloned());
                    morpheme_spans.push(MorphemeSpan {
                        label: input.base_spelling.clone(),
                        role: MorphemeRole::CompoundMember,
                        start: 0,
                        end: out.len(),
                        rule_id: None,
                    });
                    let sec_start = out.len();
                    out.extend(second.iter().cloned());
                    morpheme_spans.push(MorphemeSpan {
                        label: sec_sp.to_string(),
                        role: MorphemeRole::CompoundMember,
                        start: sec_start,
                        end: out.len(),
                        rule_id: Some(input.rule.id.clone()),
                    });
                    Some(out)
                }
                (None, _) => {
                    unknown_reason = Some("missing_base_ipa".to_string());
                    None
                }
                (Some(first), _) if first.is_empty() => {
                    unknown_reason = Some("missing_base_ipa".to_string());
                    None
                }
                (_, None) | (_, Some(_)) => {
                    unknown_reason = Some("missing_second_member_ipa".to_string());
                    None
                }
            };
            (derived_sp, seg_sp, segs)
        }
    };

    let base_zh = input
        .base_gloss_zh
        .as_deref()
        .unwrap_or(&input.base_spelling);
    let base_en = input
        .base_gloss_en
        .as_deref()
        .unwrap_or(&input.base_spelling);
    let sec_zh = input
        .second_gloss_zh
        .as_deref()
        .or(input.second_spelling.as_deref());
    let sec_en = input
        .second_gloss_en
        .as_deref()
        .or(input.second_spelling.as_deref());

    let fallback_zh = match (input.rule.kind, sec_zh) {
        (WordFormationKind::Compound, Some(s)) => format!("{base_zh}·{s}"),
        _ => base_zh.to_string(),
    };
    let fallback_en = match (input.rule.kind, sec_en) {
        (WordFormationKind::Compound, Some(s)) => format!("{base_en}-{s}"),
        _ => base_en.to_string(),
    };
    let gloss_zh =
        render_gloss_template(&input.rule.gloss_template_zh, base_zh, sec_zh, &fallback_zh);
    let gloss_en =
        render_gloss_template(&input.rule.gloss_template_en, base_en, sec_en, &fallback_en);

    let (evolved_segments, historical_steps) = match (&underlying_segments, evo) {
        (Some(segs), Some(ctx)) => {
            let eval = evaluate_entry_in_stage(
                &input.base_lexeme_id,
                &derived_spelling,
                Some(segs.as_slice()),
                &anchor,
                ctx.stage,
                ctx.variant,
                ctx.choices,
            )?;
            (eval.displayed_pronunciation, eval.steps)
        }
        (Some(segs), None) => (Some(segs.clone()), Vec::new()),
        (None, _) => (None, Vec::new()),
    };

    let status = if let Some(reason) = unknown_reason {
        CellStatus::PendingUnknownInput { reason }
    } else {
        let zero_marked = match input.rule.kind {
            WordFormationKind::Compound => false,
            _ => input
                .rule
                .affix_segments
                .as_ref()
                .map(|s| s.is_empty())
                .unwrap_or(false),
        };
        CellStatus::Realized { zero_marked }
    };

    Ok(WordFormationPreview {
        status,
        kind: input.rule.kind,
        source_lexeme_ids,
        result_pos: input.rule.result_pos.clone(),
        derived_spelling,
        segmented_spelling,
        gloss_zh,
        gloss_en,
        underlying_segments,
        evolved_segments,
        morpheme_spans,
        formation_anchor: anchor,
        historical_steps,
        preview_new_lexeme_count: 0,
    })
}

enum ConditionEval {
    Matched,
    NotMatched,
    UnknownInput(String),
}

fn evaluate_condition(
    cond: &AllomorphCondition,
    stem: &StemSpec,
    pos: &str,
    paradigm_class: Option<&str>,
) -> ConditionEval {
    match cond {
        AllomorphCondition::StemFinalSegmentIn { segments } => match stem.segments.as_deref() {
            Some(segs) if !segs.is_empty() => {
                if let Some(last) = segs.last() {
                    if segments.iter().any(|s| s == last) {
                        ConditionEval::Matched
                    } else {
                        ConditionEval::NotMatched
                    }
                } else {
                    ConditionEval::UnknownInput(
                        "missing_stem_ipa_for_allomorph_condition".to_string(),
                    )
                }
            }
            _ => {
                ConditionEval::UnknownInput("missing_stem_ipa_for_allomorph_condition".to_string())
            }
        },
        AllomorphCondition::StemLastVowelIn {
            vowel_inventory,
            matching_vowels,
        } => match stem.segments.as_deref() {
            Some(segs) if !segs.is_empty() => {
                if let Some(last_v) = segs
                    .iter()
                    .rev()
                    .find(|seg| vowel_inventory.iter().any(|v| v == *seg))
                {
                    if matching_vowels.iter().any(|m| m == last_v) {
                        ConditionEval::Matched
                    } else {
                        ConditionEval::NotMatched
                    }
                } else {
                    ConditionEval::NotMatched
                }
            }
            _ => ConditionEval::UnknownInput("missing_stem_ipa_for_vowel_harmony".to_string()),
        },
        AllomorphCondition::PosIn { pos: allowed } => {
            if allowed.iter().any(|p| p == pos) {
                ConditionEval::Matched
            } else {
                ConditionEval::NotMatched
            }
        }
        AllomorphCondition::ParadigmClassIn { classes } => match paradigm_class {
            Some(cls) if classes.iter().any(|c| c == cls) => ConditionEval::Matched,
            _ => ConditionEval::NotMatched,
        },
    }
}

fn feature_subset_matches(sub: &MorphFeatureBundle, target: &MorphFeatureBundle) -> bool {
    sub.iter().all(|(k, v)| target.get(k) == Some(v))
}

fn build_cell_combinations(axes: &[ParadigmAxis]) -> Vec<MorphFeatureBundle> {
    let mut acc: Vec<MorphFeatureBundle> = vec![BTreeMap::new()];
    for axis in axes {
        let mut next = Vec::new();
        for bundle in &acc {
            for val in &axis.values {
                let mut cloned = bundle.clone();
                cloned.insert(axis.feature_key.clone(), val.key.clone());
                next.push(cloned);
            }
        }
        acc = next;
    }
    acc
}

fn format_cell_key(axes: &[ParadigmAxis], bundle: &MorphFeatureBundle) -> String {
    axes.iter()
        .filter_map(|a| {
            bundle
                .get(&a.feature_key)
                .map(|v| format!("{}={v}", a.feature_key))
        })
        .collect::<Vec<_>>()
        .join("|")
}

/// Select the best stem for `target_features`.
/// Prefers stems that match a larger subset of `target_features`, then higher `priority`.
fn select_stem<'a>(stems: &'a [StemSpec], target: &MorphFeatureBundle) -> Option<&'a StemSpec> {
    let mut best: Option<&'a StemSpec> = None;
    for stem in stems {
        if !feature_subset_matches(&stem.realized_features, target) {
            continue;
        }
        let replace = match best {
            None => true,
            Some(cur) => {
                (stem.realized_features.len(), stem.priority)
                    > (cur.realized_features.len(), cur.priority)
            }
        };
        if replace {
            best = Some(stem);
        }
    }
    best
}

struct RuleCoverSolution<'a> {
    rules: Vec<&'a RealizationRule>,
    total_priority: i64,
    total_specificity: usize,
    rule_count: usize,
}

/// Exact deterministic non-overlapping feature-cover solver for a cell's remaining features.
/// Ensures a single feature is NEVER realized twice (e.g. fusional `-is` covers `{number, case}`
/// cleanly without also firing `{number}` or `{case}` slots; hybrid plural stem `telen` already
/// covers `{number: pl}` so `-ri` is never appended).
fn solve_feature_cover<'a>(
    remaining: &BTreeSet<String>,
    candidates: &[&'a RealizationRule],
) -> Vec<RuleCoverSolution<'a>> {
    fn recurse<'a>(
        idx: usize,
        uncovered: &BTreeSet<String>,
        candidates: &[&'a RealizationRule],
        chosen: &mut Vec<&'a RealizationRule>,
        out: &mut Vec<RuleCoverSolution<'a>>,
    ) {
        if uncovered.is_empty() {
            let total_priority = chosen.iter().map(|r| i64::from(r.priority)).sum();
            let total_specificity = chosen.iter().map(|r| r.feature_set.len()).sum();
            out.push(RuleCoverSolution {
                rules: chosen.clone(),
                total_priority,
                total_specificity,
                rule_count: chosen.len(),
            });
            return;
        }
        if idx >= candidates.len() {
            return;
        }
        let rule = candidates[idx];
        let rule_keys: BTreeSet<&str> = rule.feature_set.keys().map(String::as_str).collect();
        if !rule_keys.is_empty() && rule_keys.iter().all(|k| uncovered.contains(*k)) {
            let mut next_uncovered = uncovered.clone();
            for k in &rule_keys {
                next_uncovered.remove(*k);
            }
            chosen.push(rule);
            recurse(idx + 1, &next_uncovered, candidates, chosen, out);
            chosen.pop();
        }
        recurse(idx + 1, uncovered, candidates, chosen, out);
    }

    let mut chosen = Vec::new();
    let mut all = Vec::new();
    recurse(0, remaining, candidates, &mut chosen, &mut all);
    if all.is_empty() {
        return all;
    }
    // Prefer higher total priority, then more cumulative (fewer rules covering same features), then higher specificity.
    all.sort_by(|a, b| {
        b.total_priority
            .cmp(&a.total_priority)
            .then_with(|| a.rule_count.cmp(&b.rule_count))
            .then_with(|| b.total_specificity.cmp(&a.total_specificity))
    });
    let best_key = (
        all[0].total_priority,
        all[0].rule_count,
        all[0].total_specificity,
    );
    all.into_iter()
        .filter(|s| (s.total_priority, s.rule_count, s.total_specificity) == best_key)
        .collect()
}

fn realize_from_rules(
    lexeme_id: &LexemeId,
    stem: &StemSpec,
    rules: &[&RealizationRule],
    anchor: &FormationAnchor,
    evo: Option<&MorphologyEvolutionContext<'_>>,
) -> Result<(VariantRealization, bool, Option<String>), Diagnostic> {
    let mut prefixes: Vec<&RealizationRule> = rules
        .iter()
        .copied()
        .filter(|r| matches!(r.position, AffixPosition::Prefix | AffixPosition::Circumfix))
        .collect();
    prefixes.sort_by(|a, b| {
        a.slot_order
            .cmp(&b.slot_order)
            .then_with(|| a.id.cmp(&b.id))
    });

    let mut suffixes: Vec<&RealizationRule> = rules
        .iter()
        .copied()
        .filter(|r| matches!(r.position, AffixPosition::Suffix | AffixPosition::Circumfix))
        .collect();
    suffixes.sort_by(|a, b| {
        a.slot_order
            .cmp(&b.slot_order)
            .then_with(|| a.id.cmp(&b.id))
    });

    let mut ordered_affix_rules: Vec<&RealizationRule> = rules
        .iter()
        .copied()
        .filter(|r| r.position != AffixPosition::StemSelect)
        .collect();
    ordered_affix_rules.sort_by(|a, b| {
        a.slot_order
            .cmp(&b.slot_order)
            .then_with(|| a.position.cmp(&b.position))
            .then_with(|| a.id.cmp(&b.id))
    });

    // Build affix notation (explicit `∅` for zero realization; joined by `+` across slots).
    let mut notation_parts = Vec::new();
    let mut any_non_zero_affix = false;
    for r in &ordered_affix_rules {
        match r.position {
            AffixPosition::Circumfix => {
                let left = if r.spelling_piece.is_empty() {
                    "∅"
                } else {
                    any_non_zero_affix = true;
                    r.spelling_piece.as_str()
                };
                let right = r
                    .right_spelling_piece
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .inspect(|_| {
                        any_non_zero_affix = true;
                    })
                    .unwrap_or("∅");
                notation_parts.push(format!("{left}…{right}"));
            }
            AffixPosition::Prefix | AffixPosition::Suffix => {
                let is_zero = r.spelling_piece.is_empty()
                    && r.segments.as_ref().map(|s| s.is_empty()).unwrap_or(true);
                if is_zero {
                    notation_parts.push("∅".to_string());
                } else {
                    any_non_zero_affix = true;
                    if !r.spelling_piece.is_empty() {
                        notation_parts.push(r.spelling_piece.clone());
                    } else if let Some(segs) = &r.segments {
                        notation_parts.push(segs.join(""));
                    }
                }
            }
            AffixPosition::StemSelect => {}
        }
    }
    let affix_notation = if notation_parts.is_empty() {
        "∅".to_string()
    } else {
        notation_parts.join("+")
    };

    // Build surface spelling & segmented spelling (`mir-ta-mi-n`, `talen-ri-tu`, etc.).
    let mut surface_spelling = String::new();
    let mut seg_pieces = Vec::new();
    for p in &prefixes {
        if !p.spelling_piece.is_empty() {
            surface_spelling.push_str(&p.spelling_piece);
            seg_pieces.push(p.spelling_piece.clone());
        }
    }
    surface_spelling.push_str(&stem.spelling);
    seg_pieces.push(stem.spelling.clone());
    for s in &suffixes {
        let piece = if s.position == AffixPosition::Circumfix {
            s.right_spelling_piece.as_deref().unwrap_or("")
        } else {
            s.spelling_piece.as_str()
        };
        if !piece.is_empty() {
            surface_spelling.push_str(piece);
            seg_pieces.push(piece.to_string());
        }
    }
    let segmented_spelling = seg_pieces.join("-");

    // Assemble raw IPA segments + clean `morpheme_spans` metadata (never injecting `-` or `+`!).
    let mut missing_ipa_reason: Option<String> = None;
    let mut raw_segments: Vec<String> = Vec::new();
    let mut morpheme_spans: Vec<MorphemeSpan> = Vec::new();

    if stem.segments.as_ref().map(|s| s.is_empty()).unwrap_or(true) {
        missing_ipa_reason = Some("missing_stem_ipa".to_string());
    } else {
        for p in &prefixes {
            match &p.segments {
                Some(segs) => {
                    if !segs.is_empty() {
                        let start = raw_segments.len();
                        raw_segments.extend(segs.iter().cloned());
                        morpheme_spans.push(MorphemeSpan {
                            label: if p.spelling_piece.is_empty() {
                                segs.join("")
                            } else {
                                p.spelling_piece.clone()
                            },
                            role: if p.position == AffixPosition::Circumfix {
                                MorphemeRole::CircumfixLeft
                            } else {
                                MorphemeRole::Prefix
                            },
                            start,
                            end: raw_segments.len(),
                            rule_id: Some(p.id.clone()),
                        });
                    }
                }
                None => {
                    missing_ipa_reason = Some(format!("missing_affix_ipa:{}", p.id));
                    break;
                }
            }
        }
        if missing_ipa_reason.is_none() {
            let stem_segs = stem.segments.as_ref().expect("checked non-empty");
            let start = raw_segments.len();
            raw_segments.extend(stem_segs.iter().cloned());
            morpheme_spans.push(MorphemeSpan {
                label: stem.spelling.clone(),
                role: MorphemeRole::Stem,
                start,
                end: raw_segments.len(),
                rule_id: None,
            });

            for s in &suffixes {
                let segs_opt = if s.position == AffixPosition::Circumfix {
                    &s.right_segments
                } else {
                    &s.segments
                };
                match segs_opt {
                    Some(segs) => {
                        if !segs.is_empty() {
                            let start = raw_segments.len();
                            raw_segments.extend(segs.iter().cloned());
                            let lbl = if s.position == AffixPosition::Circumfix {
                                s.right_spelling_piece
                                    .clone()
                                    .unwrap_or_else(|| segs.join(""))
                            } else if !s.spelling_piece.is_empty() {
                                s.spelling_piece.clone()
                            } else {
                                segs.join("")
                            };
                            morpheme_spans.push(MorphemeSpan {
                                label: lbl,
                                role: if s.position == AffixPosition::Circumfix {
                                    MorphemeRole::CircumfixRight
                                } else {
                                    MorphemeRole::Suffix
                                },
                                start,
                                end: raw_segments.len(),
                                rule_id: Some(s.id.clone()),
                            });
                        }
                    }
                    None => {
                        missing_ipa_reason = Some(format!("missing_affix_ipa:{}", s.id));
                        break;
                    }
                }
            }
        }
    }

    let underlying_segments = if missing_ipa_reason.is_none() {
        Some(raw_segments)
    } else {
        morpheme_spans.clear();
        None
    };

    let (evolved_segments, historical_steps) = match (&underlying_segments, evo) {
        (Some(segs), Some(ctx)) => {
            let eval = evaluate_entry_in_stage(
                lexeme_id,
                &surface_spelling,
                Some(segs.as_slice()),
                anchor,
                ctx.stage,
                ctx.variant,
                ctx.choices,
            )?;
            (eval.displayed_pronunciation, eval.steps)
        }
        (Some(segs), None) => (Some(segs.clone()), Vec::new()),
        (None, _) => (None, Vec::new()),
    };

    let variant_tags: Vec<&str> = ordered_affix_rules
        .iter()
        .filter_map(|r| r.variant_tag.as_deref())
        .collect();
    let variant_tag = if variant_tags.is_empty() {
        None
    } else {
        Some(variant_tags.join("+"))
    };

    let realization = VariantRealization {
        variant_tag,
        selected_stem_id: stem.id.clone(),
        selected_stem_spelling: stem.spelling.clone(),
        affix_notation,
        segmented_spelling,
        surface_spelling,
        underlying_segments,
        evolved_segments,
        morpheme_spans,
        applied_rule_ids: ordered_affix_rules.iter().map(|r| r.id.clone()).collect(),
        historical_steps,
    };

    Ok((realization, !any_non_zero_affix, missing_ipa_reason))
}

/// Evaluate a complete inflection paradigm (Matrix and Slot views consume this exact output).
/// Strictly zero-IO and read-only (`preview_new_lexeme_count == 0`).
pub fn evaluate_inflection_paradigm(
    spec: &InflectionParadigmSpec,
    evo: Option<&MorphologyEvolutionContext<'_>>,
) -> Result<InflectionParadigmPreview, Diagnostic> {
    let anchor = spec
        .formation_anchor
        .clone()
        .unwrap_or(FormationAnchor::StageStart);
    let current_stage_id = evo.map(|c| &c.stage.id);

    let combinations = build_cell_combinations(&spec.axes);
    let mut cells = Vec::with_capacity(combinations.len());

    for features in combinations {
        let cell_key = format_cell_key(&spec.axes, &features);

        // Step 1: Paradigm gap / forbidden feature combination check.
        if let Some(forb) = spec
            .forbidden_cells
            .iter()
            .find(|f| feature_subset_matches(&f.feature_bundle, &features))
        {
            cells.push(WordFormCell {
                cell_key,
                features,
                status: CellStatus::ForbiddenCell {
                    reason: forb.reason.clone(),
                },
                selected_stem_id: None,
                selected_stem_spelling: None,
                affix_notation: "—".to_string(),
                segmented_spelling: None,
                surface_spelling: None,
                underlying_segments: None,
                evolved_segments: None,
                morpheme_spans: Vec::new(),
                applied_rule_ids: Vec::new(),
                historical_steps: Vec::new(),
                is_exception: false,
                exception_note: None,
                rule_predicted_spelling: None,
                rule_predicted_segments: None,
                alternate_variants: Vec::new(),
                preview_new_lexeme_count: 0,
            });
            continue;
        }

        // Step 2: Select stem & compute productive rule realization (always computed so exceptions
        // still expose rule predictions side-by-side!).
        let selected_stem = select_stem(&spec.stems, &features);
        let rule_eval_status: Option<CellStatus>;
        let mut rule_primary: Option<VariantRealization> = None;
        let mut rule_alternates: Vec<VariantRealization> = Vec::new();

        if let Some(stem) = selected_stem {
            let mut remaining: BTreeSet<String> = features.keys().cloned().collect();
            for k in stem.realized_features.keys() {
                remaining.remove(k);
            }

            // Collect rules eligible for this cell & stem.
            let mut unknown_cond_reason: Option<String> = None;
            let mut eligible: Vec<&RealizationRule> = Vec::new();
            for rule in &spec.rules {
                if !rule.pos_scope.is_empty() && !rule.pos_scope.iter().any(|p| p == &spec.pos) {
                    continue;
                }
                if let Some(req_cls) = &rule.paradigm_class {
                    if spec.paradigm_class.as_deref() != Some(req_cls.as_str()) {
                        continue;
                    }
                }
                if let Some(req_stem) = &rule.stem_id {
                    if req_stem != &stem.id {
                        continue;
                    }
                }
                if !feature_subset_matches(&rule.feature_set, &features) {
                    continue;
                }
                if let Some(cond) = &rule.condition {
                    match evaluate_condition(cond, stem, &spec.pos, spec.paradigm_class.as_deref())
                    {
                        ConditionEval::Matched => {}
                        ConditionEval::NotMatched => continue,
                        ConditionEval::UnknownInput(reason) => {
                            if unknown_cond_reason.is_none() {
                                unknown_cond_reason = Some(reason);
                            }
                            continue;
                        }
                    }
                }
                eligible.push(rule);
            }

            let solutions = solve_feature_cover(&remaining, &eligible);
            if solutions.is_empty() {
                if let Some(reason) = unknown_cond_reason {
                    rule_eval_status = Some(CellStatus::PendingUnknownInput { reason });
                } else {
                    // Identify uncovered features that had no covering candidate rule.
                    let covered_by_any: BTreeSet<&str> = eligible
                        .iter()
                        .flat_map(|r| r.feature_set.keys().map(String::as_str))
                        .collect();
                    let uncovered: Vec<String> = remaining
                        .iter()
                        .filter(|k| !covered_by_any.contains(k.as_str()))
                        .cloned()
                        .collect();
                    let uncovered_features = if uncovered.is_empty() {
                        remaining.into_iter().collect()
                    } else {
                        uncovered
                    };
                    rule_eval_status = Some(CellStatus::MissingRule { uncovered_features });
                }
            } else if solutions.len() > 1 {
                // Distinguish coexisting explicit variants (distinct non-empty variant_tag) from true conflicts!
                let mut realizations = Vec::with_capacity(solutions.len());
                let mut distinct_tags = BTreeSet::new();
                let mut all_explicit_variants = true;
                let mut primary_zero = false;
                let mut primary_missing: Option<String> = None;

                for (idx, sol) in solutions.iter().enumerate() {
                    let (real, zero_marked, missing_ipa) =
                        realize_from_rules(&spec.lexeme_id, stem, &sol.rules, &anchor, evo)?;
                    match &real.variant_tag {
                        Some(tag) if !tag.is_empty() => {
                            if !distinct_tags.insert(tag.clone()) {
                                all_explicit_variants = false;
                            }
                        }
                        _ => {
                            all_explicit_variants = false;
                        }
                    }
                    if idx == 0 {
                        primary_zero = zero_marked;
                        primary_missing = missing_ipa;
                    }
                    realizations.push(real);
                }

                if all_explicit_variants {
                    rule_primary = Some(realizations.remove(0));
                    rule_alternates = realizations;
                    rule_eval_status = Some(if let Some(reason) = primary_missing {
                        CellStatus::PendingUnknownInput { reason }
                    } else {
                        CellStatus::Realized {
                            zero_marked: primary_zero,
                        }
                    });
                } else {
                    let mut conflict_ids: BTreeSet<String> = BTreeSet::new();
                    for sol in &solutions {
                        for r in &sol.rules {
                            conflict_ids.insert(r.id.clone());
                        }
                    }
                    rule_eval_status = Some(CellStatus::PriorityConflict {
                        rule_ids: conflict_ids.into_iter().collect(),
                    });
                }
            } else {
                let (real, zero_marked, missing_ipa) =
                    realize_from_rules(&spec.lexeme_id, stem, &solutions[0].rules, &anchor, evo)?;
                rule_primary = Some(real);
                rule_eval_status = Some(if let Some(reason) = missing_ipa {
                    CellStatus::PendingUnknownInput { reason }
                } else {
                    CellStatus::Realized { zero_marked }
                });
            }
        } else {
            rule_eval_status = Some(CellStatus::MissingRule {
                uncovered_features: vec!["stem".to_string()],
            });
        }

        // Step 3: Check WholeWordException (takes precedence while keeping rule prediction intact!).
        let matched_exception = spec.exceptions.iter().find(|ex| {
            ex.feature_bundle == features
                && match (&ex.stage_id, current_stage_id) {
                    (None, _) => true,
                    (Some(req_stage), Some(cur)) => req_stage == cur,
                    (Some(_), None) => true,
                }
        });

        if let Some(ex) = matched_exception {
            let (evolved_segments, historical_steps) = match (&ex.segments, evo) {
                (Some(segs), Some(ctx)) => {
                    let eval = evaluate_entry_in_stage(
                        &spec.lexeme_id,
                        &ex.spelling,
                        Some(segs.as_slice()),
                        &anchor,
                        ctx.stage,
                        ctx.variant,
                        ctx.choices,
                    )?;
                    (eval.displayed_pronunciation, eval.steps)
                }
                (Some(segs), None) => (Some(segs.clone()), Vec::new()),
                (None, _) => (None, Vec::new()),
            };

            let ex_spans = ex
                .segments
                .as_ref()
                .map(|segs| {
                    vec![MorphemeSpan {
                        label: ex.spelling.clone(),
                        role: MorphemeRole::WholeWordException,
                        start: 0,
                        end: segs.len(),
                        rule_id: None,
                    }]
                })
                .unwrap_or_default();

            let ex_status = if ex.segments.is_none() {
                CellStatus::PendingUnknownInput {
                    reason: "missing_exception_ipa".to_string(),
                }
            } else {
                CellStatus::Realized { zero_marked: false }
            };

            let rule_predicted_spelling = rule_primary.as_ref().map(|r| r.surface_spelling.clone());
            let rule_predicted_segments = rule_primary.as_ref().and_then(|r| {
                r.evolved_segments
                    .clone()
                    .or_else(|| r.underlying_segments.clone())
            });

            cells.push(WordFormCell {
                cell_key,
                features,
                status: ex_status,
                selected_stem_id: selected_stem.map(|s| s.id.clone()),
                selected_stem_spelling: selected_stem.map(|s| s.spelling.clone()),
                affix_notation: "★".to_string(),
                segmented_spelling: Some(ex.spelling.clone()),
                surface_spelling: Some(ex.spelling.clone()),
                underlying_segments: ex.segments.clone(),
                evolved_segments,
                morpheme_spans: ex_spans,
                applied_rule_ids: Vec::new(),
                historical_steps,
                is_exception: true,
                exception_note: ex.note.clone(),
                rule_predicted_spelling,
                rule_predicted_segments,
                alternate_variants: Vec::new(),
                preview_new_lexeme_count: 0,
            });
            continue;
        }

        // Standard productive cell output.
        let status = rule_eval_status.unwrap_or(CellStatus::MissingRule {
            uncovered_features: features.keys().cloned().collect(),
        });
        if let Some(primary) = rule_primary {
            cells.push(WordFormCell {
                cell_key,
                features,
                status,
                selected_stem_id: Some(primary.selected_stem_id),
                selected_stem_spelling: Some(primary.selected_stem_spelling),
                affix_notation: primary.affix_notation,
                segmented_spelling: Some(primary.segmented_spelling),
                surface_spelling: Some(primary.surface_spelling),
                underlying_segments: primary.underlying_segments,
                evolved_segments: primary.evolved_segments,
                morpheme_spans: primary.morpheme_spans,
                applied_rule_ids: primary.applied_rule_ids,
                historical_steps: primary.historical_steps,
                is_exception: false,
                exception_note: None,
                rule_predicted_spelling: None,
                rule_predicted_segments: None,
                alternate_variants: rule_alternates,
                preview_new_lexeme_count: 0,
            });
        } else {
            cells.push(WordFormCell {
                cell_key,
                features,
                status,
                selected_stem_id: selected_stem.map(|s| s.id.clone()),
                selected_stem_spelling: selected_stem.map(|s| s.spelling.clone()),
                affix_notation: "—".to_string(),
                segmented_spelling: None,
                surface_spelling: None,
                underlying_segments: None,
                evolved_segments: None,
                morpheme_spans: Vec::new(),
                applied_rule_ids: Vec::new(),
                historical_steps: Vec::new(),
                is_exception: false,
                exception_note: None,
                rule_predicted_spelling: None,
                rule_predicted_segments: None,
                alternate_variants: Vec::new(),
                preview_new_lexeme_count: 0,
            });
        }
    }

    Ok(InflectionParadigmPreview {
        scheme_id: spec.scheme_id.clone(),
        scheme_label_zh: spec.scheme_label_zh.clone(),
        scheme_label_en: spec.scheme_label_en.clone(),
        lexeme_id: spec.lexeme_id.clone(),
        citation_spelling: spec.citation_spelling.clone(),
        pos: spec.pos.clone(),
        axes: spec.axes.clone(),
        cells,
        preview_new_lexeme_count: 0,
    })
}

fn feature_map(pairs: &[(&str, &str)]) -> MorphFeatureBundle {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect()
}

fn noun_number_case_axes() -> Vec<ParadigmAxis> {
    vec![
        ParadigmAxis {
            feature_key: "number".to_string(),
            label_zh: "数".to_string(),
            label_en: "Number".to_string(),
            values: vec![
                ParadigmAxisValue {
                    key: "sg".to_string(),
                    label_zh: "单数".to_string(),
                    label_en: "Singular".to_string(),
                },
                ParadigmAxisValue {
                    key: "pl".to_string(),
                    label_zh: "复数".to_string(),
                    label_en: "Plural".to_string(),
                },
            ],
        },
        ParadigmAxis {
            feature_key: "case".to_string(),
            label_zh: "格".to_string(),
            label_en: "Case".to_string(),
            values: vec![
                ParadigmAxisValue {
                    key: "nom".to_string(),
                    label_zh: "主格".to_string(),
                    label_en: "Nominative".to_string(),
                },
                ParadigmAxisValue {
                    key: "loc".to_string(),
                    label_zh: "处所格".to_string(),
                    label_en: "Locative".to_string(),
                },
            ],
        },
    ]
}

fn derive_alternating_stem(
    spelling: &str,
    segments: Option<&[String]>,
) -> (String, Option<Vec<String>>) {
    // Classic umlaut/ablaut fronting of the first back/low vowel (`talen` -> `telen`).
    let mut alt_sp = String::with_capacity(spelling.len());
    let mut replaced = false;
    for ch in spelling.chars() {
        if !replaced {
            let mapped = match ch {
                'a' => Some('e'),
                'o' => Some('e'),
                'u' => Some('i'),
                _ => None,
            };
            if let Some(m) = mapped {
                alt_sp.push(m);
                replaced = true;
                continue;
            }
        }
        alt_sp.push(ch);
    }
    if !replaced {
        alt_sp.push('e');
    }

    let alt_segs = segments.map(|segs| {
        let mut out = segs.to_vec();
        let mut seg_replaced = false;
        for s in &mut out {
            if !seg_replaced {
                match s.as_str() {
                    "a" | "ɑ" | "o" => {
                        *s = "e".to_string();
                        seg_replaced = true;
                    }
                    "u" => {
                        *s = "i".to_string();
                        seg_replaced = true;
                    }
                    _ => {}
                }
            }
        }
        if !seg_replaced {
            out.push("e".to_string());
        }
        out
    });

    (alt_sp, alt_segs)
}

/// Built-in reference paradigms matching `05-词形样例.tsv` (`talen` agglutinative / fusional /
/// hybrid) and verb `mir` (`mir-ta-mi-n` / `mir-om`), usable either on the reference stems or on
/// any author-selected lexeme.
pub fn builtin_paradigm_preset(
    preset_id: &str,
    lexeme_id: LexemeId,
    citation_spelling: &str,
    underlying_segments: Option<Vec<String>>,
    pos: &str,
) -> Option<InflectionParadigmSpec> {
    let base_stem = StemSpec {
        id: "stem_base".to_string(),
        spelling: citation_spelling.to_string(),
        segments: underlying_segments.clone(),
        realized_features: BTreeMap::new(),
        priority: 0,
    };

    match preset_id {
        "agglutinative" => Some(InflectionParadigmSpec {
            scheme_id: "agglutinative".to_string(),
            scheme_label_zh: "黏着式".to_string(),
            scheme_label_en: "Agglutinative".to_string(),
            lexeme_id,
            citation_spelling: citation_spelling.to_string(),
            pos: pos.to_string(),
            paradigm_class: None,
            stems: vec![base_stem],
            axes: noun_number_case_axes(),
            rules: vec![
                RealizationRule {
                    id: "agg_num_sg".to_string(),
                    pos_scope: vec![],
                    paradigm_class: None,
                    feature_set: feature_map(&[("number", "sg")]),
                    position: AffixPosition::Suffix,
                    slot_order: 1,
                    stem_id: None,
                    segments: Some(vec![]),
                    spelling_piece: String::new(),
                    right_segments: None,
                    right_spelling_piece: None,
                    condition: None,
                    priority: 10,
                    variant_tag: None,
                },
                RealizationRule {
                    id: "agg_num_pl".to_string(),
                    pos_scope: vec![],
                    paradigm_class: None,
                    feature_set: feature_map(&[("number", "pl")]),
                    position: AffixPosition::Suffix,
                    slot_order: 1,
                    stem_id: None,
                    segments: Some(vec!["r".to_string(), "i".to_string()]),
                    spelling_piece: "ri".to_string(),
                    right_segments: None,
                    right_spelling_piece: None,
                    condition: None,
                    priority: 10,
                    variant_tag: None,
                },
                RealizationRule {
                    id: "agg_case_nom".to_string(),
                    pos_scope: vec![],
                    paradigm_class: None,
                    feature_set: feature_map(&[("case", "nom")]),
                    position: AffixPosition::Suffix,
                    slot_order: 2,
                    stem_id: None,
                    segments: Some(vec![]),
                    spelling_piece: String::new(),
                    right_segments: None,
                    right_spelling_piece: None,
                    condition: None,
                    priority: 10,
                    variant_tag: None,
                },
                RealizationRule {
                    id: "agg_case_loc".to_string(),
                    pos_scope: vec![],
                    paradigm_class: None,
                    feature_set: feature_map(&[("case", "loc")]),
                    position: AffixPosition::Suffix,
                    slot_order: 2,
                    stem_id: None,
                    segments: Some(vec!["t".to_string(), "u".to_string()]),
                    spelling_piece: "tu".to_string(),
                    right_segments: None,
                    right_spelling_piece: None,
                    condition: None,
                    priority: 10,
                    variant_tag: None,
                },
            ],
            forbidden_cells: vec![],
            exceptions: vec![],
            formation_anchor: None,
        }),
        "fusional" => Some(InflectionParadigmSpec {
            scheme_id: "fusional".to_string(),
            scheme_label_zh: "融合式".to_string(),
            scheme_label_en: "Fusional".to_string(),
            lexeme_id,
            citation_spelling: citation_spelling.to_string(),
            pos: pos.to_string(),
            paradigm_class: None,
            stems: vec![base_stem],
            axes: noun_number_case_axes(),
            rules: vec![
                RealizationRule {
                    id: "fus_sg_nom".to_string(),
                    pos_scope: vec![],
                    paradigm_class: None,
                    feature_set: feature_map(&[("number", "sg"), ("case", "nom")]),
                    position: AffixPosition::Suffix,
                    slot_order: 1,
                    stem_id: None,
                    segments: Some(vec!["a".to_string()]),
                    spelling_piece: "a".to_string(),
                    right_segments: None,
                    right_spelling_piece: None,
                    condition: None,
                    priority: 20,
                    variant_tag: None,
                },
                RealizationRule {
                    id: "fus_sg_loc".to_string(),
                    pos_scope: vec![],
                    paradigm_class: None,
                    feature_set: feature_map(&[("number", "sg"), ("case", "loc")]),
                    position: AffixPosition::Suffix,
                    slot_order: 1,
                    stem_id: None,
                    segments: Some(vec!["o".to_string()]),
                    spelling_piece: "o".to_string(),
                    right_segments: None,
                    right_spelling_piece: None,
                    condition: None,
                    priority: 20,
                    variant_tag: None,
                },
                RealizationRule {
                    id: "fus_pl_nom".to_string(),
                    pos_scope: vec![],
                    paradigm_class: None,
                    feature_set: feature_map(&[("number", "pl"), ("case", "nom")]),
                    position: AffixPosition::Suffix,
                    slot_order: 1,
                    stem_id: None,
                    segments: Some(vec!["i".to_string()]),
                    spelling_piece: "i".to_string(),
                    right_segments: None,
                    right_spelling_piece: None,
                    condition: None,
                    priority: 20,
                    variant_tag: None,
                },
                RealizationRule {
                    id: "fus_pl_loc".to_string(),
                    pos_scope: vec![],
                    paradigm_class: None,
                    feature_set: feature_map(&[("number", "pl"), ("case", "loc")]),
                    position: AffixPosition::Suffix,
                    slot_order: 1,
                    stem_id: None,
                    segments: Some(vec!["i".to_string(), "s".to_string()]),
                    spelling_piece: "is".to_string(),
                    right_segments: None,
                    right_spelling_piece: None,
                    condition: None,
                    priority: 20,
                    variant_tag: None,
                },
            ],
            forbidden_cells: vec![],
            exceptions: vec![],
            formation_anchor: None,
        }),
        "hybrid" => {
            let (pl_sp, pl_segs) =
                derive_alternating_stem(citation_spelling, underlying_segments.as_deref());
            Some(InflectionParadigmSpec {
                scheme_id: "hybrid".to_string(),
                scheme_label_zh: "混合式".to_string(),
                scheme_label_en: "Hybrid (Stem Alternation)".to_string(),
                lexeme_id,
                citation_spelling: citation_spelling.to_string(),
                pos: pos.to_string(),
                paradigm_class: None,
                stems: vec![
                    StemSpec {
                        id: "stem_sg".to_string(),
                        spelling: citation_spelling.to_string(),
                        segments: underlying_segments,
                        realized_features: feature_map(&[("number", "sg")]),
                        priority: 10,
                    },
                    StemSpec {
                        id: "stem_pl".to_string(),
                        spelling: pl_sp,
                        segments: pl_segs,
                        realized_features: feature_map(&[("number", "pl")]),
                        priority: 10,
                    },
                ],
                axes: noun_number_case_axes(),
                rules: vec![
                    RealizationRule {
                        id: "hyb_case_nom".to_string(),
                        pos_scope: vec![],
                        paradigm_class: None,
                        feature_set: feature_map(&[("case", "nom")]),
                        position: AffixPosition::Suffix,
                        slot_order: 1,
                        stem_id: None,
                        segments: Some(vec![]),
                        spelling_piece: String::new(),
                        right_segments: None,
                        right_spelling_piece: None,
                        condition: None,
                        priority: 10,
                        variant_tag: None,
                    },
                    RealizationRule {
                        id: "hyb_case_loc".to_string(),
                        pos_scope: vec![],
                        paradigm_class: None,
                        feature_set: feature_map(&[("case", "loc")]),
                        position: AffixPosition::Suffix,
                        slot_order: 1,
                        stem_id: None,
                        segments: Some(vec!["t".to_string(), "u".to_string()]),
                        spelling_piece: "tu".to_string(),
                        right_segments: None,
                        right_spelling_piece: None,
                        condition: None,
                        priority: 10,
                        variant_tag: None,
                    },
                ],
                forbidden_cells: vec![],
                exceptions: vec![],
                formation_anchor: None,
            })
        }
        "verb_agglutinative" => Some(InflectionParadigmSpec {
            scheme_id: "verb_agglutinative".to_string(),
            scheme_label_zh: "动词·黏着槽位".to_string(),
            scheme_label_en: "Verb · Agglutinative Slots".to_string(),
            lexeme_id,
            citation_spelling: citation_spelling.to_string(),
            pos: "verb".to_string(),
            paradigm_class: None,
            stems: vec![base_stem],
            axes: vec![
                ParadigmAxis {
                    feature_key: "tense".to_string(),
                    label_zh: "时".to_string(),
                    label_en: "Tense".to_string(),
                    values: vec![
                        ParadigmAxisValue {
                            key: "prs".to_string(),
                            label_zh: "现在".to_string(),
                            label_en: "Present".to_string(),
                        },
                        ParadigmAxisValue {
                            key: "past".to_string(),
                            label_zh: "过去".to_string(),
                            label_en: "Past".to_string(),
                        },
                    ],
                },
                ParadigmAxis {
                    feature_key: "person".to_string(),
                    label_zh: "人称".to_string(),
                    label_en: "Person".to_string(),
                    values: vec![ParadigmAxisValue {
                        key: "1".to_string(),
                        label_zh: "第一人称".to_string(),
                        label_en: "1st".to_string(),
                    }],
                },
                ParadigmAxis {
                    feature_key: "number".to_string(),
                    label_zh: "数".to_string(),
                    label_en: "Number".to_string(),
                    values: vec![
                        ParadigmAxisValue {
                            key: "sg".to_string(),
                            label_zh: "单数".to_string(),
                            label_en: "SG".to_string(),
                        },
                        ParadigmAxisValue {
                            key: "pl".to_string(),
                            label_zh: "复数".to_string(),
                            label_en: "PL".to_string(),
                        },
                    ],
                },
            ],
            rules: vec![
                RealizationRule {
                    id: "v_agg_prs".to_string(),
                    pos_scope: vec!["verb".to_string()],
                    paradigm_class: None,
                    feature_set: feature_map(&[("tense", "prs")]),
                    position: AffixPosition::Suffix,
                    slot_order: 1,
                    stem_id: None,
                    segments: Some(vec![]),
                    spelling_piece: String::new(),
                    right_segments: None,
                    right_spelling_piece: None,
                    condition: None,
                    priority: 10,
                    variant_tag: None,
                },
                RealizationRule {
                    id: "v_agg_past".to_string(),
                    pos_scope: vec!["verb".to_string()],
                    paradigm_class: None,
                    feature_set: feature_map(&[("tense", "past")]),
                    position: AffixPosition::Suffix,
                    slot_order: 1,
                    stem_id: None,
                    segments: Some(vec!["t".to_string(), "a".to_string()]),
                    spelling_piece: "ta".to_string(),
                    right_segments: None,
                    right_spelling_piece: None,
                    condition: None,
                    priority: 10,
                    variant_tag: None,
                },
                RealizationRule {
                    id: "v_agg_1".to_string(),
                    pos_scope: vec!["verb".to_string()],
                    paradigm_class: None,
                    feature_set: feature_map(&[("person", "1")]),
                    position: AffixPosition::Suffix,
                    slot_order: 2,
                    stem_id: None,
                    segments: Some(vec!["m".to_string(), "i".to_string()]),
                    spelling_piece: "mi".to_string(),
                    right_segments: None,
                    right_spelling_piece: None,
                    condition: None,
                    priority: 10,
                    variant_tag: None,
                },
                RealizationRule {
                    id: "v_agg_sg".to_string(),
                    pos_scope: vec!["verb".to_string()],
                    paradigm_class: None,
                    feature_set: feature_map(&[("number", "sg")]),
                    position: AffixPosition::Suffix,
                    slot_order: 3,
                    stem_id: None,
                    segments: Some(vec![]),
                    spelling_piece: String::new(),
                    right_segments: None,
                    right_spelling_piece: None,
                    condition: None,
                    priority: 10,
                    variant_tag: None,
                },
                RealizationRule {
                    id: "v_agg_pl".to_string(),
                    pos_scope: vec!["verb".to_string()],
                    paradigm_class: None,
                    feature_set: feature_map(&[("number", "pl")]),
                    position: AffixPosition::Suffix,
                    slot_order: 3,
                    stem_id: None,
                    segments: Some(vec!["n".to_string()]),
                    spelling_piece: "n".to_string(),
                    right_segments: None,
                    right_spelling_piece: None,
                    condition: None,
                    priority: 10,
                    variant_tag: None,
                },
            ],
            forbidden_cells: vec![],
            exceptions: vec![],
            formation_anchor: None,
        }),
        "verb_fusional" => Some(InflectionParadigmSpec {
            scheme_id: "verb_fusional".to_string(),
            scheme_label_zh: "动词·融合词尾".to_string(),
            scheme_label_en: "Verb · Fusional Endings".to_string(),
            lexeme_id,
            citation_spelling: citation_spelling.to_string(),
            pos: "verb".to_string(),
            paradigm_class: None,
            stems: vec![base_stem],
            axes: vec![
                ParadigmAxis {
                    feature_key: "tense".to_string(),
                    label_zh: "时".to_string(),
                    label_en: "Tense".to_string(),
                    values: vec![
                        ParadigmAxisValue {
                            key: "prs".to_string(),
                            label_zh: "现在".to_string(),
                            label_en: "Present".to_string(),
                        },
                        ParadigmAxisValue {
                            key: "past".to_string(),
                            label_zh: "过去".to_string(),
                            label_en: "Past".to_string(),
                        },
                    ],
                },
                ParadigmAxis {
                    feature_key: "person".to_string(),
                    label_zh: "人称".to_string(),
                    label_en: "Person".to_string(),
                    values: vec![ParadigmAxisValue {
                        key: "1".to_string(),
                        label_zh: "第一人称".to_string(),
                        label_en: "1st".to_string(),
                    }],
                },
                ParadigmAxis {
                    feature_key: "number".to_string(),
                    label_zh: "数".to_string(),
                    label_en: "Number".to_string(),
                    values: vec![
                        ParadigmAxisValue {
                            key: "sg".to_string(),
                            label_zh: "单数".to_string(),
                            label_en: "SG".to_string(),
                        },
                        ParadigmAxisValue {
                            key: "pl".to_string(),
                            label_zh: "复数".to_string(),
                            label_en: "PL".to_string(),
                        },
                    ],
                },
            ],
            rules: vec![
                RealizationRule {
                    id: "v_fus_prs_1sg".to_string(),
                    pos_scope: vec!["verb".to_string()],
                    paradigm_class: None,
                    feature_set: feature_map(&[
                        ("tense", "prs"),
                        ("person", "1"),
                        ("number", "sg"),
                    ]),
                    position: AffixPosition::Suffix,
                    slot_order: 1,
                    stem_id: None,
                    segments: Some(vec!["o".to_string()]),
                    spelling_piece: "o".to_string(),
                    right_segments: None,
                    right_spelling_piece: None,
                    condition: None,
                    priority: 20,
                    variant_tag: None,
                },
                RealizationRule {
                    id: "v_fus_prs_1pl".to_string(),
                    pos_scope: vec!["verb".to_string()],
                    paradigm_class: None,
                    feature_set: feature_map(&[
                        ("tense", "prs"),
                        ("person", "1"),
                        ("number", "pl"),
                    ]),
                    position: AffixPosition::Suffix,
                    slot_order: 1,
                    stem_id: None,
                    segments: Some(vec!["e".to_string(), "m".to_string()]),
                    spelling_piece: "em".to_string(),
                    right_segments: None,
                    right_spelling_piece: None,
                    condition: None,
                    priority: 20,
                    variant_tag: None,
                },
                RealizationRule {
                    id: "v_fus_past_1sg".to_string(),
                    pos_scope: vec!["verb".to_string()],
                    paradigm_class: None,
                    feature_set: feature_map(&[
                        ("tense", "past"),
                        ("person", "1"),
                        ("number", "sg"),
                    ]),
                    position: AffixPosition::Suffix,
                    slot_order: 1,
                    stem_id: None,
                    segments: Some(vec!["a".to_string(), "n".to_string()]),
                    spelling_piece: "an".to_string(),
                    right_segments: None,
                    right_spelling_piece: None,
                    condition: None,
                    priority: 20,
                    variant_tag: None,
                },
                RealizationRule {
                    id: "v_fus_past_1pl".to_string(),
                    pos_scope: vec!["verb".to_string()],
                    paradigm_class: None,
                    feature_set: feature_map(&[
                        ("tense", "past"),
                        ("person", "1"),
                        ("number", "pl"),
                    ]),
                    position: AffixPosition::Suffix,
                    slot_order: 1,
                    stem_id: None,
                    segments: Some(vec!["o".to_string(), "m".to_string()]),
                    spelling_piece: "om".to_string(),
                    right_segments: None,
                    right_spelling_piece: None,
                    condition: None,
                    priority: 20,
                    variant_tag: None,
                },
            ],
            forbidden_cells: vec![],
            exceptions: vec![],
            formation_anchor: None,
        }),
        _ => None,
    }
}
