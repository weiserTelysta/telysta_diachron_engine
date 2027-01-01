//! `3BR02` (`R01`, `R02`) regression tests:
//! - Server-side full-scope report verification & budget enforcement (`reject_incomplete_adoption`)
//! - Idempotent replay BEFORE candidate/report lookup & legacy v1 receipt replay (`replay_before_candidate_lookup`)
//! - Desktop generic `commit_operation` bypass rejection for `UpsertStageRule`.

mod common;

use common::{build_s0_fixture, build_s3_budget_fixture, temp_dir};
use rusqlite::Connection;
use serde::Serialize;
use sha2::{Digest, Sha256};
use telysta_app::{
    validate_desktop_commit_mutations, AdoptCandidateRequest, AppSession, CommitRequest, Mutation,
    ProjectStore,
};
use telysta_core::diagnostic::DiagnosticCode;
use telysta_core::entity::{Lexeme, PersistedRuleConfig};
use telysta_core::id::{CandidateId, LexemeId, OperationId, RevisionId, RuleId};

#[test]
fn reject_incomplete_adoption() {
    let dir = temp_dir("3br02_incomplete");

    // 1. `S3` 129 `a`s doubled to 258 segments (> MAX_OUTPUT_SEGMENTS=256):
    //    BOTH `AppSession::adopt_temp_candidate` (even with registered report_id!) AND direct
    //    `ProjectStore::adopt_temp_candidate` MUST reject with zero formal writes and B preserved!
    let s3_path = dir.join("s3_budget.telysta");
    let mut session = AppSession::default();
    let (_blk_id, _lex_id) = build_s3_budget_fixture(&mut session, &s3_path);
    let rev_before = session.snapshot().unwrap().current_revision;

    let cand = session
        .start_temp_candidate(
            "Double A".into(),
            "a -> a a / * _ *".into(),
            vec!["a".into()],
            false,
        )
        .unwrap()
        .temp_candidate
        .unwrap();
    let rep = session.evaluate_project_evolution(None).unwrap();
    assert_eq!(rep.eval_error_count, 1);
    assert!(rep.homophony_baseline_incomplete);
    assert!(rep.candidate_b_error.is_none());

    let err = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: cand.base_revision.clone(),
            candidate_id: cand.id.clone(),
            candidate_digest: cand.digest.clone(),
            reviewed_report_id: rep.report_id.clone(),
            acknowledged_canon_ids: Vec::new(),
        })
        .expect_err("129-a budget overflow MUST be rejected by AppSession");
    assert_eq!(err.code, DiagnosticCode::InvalidInput);
    assert_eq!(
        err.params.get("detail").map(String::as_str),
        Some("adoption_eval_error_blocked")
    );
    let snap_after = session.snapshot().unwrap();
    assert_eq!(snap_after.current_revision, rev_before);
    assert!(snap_after.stage_rules.is_empty());
    assert_eq!(
        snap_after.temp_candidate.as_ref().map(|c| &c.id),
        Some(&cand.id)
    );
    session.close_project().unwrap();

    // Direct storage transaction bypass MUST ALSO reject the same budget overflow!
    let mut raw_store = ProjectStore::open(&s3_path).unwrap();
    let raw_err = raw_store
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: cand.base_revision.clone(),
            candidate_id: cand.id.clone(),
            candidate_digest: cand.digest.clone(),
            reviewed_report_id: None,
            acknowledged_canon_ids: Vec::new(),
        })
        .expect_err("ProjectStore transaction MUST ALSO reject budget overflow");
    assert_eq!(raw_err.code, DiagnosticCode::InvalidInput);
    assert_eq!(raw_store.current_revision().unwrap(), rev_before);
    assert!(raw_store.snapshot().unwrap().temp_candidate.is_some());
    raw_store.close().unwrap();

    // 2. Valid `S0` (with intentional missing IPA on `Neve`) MUST reject:
    //    - missing `reviewed_report_id` (`None`)
    //    - forged/unknown `reviewed_report_id`
    //    - partial-scope report (`evaluate_project_evolution_subset`)
    //    - cross-session report (reopened session cannot reuse old session's report_id)
    let s0_path = dir.join("s0_report_checks.telysta");
    build_s0_fixture(&mut session, &s0_path, true);
    let s0_rev = session.snapshot().unwrap().current_revision;
    let s0_cand = session
        .start_temp_candidate(
            "Dentalize".into(),
            "k -> d / V _ V".into(),
            vec!["a".into(), "u".into(), "i".into()],
            false,
        )
        .unwrap()
        .temp_candidate
        .unwrap();

    // Missing report_id
    let err_missing = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: s0_cand.base_revision.clone(),
            candidate_id: s0_cand.id.clone(),
            candidate_digest: s0_cand.digest.clone(),
            reviewed_report_id: None,
            acknowledged_canon_ids: Vec::new(),
        })
        .expect_err("missing reviewed_report_id must be rejected");
    assert_eq!(err_missing.code, DiagnosticCode::StalePreviewRejected);

    // Forged report_id
    let err_forged = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: s0_cand.base_revision.clone(),
            candidate_id: s0_cand.id.clone(),
            candidate_digest: s0_cand.digest.clone(),
            reviewed_report_id: Some("rep_forged_999".into()),
            acknowledged_canon_ids: Vec::new(),
        })
        .expect_err("forged report_id must be rejected");
    assert_eq!(err_forged.code, DiagnosticCode::StalePreviewRejected);

    // Partial-scope subset report (`max_lexemes = 5` out of 42 active lexemes)
    let partial_rep = session.evaluate_project_evolution_subset(None, 5).unwrap();
    assert!(partial_rep.report_id.is_some());
    let err_partial = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: s0_cand.base_revision.clone(),
            candidate_id: s0_cand.id.clone(),
            candidate_digest: s0_cand.digest.clone(),
            reviewed_report_id: partial_rep.report_id,
            acknowledged_canon_ids: Vec::new(),
        })
        .expect_err("partial-scope report must be rejected");
    assert_eq!(err_partial.code, DiagnosticCode::StalePreviewRejected);
    assert_eq!(
        err_partial.params.get("detail").map(String::as_str),
        Some("partial_report_cannot_adopt")
    );

    // Register valid full-scope report in Session 1, then reopen in Session 2 -> old report_id invalid!
    let full_rep_s1 = session.evaluate_project_evolution(None).unwrap();
    assert_eq!(full_rep_s1.missing_ipa_count, 1); // Neve missing IPA is allowed!
    session.close_project().unwrap();

    session.open_project(&s0_path).unwrap();
    let err_reopened = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: s0_cand.base_revision.clone(),
            candidate_id: s0_cand.id.clone(),
            candidate_digest: s0_cand.digest.clone(),
            reviewed_report_id: full_rep_s1.report_id,
            acknowledged_canon_ids: Vec::new(),
        })
        .expect_err("cross-session report_id must be rejected after reopen");
    assert_eq!(err_reopened.code, DiagnosticCode::StalePreviewRejected);
    assert_eq!(session.snapshot().unwrap().current_revision, s0_rev);

    // Desktop generic IPC bypass guard MUST block raw `UpsertStageRule` mutations!
    let ipc_bypass =
        validate_desktop_commit_mutations(&[Mutation::UpsertStageRule(PersistedRuleConfig {
            id: RuleId::new("rul_primary").unwrap(),
            label: "Bypass".into(),
            rule_source: "k -> d / V _ V".into(),
            vowels: vec!["a".into()],
            active: true,
        })])
        .expect_err("desktop generic commit_operation MUST block raw UpsertStageRule");
    assert_eq!(ipc_bypass.code, DiagnosticCode::InvalidInput);
    assert_eq!(
        ipc_bypass.params.get("detail").map(String::as_str),
        Some("stage_rule_requires_adopt_flow")
    );

    // Positive contrast: fresh full-scope report in Session 2 adopts cleanly despite `Neve` missing IPA!
    let full_rep_s2 = session.evaluate_project_evolution(None).unwrap();

    // Real report becomes stale while `report_id` is unchanged (Candidate B replaced by B2)
    let s0_cand_b2 = session
        .start_temp_candidate(
            "Dentalize B2".into(),
            "k -> t / V _ V".into(),
            vec!["a".into(), "u".into(), "i".into()],
            false,
        )
        .unwrap()
        .temp_candidate
        .unwrap();
    let err_stale_same_id = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: s0_cand_b2.base_revision.clone(),
            candidate_id: s0_cand_b2.id.clone(),
            candidate_digest: s0_cand_b2.digest.clone(),
            reviewed_report_id: full_rep_s2.report_id.clone(),
            acknowledged_canon_ids: Vec::new(),
        })
        .expect_err("real report stale while report_id unchanged MUST be rejected");
    assert_eq!(err_stale_same_id.code, DiagnosticCode::StalePreviewRejected);
    assert_eq!(
        err_stale_same_id.params.get("detail").map(String::as_str),
        Some("report_dependencies_changed")
    );
    assert_eq!(session.snapshot().unwrap().current_revision, s0_rev);

    let full_rep_b2 = session.evaluate_project_evolution(None).unwrap();
    let ok = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: s0_cand_b2.base_revision,
            candidate_id: s0_cand_b2.id,
            candidate_digest: s0_cand_b2.digest,
            reviewed_report_id: full_rep_b2.report_id,
            acknowledged_canon_ids: Vec::new(),
        })
        .unwrap();
    assert!(!ok.replayed);

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn legacy_v1_adopt_receipt_still_replays_and_rejects_mismatch() {
    let dir = temp_dir("3br02_legacy_v1_receipt");
    let path = dir.join("legacy_v1.telysta");
    let mut session = AppSession::default();
    build_s0_fixture(&mut session, &path, false);
    let rev_base = session.snapshot().unwrap().current_revision;
    session.close_project().unwrap();

    // Synthesize a pre-3BR02 `adopt_temp_candidate_v1` receipt row directly in SQLite.
    #[derive(Serialize)]
    struct AdoptDigestPayloadV1<'a> {
        kind: &'a str,
        expected_revision: &'a str,
        candidate_id: &'a str,
        candidate_digest: &'a str,
    }
    let legacy_op = OperationId::generate();
    let legacy_cand_id = CandidateId::generate();
    let legacy_cand_digest = "legacy_v1_cand_digest_abc".to_string();
    let legacy_result_rev = RevisionId::generate();
    let v1_bytes = serde_json::to_vec(&AdoptDigestPayloadV1 {
        kind: "adopt_temp_candidate_v1",
        expected_revision: rev_base.as_str(),
        candidate_id: legacy_cand_id.as_str(),
        candidate_digest: &legacy_cand_digest,
    })
    .unwrap();
    let mut hasher = Sha256::new();
    hasher.update(v1_bytes);
    let v1_digest = format!("{:x}", hasher.finalize());

    {
        let conn = Connection::open(&path).unwrap();
        conn.execute(
            "INSERT INTO operation_receipts (operation_id, input_digest, resulting_revision) VALUES (?1, ?2, ?3)",
            rusqlite::params![legacy_op.as_str(), v1_digest, legacy_result_rev.as_str()],
        )
        .unwrap();
    }

    session.open_project(&path).unwrap();
    let replayed = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: legacy_op.clone(),
            expected_revision: rev_base.clone(),
            candidate_id: legacy_cand_id.clone(),
            candidate_digest: legacy_cand_digest,
            reviewed_report_id: None,
            acknowledged_canon_ids: Vec::new(),
        })
        .expect("legacy v1 adopt receipt MUST replay cleanly even without reviewed_report_id or active candidate");
    assert!(replayed.replayed);
    assert_eq!(replayed.revision_id, legacy_result_rev);

    let mismatch = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: legacy_op,
            expected_revision: rev_base,
            candidate_id: legacy_cand_id,
            candidate_digest: "tampered_legacy_digest".into(),
            reviewed_report_id: None,
            acknowledged_canon_ids: Vec::new(),
        })
        .expect_err("tampered legacy v1 payload MUST return IdempotentKeyPayloadMismatch");
    assert_eq!(mismatch.code, DiagnosticCode::IdempotentKeyPayloadMismatch);

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn replay_before_candidate_lookup() {
    let dir = temp_dir("3br02_replay");
    let path = dir.join("replay.telysta");
    let mut session = AppSession::default();
    build_s0_fixture(&mut session, &path, false);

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
    let full_rep = session.evaluate_project_evolution(None).unwrap();
    let op_id = OperationId::generate();
    let adopt_req = AdoptCandidateRequest {
        operation_id: op_id.clone(),
        expected_revision: cand.base_revision.clone(),
        candidate_id: cand.id.clone(),
        candidate_digest: cand.digest.clone(),
        reviewed_report_id: full_rep.report_id.clone(),
        acknowledged_canon_ids: Vec::new(),
    };

    // 1. First adoption commits & consumes Temp Candidate B.
    let first = session.adopt_temp_candidate(adopt_req.clone()).unwrap();
    assert!(!first.replayed);
    assert!(session.snapshot().unwrap().temp_candidate.is_none());

    // 2. Advance formal revision further AND close/reopen session (clearing report_registry!).
    let rev_after_adopt = session.snapshot().unwrap().current_revision;
    session
        .commit(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: rev_after_adopt,
            summary: "subsequent unrelated lexeme edit".into(),
            mutations: vec![Mutation::UpsertLexeme(Lexeme {
                id: LexemeId::generate(),
                citation_spelling: "later".into(),
                underlying_ipa: Some("l a t e r".into()),
                pos: Some("noun".into()),
                retired: false,
                private_note: None,
            })],
        })
        .unwrap();
    let rev_latest = session.snapshot().unwrap().current_revision;
    session.close_project().unwrap();

    // 3. Reopen and replay the EXACT lost-receipt `adopt_req`:
    //    MUST hit `operation_receipts` FIRST and return original `first.revision_id` with `replayed=true`
    //    WITHOUT failing `no_temp_candidate`, `StaleRevisionConflict`, or `unknown_or_cross_session_report`!
    session.open_project(&path).unwrap();
    let replayed = session.adopt_temp_candidate(adopt_req).unwrap();
    assert!(replayed.replayed);
    assert_eq!(replayed.revision_id, first.revision_id);
    assert_eq!(session.snapshot().unwrap().current_revision, rev_latest);

    // 4. Reusing same `operation_id` with altered payload MUST return IdempotentKeyPayloadMismatch!
    let mismatch = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: op_id,
            expected_revision: cand.base_revision,
            candidate_id: cand.id,
            candidate_digest: "tampered_digest".into(),
            reviewed_report_id: full_rep.report_id,
            acknowledged_canon_ids: Vec::new(),
        })
        .expect_err("altered payload for same operation_id MUST fail mismatch");
    assert_eq!(mismatch.code, DiagnosticCode::IdempotentKeyPayloadMismatch);

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}
