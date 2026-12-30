//! Golden contract & counterexample verification against `fixtures/validation/V02_apa_golden_contract.json`.
//! Covers: `C01`, `C02`, `C04`, `C07`, `C10`, `C12`, `C20`, `C21`, `C22`, `C33`.

use serde_json::Value;
use std::collections::BTreeSet;
use telysta_core::choices::{
    check_canon_constraints, evaluate_entry_in_stage, AuthorChoices, CanonCheckStatus,
    CanonConstraint, DisplayOverride, FormAttribute, FormValue, InputOverride, RuleException,
};
use telysta_core::diagnostic::DiagnosticCode;
use telysta_core::history::{
    AnchorResolution, FormationAnchor, HistoricalStage, TemporalRelation, TimelineConstraintGraph,
};
use telysta_core::id::{
    CandidateId, ConstraintId, EventId, LectId, LexemeId, RevisionId, RuleId, StageId,
};
use telysta_core::sound_change::{CorrespondenceKind, NonMatchReason, SoundChangeRule};
use telysta_core::variant::{
    DesignVariantWorkspace, DraftResolution, RuleWorkingDraft, VariantRuleSet,
};

fn load_v02_contract() -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/validation/V02_apa_golden_contract.json");
    let raw = std::fs::read_to_string(&path).expect("V02_apa_golden_contract.json must exist");
    serde_json::from_str(&raw).expect("valid JSON")
}

fn json_str_vec(v: &Value) -> Vec<String> {
    v.as_array()
        .expect("array")
        .iter()
        .map(|x| x.as_str().expect("string").to_string())
        .collect()
}

fn json_usize_vec(v: &Value) -> Vec<usize> {
    v.as_array()
        .expect("array")
        .iter()
        .map(|x| x.as_u64().expect("u64") as usize)
        .collect()
}

#[test]
fn v02_apa_golden_contract_cases_and_independent_counterexamples() {
    let contract = load_v02_contract();
    assert_eq!(contract["script"].as_str(), Some("Apa"));

    let lect_id = LectId::new("lct_apa_main").unwrap();
    let stage_id = StageId::new("stg_modern").unwrap();
    let evt_r = EventId::new(contract["rule_R"]["id"].as_str().unwrap()).unwrap();
    let rule_id = RuleId::new("rul_intervocalic_voicing").unwrap();

    let vowels_primary = json_str_vec(&contract["rule_R"]["vowels_primary"]);
    let vowels_counter = json_str_vec(&contract["rule_R"]["vowels_counterexample"]);

    let rule_r =
        SoundChangeRule::intervocalic_voicing(rule_id.clone(), evt_r.clone(), vowels_primary);
    let mut stage = HistoricalStage::new(stage_id.clone(), lect_id, "Modern");
    stage.push_event(evt_r.clone());

    let formal_a = VariantRuleSet {
        rules: vec![rule_r.clone()],
        paused_events: BTreeSet::new(),
    };
    let mut paused_b_events = BTreeSet::new();
    paused_b_events.insert(evt_r.clone());
    let temp_b_paused = VariantRuleSet {
        rules: vec![rule_r],
        paused_events: paused_b_events,
    };

    let cases = contract["cases"].as_array().unwrap();
    let choices = AuthorChoices::default();

    // Case 1: apa_ancient_word (entry_order: 2, before:R_intervocalic_voicing)
    let c1 = &cases[0];
    assert_eq!(c1["id"].as_str(), Some("apa_ancient_word"));
    let lex_ancient = LexemeId::new("lex_apa_ancient").unwrap();
    let ipa_c1 = json_str_vec(&c1["underlying_ipa"]);
    let eval_c1_a = evaluate_entry_in_stage(
        &lex_ancient,
        c1["expected_spelling"].as_str().unwrap(),
        Some(&ipa_c1),
        &FormationAnchor::Before(evt_r.clone()),
        &stage,
        &formal_a,
        &choices,
    )
    .unwrap();
    assert_eq!(
        eval_c1_a.predicted_pronunciation.as_ref().unwrap(),
        &json_str_vec(&c1["expected_pronunciation_A"])
    );
    assert_eq!(
        eval_c1_a.changed_indices_summary,
        json_usize_vec(&c1["expected_changed_indices"])
    );
    assert_eq!(
        eval_c1_a.spelling,
        c1["expected_spelling"].as_str().unwrap()
    );

    let eval_c1_b = evaluate_entry_in_stage(
        &lex_ancient,
        c1["expected_spelling"].as_str().unwrap(),
        Some(&ipa_c1),
        &FormationAnchor::Before(evt_r.clone()),
        &stage,
        &temp_b_paused,
        &choices,
    )
    .unwrap();
    assert_eq!(
        eval_c1_b.predicted_pronunciation.as_ref().unwrap(),
        &json_str_vec(&c1["expected_pronunciation_B_paused"])
    );

    // Case 2: apa_late_borrowing_person (entry_order: 1, after:R_intervocalic_voicing)
    let c2 = &cases[1];
    assert_eq!(c2["id"].as_str(), Some("apa_late_borrowing_person"));
    let lex_person = LexemeId::new("lex_apa_person").unwrap();
    let ipa_c2 = json_str_vec(&c2["underlying_ipa"]);
    let eval_c2_a = evaluate_entry_in_stage(
        &lex_person,
        c2["expected_spelling"].as_str().unwrap(),
        Some(&ipa_c2),
        &FormationAnchor::After(evt_r.clone()),
        &stage,
        &formal_a,
        &choices,
    )
    .unwrap();
    assert_eq!(
        eval_c2_a.predicted_pronunciation.as_ref().unwrap(),
        &json_str_vec(&c2["expected_pronunciation_A"])
    );
    assert_eq!(
        eval_c2_a.changed_indices_summary,
        json_usize_vec(&c2["expected_changed_indices"])
    );

    // Case 3: apa_city_spelling_only_canon (C01 & C22)
    let c3 = &cases[2];
    assert_eq!(c3["id"].as_str(), Some("apa_city_spelling_only_canon"));
    let city_spelling_canon = vec![CanonConstraint {
        id: ConstraintId::new("cst_city_sp").unwrap(),
        target_label: "Apa City".into(),
        expected: FormValue::Spelling("Apa".into()),
    }];

    // When etymology missing: spelling passes, pronunciation remains Unknown (never fabricated)
    let when_missing = check_canon_constraints(&city_spelling_canon, Some("Apa"), None);
    assert_eq!(when_missing.len(), 1);
    assert_eq!(when_missing[0].status, CanonCheckStatus::Pass);

    // When linked to ancient word: predicted pronunciation is /aba/, spelling is still Apa -> PASS, zero cross-attribute conflict!
    let linked_pron = eval_c1_a.predicted_pronunciation.as_ref().unwrap();
    assert_eq!(
        linked_pron,
        &json_str_vec(&c3["when_linked_to_ancient_word"]["expected_predicted_pronunciation"])
    );
    let when_linked = check_canon_constraints(&city_spelling_canon, Some("Apa"), Some(linked_pron));
    assert_eq!(when_linked[0].attribute, FormAttribute::Spelling);
    assert_eq!(when_linked[0].status, CanonCheckStatus::Pass);

    // Case 4: apa_city_with_extra_pronunciation_constraint (C22)
    let c4 = &cases[3];
    assert_eq!(
        c4["id"].as_str(),
        Some("apa_city_with_extra_pronunciation_constraint")
    );
    let dual_canon = vec![
        CanonConstraint {
            id: ConstraintId::new("cst_city_sp").unwrap(),
            target_label: "Apa City".into(),
            expected: FormValue::Spelling("Apa".into()),
        },
        CanonConstraint {
            id: ConstraintId::new("cst_city_pr").unwrap(),
            target_label: "Apa City".into(),
            expected: FormValue::Pronunciation(vec!["a".into(), "p".into(), "a".into()]),
        },
    ];
    let dual_results = check_canon_constraints(&dual_canon, Some("Apa"), Some(linked_pron));
    assert_eq!(dual_results[0].attribute, FormAttribute::Spelling);
    assert_eq!(dual_results[0].status, CanonCheckStatus::Pass);
    assert_eq!(dual_results[1].attribute, FormAttribute::Pronunciation);
    assert_eq!(dual_results[1].status, CanonCheckStatus::Deviation);
    assert_eq!(
        dual_results[1].actual,
        Some(FormValue::Pronunciation(json_str_vec(
            &c4["when_linked_to_ancient_word"]["expected_predicted_pronunciation"]
        )))
    );

    // Independent counterexamples (/upu/ -> /ubu/, /pa/ -> /pa/, /ap/ -> /ap/)
    let counter_rule = SoundChangeRule::intervocalic_voicing(rule_id, evt_r, vowels_counter);
    for ex in contract["independent_counterexamples"].as_array().unwrap() {
        let input = json_str_vec(&ex["input"]);
        let expected = json_str_vec(&ex["expected"]);
        let step = counter_rule.apply(&input);
        assert_eq!(step.output, expected, "counterexample failed for {input:?}");
    }
}

#[test]
fn c07_c21_simultaneous_application_and_non_1_to_1_step_correspondence() {
    let vowels: BTreeSet<String> = ["a", "i", "u"].into_iter().map(str::to_string).collect();

    // 1. Simultaneous step-input proof: `a -> b / a _` on [a, a, a] MUST yield [a, b, b], NOT [a, b, a].
    let sim_rule = SoundChangeRule::parse_minimal(
        RuleId::new("rul_sim").unwrap(),
        EventId::new("evt_sim").unwrap(),
        "a -> b / a _ *",
        &vowels,
    )
    .unwrap();
    let sim = sim_rule.apply(&["a".into(), "a".into(), "a".into()]);
    assert_eq!(sim.output, vec!["a", "b", "b"]);
    assert_eq!(sim.changed_input_indices, vec![1, 2]);

    // 2. Coalescence: `a i -> eː / * _ *`
    let coal = SoundChangeRule::parse_minimal(
        RuleId::new("rul_coal").unwrap(),
        EventId::new("evt_coal").unwrap(),
        "a i -> eː / * _ *",
        &vowels,
    )
    .unwrap()
    .apply(&["k".into(), "a".into(), "i".into(), "t".into()]);
    assert_eq!(coal.output, vec!["k", "eː", "t"]);
    assert!(coal
        .correspondences
        .iter()
        .any(|c| c.kind == CorrespondenceKind::Coalesced
            && c.input_positions == vec![1, 2]
            && c.output_positions == vec![1]));

    // 3. Deletion: `p -> 0 / * _ #`
    let del = SoundChangeRule::parse_minimal(
        RuleId::new("rul_del").unwrap(),
        EventId::new("evt_del").unwrap(),
        "p -> 0 / * _ #",
        &vowels,
    )
    .unwrap()
    .apply(&["a".into(), "p".into()]);
    assert_eq!(del.output, vec!["a"]);
    assert!(del
        .correspondences
        .iter()
        .any(|c| c.kind == CorrespondenceKind::Deleted
            && c.input_positions == vec![1]
            && c.output_positions.is_empty()));

    // 4. Epenthesis: `0 -> j / a _ i`
    let ep = SoundChangeRule::parse_minimal(
        RuleId::new("rul_ep").unwrap(),
        EventId::new("evt_ep").unwrap(),
        "0 -> j / a _ i",
        &vowels,
    )
    .unwrap()
    .apply(&["a".into(), "i".into()]);
    assert_eq!(ep.output, vec!["a", "j", "i"]);
    assert!(ep
        .correspondences
        .iter()
        .any(|c| c.kind == CorrespondenceKind::Epenthetic
            && c.input_positions.is_empty()
            && c.output_positions == vec![1]));

    // 5. Duplication: `a -> a a / * _ #`
    let dup = SoundChangeRule::parse_minimal(
        RuleId::new("rul_dup").unwrap(),
        EventId::new("evt_dup").unwrap(),
        "a -> a a / * _ #",
        &vowels,
    )
    .unwrap()
    .apply(&["t".into(), "a".into()]);
    assert_eq!(dup.output, vec!["t", "a", "a"]);
    assert!(dup
        .correspondences
        .iter()
        .any(|c| c.kind == CorrespondenceKind::Duplicated
            && c.input_positions == vec![1]
            && c.output_positions == vec![1, 2]));
}

#[test]
fn c33_transitive_cross_branch_timeline_cycle_is_rejected_atomically() {
    let mut g = TimelineConstraintGraph::new();
    let n1 = StageId::new("stg_north_s1").unwrap();
    let n2 = StageId::new("stg_north_s2").unwrap();
    let s1 = StageId::new("stg_south_s1").unwrap();
    let s3 = StageId::new("stg_south_s3").unwrap();
    let e2 = StageId::new("stg_east_s2").unwrap();

    g.add_lect_chain(&[n1.clone(), n2.clone()]).unwrap();
    g.add_lect_chain(&[s1.clone(), s3.clone()]).unwrap();
    g.add_constraint(n2, TemporalRelation::Contemporaneous, s1)
        .unwrap();
    g.add_constraint(s3, TemporalRelation::StrictlyBefore, e2.clone())
        .unwrap();

    let count_before = g.constraints().len();
    // Adding East S2 < North S1 closes the transitive loop:
    // North S1 < North S2 == South S1 < South S3 < East S2 < North S1
    let err = g
        .add_constraint(e2, TemporalRelation::StrictlyBefore, n1)
        .expect_err("transitive cycle must be rejected");
    assert_eq!(err.code, DiagnosticCode::TimelineCycleDetected);
    // Graph remains cleanly unmutated
    assert_eq!(g.constraints().len(), count_before);
    assert!(g.validate().is_ok());
}

#[test]
fn c20_anchor_invalidation_marks_entry_needs_reanchor() {
    let lect = LectId::new("lct_main").unwrap();
    let stg = StageId::new("stg_1").unwrap();
    let evt = EventId::new("evt_r").unwrap();

    let mut stage = HistoricalStage::new(stg, lect, "S1");
    stage.push_event(evt.clone());
    assert!(matches!(
        stage.resolve_anchor(&FormationAnchor::After(evt.clone())),
        AnchorResolution::Valid {
            first_event_index: 1
        }
    ));

    // Delete event from stage -> anchor MUST NOT silently rebind
    assert!(stage.remove_event(&evt));
    match stage.resolve_anchor(&FormationAnchor::After(evt.clone())) {
        AnchorResolution::NeedsReanchor {
            missing_event,
            diagnostic,
        } => {
            assert_eq!(missing_event, evt);
            assert_eq!(diagnostic.code, DiagnosticCode::AnchorNeedsReanchor);
        }
        other => panic!("expected NeedsReanchor, got {other:?}"),
    }
}

#[test]
fn c10_c04_c12_broken_draft_isolation_and_temp_candidate_stale_guard() {
    let vowels: BTreeSet<String> = ["a", "u"].into_iter().map(str::to_string).collect();
    let rule_id = RuleId::new("rul_r").unwrap();
    let evt_id = EventId::new("evt_r").unwrap();
    let valid_rule = SoundChangeRule::intervocalic_voicing(rule_id.clone(), evt_id.clone(), ["a"]);

    // Broken draft with an existing valid rule falls back cleanly without losing draft text
    let broken_with_fallback = RuleWorkingDraft::edit(
        rule_id.clone(),
        evt_id.clone(),
        "p -> ??? broken syntax",
        Some(valid_rule.clone()),
        &vowels,
    );
    assert_eq!(broken_with_fallback.raw_source, "p -> ??? broken syntax");
    assert!(broken_with_fallback.parse_error.is_some());
    assert!(matches!(
        broken_with_fallback.resolve(&vowels),
        DraftResolution::FallbackToLastValid { .. }
    ));

    // Broken draft without any prior valid rule pauses explicitly
    let broken_no_prior = RuleWorkingDraft::edit(rule_id, evt_id.clone(), "broken", None, &vowels);
    assert!(matches!(
        broken_no_prior.resolve(&vowels),
        DraftResolution::PausedNoValidRule { .. }
    ));

    // Formal A vs Temp B discard & stale adopt protection (C04, C12)
    let rev1 = RevisionId::new("rev_1").unwrap();
    let rev2 = RevisionId::new("rev_2").unwrap();
    let rev3 = RevisionId::new("rev_3").unwrap();

    let formal_a = VariantRuleSet {
        rules: vec![valid_rule.clone()],
        paused_events: BTreeSet::new(),
    };
    let mut paused = BTreeSet::new();
    paused.insert(evt_id);
    let temp_b_rules = VariantRuleSet {
        rules: vec![valid_rule],
        paused_events: paused,
    };

    let mut ws = DesignVariantWorkspace::new(rev1.clone(), formal_a.clone());
    ws.start_temp_b(
        CandidateId::new("cnd_b1").unwrap(),
        "Pause R",
        temp_b_rules.clone(),
    );
    assert!(ws.discard_temp_b());
    assert_eq!(ws.formal_a, formal_a);
    assert!(ws.temp_b.is_none());

    // Start Temp B pinned to rev1, then advance Formal A to rev2 -> adopting stale B MUST fail!
    ws.start_temp_b(CandidateId::new("cnd_b2").unwrap(), "Pause R", temp_b_rules);
    ws.advance_formal_revision(rev2, formal_a);
    let err = ws.adopt_temp_b(rev3).unwrap_err();
    assert_eq!(err.code, DiagnosticCode::StalePreviewRejected);
}

#[test]
fn a05_rule_exception_display_override_and_conflicting_input_override() {
    let lect = LectId::new("lct_main").unwrap();
    let stg = StageId::new("stg_1").unwrap();
    let evt = EventId::new("evt_r").unwrap();
    let rule =
        SoundChangeRule::intervocalic_voicing(RuleId::new("rul_r").unwrap(), evt.clone(), ["a"]);
    let mut stage = HistoricalStage::new(stg.clone(), lect, "S1");
    stage.push_event(evt.clone());
    let variant = VariantRuleSet {
        rules: vec![rule],
        paused_events: BTreeSet::new(),
    };
    let lex = LexemeId::new("lex_apa").unwrap();
    let base_ipa = vec!["a".into(), "p".into(), "a".into()];

    // 1. RuleException exempts only this lexeme from evt_r
    let choices_ex = AuthorChoices {
        rule_exceptions: vec![RuleException {
            lexeme_id: lex.clone(),
            event_id: evt.clone(),
            reason: "ritual conservatism".into(),
        }],
        ..Default::default()
    };
    let res_ex = evaluate_entry_in_stage(
        &lex,
        "apa",
        Some(&base_ipa),
        &FormationAnchor::Before(evt.clone()),
        &stage,
        &variant,
        &choices_ex,
    )
    .unwrap();
    assert_eq!(
        res_ex.predicted_pronunciation.as_deref(),
        Some(base_ipa.as_slice())
    );
    assert_eq!(
        res_ex.steps[0].non_match_reason,
        Some(NonMatchReason::SkippedByRuleException)
    );

    // 2. DisplayOverride changes display spelling without altering predicted pronunciation
    let choices_disp = AuthorChoices {
        display_overrides: vec![DisplayOverride {
            lexeme_id: lex.clone(),
            stage_id: stg.clone(),
            value: FormValue::Spelling("Appa".into()),
        }],
        ..Default::default()
    };
    let res_disp = evaluate_entry_in_stage(
        &lex,
        "apa",
        Some(&base_ipa),
        &FormationAnchor::Before(evt.clone()),
        &stage,
        &variant,
        &choices_disp,
    )
    .unwrap();
    assert_eq!(res_disp.spelling, "Appa");
    assert_eq!(
        res_disp.predicted_pronunciation,
        Some(vec!["a".into(), "b".into(), "a".into()])
    );

    // 3. Conflicting InputOverrides on the same (lexeme, stage, attribute) pause strict derivation cleanly
    let choices_conflict = AuthorChoices {
        input_overrides: vec![
            InputOverride {
                lexeme_id: lex.clone(),
                stage_id: stg.clone(),
                value: FormValue::Pronunciation(vec!["a".into(), "p".into(), "a".into()]),
            },
            InputOverride {
                lexeme_id: lex.clone(),
                stage_id: stg,
                value: FormValue::Pronunciation(vec!["a".into(), "t".into(), "a".into()]),
            },
        ],
        ..Default::default()
    };
    let err = evaluate_entry_in_stage(
        &lex,
        "apa",
        Some(&base_ipa),
        &FormationAnchor::Before(evt),
        &stage,
        &variant,
        &choices_conflict,
    )
    .unwrap_err();
    assert_eq!(err.code, DiagnosticCode::ConflictingInputOverride);
}
