//! `3BR01` (`R01`) regression tests: v3 single-step adoption plan MUST match preview exactly;
//! multi-step or non-primary formal chains MUST mark SingleStepTrialOnly and reject adoption
//! without mutating Formal A or dropping Candidate B.

mod common;

use common::{append_s1_tail_rule, build_s0_fixture, temp_dir};
use telysta_app::{
    AdoptCandidateRequest, AppSession, CandidateRuleOverride, CommitRequest, Mutation,
};
use telysta_core::diagnostic::DiagnosticCode;
use telysta_core::entity::{Lexeme, PersistedRuleConfig, V3AdoptionPlan};
use telysta_core::id::{LexemeId, OperationId, RuleId};

#[test]
fn v3_plan_matches_commit() {
    // Case 1: S0 sole `rul_primary` (`k -> g / V _ V`, V={a,u,i}) -> Candidate B (`k -> d / V _ V`)
    // Preview B is `/a d i/`, adoption succeeds, reopened Formal A is `/a d i/`!
    let dir = temp_dir("3br01_match");
    let s0_path = dir.join("s0.telysta");
    let mut session = AppSession::default();
    let s0 = build_s0_fixture(&mut session, &s0_path, false);

    // Counterexample: V removing `i` yields `/a k i/`.
    let no_i = session
        .evaluate_project_evolution(Some(&CandidateRuleOverride {
            rule_source: "k -> d / V _ V".into(),
            vowels: vec!["a".into(), "u".into()],
            paused: false,
        }))
        .unwrap();
    assert_eq!(no_i.v3_adoption_plan, V3AdoptionPlan::UpdateSolePrimary);
    let aki_no_i = no_i
        .rows
        .iter()
        .find(|r| r.lexeme_id == s0.lex_aki)
        .unwrap();
    assert_eq!(
        aki_no_i.candidate_b_segments,
        Some(vec!["a".into(), "k".into(), "i".into()])
    );

    let staged = session
        .start_temp_candidate(
            "Dentalize".into(),
            "k -> d / V _ V".into(),
            vec!["a".into(), "u".into(), "i".into()],
            false,
        )
        .unwrap()
        .temp_candidate
        .unwrap();
    let preview = session.evaluate_project_evolution(None).unwrap();
    assert_eq!(preview.v3_adoption_plan, V3AdoptionPlan::UpdateSolePrimary);
    let aki_prev = preview
        .rows
        .iter()
        .find(|r| r.lexeme_id == s0.lex_aki)
        .unwrap();
    assert_eq!(
        aki_prev.candidate_b_segments,
        Some(vec!["a".into(), "d".into(), "i".into()])
    );

    session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: staged.base_revision,
            candidate_id: staged.id,
            candidate_digest: staged.digest,
            reviewed_report_id: preview.report_id,
            acknowledged_canon_ids: Vec::new(),
        })
        .unwrap();
    session.close_project().unwrap();

    // Reopen from disk and confirm Formal A matches previewed `/a d i/`.
    session.open_project(&s0_path).unwrap();
    let reopened_eval = session.evaluate_project_evolution(None).unwrap();
    let aki_after = reopened_eval
        .rows
        .iter()
        .find(|r| r.lexeme_id == s0.lex_aki)
        .unwrap();
    assert_eq!(
        aki_after.formal_a_segments,
        Some(vec!["a".into(), "d".into(), "i".into()])
    );
    assert_eq!(reopened_eval.formal_a_chain, vec!["k -> d / V _ V"]);
    session.close_project().unwrap();

    // Case 2: Empty Formal A chain -> InsertFirstPrimary succeeds and matches preview!
    let empty_path = dir.join("empty.telysta");
    let init = session
        .create_project(&empty_path, "EmptyChain", "zh-CN")
        .unwrap();
    let lex_aki = LexemeId::generate();
    session
        .commit(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: init.current_revision,
            summary: "add aki".into(),
            mutations: vec![Mutation::UpsertLexeme(Lexeme {
                id: lex_aki.clone(),
                citation_spelling: "aki".into(),
                underlying_ipa: Some("a k i".into()),
                pos: Some("noun".into()),
                retired: false,
                private_note: None,
            })],
        })
        .unwrap();
    let b_first = session
        .start_temp_candidate(
            "First Rule".into(),
            "k -> d / V _ V".into(),
            vec!["a".into(), "u".into(), "i".into()],
            false,
        )
        .unwrap()
        .temp_candidate
        .unwrap();
    let prev_empty = session.evaluate_project_evolution(None).unwrap();
    assert_eq!(
        prev_empty.v3_adoption_plan,
        V3AdoptionPlan::InsertFirstPrimary
    );
    session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: b_first.base_revision,
            candidate_id: b_first.id,
            candidate_digest: b_first.digest,
            reviewed_report_id: prev_empty.report_id,
            acknowledged_canon_ids: Vec::new(),
        })
        .unwrap();
    let after_empty = session.evaluate_project_evolution(None).unwrap();
    let aki_empty = after_empty
        .rows
        .iter()
        .find(|r| r.lexeme_id == lex_aki)
        .unwrap();
    assert_eq!(
        aki_empty.formal_a_segments,
        Some(vec!["a".into(), "d".into(), "i".into()])
    );
    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn v3_ambiguous_chain_rejected() {
    let dir = temp_dir("3br01_ambig");
    let mut session = AppSession::default();

    // Counterexample 1 (`S1`): Formal A has `[rul_primary: k->g, rul_z: d->t]`.
    // Single-step Candidate B (`k->d`) MUST report SingleStepTrialOnly and reject adoption
    // so Formal A never silently turns `/a k i/` into `/a t i/`!
    let s1_path = dir.join("s1.telysta");
    let s0 = build_s0_fixture(&mut session, &s1_path, false);
    append_s1_tail_rule(&mut session);
    let rev_before = session.snapshot().unwrap().current_revision;
    let staged = session
        .start_temp_candidate(
            "Single step B".into(),
            "k -> d / V _ V".into(),
            vec!["a".into(), "u".into(), "i".into()],
            false,
        )
        .unwrap()
        .temp_candidate
        .unwrap();
    let rep = session.evaluate_project_evolution(None).unwrap();
    assert_eq!(
        rep.v3_adoption_plan,
        V3AdoptionPlan::SingleStepTrialOnly {
            reason: "v3_multi_step_formal_chain".into()
        }
    );
    let err = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: staged.base_revision.clone(),
            candidate_id: staged.id.clone(),
            candidate_digest: staged.digest.clone(),
            reviewed_report_id: rep.report_id,
            acknowledged_canon_ids: Vec::new(),
        })
        .expect_err("S1 multi-step formal chain MUST reject v3 single-step adoption");
    assert_eq!(err.code, DiagnosticCode::InvalidInput);
    assert_eq!(
        err.params.get("detail").map(String::as_str),
        Some("v3_multi_step_formal_chain")
    );
    // Formal revision unchanged, Formal A still `/a g i/`, and Candidate B preserved!
    let after = session.snapshot().unwrap();
    assert_eq!(after.current_revision, rev_before);
    assert_eq!(
        after.temp_candidate.as_ref().map(|c| &c.id),
        Some(&staged.id)
    );
    assert_eq!(after.stage_rules.len(), 2);
    let after_eval = session.evaluate_project_evolution(None).unwrap();
    assert_eq!(
        after_eval
            .rows
            .iter()
            .find(|r| r.lexeme_id == s0.lex_aki)
            .unwrap()
            .formal_a_segments,
        Some(vec!["a".into(), "g".into(), "i".into()])
    );
    session.close_project().unwrap();

    // Counterexample 2: Sole non-primary rule (`rul_custom`, active).
    let non_prim_path = dir.join("non_primary.telysta");
    let init2 = session
        .create_project(&non_prim_path, "NonPrimary", "zh-CN")
        .unwrap();
    session
        .commit(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: init2.current_revision,
            summary: "sole non-primary rule".into(),
            mutations: vec![Mutation::UpsertStageRule(PersistedRuleConfig {
                id: RuleId::new("rul_custom").unwrap(),
                label: "Custom".into(),
                rule_source: "p -> b / V _ V".into(),
                vowels: vec!["a".into(), "u".into()],
                active: true,
            })],
        })
        .unwrap();
    let rev2 = session.snapshot().unwrap().current_revision;
    let b2 = session
        .start_temp_candidate(
            "B2".into(),
            "k -> d / V _ V".into(),
            vec!["a".into()],
            false,
        )
        .unwrap()
        .temp_candidate
        .unwrap();
    let rep2 = session.evaluate_project_evolution(None).unwrap();
    assert_eq!(
        rep2.v3_adoption_plan,
        V3AdoptionPlan::SingleStepTrialOnly {
            reason: "v3_non_primary_sole_rule".into()
        }
    );
    let err2 = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: b2.base_revision,
            candidate_id: b2.id.clone(),
            candidate_digest: b2.digest,
            reviewed_report_id: rep2.report_id,
            acknowledged_canon_ids: Vec::new(),
        })
        .expect_err("sole non-primary rule MUST reject v3 single-step adoption");
    assert_eq!(err2.code, DiagnosticCode::InvalidInput);
    assert_eq!(session.snapshot().unwrap().current_revision, rev2);
    assert_eq!(
        session
            .snapshot()
            .unwrap()
            .temp_candidate
            .as_ref()
            .map(|c| &c.id),
        Some(&b2.id)
    );
    session.close_project().unwrap();

    // Counterexample 3: No `rul_primary` and a paused non-primary rule (`rul_paused`, active = false).
    let paused_path = dir.join("paused_non_primary.telysta");
    let init3 = session
        .create_project(&paused_path, "PausedNonPrimary", "zh-CN")
        .unwrap();
    session
        .commit(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: init3.current_revision,
            summary: "paused non-primary rule".into(),
            mutations: vec![Mutation::UpsertStageRule(PersistedRuleConfig {
                id: RuleId::new("rul_paused").unwrap(),
                label: "Paused".into(),
                rule_source: "d -> t / V _ V".into(),
                vowels: vec!["a".into(), "i".into()],
                active: false,
            })],
        })
        .unwrap();
    let b3 = session
        .start_temp_candidate(
            "B3".into(),
            "k -> d / V _ V".into(),
            vec!["a".into()],
            false,
        )
        .unwrap()
        .temp_candidate
        .unwrap();
    let err3 = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: b3.base_revision,
            candidate_id: b3.id.clone(),
            candidate_digest: b3.digest,
            reviewed_report_id: None,
            acknowledged_canon_ids: Vec::new(),
        })
        .expect_err("paused non-primary rule MUST reject v3 single-step adoption");
    assert_eq!(err3.code, DiagnosticCode::InvalidInput);
    assert_eq!(
        session
            .snapshot()
            .unwrap()
            .temp_candidate
            .as_ref()
            .map(|c| &c.id),
        Some(&b3.id)
    );
    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}
