//! C08/C21/C22/C23. A surface is historical evidence, not proof of a current binding.
mod common;
use common::{add_canon_constraint, build_s0_fixture, temp_dir};
use telysta_app::{AdoptCandidateRequest, AppSession};
use telysta_core::{choices::FormAttribute, id::OperationId};

#[test]
fn removing_a_repeat_never_merges_bindings_or_passes_canon() {
    for (name, text, keep_first) in [
        ("one", "第 40 段：先提 aki，再看海。", true),
        ("none", "没有原来的名字。", false),
        ("embedded", "只有 makiri。", false),
        ("suffix", "第 40 段：先提 akira。", false),
        ("combining", "第 40 段：先提 aki\u{301}。", false),
        ("shift", "后来才见 aki。", false),
    ] {
        let mut s = AppSession::default();
        let path = temp_dir(name).join("s0.telysta");
        let f = build_s0_fixture(&mut s, &path, false);
        add_canon_constraint(
            &mut s,
            f.occ_40_second.clone(),
            FormAttribute::Spelling,
            "aki",
        );
        add_canon_constraint(
            &mut s,
            f.occ_40_second.clone(),
            FormAttribute::Pronunciation,
            "a g i",
        );
        let ed = s.snapshot().unwrap().editions;
        let up = s.update_block_text(&f.blk_40, text.into()).unwrap();
        for o in up.occurrences.iter().filter(|o| o.block_id == f.blk_40) {
            let valid = keep_first && o.id != f.occ_40_second;
            assert_eq!(
                (o.char_start, o.char_end, o.needs_review),
                if valid {
                    (Some(10), Some(13), false)
                } else {
                    (None, None, true)
                },
                "{name}"
            );
            assert_eq!(o.lexeme_id.as_ref(), Some(&f.lex_aki));
        }
        s.undo().unwrap();
        assert_eq!(
            s.evaluate_project_evolution(None)
                .unwrap()
                .canon_unknown_count,
            0
        );
        s.redo().unwrap();
        s.close_project().unwrap();
        s.open_project(&path).unwrap();
        let c = s
            .start_temp_candidate(
                "experiment".into(),
                "k -> g / V _ V".into(),
                vec!["a".into(), "i".into()],
                false,
            )
            .unwrap()
            .temp_candidate
            .unwrap();
        let r = s.evaluate_project_evolution(None).unwrap();
        assert_eq!(r.canon_unknown_count, 2);
        assert!(r
            .canon_details
            .iter()
            .all(|d| d.actual.is_none() && d.surface == "aki"));
        assert!(s
            .adopt_temp_candidate(AdoptCandidateRequest {
                operation_id: OperationId::generate(),
                expected_revision: c.base_revision,
                candidate_id: c.id,
                candidate_digest: c.digest,
                reviewed_report_id: r.report_id,
                acknowledged_canon_ids: vec![]
            })
            .is_err());
        assert_eq!(ed, s.snapshot().unwrap().editions);
    }
}

#[test]
fn whole_word_deletion_alerts_in_preview_and_after_adoption() {
    let mut s = AppSession::default();
    let path = temp_dir("empty").join("s0.telysta");
    let f = build_s0_fixture(&mut s, &path, false);
    assert_eq!(
        s.evaluate_project_evolution(None)
            .unwrap()
            .watched_alert_count,
        0
    );
    let c = s
        .start_temp_candidate(
            "delete".into(),
            "a k i -> 0 / * _ *".into(),
            vec!["a".into(), "i".into()],
            false,
        )
        .unwrap()
        .temp_candidate
        .unwrap();
    let r = s.evaluate_project_evolution(None).unwrap();
    let aki = r.rows.iter().find(|l| l.lexeme_id == f.lex_aki).unwrap();
    assert_eq!(aki.candidate_b_segments, Some(vec![]));
    assert_eq!(r.watched_alert_count, 1);
    assert_eq!(r.homophony_evaluated_count, 0);
    s.adopt_temp_candidate(AdoptCandidateRequest {
        operation_id: OperationId::generate(),
        expected_revision: c.base_revision,
        candidate_id: c.id,
        candidate_digest: c.digest,
        reviewed_report_id: r.report_id,
        acknowledged_canon_ids: vec![],
    })
    .unwrap();
    assert_eq!(
        s.evaluate_project_evolution(None)
            .unwrap()
            .watched_alert_count,
        1
    );
}
