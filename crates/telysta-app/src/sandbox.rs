//! Pure zero-IO sound-change preview and `Apa` golden sandbox evaluator.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use telysta_core::choices::{
    check_canon_constraints, evaluate_entry_in_stage, AuthorChoices, CanonCheckOutcome,
    CanonConstraint, FormValue,
};
use telysta_core::diagnostic::{Diagnostic, DiagnosticCode};
use telysta_core::history::{FormationAnchor, HistoricalStage};
use telysta_core::id::{ConstraintId, EventId, LectId, LexemeId, RuleId, StageId};
use telysta_core::sound_change::{SoundChangeRule, StepResult};
use telysta_core::variant::VariantRuleSet;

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
