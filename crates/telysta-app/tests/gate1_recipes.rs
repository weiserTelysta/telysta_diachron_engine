//! G1-02: enforce W2 constraints on storage, preview and formal bulk entry.
mod common;
use common::temp_dir;
use std::collections::BTreeSet;
use telysta_app::AppSession;
use telysta_core::phonology::{
    generate_roots_checked, PhonologyProfile, RootGenerationRequest, RootGenerationStatus,
};

fn profile(seq: &str) -> PhonologyProfile {
    let recipe=serde_json::from_value(serde_json::json!({
        "enabled":true, "recipeVersion":2, "fixedSyllableSequence":seq.split('.').collect::<Vec<_>>()
    })).unwrap();
    PhonologyProfile {
        word_shape_v2: Some(recipe),
        ..Default::default()
    }
}

fn request() -> RootGenerationRequest {
    RootGenerationRequest {
        seed: 42,
        count: 4,
        min_syllables: 1,
        max_syllables: 1,
        max_attempts: 1,
    }
}

#[test]
fn invalid_recipes_cannot_create_revisions() {
    let mut s = AppSession::default();
    let before = s
        .create_project(
            temp_dir("invalid_recipe").join("sample.telysta"),
            "test",
            "en",
        )
        .unwrap();
    let mut bad_weight = profile("CV");
    bad_weight
        .word_shape_v2
        .as_mut()
        .unwrap()
        .length_weights
        .insert(1, 0);
    let mut bad_segment = profile("CV");
    bad_segment.word_shape_v2.as_mut().unwrap().onsets =
        serde_json::from_str(r#"[{"segments":["r:0"],"weight":1}]"#).unwrap();
    let mut empty = profile("CV");
    empty.consonants.clear();
    for p in [
        profile("CV.CV.CV.CV.CV.CV.CV"),
        profile("VX"),
        profile("CV..CV"),
        bad_weight,
        bad_segment,
        empty,
    ] {
        assert!(s.update_phonology(p.clone()).is_err(), "{p:?}");
        assert!(generate_roots_checked(&p, &BTreeSet::new(), &request()).is_err());
        assert_eq!(
            s.snapshot().unwrap().current_revision,
            before.current_revision
        );
    }
}

#[test]
fn fixed_length_must_match_preview_and_bulk_request() {
    let mut s = AppSession::default();
    s.create_project(temp_dir("fixed_range").join("test.telysta"), "test", "en")
        .unwrap();
    let before = s.update_phonology(profile("VC.CCV")).unwrap();
    assert!(s.generate_root_candidates(&request()).is_err());
    assert!(s.auto_seed_core_lexicon_detailed(42, 4, 6, 6).is_err());
    let after = s.snapshot().unwrap();
    assert_eq!(before.current_revision, after.current_revision);
    assert!(after.lexemes.is_empty());
}

#[test]
fn fallback_inventory_is_not_a_single_choice_space() {
    let mut p = profile("CV");
    for _ in 0..2 {
        let r = generate_roots_checked(&p, &BTreeSet::new(), &request()).unwrap();
        assert_eq!(r.status, RootGenerationStatus::BudgetExhausted);
        assert_eq!(r.estimated_max_space, None);
        let r = generate_roots_checked(
            &p,
            &BTreeSet::new(),
            &RootGenerationRequest {
                max_attempts: 120,
                ..request()
            },
        )
        .unwrap();
        assert_eq!(r.candidates.len(), 4);
        p.word_shape_v2.as_mut().unwrap().onsets =
            serde_json::from_str(r#"[{"segments":["t","r"],"weight":1}]"#).unwrap();
    }
}

#[test]
fn v1_seed42_matches_pre_recipe_output() {
    let r = generate_roots_checked(
        &PhonologyProfile::default(),
        &BTreeSet::new(),
        &RootGenerationRequest {
            count: 10,
            max_attempts: 600,
            max_syllables: 2,
            ..request()
        },
    )
    .unwrap();
    assert_eq!(
        r.candidates
            .iter()
            .map(|c| c.spelling.as_str())
            .collect::<Vec<_>>(),
        ["tao", "ke", "mib", "keb", "meh", "oa", "nip", "o", "hekot", "sumpar"]
    );
}
