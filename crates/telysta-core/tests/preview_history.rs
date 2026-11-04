use telysta_core::preview::{
    history::{
        BuiltinChange as Change, Context, Effect, FeatureClass, HistoryError, SoundRule,
        SpellingMode as Spelling,
    },
    phonology::Segment,
    ExpressionGap, Lexeme, Meaning, MorphKind, Noun, NounPhrase, Number, Polarity, Predicate,
    PreviewLanguage, SpeechAct, Tense,
};
fn clause() -> Meaning {
    Meaning {
        subject: NounPhrase {
            noun: Noun::Hunter,
            number: Number::Plural,
        },
        predicate: Predicate::See,
        object: Some(NounPhrase {
            noun: Noun::Child,
            number: Number::Singular,
        }),
        polarity: Polarity::Negative,
        tense: Tense::Past,
        speech_act: SpeechAct::Statement,
    }
}
#[test]
fn change_crosses_morpheme_boundaries_but_never_word_boundaries() {
    let ancestor = PreviewLanguage::generate(42);
    let evolved = ancestor
        .evolve(&[Change::IntervocalicVoicing.rule()], Spelling::Phonemic)
        .unwrap();
    let utterance = evolved.realize(&clause()).unwrap();
    assert_eq!(utterance.surface(), "kimumi madi nu sudada");
    assert_eq!(
        evolved.analyze(&utterance.surface()).unwrap().meaning(),
        &clause()
    );
    let verb = &utterance.words()[3];
    assert_eq!(verb.morphs()[1].kind(), MorphKind::Past);
    assert_eq!(verb.morphs()[1].segments(), &[Segment::D, Segment::A]);
    let effects = &verb.traces()[0].effects;
    assert_eq!(effects.len(), 2);
    assert_eq!(
        (
            effects[1].morph_index,
            effects[1].source_offset,
            effects[1].input_index
        ),
        (1, 0, 4)
    );
    // Last word's first consonant is still s; no sentence-level matching.
    assert_eq!(verb.segments()[0], Segment::S);
    assert_eq!(
        ancestor.realize(&clause()).unwrap().surface(),
        "kimumi mati nu sutata"
    );
    let mut walk = clause();
    walk.predicate = Predicate::Walk;
    walk.object = None;
    walk.tense = Tense::Present;
    assert_eq!(evolved.realize(&walk).unwrap().surface(), "kimumi nu puma");
    // Applying V_V across spaces would incorrectly voice word-initial p.
}
#[test]
fn order_and_conservative_spelling_are_part_of_replay_identity() {
    let ancestor = PreviewLanguage::generate(42);
    let rules = [
        Change::IntervocalicVoicing.rule(),
        Change::FinalFrontVowelLoss.rule(),
    ];
    let a = ancestor.evolve(&rules, Spelling::Phonemic).unwrap();
    let b = ancestor
        .evolve(&[rules[1].clone(), rules[0].clone()], Spelling::Phonemic)
        .unwrap();
    let child = Lexeme::Noun(Noun::Child);
    assert_eq!(a.spelling(child), "mad");
    assert_eq!(b.spelling(child), "mat");
    assert_ne!(a.fingerprint(), b.fingerprint());
    let replayed = PreviewLanguage::generate(42)
        .evolve(a.rules(), a.spelling_mode())
        .unwrap();
    assert_eq!(a.report_json(), replayed.report_json());
    assert_eq!(
        a.manual(&[clause()]).unwrap(),
        replayed.manual(&[clause()]).unwrap()
    );
    let conservative = ancestor.evolve(&rules, Spelling::Conservative).unwrap();
    let spoken = conservative.realize(&clause()).unwrap();
    assert_eq!(spoken.surface(), "kimumi mati nu sutata");
    assert_eq!(spoken.phonemic(), "kimum mad nu sudada");
    assert_eq!(spoken.segmentation(), "kimu-m mad-Ø nu suda-da");
    assert_eq!(
        conservative.analyze(&spoken.surface()).unwrap().meaning(),
        &clause()
    );
    assert_ne!(conservative.fingerprint(), a.fingerprint());
}
#[test]
fn homophony_keeps_lexical_identity_and_rejects_ambiguous_meanings() {
    let ancestor = PreviewLanguage::generate(14);
    let rule = Change::SibilantStopMerger.rule();
    let changed = ancestor
        .evolve(&[rule.clone()], Spelling::Phonemic)
        .unwrap();
    assert_eq!(changed.spelling(Lexeme::Noun(Noun::Hunter)), "titu");
    assert_eq!(changed.spelling(Lexeme::Noun(Noun::Dog)), "titu");
    let verb = changed.spelling(Lexeme::Predicate(Predicate::Sleep));
    assert_eq!(
        changed.analyze(&format!("titu {verb}")),
        Err(ExpressionGap::AmbiguousSurface)
    );
    let conservative = ancestor.evolve(&[rule], Spelling::Conservative).unwrap();
    assert_eq!(
        conservative
            .analyze(&format!(
                "tisu {}",
                conservative.spelling(Lexeme::Predicate(Predicate::Sleep))
            ))
            .unwrap()
            .meaning()
            .subject
            .noun,
        Noun::Hunter
    );
    assert_eq!(
        conservative
            .analyze(&format!(
                "titu {}",
                conservative.spelling(Lexeme::Predicate(Predicate::Sleep))
            ))
            .unwrap()
            .meaning()
            .subject
            .noun,
        Noun::Dog
    );
    // Cross-category homophones alone need not make a sentence ambiguous.
    let changed = PreviewLanguage::generate(42)
        .evolve(&[Change::SibilantStopMerger.rule()], Spelling::Phonemic)
        .unwrap();
    let parsed = changed.analyze("kimu tuta tuta").unwrap();
    assert_eq!(parsed.meaning().predicate, Predicate::See);
    assert_eq!(parsed.meaning().object.unwrap().noun, Noun::House);
}
#[test]
fn invalid_later_rule_leaves_original_and_prior_queries_untouched() {
    let ancestor = PreviewLanguage::generate(42);
    let before = ancestor.report_json();
    let delete = SoundRule::new(
        "erase-all-v1",
        FeatureClass::Any,
        Context::Any,
        Context::Any,
        Effect::Delete,
        "adversarial creative rule",
    )
    .unwrap();
    assert!(matches!(
        ancestor.evolve(
            &[Change::IntervocalicVoicing.rule(), delete],
            Spelling::Phonemic
        ),
        Err(HistoryError::InvalidWord { .. })
    ));
    assert_eq!(ancestor.report_json(), before);
    assert_eq!(
        ancestor.evolve(
            &vec![Change::IntervocalicVoicing.rule(); 9],
            Spelling::Phonemic
        ),
        Err(HistoryError::TooManyRules)
    );
    assert_eq!(
        SoundRule::new(
            "bad",
            FeatureClass::Vowel,
            Context::Any,
            Context::Any,
            Effect::VoiceStop,
            "not valid"
        ),
        Err(HistoryError::InvalidRule)
    );
    assert_eq!(
        SoundRule::new(
            "bad",
            FeatureClass::Any,
            Context::Any,
            Context::Any,
            Effect::Delete,
            " "
        ),
        Err(HistoryError::InvalidRule)
    );
}
#[test]
fn new_combinations_round_trip_after_deletion_with_zero_and_deleted_exponents() {
    for seed in [0, 42, u64::MAX] {
        let language = PreviewLanguage::generate(seed)
            .evolve(
                &[
                    Change::IntervocalicVoicing.rule(),
                    Change::FinalFrontVowelLoss.rule(),
                ],
                Spelling::Phonemic,
            )
            .unwrap();
        let before = language.report_json();
        for noun in [Noun::Person, Noun::Dog, Noun::Fish] {
            for p in Predicate::ALL {
                for number in [Number::Singular, Number::Plural] {
                    for polarity in [Polarity::Positive, Polarity::Negative] {
                        for tense in [Tense::Present, Tense::Past] {
                            let mut meaning = clause();
                            meaning.subject = NounPhrase { noun, number };
                            meaning.predicate = p;
                            meaning.object = p.is_transitive().then_some(NounPhrase {
                                noun: Noun::Tree,
                                number,
                            });
                            meaning.polarity = polarity;
                            meaning.tense = tense;
                            let generated = language.realize(&meaning).unwrap();
                            assert_eq!(
                                language.analyze(&generated.surface()).unwrap().meaning(),
                                &meaning
                            );
                        }
                    }
                }
            }
        }
        assert_eq!(language.report_json(), before);
    }
}
