//! Four orthogonal author choices (`RuleException`, `DisplayOverride`, `InputOverride`,
//! `CanonConstraint`) and deterministic evaluation for the `Apa` golden contract (`A05`, `C01`, `C22`).

use crate::diagnostic::{Diagnostic, DiagnosticCode};
use crate::history::{FormationAnchor, HistoricalStage};
use crate::id::{ConstraintId, EventId, LexemeId, StageId};
use crate::sound_change::{NonMatchReason, StepResult, MAX_CHAIN_STEPS, MAX_OUTPUT_SEGMENTS};
use crate::variant::VariantRuleSet;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Attribute axis for constraints and overrides.
/// Comparisons MUST NEVER cross attributes (e.g. Spelling vs. Pronunciation, `C01`/`C22`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormAttribute {
    Spelling,
    Pronunciation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum FormValue {
    Spelling(String),
    Pronunciation(Vec<String>),
}

impl FormValue {
    pub fn attribute(&self) -> FormAttribute {
        match self {
            Self::Spelling(_) => FormAttribute::Spelling,
            Self::Pronunciation(_) => FormAttribute::Pronunciation,
        }
    }
}

/// Choice 1: Exempt a specific entry from a specific historical event without altering the rule globally.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleException {
    pub lexeme_id: LexemeId,
    pub event_id: EventId,
    pub reason: String,
}

/// Choice 2: Override displayed form only (does not alter underlying phonological input to downstream rules).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayOverride {
    pub lexeme_id: LexemeId,
    pub stage_id: StageId,
    pub value: FormValue,
}

/// Choice 3: Override derivation input at a specific stage & attribute.
/// Conflicting overrides on the exact same `(lexeme_id, stage_id, attribute)` pause strict derivation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InputOverride {
    pub lexeme_id: LexemeId,
    pub stage_id: StageId,
    pub value: FormValue,
}

/// Choice 4: Worldbuilding Canon constraint bound to a specific attribute (`Spelling` or `Pronunciation`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonConstraint {
    pub id: ConstraintId,
    pub target_label: String,
    pub expected: FormValue,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CanonCheckStatus {
    Pass,
    Deviation,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonCheckOutcome {
    pub constraint_id: ConstraintId,
    pub attribute: FormAttribute,
    pub status: CanonCheckStatus,
    pub expected: FormValue,
    pub actual: Option<FormValue>,
}

/// Combined four-choice set attached to an evaluation run.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorChoices {
    pub rule_exceptions: Vec<RuleException>,
    pub display_overrides: Vec<DisplayOverride>,
    pub input_overrides: Vec<InputOverride>,
    pub canon_constraints: Vec<CanonConstraint>,
}

impl AuthorChoices {
    pub fn is_exempt(&self, lexeme_id: &LexemeId, event_id: &EventId) -> bool {
        self.rule_exceptions
            .iter()
            .any(|ex| &ex.lexeme_id == lexeme_id && &ex.event_id == event_id)
    }

    /// Resolve a unique `InputOverride` for `(lexeme_id, stage_id, attribute)`.
    /// Returns `Err(ConflictingInputOverride)` if multiple distinct values target the same scope.
    pub fn resolve_input_override(
        &self,
        lexeme_id: &LexemeId,
        stage_id: &StageId,
        attribute: FormAttribute,
    ) -> Result<Option<&FormValue>, Diagnostic> {
        let mut found: Option<&FormValue> = None;
        for ov in &self.input_overrides {
            if &ov.lexeme_id == lexeme_id
                && &ov.stage_id == stage_id
                && ov.value.attribute() == attribute
            {
                if let Some(prev) = found {
                    if prev != &ov.value {
                        return Err(Diagnostic::error(DiagnosticCode::ConflictingInputOverride)
                            .with_param("lexemeId", lexeme_id.as_str())
                            .with_param("stageId", stage_id.as_str()));
                    }
                } else {
                    found = Some(&ov.value);
                }
            }
        }
        Ok(found)
    }

    pub fn resolve_display_override(
        &self,
        lexeme_id: &LexemeId,
        stage_id: &StageId,
        attribute: FormAttribute,
    ) -> Option<&FormValue> {
        self.display_overrides
            .iter()
            .rev()
            .find(|ov| {
                &ov.lexeme_id == lexeme_id
                    && &ov.stage_id == stage_id
                    && ov.value.attribute() == attribute
            })
            .map(|ov| &ov.value)
    }
}

/// Complete deterministic evaluation of one historical entry inside a stage under a design variant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryEvaluation {
    pub lexeme_id: LexemeId,
    pub spelling: String,
    pub predicted_pronunciation: Option<Vec<String>>,
    pub displayed_pronunciation: Option<Vec<String>>,
    pub steps: Vec<StepResult>,
    pub changed_indices_summary: Vec<usize>,
}

/// Trace each output segment of a multi-step derivation back to its original underlying segment
/// indices (`U07`, `02-音变与工程评审.md`). Epenthetic segments carry an empty origin set `[]`,
/// coalesced segments carry the sorted union of their source origins, and deleted segments leave
/// no output position while marking their source origins as changed.
pub fn trace_underlying_origins(steps: &[StepResult], underlying_len: usize) -> Vec<Vec<usize>> {
    let mut current_origins: Vec<Vec<usize>> = (0..underlying_len).map(|i| vec![i]).collect();

    for step in steps {
        if step.correspondences.is_empty() {
            if step.output.len() == current_origins.len() {
                continue;
            }
            current_origins = (0..step.output.len()).map(|_| Vec::new()).collect();
            continue;
        }
        let mut next_origins: Vec<Vec<usize>> = vec![Vec::new(); step.output.len()];
        for corr in &step.correspondences {
            let mut merged = BTreeSet::new();
            for &in_pos in &corr.input_positions {
                if let Some(orig) = current_origins.get(in_pos) {
                    merged.extend(orig.iter().copied());
                }
            }
            let merged_vec: Vec<usize> = merged.into_iter().collect();
            for &out_pos in &corr.output_positions {
                if let Some(slot) = next_origins.get_mut(out_pos) {
                    *slot = merged_vec.clone();
                }
            }
        }
        current_origins = next_origins;
    }

    current_origins
}

/// Compute the sorted set of ORIGINAL underlying segment indices mutated, deleted, coalesced,
/// or expanded across a multi-step derivation (`U07`). Unlike merging raw step-local
/// `changed_input_indices`, this stays accurate after earlier insertions or deletions shift
/// positions (e.g. `aki -> ajki -> ajgi` reports underlying index `1` (`k`), not step-local `2`).
pub fn compute_underlying_changed_indices(
    steps: &[StepResult],
    underlying_len: usize,
) -> Vec<usize> {
    let mut current_origins: Vec<Vec<usize>> = (0..underlying_len).map(|i| vec![i]).collect();
    let mut changed_underlying = BTreeSet::new();

    for step in steps {
        if step.correspondences.is_empty() {
            for &idx in &step.changed_input_indices {
                if let Some(orig) = current_origins.get(idx) {
                    changed_underlying.extend(orig.iter().copied());
                }
            }
            if step.output.len() != current_origins.len() {
                current_origins = (0..step.output.len()).map(|_| Vec::new()).collect();
            }
            continue;
        }

        let mut next_origins: Vec<Vec<usize>> = vec![Vec::new(); step.output.len()];
        for corr in &step.correspondences {
            let mut merged = BTreeSet::new();
            for &in_pos in &corr.input_positions {
                if let Some(orig) = current_origins.get(in_pos) {
                    merged.extend(orig.iter().copied());
                }
            }
            if corr.kind != crate::sound_change::CorrespondenceKind::Preserved
                && corr.kind != crate::sound_change::CorrespondenceKind::Epenthetic
            {
                changed_underlying.extend(merged.iter().copied());
            }
            let merged_vec: Vec<usize> = merged.into_iter().collect();
            for &out_pos in &corr.output_positions {
                if let Some(slot) = next_origins.get_mut(out_pos) {
                    *slot = merged_vec.clone();
                }
            }
        }
        current_origins = next_origins;
    }

    changed_underlying.into_iter().collect()
}

/// Evaluate a single entry in `stage` under `variant` and `choices`.
/// Notice that `entry_order` is intentionally absent from the function signature so insertion order
/// can NEVER influence linguistic derivation (`C02` / `V02`).
pub fn evaluate_entry_in_stage(
    lexeme_id: &LexemeId,
    base_spelling: &str,
    underlying_ipa: Option<&[String]>,
    anchor: &FormationAnchor,
    stage: &HistoricalStage,
    variant: &VariantRuleSet,
    choices: &AuthorChoices,
) -> Result<EntryEvaluation, Diagnostic> {
    let applicable = stage.applicable_events(anchor)?;

    // Check input override for pronunciation (detects conflicting overrides cleanly).
    let overridden_input =
        choices.resolve_input_override(lexeme_id, &stage.id, FormAttribute::Pronunciation)?;
    let initial_pron: Option<Vec<String>> = match overridden_input {
        Some(FormValue::Pronunciation(segs)) => Some(segs.clone()),
        _ => underlying_ipa.map(|s| s.to_vec()),
    };

    let mut steps = Vec::new();
    let mut base_underlying_len = 0usize;

    let predicted_pronunciation = if let Some(mut current) = initial_pron {
        base_underlying_len = current.len();
        if applicable.len() > MAX_CHAIN_STEPS {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "execution_budget_exceeded")
                .with_param("maxSteps", MAX_CHAIN_STEPS.to_string()));
        }
        if current.len() > MAX_OUTPUT_SEGMENTS {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "execution_budget_exceeded")
                .with_param("maxSegments", MAX_OUTPUT_SEGMENTS.to_string()));
        }
        for evt_id in applicable {
            if choices.is_exempt(lexeme_id, evt_id) {
                if let Some(rule) = variant.rules.iter().find(|r| &r.event_id == evt_id) {
                    steps.push(StepResult {
                        rule_id: rule.id.clone(),
                        event_id: evt_id.clone(),
                        input: current.clone(),
                        output: current.clone(),
                        changed_input_indices: Vec::new(),
                        correspondences: Vec::new(),
                        non_match_reason: Some(NonMatchReason::SkippedByRuleException),
                    });
                }
                continue;
            }
            if let Some(rule) = variant.active_rule_for_event(evt_id) {
                let res = rule.apply_bounded(&current, MAX_OUTPUT_SEGMENTS)?;
                current = res.output.clone();
                steps.push(res);
            }
        }
        Some(current)
    } else {
        None
    };

    let changed_indices_summary = compute_underlying_changed_indices(&steps, base_underlying_len);

    let spelling =
        match choices.resolve_display_override(lexeme_id, &stage.id, FormAttribute::Spelling) {
            Some(FormValue::Spelling(s)) => s.clone(),
            _ => base_spelling.to_string(),
        };

    let displayed_pronunciation = match choices.resolve_display_override(
        lexeme_id,
        &stage.id,
        FormAttribute::Pronunciation,
    ) {
        Some(FormValue::Pronunciation(p)) => Some(p.clone()),
        _ => predicted_pronunciation.clone(),
    };

    Ok(EntryEvaluation {
        lexeme_id: lexeme_id.clone(),
        spelling,
        predicted_pronunciation,
        displayed_pronunciation,
        steps,
        changed_indices_summary,
    })
}

/// Evaluate Canon constraints strictly by matching attribute (`C01`, `C22`).
/// Spelling constraints are checked ONLY against `actual_spelling`;
/// Pronunciation constraints are checked ONLY against `actual_pronunciation`.
/// Never fabricates missing pronunciation (`Unknown` when `None`).
pub fn check_canon_constraints(
    constraints: &[CanonConstraint],
    actual_spelling: Option<&str>,
    actual_pronunciation: Option<&[String]>,
) -> Vec<CanonCheckOutcome> {
    constraints
        .iter()
        .map(|c| match &c.expected {
            FormValue::Spelling(expected_sp) => match actual_spelling {
                Some(actual) => CanonCheckOutcome {
                    constraint_id: c.id.clone(),
                    attribute: FormAttribute::Spelling,
                    status: if actual == expected_sp {
                        CanonCheckStatus::Pass
                    } else {
                        CanonCheckStatus::Deviation
                    },
                    expected: c.expected.clone(),
                    actual: Some(FormValue::Spelling(actual.to_string())),
                },
                None => CanonCheckOutcome {
                    constraint_id: c.id.clone(),
                    attribute: FormAttribute::Spelling,
                    status: CanonCheckStatus::Unknown,
                    expected: c.expected.clone(),
                    actual: None,
                },
            },
            FormValue::Pronunciation(expected_pr) => match actual_pronunciation {
                Some(actual) => CanonCheckOutcome {
                    constraint_id: c.id.clone(),
                    attribute: FormAttribute::Pronunciation,
                    status: if actual == expected_pr.as_slice() {
                        CanonCheckStatus::Pass
                    } else {
                        CanonCheckStatus::Deviation
                    },
                    expected: c.expected.clone(),
                    actual: Some(FormValue::Pronunciation(actual.to_vec())),
                },
                None => CanonCheckOutcome {
                    constraint_id: c.id.clone(),
                    attribute: FormAttribute::Pronunciation,
                    status: CanonCheckStatus::Unknown,
                    expected: c.expected.clone(),
                    actual: None,
                },
            },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::id::{LectId, RuleId};
    use crate::sound_change::SoundChangeRule;

    #[test]
    fn step10_evaluate_entry_in_stage_rejects_exponential_duplication_budget() {
        let stage_id = StageId::new("stg_budget").unwrap();
        let lect_id = LectId::new("lec_budget").unwrap();
        let mut events = Vec::new();
        let mut rules = Vec::new();
        let vowels = BTreeSet::new();
        for i in 0..10 {
            let evt = EventId::new(format!("evt_dup_{i}")).unwrap();
            let rul = RuleId::new(format!("rul_dup_{i}")).unwrap();
            rules.push(
                SoundChangeRule::parse_minimal(rul, evt.clone(), "a -> a a / * _ *", &vowels)
                    .unwrap(),
            );
            events.push(evt);
        }
        let stage = HistoricalStage {
            id: stage_id,
            lect_id,
            label: "BudgetStage".into(),
            event_order: events,
        };
        let variant = VariantRuleSet {
            rules,
            paused_events: BTreeSet::new(),
        };
        let lex_id = LexemeId::generate();
        let err = evaluate_entry_in_stage(
            &lex_id,
            "a",
            Some(&["a".to_string()]),
            &FormationAnchor::StageStart,
            &stage,
            &variant,
            &AuthorChoices::default(),
        )
        .expect_err("10x duplication (1024 segments) must trip MAX_OUTPUT_SEGMENTS");
        assert_eq!(err.code, DiagnosticCode::InvalidInput);
        assert_eq!(
            err.params.get("detail").map(String::as_str),
            Some("execution_budget_exceeded")
        );
    }
}
