//! `3BR10` regressions (`R-Lock`, `U03`, `P03`):
//! - Reject malformed double-arrow (`k -> d -> g / V _ V`), extra `/`, extra `_`, and reserved
//!   operators in sound-change rules across core parser, preview, staging, and direct adoption.
//! - Enforce pre-allocation bounded output ceiling (`MAX_OUTPUT_SEGMENTS = 256`) on both normal
//!   and epenthetic rules (including 1-to-300 RHS bombs).
//! - Verify `ReportRegistry` evicts strictly FIFO (not lexicographical where `_10` < `_2`) at 65..100.

mod common;

use common::{build_s0_fixture, temp_dir};
use std::collections::BTreeSet;
use telysta_app::{AdoptCandidateRequest, AppSession};
use telysta_core::diagnostic::DiagnosticCode;
use telysta_core::entity::EditionFolioV1;
use telysta_core::id::{EventId, OperationId, RuleId};
use telysta_core::sound_change::{apply_diachronic_chain, SoundChangeRule, MAX_OUTPUT_SEGMENTS};

fn vowels() -> BTreeSet<String> {
    ["a", "e", "i", "o", "u"]
        .into_iter()
        .map(str::to_string)
        .collect()
}

#[test]
fn u03_rejects_multiple_arrows_slashes_underscores_and_preserves_legacy_valid_rules() {
    let assert_rejected = |src: &str, expected_detail: &str| {
        let err = SoundChangeRule::parse_minimal(
            RuleId::new("rul_bad").unwrap(),
            EventId::new("evt_bad").unwrap(),
            src,
            &vowels(),
        )
        .expect_err("malformed rule must fail");
        assert_eq!(err.code, DiagnosticCode::InvalidInput);
        assert_eq!(
            err.params.get("detail").map(String::as_str),
            Some(expected_detail),
            "unexpected detail for `{src}`: {:?}",
            err.params
        );
    };

    // Exact native regression from U03: double arrow must NEVER inject `->` into formal pronunciation.
    assert_rejected("k -> d -> g / V _ V", "multiple_arrows");
    assert_rejected("k -> d -> g / * _ *", "multiple_arrows");
    assert_rejected("a / b -> c / * _ *", "multiple_slashes");
    assert_rejected("a -> b / V _ V _ #", "multiple_underscores");
    assert_rejected("a _ b -> c / * _ *", "reserved_operator_in_rule");
    assert_rejected("a -> b / * _ ->", "reserved_operator_in_context");
    assert_rejected("a 0 -> b / * _ *", "mixed_zero_in_sequence");
    assert_rejected("p, -> b,d / * _ *", "empty_rule_side");

    // Verify 1-based scalar column offset for `k -> d -> g / V _ V` points right at the second `->` (col 8).
    let err = SoundChangeRule::parse_minimal(
        RuleId::new("rul_bad").unwrap(),
        EventId::new("evt_bad").unwrap(),
        "k -> d -> g / V _ V",
        &vowels(),
    )
    .unwrap_err();
    assert_eq!(err.params.get("col").map(String::as_str), Some("8"));

    // Legacy omitted context & valid multi-segment/parallel rules remain 100% accepted.
    for valid in [
        "p -> b / _ #",
        "k,g -> t͡ʃ,d͡ʒ / * _ i,e",
        "a i -> eː / * _ *",
        "0 -> j / i _ a",
        "a -> aː / * _ #",
        "e -> 0 / t _ r",
    ] {
        assert!(
            SoundChangeRule::parse_minimal(
                RuleId::new("rul_ok").unwrap(),
                EventId::new("evt_ok").unwrap(),
                valid,
                &vowels(),
            )
            .is_ok(),
            "valid rule `{valid}` must parse"
        );
    }
}

#[test]
fn u03_malformed_double_arrow_cannot_be_adopted_or_mutate_e1() {
    let dir = temp_dir("3br10_u03");
    let path = dir.join("u03_double_arrow.telysta");
    let mut session = AppSession::default();
    let s0 = build_s0_fixture(&mut session, &path, false);

    let snap_before = session.snapshot().unwrap();
    let rev_before = snap_before.current_revision.clone();
    let e1_before = snap_before
        .editions
        .iter()
        .find(|e| e.id == s0.e1_id)
        .unwrap()
        .snapshot_json
        .clone();

    // Staging an incomplete/malformed rule into isolated Candidate B preserves draft without touching formal A.
    let staged = session
        .start_temp_candidate(
            "Broken Double Arrow".into(),
            "k -> d -> g / V _ V".into(),
            vec!["a".into(), "u".into(), "i".into()],
            false,
        )
        .unwrap()
        .temp_candidate
        .unwrap();

    // Pure preview of broken Candidate B must report `candidate_b_error` and never inject `"->"` into segments.
    let preview = session.evaluate_project_evolution(None).unwrap();
    assert_eq!(
        preview.candidate_b_error.as_deref(),
        Some("multiple_arrows")
    );
    let aki_row = preview
        .rows
        .iter()
        .find(|r| r.lexeme_id == s0.lex_aki)
        .unwrap();
    assert!(
        aki_row
            .candidate_b_segments
            .as_ref()
            .is_none_or(|segs| !segs.iter().any(|s| s == "->")),
        "arrow token must never enter candidate segments"
    );

    // Adopting through AppSession MUST fail cleanly even with the freshly returned report_id.
    let adopt_err = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: staged.base_revision.clone(),
            candidate_id: staged.id.clone(),
            candidate_digest: staged.digest.clone(),
            reviewed_report_id: preview.report_id,
            acknowledged_canon_ids: Vec::new(),
        })
        .expect_err("AppSession must reject adopting malformed double-arrow candidate");
    assert_eq!(adopt_err.code, DiagnosticCode::InvalidInput);

    // Even bypassing AppSession and calling ProjectStore::adopt_temp_candidate directly MUST fail
    // with `multiple_arrows`!
    session.close_project().unwrap();
    {
        let mut store = telysta_storage::ProjectStore::open(&path).unwrap();
        let store_err = store
            .adopt_temp_candidate(AdoptCandidateRequest {
                operation_id: OperationId::generate(),
                expected_revision: staged.base_revision,
                candidate_id: staged.id,
                candidate_digest: staged.digest,
                reviewed_report_id: None,
                acknowledged_canon_ids: Vec::new(),
            })
            .expect_err("direct ProjectStore must reject double-arrow candidate");
        assert_eq!(store_err.code, DiagnosticCode::InvalidInput);
        assert_eq!(
            store_err.params.get("detail").map(String::as_str),
            Some("multiple_arrows")
        );
    }

    session.open_project(&path).unwrap();
    let snap_after = session.snapshot().unwrap();
    assert_eq!(snap_after.current_revision, rev_before);
    assert!(snap_after.temp_candidate.is_some());
    let e1_after = snap_after
        .editions
        .iter()
        .find(|e| e.id == s0.e1_id)
        .unwrap()
        .snapshot_json
        .clone();
    assert_eq!(e1_after, e1_before);
    let e1_folio: EditionFolioV1 = serde_json::from_str(&e1_after).unwrap();
    assert_eq!(
        e1_folio
            .lexemes
            .iter()
            .find(|l| l.lexeme.id == s0.lex_aki)
            .unwrap()
            .frozen_formal_ipa
            .as_deref(),
        Some("a g i")
    );

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn p03_pre_allocation_budget_blocks_rhs_and_epenthesis_bombs() {
    // 1-to-300 single-rule RHS expansion bomb
    let big_rhs = vec!["b"; 300].join(" ");
    let bomb = SoundChangeRule::parse_minimal(
        RuleId::new("rul_bomb").unwrap(),
        EventId::new("evt_bomb").unwrap(),
        &format!("a -> {big_rhs} / * _ *"),
        &vowels(),
    )
    .unwrap();
    let err = bomb
        .apply_bounded(&["a".into()], MAX_OUTPUT_SEGMENTS)
        .expect_err("300-segment RHS must be rejected pre-allocation");
    assert_eq!(
        err.params.get("detail").map(String::as_str),
        Some("execution_budget_exceeded")
    );

    // Epenthesis bomb: inserting 150 `j`s at both boundaries of a 2-segment word (>256)
    let big_ep = vec!["j"; 150].join(" ");
    let ep_bomb = SoundChangeRule::parse_minimal(
        RuleId::new("rul_ep").unwrap(),
        EventId::new("evt_ep").unwrap(),
        &format!("0 -> {big_ep} / * _ *"),
        &vowels(),
    )
    .unwrap();
    let ep_err = ep_bomb
        .apply_bounded(&["a".into(), "i".into()], MAX_OUTPUT_SEGMENTS)
        .expect_err("epenthesis bomb must be rejected pre-allocation");
    assert_eq!(
        ep_err.params.get("detail").map(String::as_str),
        Some("execution_budget_exceeded")
    );

    // Chain wrapper stops cleanly with `truncated_by_budget = true` and leaves `final_output <= 256`.
    let chain = apply_diachronic_chain(&[bomb], &["a".into()]);
    assert!(chain.truncated_by_budget);
    assert!(chain.final_output.len() <= MAX_OUTPUT_SEGMENTS);
}

#[test]
fn p03_report_registry_evicts_strictly_fifo_beyond_64_reports() {
    let dir = temp_dir("3br10_fifo");
    let path = dir.join("fifo_registry.telysta");
    let mut session = AppSession::default();
    let _s0 = build_s0_fixture(&mut session, &path, false);

    let cand = session
        .start_temp_candidate(
            "Voicing -> Dental".into(),
            "k -> d / V _ V".into(),
            vec!["a".into(), "u".into(), "i".into()],
            false,
        )
        .unwrap()
        .temp_candidate
        .unwrap();

    // Register 75 full reports in the same session.
    // Under the old lexicographical `BTreeMap::keys().next()` eviction bug, `rep_s1_10` was evicted
    // BEFORE `rep_s1_2`! With true FIFO (`VecDeque`), reports 1..=11 are evicted and 12..=75 remain.
    let mut ids = Vec::with_capacity(75);
    for _ in 0..75 {
        let rep = session.evaluate_project_evolution(None).unwrap();
        ids.push(rep.report_id.expect("full report must be registered"));
    }

    // Report #1 (index 0) and #11 (index 10) MUST be evicted -> adopt rejects with stale/missing report.
    for &evicted_idx in &[0usize, 1usize, 9usize, 10usize] {
        let err = session
            .adopt_temp_candidate(AdoptCandidateRequest {
                operation_id: OperationId::generate(),
                expected_revision: cand.base_revision.clone(),
                candidate_id: cand.id.clone(),
                candidate_digest: cand.digest.clone(),
                reviewed_report_id: Some(ids[evicted_idx].clone()),
                acknowledged_canon_ids: Vec::new(),
            })
            .expect_err("evicted old report must be rejected");
        assert_eq!(err.code, DiagnosticCode::StalePreviewRejected);
    }

    // Report #12 (index 11) is the oldest surviving report in the 64-entry FIFO window (12..=75).
    // Adopting with report #12 MUST succeed!
    let receipt = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: OperationId::generate(),
            expected_revision: cand.base_revision,
            candidate_id: cand.id,
            candidate_digest: cand.digest,
            reviewed_report_id: Some(ids[11].clone()),
            acknowledged_canon_ids: Vec::new(),
        })
        .expect("report #12 must still reside in 64-entry FIFO window");
    assert!(!receipt.replayed);

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}
