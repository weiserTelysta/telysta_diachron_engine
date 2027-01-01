mod common;
use common::{build_s0_fixture, temp_dir};
use telysta_app::{AppSession, PreviewWordFormationRequest};
use telysta_core::history::FormationAnchor;

#[test]
fn desktop_request_respects_formation_time_and_detaches_demo() {
    let mut session = AppSession::default();
    let f = build_s0_fixture(&mut session, &temp_dir("preview").join("s0.telysta"), false);
    let before = session.snapshot().unwrap();
    let mut req: PreviewWordFormationRequest =
        serde_json::from_str(include_str!("../../../fixtures/contracts/formation.json")).unwrap();
    req.base_lexeme_id = f.lex_aki;
    let early = session.preview_word_formation(&req).unwrap();
    assert_eq!(early.evolved_segments.unwrap().concat(), "agien");
    assert_eq!(early.historical_steps.len(), 1);
    req.rule.formation_anchor = Some(FormationAnchor::StageEnd);
    let late = session.preview_word_formation(&req).unwrap();
    assert_eq!(late.evolved_segments.unwrap().concat(), "akien");
    assert!(late.historical_steps.is_empty());
    req.override_base_spelling = Some("tal".into());
    req.override_base_ipa = Some("t a l".into());
    let demo = session.preview_word_formation(&req).unwrap();
    assert_eq!(demo.derived_spelling, "talen");
    assert!(demo.source_lexeme_ids.is_empty());
    assert_ne!(demo.gloss_zh, early.gloss_zh);
    assert_eq!(before, session.snapshot().unwrap());
}
