//! `3BR07` (`R07`, `C01`, `C04`, `C12`, `C22`, `C23`) regression tests:
//! - `canon_and_watch_are_distinct`: same occurrence with BOTH Pronunciation Canon and WatchedPassage
//!   reports `canon_deviation_count == 1` & `watched_alert_count == 1` separately; unacknowledged Canon
//!   is rejected by `AppSession::adopt_temp_candidate`; explicit acknowledgment succeeds WITHOUT
//!   mutating the Canon constraint or occurrence; spelling-only Canon does NOT fire on pronunciation
//!   change; watched-only and missing-IPA-only adopt cleanly.
//! - `ack_bound_to_report`: acknowledgment bound to Report 1 CANNOT be reused for Report 2 after
//!   Candidate B changes; missing-IPA + broken anchor remains hard-blocked even if Canon ack is passed.

mod common;

use common::{add_canon_constraint, build_s0_fixture, temp_dir};
use std::collections::BTreeMap;
use telysta_app::{
    evaluate_project_chain_evolution_on_snapshot, AdoptCandidateRequest, AppSession,
    CandidateChainOverride, CandidateChainStep, CommitRequest, Mutation,
};
use telysta_core::choices::{CanonCheckStatus, FormAttribute};
use telysta_core::diagnostic::DiagnosticCode;
use telysta_core::entity::PersistedCanonRule;
use telysta_core::history::FormationAnchor;
use telysta_core::id::{ConstraintId, EventId, OperationId};

#[test]
fn canon_and_watch_are_distinct() {
    let dir = temp_dir("3br07_canon_watch");

    // 1. S3 Canon fixture: 2nd `aki` in Block 40 has BOTH Pronunciation Canon (`a g i`) AND WatchedPassage!
    let s3_path = dir.join("s3_pron_canon.telysta");
    let mut session = AppSession::default();
    let s0 = build_s0_fixture(&mut session, &s3_path, true);
    let cst_pron = add_canon_constraint(
        &mut session,
        s0.occ_40_second.clone(),
        FormAttribute::Pronunciation,
        "a g i",
    );
    let rev_before = session.snapshot().unwrap().current_revision;

    let cand = session
        .start_temp_candidate(
            "Dentalize".into(),
            "k -> d / V _ V".into(),
            vec!["a".into(), "u".into(), "i".into()],
            false,
        )
        .unwrap()
        .temp_candidate
        .unwrap();

    let rep = session.evaluate_project_evolution(None).unwrap();
    assert_eq!(rep.canon_deviation_count, 1);
    assert_eq!(rep.canon_unknown_count, 0);
    assert_eq!(rep.watched_alert_count, 1);
    assert_eq!(rep.canon_details.len(), 1);
    let detail = &rep.canon_details[0];
    assert_eq!(detail.constraint_id, cst_pron);
    assert_eq!(detail.occurrence_id, s0.occ_40_second);
    assert_eq!(detail.block_position, Some(39)); // 0-based index of Block 40
    assert_eq!(detail.surface, "aki");
    assert_eq!(detail.attribute, FormAttribute::Pronunciation);
    assert_eq!(detail.status, CanonCheckStatus::Deviation);
    assert_eq!(detail.expected, "a g i");
    assert_eq!(detail.actual.as_deref(), Some("a d i"));

    // Unacknowledged Canon deviation MUST be rejected directly by AppSession!
    let err_no_ack = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: cand.base_revision.clone(),
            candidate_id: cand.id.clone(),
            candidate_digest: cand.digest.clone(),
            reviewed_report_id: rep.report_id.clone(),
            acknowledged_canon_ids: Vec::new(),
        })
        .expect_err("unacknowledged Canon deviation MUST be rejected");
    assert_eq!(err_no_ack.code, DiagnosticCode::InvalidInput);
    assert_eq!(
        err_no_ack.params.get("detail").map(String::as_str),
        Some("canon_acknowledgment_required")
    );
    assert_eq!(session.snapshot().unwrap().current_revision, rev_before);
    assert!(session.snapshot().unwrap().temp_candidate.is_some());

    // Explicit report-bound acknowledgment of `cst_pron` adopts cleanly WITHOUT altering Canon or prose!
    let ok = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: cand.base_revision,
            candidate_id: cand.id,
            candidate_digest: cand.digest,
            reviewed_report_id: rep.report_id,
            acknowledged_canon_ids: vec![cst_pron.clone()],
        })
        .unwrap();
    assert!(!ok.replayed);

    let after = session.snapshot().unwrap();
    let canon_after = after
        .canon_rules
        .iter()
        .find(|c| c.id == cst_pron)
        .expect("Canon constraint MUST remain intact after adoption");
    assert_eq!(canon_after.expected_text, "a g i");
    let occ_after = after
        .occurrences
        .iter()
        .find(|o| o.id == s0.occ_40_second)
        .unwrap();
    assert_eq!(occ_after.surface, "aki");
    session.close_project().unwrap();

    // 2. Spelling-only Canon + WatchedPassage + missing IPA (`Neve`):
    //    Pronunciation change MUST NOT trigger Spelling Canon; watched-only & missing-IPA-only adopt cleanly!
    let sp_path = dir.join("s3_spelling_only_canon.telysta");
    let s0_sp = build_s0_fixture(&mut session, &sp_path, true);
    let rev_sp = session.snapshot().unwrap().current_revision;
    let cst_spell = ConstraintId::new("cst_aki_spelling_only").unwrap();
    session
        .commit(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: rev_sp,
            summary: "add spelling-only canon on 2nd aki".into(),
            mutations: vec![Mutation::UpsertCanonRule(PersistedCanonRule {
                id: cst_spell,
                occurrence_id: s0_sp.occ_40_second.clone(),
                attribute: FormAttribute::Spelling,
                expected_text: "aki".into(),
            })],
        })
        .unwrap();
    let cand_sp = session
        .start_temp_candidate(
            "Dentalize".into(),
            "k -> d / V _ V".into(),
            vec!["a".into(), "u".into(), "i".into()],
            false,
        )
        .unwrap()
        .temp_candidate
        .unwrap();
    let rep_sp = session.evaluate_project_evolution(None).unwrap();
    assert_eq!(rep_sp.canon_deviation_count, 0);
    assert_eq!(rep_sp.canon_unknown_count, 0);
    assert_eq!(rep_sp.watched_alert_count, 1);
    assert_eq!(rep_sp.missing_ipa_count, 1); // Neve missing IPA

    let ok_sp = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: cand_sp.base_revision,
            candidate_id: cand_sp.id,
            candidate_digest: cand_sp.digest,
            reviewed_report_id: rep_sp.report_id,
            acknowledged_canon_ids: Vec::new(), // Watched-only & spelling-only Canon need ZERO ack!
        })
        .unwrap();
    assert!(!ok_sp.replayed);

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn ack_bound_to_report() {
    let dir = temp_dir("3br07_ack_bound");
    let path = dir.join("s3_ack_bound.telysta");
    let mut session = AppSession::default();
    let s0 = build_s0_fixture(&mut session, &path, true);
    let cst_pron = add_canon_constraint(
        &mut session,
        s0.occ_40_second.clone(),
        FormAttribute::Pronunciation,
        "a g i",
    );

    // Stage Candidate B1 (`k -> d`), review Report 1.
    let _cand_b1 = session
        .start_temp_candidate(
            "B1".into(),
            "k -> d / V _ V".into(),
            vec!["a".into(), "u".into(), "i".into()],
            false,
        )
        .unwrap()
        .temp_candidate
        .unwrap();
    let rep1 = session.evaluate_project_evolution(None).unwrap();
    assert_eq!(rep1.canon_deviation_count, 1);

    // Replace with Candidate B2 (`k -> t`), and attempt adopting B2 using Report 1's ID + ack!
    let cand_b2 = session
        .start_temp_candidate(
            "B2".into(),
            "k -> t / V _ V".into(),
            vec!["a".into(), "u".into(), "i".into()],
            false,
        )
        .unwrap()
        .temp_candidate
        .unwrap();
    let err_wrong_report = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: cand_b2.base_revision.clone(),
            candidate_id: cand_b2.id.clone(),
            candidate_digest: cand_b2.digest.clone(),
            reviewed_report_id: rep1.report_id,
            acknowledged_canon_ids: vec![cst_pron.clone()],
        })
        .expect_err("ack bound to Report 1 MUST NOT authorize adopting Candidate B2");
    assert_eq!(err_wrong_report.code, DiagnosticCode::StalePreviewRejected);

    // Contrast: missing IPA (`Neve`) + broken anchor MUST STILL report `needs_anchor_review_count == 1`
    // (hard-blocked, never downgraded to missing-IPA-only!).
    let snap = session.snapshot().unwrap();
    let mut anchors = BTreeMap::new();
    anchors.insert(
        s0.lex_neve.clone(),
        FormationAnchor::After(EventId::new("evt_deleted_everywhere").unwrap()),
    );
    let broken_rep = evaluate_project_chain_evolution_on_snapshot(
        &snap,
        Some(&CandidateChainOverride {
            steps: vec![CandidateChainStep {
                label: "B2".into(),
                rule_source: "k -> t / V _ V".into(),
                vowels: vec!["a".into(), "u".into(), "i".into()],
                paused: false,
                event_id: None,
            }],
            lexeme_anchors: anchors,
        }),
    );
    assert_eq!(broken_rep.needs_anchor_review_count, 1);
    assert_eq!(broken_rep.missing_ipa_any_count, 1);
    assert_eq!(broken_rep.missing_ipa_count, 0); // Anchor anomaly takes precedence over pure MissingIpa!

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}
