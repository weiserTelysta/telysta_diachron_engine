use std::collections::{BTreeMap, BTreeSet};
use telysta_core::{
    preview::{
        history::{BuiltinChange, SpellingMode},
        phonology::{Backness, Features, Height, Manner, Place, Segment},
        sound_design::{RootShape, SoundDesign},
        ExpressionGap, Meaning, Noun, NounPhrase, Number, Polarity, Predicate, PreviewLanguage,
        ProfileId, SpeechAct, Tense,
    },
    speech::{PronunciationPlan, SpeechError},
};

fn meanings() -> Vec<Meaning> {
    let mut out = vec![];
    for subject in Noun::ALL.into_iter().filter(|n| n.is_animate()) {
        for sn in [Number::Singular, Number::Plural] {
            for predicate in Predicate::ALL {
                let objects: Vec<_> = if predicate.is_transitive() {
                    Noun::ALL
                        .into_iter()
                        .flat_map(|noun| {
                            [Number::Singular, Number::Plural]
                                .map(|number| Some(NounPhrase { noun, number }))
                        })
                        .collect()
                } else {
                    vec![None]
                };
                for object in objects {
                    for tense in [Tense::Present, Tense::Past] {
                        for polarity in [Polarity::Positive, Polarity::Negative] {
                            out.push(Meaning {
                                subject: NounPhrase {
                                    noun: subject,
                                    number: sn,
                                },
                                predicate,
                                object,
                                tense,
                                polarity,
                                speech_act: SpeechAct::Statement,
                            });
                        }
                    }
                }
            }
        }
    }
    out
}

#[test]
fn configured_shapes_cover_the_finite_semantic_space_without_false_unique_readings() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        let designs = RootShape::ALL
            .into_iter()
            .map(|shape| SoundDesign::all_sounds([(shape, 1)]))
            .chain(std::iter::once(SoundDesign::all_sounds(
                RootShape::ALL.into_iter().map(|shape| (shape, 1)),
            )));
        for design in designs {
            let case = design.root_shapes.clone();
            let (language, draws) =
                PreviewLanguage::generate_configured_for(profile, 42, design.clone(), 4096)
                    .unwrap();
            assert!(draws >= 20);
            assert_eq!(language.generation(), Some(&design));
            let mut oracle: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
            for meaning in meanings() {
                let utterance = language.realize(&meaning).unwrap();
                oracle
                    .entry(utterance.surface())
                    .or_default()
                    .insert(serde_json::to_string(&meaning).unwrap());
            }
            for (surface, readings) in oracle {
                match language.analyze(&surface) {
                    Ok(found) => assert_eq!(
                        readings,
                        BTreeSet::from([serde_json::to_string(found.meaning()).unwrap()])
                    ),
                    Err(ExpressionGap::AmbiguousSurface) => assert!(readings.len() > 1),
                    other => panic!("lost reading for {profile:?}/{case:?}/{surface}: {other:?}"),
                }
            }
            let proof = language.materialization_proof().unwrap();
            let value: serde_json::Value = serde_json::from_str(proof.json()).unwrap();
            assert_eq!(
                value["schemaVersion"],
                "telysta-finite-materialization-proof.v3"
            );
            assert_eq!(value["segmentDefinitions"].as_array().unwrap().len(), 16);
            let evolved = language
                .evolve(
                    &[BuiltinChange::IntervocalicVoicing.rule()],
                    SpellingMode::Conservative,
                )
                .unwrap();
            assert_eq!(evolved.ancestor(), language);
            assert_eq!(evolved.generation(), Some(&design));
            let regenerated = PreviewLanguage::generate_configured_for(profile, 42, design, 4096)
                .unwrap()
                .0;
            assert_eq!(regenerated, language);
        }
    }
}

#[test]
fn short_roots_reject_vowelless_history_without_changing_the_source() {
    let design = SoundDesign::all_sounds([(RootShape::Cv, 1)]);
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        let language = PreviewLanguage::generate_configured_for(profile, 42, design.clone(), 4096)
            .unwrap()
            .0;
        let before = language.clone();
        let result = language.evolve(
            &[BuiltinChange::FinalFrontVowelLoss.rule()],
            SpellingMode::Phonemic,
        );
        assert!(matches!(
            result,
            Err(telysta_core::preview::history::HistoryError::InvalidWord { .. })
        ));
        assert_eq!(language, before);
    }
}

#[test]
fn new_sound_definitions_are_typed_and_unsupported_audio_fails_before_rendering() {
    assert_eq!(
        Segment::L.features(),
        Features::Consonant {
            place: Place::Alveolar,
            manner: Manner::LateralApproximant,
            voiced: true
        }
    );
    assert_eq!(
        Segment::R.features(),
        Features::Consonant {
            place: Place::Alveolar,
            manner: Manner::Trill,
            voiced: true
        }
    );
    assert_eq!(
        Segment::E.features(),
        Features::Vowel {
            height: Height::CloseMid,
            backness: Backness::Front,
            rounded: false
        }
    );
    assert_eq!(
        Segment::O.features(),
        Features::Vowel {
            height: Height::CloseMid,
            backness: Backness::Back,
            rounded: true
        }
    );
    for sound in [Segment::L, Segment::R, Segment::E, Segment::O] {
        let mut design = SoundDesign::all_sounds([(RootShape::Cvcv, 1)]);
        design
            .phonemes
            .retain(|s, _| Segment::ALL.contains(s) || *s == sound);
        design.phonemes.insert(sound, 16);
        let language =
            PreviewLanguage::generate_configured_for(ProfileId::AgglutinativeV1, 42, design, 4096)
                .unwrap()
                .0;
        let meaning = meanings()
            .into_iter()
            .find(|m| {
                language
                    .realize(m)
                    .unwrap()
                    .words()
                    .iter()
                    .any(|w| w.segments().contains(&sound))
            })
            .expect("new sound occurs in a usable sentence");
        let sentence = language.realize(&meaning).unwrap();
        assert!(matches!(
            PronunciationPlan::from_utterance(&sentence),
            Err(SpeechError::UnsupportedSegment(found)) if found==sound
        ));
        assert!(sentence.phonemic().contains(sound.symbol()));
    }
}

#[test]
fn sound_report_and_teaching_page_separate_preferences_from_actual_complete_forms() {
    let design = SoundDesign::all_sounds([(RootShape::Cv, 1)]);
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        let ancestor = PreviewLanguage::generate_configured_for(profile, 42, design.clone(), 4096)
            .unwrap()
            .0;
        let current = ancestor
            .evolve(
                &[BuiltinChange::IntervocalicVoicing.rule()],
                SpellingMode::Conservative,
            )
            .unwrap();
        let report = current.sound_design_report().unwrap();
        assert_eq!(report.configuration, design);
        assert_eq!(report.root_candidate_count, 55);
        assert_eq!(report.root_phone_counts.values().sum::<u32>(), 40);
        assert_eq!(report.root_shape_counts[&RootShape::Cv], 20);
        if profile == ProfileId::AgglutinativeV1 {
            // Root-final V + bound PST ta places t between vowels in one word.
            assert!(
                report.current_paradigm_phone_counts[&Segment::D]
                    > report.ancestral_paradigm_phone_counts[&Segment::D]
            );
        } else {
            // CV roots and independent ta have no internal V-t-V. The rule must
            // not cross word boundaries merely because neighboring words end in V.
            assert_eq!(
                report.current_paradigm_phone_counts,
                report.ancestral_paradigm_phone_counts
            );
        }
        let manual = current.manual(&meanings()[..1]).unwrap();
        assert!(manual.contains("## 作者声音设计"));
        assert!(manual.contains("完整形式例解"));
        assert!(manual.contains("独立语法词保留词界"));
        assert!(manual.contains("不是词频配额"));
        assert!(manual.contains("/r/"));
    }
}

#[test]
fn configured_manual_does_not_inherit_the_old_cv_syllable_and_cvcv_root_claim() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        for shape in RootShape::ALL {
            let design = SoundDesign::all_sounds([(shape, 1)]);
            let language = PreviewLanguage::generate_configured_for(profile, 42, design, 4096)
                .unwrap()
                .0;
            for current in [
                language.clone(),
                language
                    .evolve(
                        &[BuiltinChange::IntervocalicVoicing.rule()],
                        SpellingMode::Conservative,
                    )
                    .unwrap(),
            ] {
                let manual = current.manual(&[]).unwrap();
                let label = serde_json::to_value(shape).unwrap();
                assert!(manual.contains(&format!("祖语裸词根构型：{}", label.as_str().unwrap())));
                assert!(!manual.contains("音节仅 CV"));
                assert!(!manual.contains("祖语音节 CV、词根 CVCV"));
                assert!(manual.contains("未据此推断音节划分"));
            }
        }
    }
}

#[test]
fn legacy_roots_reject_new_segment_targets_even_for_no_hit_rules() {
    use telysta_core::preview::history::{Context, Effect, FeatureClass, HistoryError, SoundRule};
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        let legacy = PreviewLanguage::generate_for(profile, 53);
        let configured = PreviewLanguage::generate_configured_for(
            profile,
            53,
            SoundDesign::all_sounds([(RootShape::Cvcv, 1)]),
            4096,
        )
        .unwrap()
        .0;
        for segment in [Segment::L, Segment::R, Segment::E, Segment::O] {
            for (left, right) in [
                (Context::Any, Context::Any),
                (Context::WordBoundary, Context::WordBoundary),
            ] {
                let rule = SoundRule::new(
                    "new-domain-replacement",
                    FeatureClass::VoicelessStop,
                    left,
                    right,
                    Effect::Replace(segment),
                    "version-boundary regression",
                )
                .unwrap();
                let before = legacy.report_json();
                assert!(
                    matches!(legacy.evolve(std::slice::from_ref(&rule),SpellingMode::Phonemic),Err(HistoryError::UnsupportedSegment{segment:found,..}) if found==segment)
                );
                assert_eq!(legacy.report_json(), before);
                let after = configured.evolve(&[rule], SpellingMode::Phonemic).unwrap();
                let proof: serde_json::Value =
                    serde_json::from_str(after.materialization_proof().unwrap().json()).unwrap();
                assert_eq!(
                    proof["schemaVersion"],
                    "telysta-finite-materialization-proof.v3"
                );
                assert!(proof["segmentDefinitions"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|d| d["segment"] == serde_json::to_value(segment).unwrap()));
            }
        }
        // Existing custom-rule capability inside the old twelve-sound domain
        // is preserved, rather than disabled to make the new boundary pass.
        let old_rule = SoundRule::new(
            "legacy-domain-replacement",
            FeatureClass::VoicelessStop,
            Context::Any,
            Context::Any,
            Effect::Replace(Segment::M),
            "existing supported domain",
        )
        .unwrap();
        assert!(legacy.evolve(&[old_rule], SpellingMode::Phonemic).is_ok());
    }
}

#[test]
fn configured_ancestral_exclusion_checks_complete_words_but_history_can_introduce_new_sounds() {
    let mut design = SoundDesign::all_sounds([(RootShape::Cvcv, 1)]);
    for sound in [Segment::B, Segment::D, Segment::G, Segment::I] {
        design.phonemes.remove(&sound);
    }
    let ancestor = PreviewLanguage::generate_configured_for(
        ProfileId::IsolatingSvoV1,
        42,
        design.clone(),
        4096,
    )
    .unwrap()
    .0;
    for m in meanings().into_iter().take(128) {
        for sound in ancestor
            .realize(&m)
            .unwrap()
            .words()
            .iter()
            .flat_map(|w| w.segments())
        {
            assert!(design.phonemes.contains_key(&sound));
        }
    }
    let evolved = ancestor
        .evolve(
            &[BuiltinChange::IntervocalicVoicing.rule()],
            SpellingMode::Conservative,
        )
        .unwrap();
    assert_eq!(evolved.ancestor(), ancestor);
    let changed = meanings()
        .into_iter()
        .find(|m| ancestor.realize(m).unwrap().phonemic() != evolved.realize(m).unwrap().phonemic())
        .unwrap();
    assert_eq!(
        ancestor.realize(&changed).unwrap().surface(),
        evolved.realize(&changed).unwrap().surface()
    );
    assert!(evolved
        .realize(&changed)
        .unwrap()
        .words()
        .iter()
        .flat_map(|w| w.segments())
        .any(|s| matches!(s, Segment::B | Segment::D | Segment::G)));
}
