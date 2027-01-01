//! `3BR04` (`R04`, `C08`, `C16`, `C17`, `C18`) regression tests:
//! - `edit_replay_one_undo`: `before -> after` sent twice produces ONE revision and ONE undo restores `"before"`.
//! - `late_edit_preserves_newer_revision`: replay of edit 1 after edit 2/3 returns edit 1's receipt WITHOUT
//!   clobbering newer text; stale base with a DIFFERENT `operation_id` is rejected; ambiguous duplicate `aki`
//!   preserves original bindings and flags `needs_review = true`.

mod common;

use common::{build_s0_fixture, temp_dir};
use rusqlite::Connection;
use telysta_app::{AppSession, OperationReceiptStatus, UpdateBlockTextRequest};
use telysta_core::diagnostic::DiagnosticCode;
use telysta_core::id::OperationId;

fn count_revisions(path: &std::path::Path) -> i64 {
    let conn = Connection::open(path).unwrap();
    conn.query_row("SELECT COUNT(1) FROM revisions", [], |r| r.get(0))
        .unwrap()
}

#[test]
fn edit_replay_one_undo() {
    let dir = temp_dir("3br04_one_undo");
    let path = dir.join("s0_edit_replay.telysta");
    let mut session = AppSession::default();
    let s0 = build_s0_fixture(&mut session, &path, false);

    let blk0 = session
        .snapshot()
        .unwrap()
        .blocks
        .iter()
        .find(|b| b.position == 0)
        .unwrap()
        .clone();
    let rev_before = session.snapshot().unwrap().current_revision;
    let revs_before = count_revisions(&path);
    let original_text = blk0.raw_text.clone();

    let op1 = OperationId::generate();
    let req1 = UpdateBlockTextRequest {
        operation_id: op1.clone(),
        expected_revision: rev_before.clone(),
        block_id: blk0.id.clone(),
        new_text: "after: revised paragraph 1".into(),
    };

    // Pre-write check returns NotFound.
    assert_eq!(
        session.check_update_block_receipt(&req1).unwrap(),
        OperationReceiptStatus::NotFound
    );

    // First send commits once (before -> after).
    let r1 = session.update_block_text_idempotent(req1.clone()).unwrap();
    assert!(!r1.replayed);
    assert_eq!(count_revisions(&path), revs_before + 1);

    // Reconcile matches exact revision.
    assert_eq!(
        session.check_update_block_receipt(&req1).unwrap(),
        OperationReceiptStatus::CommittedMatched {
            revision_id: r1.revision_id.clone(),
        }
    );

    // Second send (lost-receipt retry of exact same request) MUST replay without adding a 2nd revision!
    let r2 = session.update_block_text_idempotent(req1.clone()).unwrap();
    assert!(r2.replayed);
    assert_eq!(r2.revision_id, r1.revision_id);
    assert_eq!(count_revisions(&path), revs_before + 1);

    // Single undo restores original "before" text verbatim!
    let undone_rev = session.undo().unwrap();
    assert_eq!(undone_rev, rev_before);
    let restored = session
        .snapshot()
        .unwrap()
        .blocks
        .into_iter()
        .find(|b| b.id == blk0.id)
        .unwrap();
    assert_eq!(restored.raw_text, original_text);

    // Suppress unused field warning by checking block 40 still intact.
    assert!(session
        .snapshot()
        .unwrap()
        .blocks
        .iter()
        .any(|b| b.id == s0.blk_40));

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn late_edit_preserves_newer_revision() {
    let dir = temp_dir("3br04_late_replay");
    let path = dir.join("s0_late_edit.telysta");
    let mut session = AppSession::default();
    let s0 = build_s0_fixture(&mut session, &path, false);

    let rev0 = session.snapshot().unwrap().current_revision;
    let blk40_id = s0.blk_40.clone();

    // Edit 1: shift prefix of Block 40 -> ambiguous duplicate `aki` MUST preserve both bindings & mark needs_review!
    let op1 = OperationId::generate();
    let req1 = UpdateBlockTextRequest {
        operation_id: op1.clone(),
        expected_revision: rev0.clone(),
        block_id: blk40_id.clone(),
        new_text: "修订一：先提 aki，再望远处 aki。".into(),
    };
    let r1 = session.update_block_text_idempotent(req1.clone()).unwrap();
    assert!(!r1.replayed);

    let snap1 = session.snapshot().unwrap();
    let occ1 = snap1
        .occurrences
        .iter()
        .find(|o| o.id == s0.occ_40_first)
        .unwrap();
    let occ2 = snap1
        .occurrences
        .iter()
        .find(|o| o.id == s0.occ_40_second)
        .unwrap();
    // Anti-guessing invariant: both duplicate `aki` occurrences keep lexeme/sense evidence & flag needs_review!
    assert!(occ1.needs_review);
    assert!(occ2.needs_review);
    assert_eq!(occ1.char_start, None);
    assert_eq!(occ2.char_start, None);
    assert_eq!(occ1.lexeme_id.as_ref(), Some(&s0.lex_aki));
    assert_eq!(occ2.lexeme_id.as_ref(), Some(&s0.lex_aki));
    assert_eq!(occ2.sense_id.as_ref(), Some(&s0.sense_aki));

    // Edit 2 (subsequent newer edit by author): lands cleanly on top of r1.
    let req2 = UpdateBlockTextRequest {
        operation_id: OperationId::generate(),
        expected_revision: r1.revision_id.clone(),
        block_id: blk40_id.clone(),
        new_text: "修订二：最新定稿，先提 aki，再望远处 aki。".into(),
    };
    let r2 = session.update_block_text_idempotent(req2).unwrap();
    assert!(!r2.replayed);
    let revs_after_2 = count_revisions(&path);

    // Late duplicate replay of Edit 1 MUST return Edit 1's receipt (replayed=true)
    // WITHOUT clobbering Edit 2's newer text or adding a revision!
    let late_r1 = session.update_block_text_idempotent(req1.clone()).unwrap();
    assert!(late_r1.replayed);
    assert_eq!(late_r1.revision_id, r1.revision_id);
    assert_eq!(count_revisions(&path), revs_after_2);
    let snap_after_late = session.snapshot().unwrap();
    assert_eq!(snap_after_late.current_revision, r2.revision_id);
    assert_eq!(
        snap_after_late
            .blocks
            .iter()
            .find(|b| b.id == blk40_id)
            .unwrap()
            .raw_text,
        "修订二：最新定稿，先提 aki，再望远处 aki。"
    );

    // Different operation_id against stale base `rev0` MUST be rejected with StaleRevisionConflict!
    let stale_other_key = session
        .update_block_text_idempotent(UpdateBlockTextRequest {
            operation_id: OperationId::generate(),
            expected_revision: rev0.clone(),
            block_id: blk40_id.clone(),
            new_text: "stale attempt".into(),
        })
        .expect_err("stale base with new operation_id must fail CAS");
    assert_eq!(stale_other_key.code, DiagnosticCode::StaleRevisionConflict);

    // Same operation_id `op1` with tampered new_text MUST fail IdempotentKeyPayloadMismatch!
    let tampered = UpdateBlockTextRequest {
        operation_id: op1,
        expected_revision: rev0,
        block_id: blk40_id,
        new_text: "tampered text".into(),
    };
    assert_eq!(
        session.check_update_block_receipt(&tampered).unwrap(),
        OperationReceiptStatus::CommittedPayloadMismatch {
            revision_id: r1.revision_id,
        }
    );
    assert_eq!(
        session
            .update_block_text_idempotent(tampered)
            .unwrap_err()
            .code,
        DiagnosticCode::IdempotentKeyPayloadMismatch
    );

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}
