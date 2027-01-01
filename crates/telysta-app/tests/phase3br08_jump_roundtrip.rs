//! `3BR08` (`R08`, `C08`, `C15`) S0 long-text second-occurrence split & edit roundtrip tests.

mod common;

use common::{build_s0_fixture, slice_unicode_scalar, temp_dir, BLOCK_40_TEXT};
use telysta_app::{AppSession, UpdateBlockTextRequest};
use telysta_core::id::OperationId;

#[test]
fn jump_second_occurrence() {
    let dir = temp_dir("3br08_jump_second");
    let path = dir.join("s0_jump.telysta");
    let mut session = AppSession::default();
    let s0 = build_s0_fixture(&mut session, &path, true);

    // 1. Verify S0 Block 40 has 2 distinct `aki` occurrences with exact scalar slices & 2nd watched.
    let snap0 = session.snapshot().unwrap();
    assert_eq!(snap0.blocks.len(), 40);
    let blk40 = snap0.blocks.iter().find(|b| b.id == s0.blk_40).unwrap();
    assert_eq!(blk40.raw_text, BLOCK_40_TEXT);
    let occ1 = snap0
        .occurrences
        .iter()
        .find(|o| o.id == s0.occ_40_first)
        .unwrap();
    let occ2 = snap0
        .occurrences
        .iter()
        .find(|o| o.id == s0.occ_40_second)
        .unwrap();
    assert_ne!(occ1.id, occ2.id);
    assert_eq!(
        slice_unicode_scalar(
            &blk40.raw_text,
            occ1.char_start.unwrap(),
            occ1.char_end.unwrap()
        ),
        "aki"
    );
    assert_eq!(
        slice_unicode_scalar(
            &blk40.raw_text,
            occ2.char_start.unwrap(),
            occ2.char_end.unwrap()
        ),
        "aki"
    );

    // 2. Split Block 40 right between 1st `aki` (`[10,13)`) and 2nd `aki` (`[19,22)`) at scalar offset 14!
    let after_split = session.split_block(&s0.blk_40, 14).unwrap();
    assert_eq!(after_split.blocks.len(), 41);
    let occ1_split = after_split
        .occurrences
        .iter()
        .find(|o| o.id == s0.occ_40_first)
        .unwrap();
    let occ2_split = after_split
        .occurrences
        .iter()
        .find(|o| o.id == s0.occ_40_second)
        .unwrap();
    assert_eq!(occ1_split.block_id, s0.blk_40);
    assert_ne!(occ2_split.block_id, s0.blk_40);
    let blk_for_occ2 = after_split
        .blocks
        .iter()
        .find(|b| b.id == occ2_split.block_id)
        .unwrap();
    assert_eq!(
        slice_unicode_scalar(
            &blk_for_occ2.raw_text,
            occ2_split.char_start.unwrap(),
            occ2_split.char_end.unwrap()
        ),
        "aki"
    );
    assert!(!occ2_split.needs_review);

    // 3. Undo split, then edit Block 40 shifting both `aki`s ambiguously -> preserves original bindings + needs_review!
    session.undo().unwrap();
    let rev_restored = session.snapshot().unwrap().current_revision;
    session
        .update_block_text_idempotent(UpdateBlockTextRequest {
            operation_id: OperationId::generate(),
            expected_revision: rev_restored,
            block_id: s0.blk_40.clone(),
            new_text: "新增前缀：先提 aki，再望远处 aki。".into(),
        })
        .unwrap();
    let after_edit = session.snapshot().unwrap();
    let occ2_edited = after_edit
        .occurrences
        .iter()
        .find(|o| o.id == s0.occ_40_second)
        .unwrap();
    assert!(occ2_edited.needs_review);
    assert_eq!(occ2_edited.char_start, None);
    assert_eq!(occ2_edited.lexeme_id.as_ref(), Some(&s0.lex_aki));
    assert_eq!(occ2_edited.sense_id.as_ref(), Some(&s0.sense_aki));

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}
