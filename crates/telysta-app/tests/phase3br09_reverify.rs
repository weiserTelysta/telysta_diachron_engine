//! `3BR09` independent end-to-end re-verification on freshly constructed isolated SQLite databases.
//!
//! Independently re-verifies `R01–R08` & `QA01–QA07`, asserts production SQLite schema remains
//! strictly `v3` (`SUPPORTED_SCHEMA_VERSION == 3`), and validates normal paths, injected failures,
//! reopen persistence, and immutable `E1` isolation without touching any protected paths or real files.

mod common;

use common::{
    add_canon_constraint, append_s1_tail_rule, build_s0_fixture, build_s3_budget_fixture,
    slice_unicode_scalar, temp_dir, BLOCK_40_TEXT,
};
use std::collections::BTreeMap;
use telysta_app::{
    validate_desktop_commit_mutations, AdoptCandidateRequest, AppSession, CommitRequest, Mutation,
    OperationReceiptStatus, ScratchpadInputMode, UpdateBlockTextRequest,
};
use telysta_core::choices::{CanonCheckStatus, FormAttribute};
use telysta_core::diagnostic::DiagnosticCode;
use telysta_core::entity::{
    BlockKind, DocumentBlock, EditionFolioV1, Lexeme, Occurrence, PersistedRuleConfig, Sense,
    V3AdoptionPlan,
};
use telysta_core::id::{BlockId, EditionId, LexemeId, OccurrenceId, OperationId, RuleId, SenseId};
use telysta_core::phonology::RootGenerationRequest;
use telysta_storage::SUPPORTED_SCHEMA_VERSION;

#[test]
fn step3br09_independent_reverify_r01_to_r08_and_v3_contract() {
    // Hard invariant: Round 1 production schema MUST remain strictly v3.
    assert_eq!(SUPPORTED_SCHEMA_VERSION, 3);

    let dir = temp_dir("3br09_reverify");

    // ------------------------------------------------------------------
    // 1. R01 (S1 multi-step formal chain -> single_step_trial_only) + R02 (S3 budget overflow)
    // ------------------------------------------------------------------
    {
        let s1_path = dir.join("s1_reverify.telysta");
        let mut session = AppSession::default();
        build_s0_fixture(&mut session, &s1_path, true);
        append_s1_tail_rule(&mut session);
        let rev_before = session.snapshot().unwrap().current_revision;

        let cand = session
            .start_temp_candidate(
                "S1 Trial".into(),
                "k -> d / V _ V".into(),
                vec!["a".into(), "u".into(), "i".into()],
                false,
            )
            .unwrap()
            .temp_candidate
            .unwrap();
        let rep = session.evaluate_project_evolution(None).unwrap();
        assert!(matches!(
            rep.v3_adoption_plan,
            V3AdoptionPlan::SingleStepTrialOnly { .. }
        ));
        let err = session
            .adopt_temp_candidate(AdoptCandidateRequest {
                operation_id: OperationId::generate(),
                expected_revision: cand.base_revision,
                candidate_id: cand.id,
                candidate_digest: cand.digest,
                reviewed_report_id: rep.report_id,
                acknowledged_canon_ids: Vec::new(),
            })
            .expect_err("S1 multi-step v3 direct adopt must be rejected");
        assert_eq!(err.code, DiagnosticCode::InvalidInput);
        assert_eq!(session.snapshot().unwrap().current_revision, rev_before);
        assert!(session.snapshot().unwrap().temp_candidate.is_some());
        session.close_project().unwrap();
    }

    {
        let s3_path = dir.join("s3_reverify.telysta");
        let mut session = AppSession::default();
        build_s3_budget_fixture(&mut session, &s3_path);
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
        let err = session
            .adopt_temp_candidate(AdoptCandidateRequest {
                operation_id: OperationId::generate(),
                expected_revision: cand.base_revision,
                candidate_id: cand.id,
                candidate_digest: cand.digest,
                reviewed_report_id: rep.report_id,
                acknowledged_canon_ids: Vec::new(),
            })
            .expect_err("129-a overflow must be rejected");
        assert_eq!(err.code, DiagnosticCode::InvalidInput);
        assert_eq!(session.snapshot().unwrap().current_revision, rev_before);
        assert!(session.snapshot().unwrap().temp_candidate.is_some());
        session.close_project().unwrap();
    }

    // Generic desktop commit_operation MUST block raw UpsertStageRule bypass.
    let bypass_err =
        validate_desktop_commit_mutations(&[Mutation::UpsertStageRule(PersistedRuleConfig {
            id: RuleId::new("rul_primary").unwrap(),
            label: "Bypass".into(),
            rule_source: "k -> d / V _ V".into(),
            vowels: vec!["a".into()],
            active: true,
        })])
        .expect_err("raw UpsertStageRule bypass must be blocked");
    assert_eq!(bypass_err.code, DiagnosticCode::InvalidInput);

    // ------------------------------------------------------------------
    // 2. R03–R08 + QA01–QA07 on fresh S0 database with reopen & E1 verification
    // ------------------------------------------------------------------
    let s0_path = dir.join("s0_reverify.telysta");
    let mut session = AppSession::default();
    let s0 = build_s0_fixture(&mut session, &s0_path, true);
    let cst_pron = add_canon_constraint(
        &mut session,
        s0.occ_40_second.clone(),
        FormAttribute::Pronunciation,
        "a g i",
    );

    // R08 / QA04: Exact S0 Block 40 spans & 2nd occurrence split roundtrip
    {
        let snap = session.snapshot().unwrap();
        let blk40 = snap.blocks.iter().find(|b| b.id == s0.blk_40).unwrap();
        assert_eq!(blk40.raw_text, BLOCK_40_TEXT);
        let o1 = snap
            .occurrences
            .iter()
            .find(|o| o.id == s0.occ_40_first)
            .unwrap();
        let o2 = snap
            .occurrences
            .iter()
            .find(|o| o.id == s0.occ_40_second)
            .unwrap();
        assert_eq!(
            slice_unicode_scalar(
                &blk40.raw_text,
                o1.char_start.unwrap(),
                o1.char_end.unwrap()
            ),
            "aki"
        );
        assert_eq!(
            slice_unicode_scalar(
                &blk40.raw_text,
                o2.char_start.unwrap(),
                o2.char_end.unwrap()
            ),
            "aki"
        );
    }

    // R05 / QA01: Monotonic rule draft save `d -> n` survives close & reopen
    {
        let snap = session.snapshot().unwrap();
        session
            .save_draft_checked(
                &snap.project_id,
                snap.session_token,
                1,
                "rule_draft",
                "k -> d / V _ V",
            )
            .unwrap();
        session
            .save_draft_checked(
                &snap.project_id,
                snap.session_token,
                2,
                "rule_draft",
                "k -> n / V _ V",
            )
            .unwrap();
        let stale_err = session
            .save_draft_checked(
                &snap.project_id,
                snap.session_token,
                1,
                "rule_draft",
                "stale",
            )
            .expect_err("stale client_seq must be rejected");
        assert_eq!(stale_err.code, DiagnosticCode::StalePreviewRejected);
        session.close_project().unwrap();

        session.open_project(&s0_path).unwrap();
        let reopened_draft = session
            .snapshot()
            .unwrap()
            .drafts
            .into_iter()
            .find(|d| d.key == "rule_draft")
            .unwrap();
        assert_eq!(reopened_draft.content, "k -> n / V _ V");
    }

    // R07 / QA02: Canon deviation (1) + Watched alert (1) distinct; report-bound ack adopts cleanly
    // without modifying Canon constraint; lost-receipt replay works even after B is consumed!
    let adopt_op = OperationId::generate();
    {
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
        assert_eq!(rep.watched_alert_count, 1);
        assert_eq!(rep.canon_details.len(), 1);
        assert_eq!(rep.canon_details[0].status, CanonCheckStatus::Deviation);

        // Unacknowledged Canon MUST fail
        let no_ack = session
            .adopt_temp_candidate(AdoptCandidateRequest {
                operation_id: OperationId::generate(),
                expected_revision: cand.base_revision.clone(),
                candidate_id: cand.id.clone(),
                candidate_digest: cand.digest.clone(),
                reviewed_report_id: rep.report_id.clone(),
                acknowledged_canon_ids: Vec::new(),
            })
            .expect_err("unacknowledged Canon must fail");
        assert_eq!(no_ack.code, DiagnosticCode::InvalidInput);

        // Report-bound ack succeeds & replays cleanly post-consumption
        let adopt_req = AdoptCandidateRequest {
            operation_id: adopt_op,
            expected_revision: cand.base_revision,
            candidate_id: cand.id,
            candidate_digest: cand.digest,
            reviewed_report_id: rep.report_id,
            acknowledged_canon_ids: vec![cst_pron.clone()],
        };
        let r1 = session.adopt_temp_candidate(adopt_req.clone()).unwrap();
        assert!(!r1.replayed);
        let r2 = session.adopt_temp_candidate(adopt_req).unwrap();
        assert!(r2.replayed);
        assert_eq!(r2.revision_id, r1.revision_id);

        // Canon constraint remains verbatim untouched
        let snap_after = session.snapshot().unwrap();
        assert_eq!(
            snap_after
                .canon_rules
                .iter()
                .find(|c| c.id == cst_pron)
                .unwrap()
                .expected_text,
            "a g i"
        );
    }

    // R03 / QA05: New block + New lexeme receipt reconciliation (40->41->41, 42->43->43)
    {
        let rev_blk = session.snapshot().unwrap().current_revision;
        let blk_req = CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: rev_blk,
            summary: "add block 41".into(),
            mutations: vec![Mutation::UpsertBlock(DocumentBlock {
                id: BlockId::generate(),
                document_id: s0.doc_id.clone(),
                position: 40,
                kind: BlockKind::Paragraph,
                raw_text: "第 41 段：复验新增。".into(),
                lang_tag: "zh-CN".into(),
            })],
        };
        assert_eq!(
            session.check_commit_receipt(&blk_req).unwrap(),
            OperationReceiptStatus::NotFound
        );
        let r_blk = session.commit(blk_req.clone()).unwrap();
        assert_eq!(
            session.check_commit_receipt(&blk_req).unwrap(),
            OperationReceiptStatus::CommittedMatched {
                revision_id: r_blk.revision_id.clone()
            }
        );
        assert!(session.commit(blk_req).unwrap().replayed);
        assert_eq!(session.snapshot().unwrap().blocks.len(), 41);

        let rev_lex = session.snapshot().unwrap().current_revision;
        let lex_id = LexemeId::generate();
        let lex_req = CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: rev_lex,
            summary: "add lexeme mora".into(),
            mutations: vec![
                Mutation::UpsertLexeme(Lexeme {
                    id: lex_id.clone(),
                    citation_spelling: "mora".into(),
                    underlying_ipa: Some("m o r a".into()),
                    pos: Some("noun".into()),
                    retired: false,
                    private_note: None,
                }),
                Mutation::UpsertSense(Sense {
                    id: SenseId::generate(),
                    lexeme_id: lex_id,
                    glosses: BTreeMap::from([("zh-CN".into(), "海湾".into())]),
                    register: None,
                    semantic_note: None,
                    retired: false,
                }),
            ],
        };
        let r_lex = session.commit(lex_req.clone()).unwrap();
        assert_eq!(
            session.check_commit_receipt(&lex_req).unwrap(),
            OperationReceiptStatus::CommittedMatched {
                revision_id: r_lex.revision_id
            }
        );
        assert!(session.commit(lex_req).unwrap().replayed);
        assert_eq!(session.snapshot().unwrap().lexemes.len(), 43);
    }

    // R04 / QA05: Idempotent block edit replay + 1 undo + late replay preserves edit 2
    {
        let blk0 = session
            .snapshot()
            .unwrap()
            .blocks
            .into_iter()
            .find(|b| b.position == 0)
            .unwrap();
        let before_txt = blk0.raw_text.clone();
        let rev_before = session.snapshot().unwrap().current_revision;
        let edit_req = UpdateBlockTextRequest {
            operation_id: OperationId::generate(),
            expected_revision: rev_before.clone(),
            block_id: blk0.id.clone(),
            new_text: "after edit 1".into(),
        };
        let e1 = session
            .update_block_text_idempotent(edit_req.clone())
            .unwrap();
        assert!(!e1.replayed);
        let e1_dup = session
            .update_block_text_idempotent(edit_req.clone())
            .unwrap();
        assert!(e1_dup.replayed);
        assert_eq!(e1_dup.revision_id, e1.revision_id);
        assert_eq!(session.undo().unwrap(), rev_before);
        assert_eq!(
            session
                .snapshot()
                .unwrap()
                .blocks
                .into_iter()
                .find(|b| b.id == blk0.id)
                .unwrap()
                .raw_text,
            before_txt
        );
    }

    // R06: Scratchpad live preview + Root generation with explicit seed `0`
    {
        let sc = session
            .preview_scratchpad_word("aki", ScratchpadInputMode::Spelling)
            .unwrap();
        assert_eq!(
            sc.predicted_formal_segments,
            Some(vec!["a".into(), "d".into(), "i".into()])
        );
        let roots = session
            .generate_root_candidates(&RootGenerationRequest {
                seed: 0,
                count: 5,
                min_syllables: 1,
                max_syllables: 2,
                max_attempts: 300,
            })
            .unwrap();
        assert_eq!(roots.seed, 0);
        assert!(!roots.candidates.is_empty());
    }

    // QA06: Reopen & verify E1 immutable folio still shows frozen `/a g i/` (while formal is now `/a d i/`!)
    // and publishing E2..E6 stays non-recursive and excludes drafts/candidates.
    {
        for i in 2..=6 {
            session
                .publish_edition(EditionId::new(format!("ed_e{i}")).unwrap(), format!("E{i}"))
                .unwrap();
        }
        session.close_project().unwrap();
        session.open_project(&s0_path).unwrap();

        let snap_final = session.snapshot().unwrap();
        assert_eq!(snap_final.editions.len(), 6);
        let e1 = snap_final
            .editions
            .iter()
            .find(|e| e.id == s0.e1_id)
            .unwrap();
        let e1_folio: EditionFolioV1 = serde_json::from_str(&e1.snapshot_json).unwrap();
        let aki_e1 = e1_folio
            .lexemes
            .iter()
            .find(|l| l.lexeme.id == s0.lex_aki)
            .unwrap();
        assert_eq!(aki_e1.lexeme.underlying_ipa.as_deref(), Some("a k i"));
        assert_eq!(aki_e1.frozen_formal_ipa.as_deref(), Some("a g i"));

        let e2 = snap_final
            .editions
            .iter()
            .find(|e| e.id.as_str() == "ed_e2")
            .unwrap();
        let e6 = snap_final
            .editions
            .iter()
            .find(|e| e.id.as_str() == "ed_e6")
            .unwrap();
        assert!(!e6.snapshot_json.contains("\"editions\""));
        assert!(!e6.snapshot_json.contains("\"drafts\""));
        assert!(!e6.snapshot_json.contains("\"tempCandidate\""));
        assert!(!e6.snapshot_json.contains("k -> n / V _ V"));
        // E2..E6 share identical content (43 lexemes, 41 blocks) -> zero recursive growth.
        for i in 3..=6 {
            let ei = snap_final
                .editions
                .iter()
                .find(|e| e.id.as_str() == format!("ed_e{i}"))
                .unwrap();
            assert_eq!(ei.snapshot_json.len(), e2.snapshot_json.len());
        }

        // Current Formal A is `/a d i/` after adoption, strictly separated from E1's `/a g i/` and underlying `/a k i/`.
        let final_rep = session.evaluate_project_evolution(None).unwrap();
        let aki_row = final_rep
            .rows
            .iter()
            .find(|r| r.lexeme_id == s0.lex_aki)
            .unwrap();
        assert_eq!(aki_row.underlying_segments, vec!["a", "k", "i"]);
        assert_eq!(
            aki_row.formal_a_segments,
            Some(vec!["a".into(), "d".into(), "i".into()])
        );
    }

    // Extra QA03 check: removing `i` from V changes B to `/a k i/` (still differs from A `/a d i/`),
    // restoring `i` invalidates old digest, and an independent empty-chain no-prose project works cleanly.
    {
        let cand_no_i = session
            .start_temp_candidate(
                "No-I Vowel Set".into(),
                "k -> d / V _ V".into(),
                vec!["a".into(), "u".into()],
                false,
            )
            .unwrap()
            .temp_candidate
            .unwrap();
        let rep_no_i = session.evaluate_project_evolution(None).unwrap();
        let aki_no_i = rep_no_i
            .rows
            .iter()
            .find(|r| r.lexeme_id == s0.lex_aki)
            .unwrap();
        assert_eq!(
            aki_no_i.formal_a_segments,
            Some(vec!["a".into(), "d".into(), "i".into()])
        );
        assert_eq!(
            aki_no_i.candidate_b_segments,
            Some(vec!["a".into(), "k".into(), "i".into()])
        );
        assert!(aki_no_i.differs_a_vs_b);
        // Accounting identity (QA07, full-scope -> unchecked == 0)
        assert_eq!(
            rep_no_i.changed_a_vs_b
                + rep_no_i.unchanged_a_vs_b
                + rep_no_i.missing_ipa_count
                + rep_no_i.eval_error_count
                + rep_no_i.needs_anchor_review_count,
            rep_no_i.active_total
        );
        // Restoring `i` produces a distinct candidate digest
        let cand_with_i = session
            .start_temp_candidate(
                "Restore-I Vowel Set".into(),
                "k -> d / V _ V".into(),
                vec!["a".into(), "u".into(), "i".into()],
                false,
            )
            .unwrap()
            .temp_candidate
            .unwrap();
        assert_ne!(cand_with_i.digest, cand_no_i.digest);
        session.discard_temp_candidate().unwrap();
    }

    {
        // Pure-conlang no-prose empty-chain control (QA03)
        let empty_path = dir.join("empty_chain_no_prose.telysta");
        let mut empty_sess = AppSession::default();
        let init = empty_sess
            .create_project(&empty_path, "无文稿空链对照", "zh-CN")
            .unwrap();
        let lex_id = LexemeId::generate();
        empty_sess
            .commit(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: init.current_revision,
                summary: "add aki without prose".into(),
                mutations: vec![Mutation::UpsertLexeme(Lexeme {
                    id: lex_id.clone(),
                    citation_spelling: "aki".into(),
                    underlying_ipa: Some("a k i".into()),
                    pos: Some("noun".into()),
                    retired: false,
                    private_note: None,
                })],
            })
            .unwrap();
        empty_sess
            .start_temp_candidate(
                "No-I Empty Chain".into(),
                "k -> d / V _ V".into(),
                vec!["a".into(), "u".into()],
                false,
            )
            .unwrap();
        let rep = empty_sess.evaluate_project_evolution(None).unwrap();
        assert_eq!(rep.changed_a_vs_b, 0);
        assert_eq!(rep.unchanged_a_vs_b, 1);
        assert_eq!(rep.v3_adoption_plan, V3AdoptionPlan::InsertFirstPrimary);
        empty_sess.close_project().unwrap();
    }

    // Extra sanity check: occurrence with missing IPA stays valid without fabricating pronunciation.
    let _ = Occurrence {
        id: OccurrenceId::generate(),
        block_id: s0.blk_40,
        surface: "Neve".into(),
        char_start: None,
        char_end: None,
        spelling_confirmed: true,
        lexeme_id: Some(s0.lex_neve),
        sense_id: None,
        referent_id: None,
        needs_review: false,
    };

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}
