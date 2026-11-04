use telysta_core::preview::{
    history::{BuiltinChange, SpellingMode},
    phonology::Segment,
    ExpressionGap, Lexeme, Meaning, MorphKind, Noun, NounPhrase, Number, Polarity, Predicate,
    PreviewLanguage, ProfileId, SpeechAct, Tense,
};
fn language() -> PreviewLanguage {
    PreviewLanguage::generate_for(ProfileId::IsolatingSvoV1, 42)
}
fn clause() -> Meaning {
    Meaning {
        subject: NounPhrase {
            noun: Noun::Hunter,
            number: Number::Plural,
        },
        predicate: Predicate::See,
        object: Some(NounPhrase {
            noun: Noun::Child,
            number: Number::Plural,
        }),
        polarity: Polarity::Negative,
        tense: Tense::Past,
        speech_act: SpeechAct::Statement,
    }
}
#[test]
fn free_particles_are_real_words_with_one_number_and_tense_contribution() {
    let language = language();
    let meaning = clause();
    let sentence = language.realize(&meaning).unwrap();
    assert_eq!(sentence.words().len(), 7);
    let surfaces: Vec<_> = sentence.words().iter().map(|w| w.surface()).collect();
    assert_eq!(
        surfaces,
        vec![
            language.spelling(Lexeme::Noun(Noun::Hunter)),
            "mu".into(),
            "ta".into(),
            "nu".into(),
            language.spelling(Lexeme::Predicate(Predicate::See)),
            language.spelling(Lexeme::Noun(Noun::Child)),
            "mu".into()
        ]
    );
    for index in [0, 4, 5] {
        assert_eq!(sentence.words()[index].morphs().len(), 1);
    }
    for (index, kind) in [
        (1, MorphKind::Plural),
        (2, MorphKind::Past),
        (3, MorphKind::Negation),
        (6, MorphKind::Plural),
    ] {
        assert_eq!(sentence.words()[index].morphs()[0].kind(), kind);
    }
    assert_eq!(
        language.analyze(&sentence.surface()).unwrap().meaning(),
        &meaning
    );
    let mut simple = meaning;
    simple.subject.number = Number::Singular;
    simple.object.as_mut().unwrap().number = Number::Singular;
    simple.tense = Tense::Present;
    simple.polarity = Polarity::Positive;
    let zero = language.realize(&simple).unwrap();
    assert_eq!(zero.words().len(), 3);
    assert_eq!(zero.words()[0].morphs()[1].kind(), MorphKind::Singular);
    assert_eq!(zero.words()[1].morphs()[1].kind(), MorphKind::Present);
    assert!(zero.words().iter().all(|w| !w.segments().is_empty()));
}
#[test]
fn all_4224_legal_meanings_parse_independently_in_the_base_profile() {
    let language = language();
    let mut count = 0;
    for noun in Noun::ALL.into_iter().filter(|n| n.is_animate()) {
        for number in [Number::Singular, Number::Plural] {
            for predicate in Predicate::ALL {
                let objects: Vec<_> = if predicate.is_transitive() {
                    Noun::ALL
                        .into_iter()
                        .flat_map(|noun| {
                            [Number::Singular, Number::Plural]
                                .into_iter()
                                .map(move |number| Some(NounPhrase { noun, number }))
                        })
                        .collect()
                } else {
                    vec![None]
                };
                for object in objects {
                    for polarity in [Polarity::Positive, Polarity::Negative] {
                        for tense in [Tense::Present, Tense::Past] {
                            let meaning = Meaning {
                                subject: NounPhrase { noun, number },
                                predicate,
                                object,
                                polarity,
                                tense,
                                speech_act: SpeechAct::Statement,
                            };
                            let text = language.realize(&meaning).unwrap().surface();
                            assert_eq!(
                                language.analyze(&text).unwrap().meaning(),
                                &meaning,
                                "{text}"
                            );
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(count, 4224);
}
#[test]
fn ordering_repetition_attachment_and_valency_are_not_silently_repaired() {
    let language = language();
    let good = language.realize(&clause()).unwrap();
    let tokens: Vec<_> = good
        .surface()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let mut wrong = tokens.clone();
    wrong.swap(2, 3);
    assert!(language.analyze(&wrong.join(" ")).is_err());
    wrong = tokens.clone();
    wrong.insert(2, "mu".into());
    assert!(language.analyze(&wrong.join(" ")).is_err());
    wrong = tokens.clone();
    wrong[0].push_str("mu");
    wrong.remove(1);
    assert!(language.analyze(&wrong.join(" ")).is_err());
    let hunter = language.spelling(Lexeme::Noun(Noun::Hunter));
    let child = language.spelling(Lexeme::Noun(Noun::Child));
    let see = language.spelling(Lexeme::Predicate(Predicate::See));
    let sleep = language.spelling(Lexeme::Predicate(Predicate::Sleep));
    assert!(language
        .analyze(&format!("{hunter} {child} {see}"))
        .is_err());
    assert!(matches!(
        language.analyze(&format!("{hunter} {see}")),
        Err(ExpressionGap::ValencyMismatch(Predicate::See))
    ));
    assert!(matches!(
        language.analyze(&format!("{hunter} {sleep} {child}")),
        Err(ExpressionGap::ValencyMismatch(Predicate::Sleep))
    ));
    let forward = language
        .analyze(&format!("{hunter} {see} {child}"))
        .unwrap();
    let reverse = language
        .analyze(&format!("{child} {see} {hunter}"))
        .unwrap();
    assert_ne!(forward.meaning().subject, reverse.meaning().subject);
    assert_eq!(
        forward.meaning().object.unwrap().noun,
        reverse.meaning().subject.noun
    );
}
#[test]
fn history_and_v2_proof_preserve_actual_particle_word_boundaries() {
    let ancestor = language();
    let mut meaning = clause();
    meaning.object.as_mut().unwrap().noun = Noun::ALL
        .into_iter()
        .find(|n| ancestor.root(Lexeme::Noun(*n)).last() == Some(&Segment::I))
        .unwrap();
    let source = ancestor.realize(&meaning).unwrap();
    let language = ancestor
        .evolve(
            &[BuiltinChange::FinalFrontVowelLoss.rule()],
            SpellingMode::Phonemic,
        )
        .unwrap();
    let current = language.realize(&meaning).unwrap();
    let root = source.words()[5].segments();
    assert_eq!(current.words()[5].segments(), root[..root.len() - 1]);
    assert_eq!(current.words()[6].surface(), "mu");
    let voiced = ancestor
        .evolve(
            &[BuiltinChange::IntervocalicVoicing.rule()],
            SpellingMode::Phonemic,
        )
        .unwrap();
    assert_eq!(
        voiced.realize(&meaning).unwrap().words()[2].segments(),
        vec![Segment::T, Segment::A]
    );
    assert_eq!(voiced.ancestor().profile(), ProfileId::IsolatingSvoV1);
    let proof: serde_json::Value =
        serde_json::from_str(voiced.materialization_proof().unwrap().json()).unwrap();
    assert_eq!(
        proof["schemaVersion"],
        "telysta-finite-materialization-proof.v2"
    );
    assert_eq!(proof["paradigms"].as_array().unwrap().len(), 41);
    assert!(proof["paradigms"]
        .as_array()
        .unwrap()
        .iter()
        .any(|slot| slot["words"].as_array().unwrap().len() == 2));
    assert!(proof["constructionWitnesses"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["meaning"]["subject"]["number"] == "Plural"
            && c["meaning"]["object"]["number"] == "Plural"));
    let manual = voiced.manual(&[meaning]).unwrap();
    assert!(manual.contains("NP(S) [PST ta] [NEG nu] V [NP(O)]"));
    assert!(manual.contains("telysta-isolating-svo.v1"));
}
