//! `W1` & `W2` tests: 1–6 syllable validation, v1 seed-42 stability, `as.tra` (`VC.CCV`) recipe,
//! segment-boundary-exact banning vs orthographic banning, and 100-word length distribution integrity.

mod common;

use common::temp_dir;
use std::collections::{BTreeMap, BTreeSet};
use telysta_app::AppSession;
use telysta_core::diagnostic::DiagnosticCode;
use telysta_core::phonology::{
    generate_roots, generate_roots_checked, PhonologyProfile, RootGenerationRequest,
    RootGenerationStatus, WeightedTemplate, WeightedUnit, WordShapeRecipeV2,
};

#[test]
fn w1_validates_1_to_6_syllable_bounds_and_keeps_v1_seed42_identical() {
    let profile = PhonologyProfile::default();
    let empty = BTreeSet::new();

    // Fixed lengths 1, 3, 4, 6 and range 4..=6 all succeed honestly!
    for &(min_s, max_s) in &[(1, 1), (3, 3), (4, 4), (6, 6), (4, 6)] {
        let rep = generate_roots_checked(
            &profile,
            &empty,
            &RootGenerationRequest {
                seed: 42,
                count: 10,
                min_syllables: min_s,
                max_syllables: max_s,
                max_attempts: 2000,
            },
        )
        .unwrap();
        assert_eq!(rep.status, RootGenerationStatus::Completed);
        assert_eq!(rep.candidates.len(), 10);
        for c in &rep.candidates {
            assert!(
                c.template_boundaries.len() >= min_s && c.template_boundaries.len() <= max_s,
                "candidate {} boundary count {} outside {}..={}",
                c.spelling,
                c.template_boundaries.len(),
                min_s,
                max_s
            );
        }
        let dist_sum: usize = rep.length_distribution.values().sum();
        assert_eq!(dist_sum, rep.candidates.len());
    }

    // Invalid bounds `0..2`, `3..2`, `7..7`, `0` count MUST return `InvalidInput` (NEVER clamp!)
    for &(min_s, max_s, count, expected_detail) in &[
        (0, 2, 10, "invalid_min_syllables"),
        (7, 7, 10, "invalid_min_syllables"),
        (1, 7, 10, "invalid_max_syllables"),
        (3, 2, 10, "reversed_syllable_range"),
        (1, 2, 0, "invalid_root_count"),
    ] {
        let err = generate_roots_checked(
            &profile,
            &empty,
            &RootGenerationRequest {
                seed: 42,
                count,
                min_syllables: min_s,
                max_syllables: max_s,
                max_attempts: 500,
            },
        )
        .expect_err("invalid request must fail");
        assert_eq!(err.code, DiagnosticCode::InvalidInput);
        assert_eq!(
            err.params.get("detail").map(String::as_str),
            Some(expected_detail)
        );
    }

    // Empty templates MUST fail instead of silently falling back to CV
    let mut no_tmpl = profile.clone();
    no_tmpl.syllable_templates.clear();
    let err = generate_roots_checked(
        &no_tmpl,
        &empty,
        &RootGenerationRequest {
            seed: 42,
            count: 5,
            min_syllables: 1,
            max_syllables: 2,
            max_attempts: 500,
        },
    )
    .expect_err("empty templates must fail");
    assert_eq!(
        err.params.get("detail").map(String::as_str),
        Some("empty_syllable_templates")
    );

    // v1 seed=42 stability check: `generate_roots_checked` equals `generate_roots` word-for-word!
    let req42 = RootGenerationRequest {
        seed: 42,
        count: 18,
        min_syllables: 1,
        max_syllables: 2,
        max_attempts: 1080,
    };
    let legacy = generate_roots(&profile, &empty, &req42);
    let checked = generate_roots_checked(&profile, &empty, &req42).unwrap();
    assert_eq!(legacy.candidates, checked.candidates);
}

#[test]
fn w2_vc_ccv_recipe_produces_astra_explains_banned_tr_and_preserves_segment_boundaries() {
    let dir = temp_dir("w2_astra");
    let path = dir.join("w2_astra.telysta");
    let mut session = AppSession::default();
    session
        .create_project(&path, "W2 Astra Test", "en")
        .unwrap();

    // 1. Locked `VC.CCV` recipe with `a + s` and `tr + a` deterministically produces `as.tra`!
    let astra_recipe = WordShapeRecipeV2 {
        enabled: true,
        recipe_version: 2,
        label: "Astra VC.CCV".into(),
        onsets: vec![WeightedUnit {
            segments: vec!["t".into(), "r".into()],
            weight: 1,
        }],
        nuclei: vec![WeightedUnit {
            segments: vec!["a".into()],
            weight: 1,
        }],
        codas: vec![WeightedUnit {
            segments: vec!["s".into()],
            weight: 1,
        }],
        fixed_syllable_sequence: vec!["VC".into(), "CCV".into()],
        templates: Vec::new(),
        length_weights: BTreeMap::new(),
        forbidden_segment_sequences: Vec::new(),
        forbidden_spelling_substrings: Vec::new(),
    };
    let mut prof = session.snapshot().unwrap().phonology;
    prof.word_shape_v2 = Some(astra_recipe.clone());
    session.update_phonology(prof.clone()).unwrap();

    // Verify `word_shape_v2` persists cleanly across reopen on SQLite v3!
    session.close_project().unwrap();
    session.open_project(&path).unwrap();
    assert!(session
        .snapshot()
        .unwrap()
        .phonology
        .word_shape_v2
        .is_some());

    let rep = session
        .generate_root_candidates(&RootGenerationRequest {
            seed: 42,
            count: 1,
            min_syllables: 2,
            max_syllables: 2,
            max_attempts: 200,
        })
        .unwrap();
    assert_eq!(rep.recipe_version, 2);
    assert_eq!(rep.status, RootGenerationStatus::Completed);
    assert_eq!(rep.candidates.len(), 1);
    assert_eq!(rep.candidates[0].spelling, "astra");
    assert_eq!(
        rep.candidates[0].template_boundaries,
        vec![
            vec!["a".to_string(), "s".to_string()],
            vec!["t".to_string(), "r".to_string(), "a".to_string()]
        ]
    );

    // 2. Banning `["t", "r"]` MUST report `SpaceExhausted` + explicit `forbidden_segment` reason!
    let mut banned = astra_recipe;
    banned.forbidden_segment_sequences = vec![vec!["t".into(), "r".into()]];
    prof.word_shape_v2 = Some(banned);
    session.update_phonology(prof.clone()).unwrap();
    let rep_banned = session
        .generate_root_candidates(&RootGenerationRequest {
            seed: 42,
            count: 1,
            min_syllables: 2,
            max_syllables: 2,
            max_attempts: 200,
        })
        .unwrap();
    assert_eq!(rep_banned.status, RootGenerationStatus::SpaceExhausted);
    assert!(rep_banned.candidates.is_empty());
    assert!(
        rep_banned
            .rejection_summary
            .get("forbidden_segment")
            .copied()
            .unwrap_or(0)
            > 0
    );

    // 3. Segment-level ban `["ʃ"]` MUST NOT false-ban atomic affricate `t͡ʃ`!
    let affricate_recipe = WordShapeRecipeV2 {
        enabled: true,
        recipe_version: 2,
        label: "Affricate Segment Boundary".into(),
        onsets: vec![
            WeightedUnit {
                segments: vec!["t͡ʃ".into()],
                weight: 3,
            },
            WeightedUnit {
                segments: vec!["k".into()],
                weight: 2,
            },
            WeightedUnit {
                segments: vec!["m".into()],
                weight: 2,
            },
            WeightedUnit {
                segments: vec!["l".into()],
                weight: 2,
            },
            WeightedUnit {
                segments: vec!["ʃ".into()],
                weight: 2,
            },
        ],
        nuclei: vec![
            WeightedUnit {
                segments: vec!["a".into()],
                weight: 3,
            },
            WeightedUnit {
                segments: vec!["e".into()],
                weight: 2,
            },
            WeightedUnit {
                segments: vec!["i".into()],
                weight: 2,
            },
            WeightedUnit {
                segments: vec!["o".into()],
                weight: 2,
            },
        ],
        codas: vec![
            WeightedUnit {
                segments: vec!["n".into()],
                weight: 2,
            },
            WeightedUnit {
                segments: vec!["r".into()],
                weight: 2,
            },
            WeightedUnit {
                segments: vec!["s".into()],
                weight: 2,
            },
        ],
        fixed_syllable_sequence: Vec::new(),
        templates: vec![
            WeightedTemplate {
                pattern: "ON".into(),
                weight: 3,
            },
            WeightedTemplate {
                pattern: "ONK".into(),
                weight: 2,
            },
        ],
        length_weights: BTreeMap::from([(2, 3), (3, 5), (4, 2)]),
        forbidden_segment_sequences: vec![vec!["ʃ".into()]],
        forbidden_spelling_substrings: Vec::new(),
    };
    prof.word_shape_v2 = Some(affricate_recipe);
    session.update_phonology(prof).unwrap();
    let rep_100 = session
        .generate_root_candidates(&RootGenerationRequest {
            seed: 99,
            count: 100,
            min_syllables: 2,
            max_syllables: 4,
            max_attempts: 5000,
        })
        .unwrap();
    assert_eq!(rep_100.candidates.len(), 100);
    assert_eq!(rep_100.length_distribution.values().sum::<usize>(), 100);
    // Zero standalone `ʃ` emitted, while atomic `t͡ʃ` IS allowed!
    assert!(rep_100
        .candidates
        .iter()
        .all(|c| !c.ipa_segments.iter().any(|s| s == "ʃ")));
    assert!(rep_100
        .candidates
        .iter()
        .any(|c| c.ipa_segments.iter().any(|s| s == "t͡ʃ")));

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}
