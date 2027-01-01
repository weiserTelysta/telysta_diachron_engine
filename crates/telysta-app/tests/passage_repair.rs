mod common;
use common::{add_canon_constraint, build_s0_fixture, temp_dir};
use telysta_app::{AppSession, CommitRequest, Mutation, OperationReceiptStatus};
use telysta_core::{choices::FormAttribute, diagnostic::DiagnosticCode, id::OperationId};

#[test]
fn c08_c22_verify_repair_against_current_block_and_keep_watch_identity() {
    let path = temp_dir("bind_repair").join("s0.telysta");
    let mut s = AppSession::default();
    let f = build_s0_fixture(&mut s, &path, false);
    add_canon_constraint(
        &mut s,
        f.occ_40_second.clone(),
        FormAttribute::Spelling,
        "aki",
    );
    let old = s.snapshot().unwrap();
    let next = s
        .update_block_text(&f.blk_40, "🌊 aki, aki".into())
        .unwrap();
    let occ = next
        .occurrences
        .iter()
        .find(|o| o.id == f.occ_40_second)
        .unwrap();
    assert!(occ.needs_review);
    let bind = |start: Option<u32>| {
        let mut o = occ.clone();
        o.needs_review = false;
        o.char_start = start;
        o.char_end = start.map(|n| n + 3);
        CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: next.current_revision.clone(),
            summary: "confirm passage".into(),
            mutations: vec![Mutation::UpsertOccurrence(o)],
        }
    };
    for bad in [bind(None), bind(Some(3)), bind(Some(8)), bind(Some(77))] {
        assert_eq!(
            s.commit(bad.clone()).unwrap_err().code,
            DiagnosticCode::InvalidInput
        );
        assert_eq!(
            s.check_commit_receipt(&bad).unwrap(),
            OperationReceiptStatus::NotFound
        );
        assert_eq!(s.snapshot().unwrap(), next);
    }
    let good = bind(Some(7));
    let stale = bind(Some(2));
    s.commit(good.clone()).unwrap();
    assert!(s.commit(good).unwrap().replayed);
    assert_eq!(
        s.commit(stale).unwrap_err().code,
        DiagnosticCode::StaleRevisionConflict
    );
    assert_eq!(
        s.evaluate_project_evolution(None)
            .unwrap()
            .canon_unknown_count,
        0
    );
    let mut conflict = bind(Some(7));
    conflict.expected_revision = s.snapshot().unwrap().current_revision;
    let Mutation::UpsertOccurrence(first) = &mut conflict.mutations[0] else {
        unreachable!()
    };
    first.id = f.occ_40_first;
    assert_eq!(
        s.commit(conflict).unwrap_err().code,
        DiagnosticCode::InvalidInput
    );
    s.undo().unwrap();
    assert_eq!(
        s.evaluate_project_evolution(None)
            .unwrap()
            .canon_unknown_count,
        1
    );
    s.redo().unwrap();
    s.close_project().unwrap();
    let after = s.open_project(&path).unwrap();
    let fixed = after
        .occurrences
        .iter()
        .find(|o| o.id == f.occ_40_second)
        .unwrap();
    assert_eq!(
        (fixed.char_start, fixed.char_end, fixed.needs_review),
        (Some(7), Some(10), false)
    );
    assert_eq!(after.watched_passages, old.watched_passages);
    assert_eq!(after.canon_rules, old.canon_rules);
    assert_eq!(after.editions, old.editions);
}
