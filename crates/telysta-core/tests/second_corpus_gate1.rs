//! Gate 1 (`A08`) second independent non-`Apa` linguistic corpus ("Kalen"):
//! Verifies multi-rule stage ordering (`a i -> eː` coalescence followed by `p -> 0 / * _ #` final stop loss),
//! intermediate historical anchors (`StageStart`, `After(R1)`, `After(R2)`), exact `StepCorrespondence`,
//! `RuleException`, and attribute-scoped Canon coexistence without touching `Apa`.

use std::collections::BTreeSet;
use telysta_core::choices::{
    check_canon_constraints, evaluate_entry_in_stage, AuthorChoices, CanonCheckStatus,
    CanonConstraint, FormAttribute, FormValue, RuleException,
};
use telysta_core::history::{FormationAnchor, HistoricalStage};
use telysta_core::id::{ConstraintId, EventId, LectId, LexemeId, RuleId, StageId};
use telysta_core::sound_change::{CorrespondenceKind, SoundChangeRule};
use telysta_core::variant::VariantRuleSet;

#[test]
fn a08_second_independent_corpus_kalen_multi_step_anchors_and_canon() {
    let vowels: BTreeSet<String> = ["a", "e", "i", "o", "u"]
        .into_iter()
        .map(str::to_string)
        .collect();

    let lect = LectId::new("lct_kalen").unwrap();
    let stg = StageId::new("stg_kalen_classic").unwrap();
    let evt_r1 = EventId::new("evt_kalen_coalesce").unwrap();
    let evt_r2 = EventId::new("evt_kalen_final_p_loss").unwrap();

    let r1 = SoundChangeRule::parse_minimal(
        RuleId::new("rul_kalen_r1").unwrap(),
        evt_r1.clone(),
        "a i -> eː / * _ *",
        &vowels,
    )
    .unwrap();
    let r2 = SoundChangeRule::parse_minimal(
        RuleId::new("rul_kalen_r2").unwrap(),
        evt_r2.clone(),
        "p -> 0 / * _ #",
        &vowels,
    )
    .unwrap();

    let mut stage = HistoricalStage::new(stg, lect, "Classical Kalen");
    stage.push_event(evt_r1.clone());
    stage.push_event(evt_r2.clone());

    let formal_a = VariantRuleSet {
        rules: vec![r1, r2],
        paused_events: BTreeSet::new(),
    };
    let choices = AuthorChoices::default();
    let kaip: Vec<String> = ["k", "a", "i", "p"]
        .into_iter()
        .map(str::to_string)
        .collect();

    // 1. Ancient native word (StageStart): undergoes R1 then R2 -> /k eː/
    let lex_native = LexemeId::new("lex_kalen_native").unwrap();
    let native_eval = evaluate_entry_in_stage(
        &lex_native,
        "kaip",
        Some(&kaip),
        &FormationAnchor::StageStart,
        &stage,
        &formal_a,
        &choices,
    )
    .unwrap();
    assert_eq!(
        native_eval.predicted_pronunciation,
        Some(vec!["k".into(), "eː".into()])
    );
    assert!(native_eval.steps[0]
        .correspondences
        .iter()
        .any(|c| c.kind == CorrespondenceKind::Coalesced));
    assert!(native_eval.steps[1]
        .correspondences
        .iter()
        .any(|c| c.kind == CorrespondenceKind::Deleted));

    // 2. Mid-era borrowing (After R1, before R2): skips R1, undergoes R2 -> /k a i/
    let lex_mid = LexemeId::new("lex_kalen_mid_loan").unwrap();
    let mid_eval = evaluate_entry_in_stage(
        &lex_mid,
        "Kaip",
        Some(&kaip),
        &FormationAnchor::After(evt_r1),
        &stage,
        &formal_a,
        &choices,
    )
    .unwrap();
    assert_eq!(
        mid_eval.predicted_pronunciation,
        Some(vec!["k".into(), "a".into(), "i".into()])
    );

    // 3. Late borrowing (After R2): undergoes neither -> /k a i p/
    let lex_late = LexemeId::new("lex_kalen_late_loan").unwrap();
    let late_eval = evaluate_entry_in_stage(
        &lex_late,
        "Kaip",
        Some(&kaip),
        &FormationAnchor::After(evt_r2.clone()),
        &stage,
        &formal_a,
        &choices,
    )
    .unwrap();
    assert_eq!(late_eval.predicted_pronunciation, Some(kaip.clone()));

    // 4. RuleException on R2 for an archaic ceremonial form: undergoes R1 only -> /k eː p/
    let lex_ritual = LexemeId::new("lex_kalen_ritual").unwrap();
    let ritual_choices = AuthorChoices {
        rule_exceptions: vec![RuleException {
            lexeme_id: lex_ritual.clone(),
            event_id: evt_r2,
            reason: "ceremonial retention of final -p".into(),
        }],
        ..Default::default()
    };
    let ritual_eval = evaluate_entry_in_stage(
        &lex_ritual,
        "kaip",
        Some(&kaip),
        &FormationAnchor::StageStart,
        &stage,
        &formal_a,
        &ritual_choices,
    )
    .unwrap();
    assert_eq!(
        ritual_eval.predicted_pronunciation,
        Some(vec!["k".into(), "eː".into(), "p".into()])
    );

    // 5. Spelling-only Canon `⟨Kaip⟩` passes cleanly alongside `/k eː/` pronunciation (zero cross-attribute conflict)
    let canon = vec![CanonConstraint {
        id: ConstraintId::new("cst_kalen_sp").unwrap(),
        target_label: "Port Kaip".into(),
        expected: FormValue::Spelling("Kaip".into()),
    }];
    let outcomes = check_canon_constraints(
        &canon,
        Some("Kaip"),
        native_eval.predicted_pronunciation.as_deref(),
    );
    assert_eq!(outcomes[0].attribute, FormAttribute::Spelling);
    assert_eq!(outcomes[0].status, CanonCheckStatus::Pass);
}
