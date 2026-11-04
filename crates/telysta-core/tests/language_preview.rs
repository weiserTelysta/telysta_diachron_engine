use std::collections::BTreeSet;
use telysta_core::preview::{
    phonology::{Features, Segment},
    ExpressionGap, Lexeme, Meaning, MorphKind, Noun, NounPhrase, Number, Polarity, Predicate,
    PreviewLanguage, SpeechAct, Tense,
};

fn clause(predicate: Predicate) -> Meaning {
    Meaning {
        subject: NounPhrase {
            noun: Noun::Hunter,
            number: Number::Singular,
        },
        predicate,
        object: predicate.is_transitive().then_some(NounPhrase {
            noun: Noun::Child,
            number: Number::Singular,
        }),
        polarity: Polarity::Positive,
        tense: Tense::Present,
        speech_act: SpeechAct::Statement,
    }
}

#[test]
fn generated_roots_have_typed_cv_structure_and_stable_lexical_identity() {
    for seed in [0, 1, 42, 888, u64::MAX] {
        let language = PreviewLanguage::generate(seed);
        let again = PreviewLanguage::generate(seed);
        assert_eq!(language.report_json(), again.report_json());
        assert_eq!(language.fingerprint(), again.fingerprint());
        let mut roots = BTreeSet::new();
        for lexeme in Noun::ALL
            .into_iter()
            .map(Lexeme::Noun)
            .chain(Predicate::ALL.into_iter().map(Lexeme::Predicate))
        {
            let segments = language.root(lexeme);
            assert_eq!(segments.len(), 4);
            assert!(roots.insert(segments.to_vec()));
            for syllable in segments.chunks_exact(2) {
                assert!(matches!(syllable[0].features(), Features::Consonant { .. }));
                assert!(matches!(syllable[1].features(), Features::Vowel { .. }));
            }
        }
        assert_eq!(roots.len(), 20);
    }
    assert_ne!(
        PreviewLanguage::generate(1).fingerprint(),
        PreviewLanguage::generate(2).fingerprint()
    );
}

#[test]
fn seed_42_matches_independently_computed_shuffle_vector() {
    // Independently calculated with Python hashlib/struct, not by this
    // generator: LE-u64 seed/counter, LE-u32 path lengths, SHA-256 stream,
    // v1 rejection bound and descending Fisher-Yates on ordered CVCV roots.
    // Changing inventory order, RNG path or sampling changes the profile.
    let language = PreviewLanguage::generate(42);
    let actual: Vec<_> = Noun::ALL
        .into_iter()
        .map(Lexeme::Noun)
        .chain(Predicate::ALL.into_iter().map(Lexeme::Predicate))
        .map(|lexeme| language.spelling(lexeme))
        .collect();
    assert_eq!(
        actual,
        [
            "mumi", "mati", "kimu", "sinu", "pipa", "pusi", "kisa", "kama", "nasa", "mutu", "pisa",
            "tuta", "munu", "nipu", "taka", "naki", "mima", "puma", "suta", "sisi",
        ]
    );
}

#[test]
fn formal_root_budget_uses_the_same_generator_without_partial_fallback() {
    use telysta_core::rng::RngError;
    for seed in [0, 42, u64::MAX] {
        let (bounded, draws) = PreviewLanguage::generate_budgeted(seed, 4096).unwrap();
        assert_eq!(
            bounded.report_json(),
            PreviewLanguage::generate(seed).report_json()
        );
        assert_eq!(draws, 323);
    }
    for budget in [0, 1, 322] {
        assert_eq!(
            PreviewLanguage::generate_budgeted(42, budget),
            Err(RngError::StreamExhausted)
        );
    }
    assert_eq!(PreviewLanguage::generate_budgeted(42, 323).unwrap().1, 323);
}

#[test]
fn unseen_combinations_preserve_roles_number_polarity_and_tense() {
    // Includes subjects and objects absent from the CLI examples. Target
    // Meaning is supplied only to the realizer; the parser receives text.
    for seed in [0, 42, u64::MAX] {
        let language = PreviewLanguage::generate(seed);
        let before = language.report_json();
        for noun in [Noun::Person, Noun::Friend, Noun::Dog] {
            for predicate in Predicate::ALL {
                for number in [Number::Singular, Number::Plural] {
                    for polarity in [Polarity::Positive, Polarity::Negative] {
                        for tense in [Tense::Present, Tense::Past] {
                            let mut meaning = clause(predicate);
                            meaning.subject = NounPhrase { noun, number };
                            meaning.object = predicate.is_transitive().then_some(NounPhrase {
                                noun: Noun::Boat,
                                number,
                            });
                            meaning.polarity = polarity;
                            meaning.tense = tense;
                            let generated = language.realize(&meaning).unwrap();
                            let parsed = language.analyze(&generated.surface()).unwrap();
                            assert_eq!(parsed.meaning(), &meaning);
                            assert_eq!(parsed, generated);
                            assert_eq!(parsed.preview_sha256(), language.fingerprint());
                        }
                    }
                }
            }
        }
        assert_eq!(before, language.report_json());
    }
}

#[test]
fn parser_obeys_surface_roles_and_morphology_without_a_target_answer() {
    let language = PreviewLanguage::generate(42);
    let hunter = language.spelling(Lexeme::Noun(Noun::Hunter));
    let child = language.spelling(Lexeme::Noun(Noun::Child));
    let see = language.spelling(Lexeme::Predicate(Predicate::See));
    let parsed = language
        .analyze(&format!("{child}mi {hunter} nu {see}ta"))
        .unwrap();
    // Independent profile oracle: S O NEG V, PL=-mi, PST=-ta.
    assert_eq!(
        parsed.meaning(),
        &Meaning {
            subject: NounPhrase {
                noun: Noun::Child,
                number: Number::Plural
            },
            object: Some(NounPhrase {
                noun: Noun::Hunter,
                number: Number::Singular
            }),
            predicate: Predicate::See,
            polarity: Polarity::Negative,
            tense: Tense::Past,
            speech_act: SpeechAct::Statement,
        }
    );
    assert_ne!(parsed.meaning(), &clause(Predicate::See));
}

#[test]
fn forbidden_forms_and_meanings_are_rejected_not_repaired() {
    let language = PreviewLanguage::generate(42);
    let hunter = language.spelling(Lexeme::Noun(Noun::Hunter));
    let child = language.spelling(Lexeme::Noun(Noun::Child));
    let see = language.spelling(Lexeme::Predicate(Predicate::See));
    let sleep = language.spelling(Lexeme::Predicate(Predicate::Sleep));
    let stone = language.spelling(Lexeme::Noun(Noun::Stone));
    for text in [
        String::new(),
        hunter.clone(),
        format!("{hunter} {see}"),
        format!("{hunter} {child} {sleep}"),
        format!("{stone} {sleep}"),
        format!("{see} {hunter} {child}"),
        format!("{hunter} nu nu {sleep}"),
        format!("{hunter}mimi {sleep}"),
        format!("{hunter}ta {sleep}"),
        format!("{hunter} {child} {see}mi"),
        format!("{hunter} {child} {see}tata"),
        format!("{hunter} UNKNOWN {see}"),
        format!("{hunter} {child} {see}?"),
    ] {
        assert!(
            language.analyze(&text).is_err(),
            "unexpected acceptance: {text}"
        );
    }
    assert_eq!(
        language.analyze(&"x".repeat(257)),
        Err(ExpressionGap::InputTooLong)
    );
    for act in [SpeechAct::Question, SpeechAct::Command] {
        let mut meaning = clause(Predicate::See);
        meaning.speech_act = act;
        assert_eq!(
            language.realize(&meaning),
            Err(ExpressionGap::UnsupportedSpeechAct(act))
        );
    }
    let mut meaning = clause(Predicate::Sleep);
    meaning.object = Some(meaning.subject);
    assert_eq!(
        language.realize(&meaning),
        Err(ExpressionGap::ValencyMismatch(Predicate::Sleep))
    );
    meaning.object = None;
    meaning.subject.noun = Noun::Stone;
    assert_eq!(
        language.realize(&meaning),
        Err(ExpressionGap::AnimateSubjectRequired(Noun::Stone))
    );
    assert!(language.manual(&[meaning]).is_err());
}

#[test]
fn zero_exponents_repeated_words_and_inflection_have_explicit_occurrences() {
    let language = PreviewLanguage::generate(7);
    let mut meaning = clause(Predicate::See);
    meaning.object = Some(meaning.subject);
    let u = language.realize(&meaning).unwrap();
    assert_eq!(u.words().len(), 3);
    for w in &u.words()[..2] {
        assert_eq!(
            w.morphs()[0].kind(),
            MorphKind::Root(Lexeme::Noun(Noun::Hunter))
        );
        assert_eq!(w.morphs()[1].kind(), MorphKind::Singular);
        assert!(w.morphs()[1].segments().is_empty());
    }
    assert_eq!(u.words()[2].morphs()[1].kind(), MorphKind::Present);
    assert!(u.words()[2].morphs()[1].segments().is_empty());
    meaning.subject.number = Number::Plural;
    meaning.tense = Tense::Past;
    let inflected = language.realize(&meaning).unwrap();
    assert_eq!(
        inflected.words()[0].morphs()[1].segments(),
        &[Segment::M, Segment::I]
    );
    assert_eq!(
        inflected.words()[2].morphs()[1].segments(),
        &[Segment::T, Segment::A]
    );
    assert_eq!(
        language.analyze(&inflected.surface()).unwrap().meaning(),
        &meaning
    );
}

#[test]
fn manual_contains_the_same_generated_analysis_and_declared_limitations() {
    let language = PreviewLanguage::generate(29);
    let meaning = clause(Predicate::Carry);
    let u = language.realize(&meaning).unwrap();
    let manual = language.manual(&[meaning]).unwrap();
    for projection in [
        u.surface(),
        u.phonemic(),
        u.segmentation(),
        u.gloss(),
        language.fingerprint(),
    ] {
        assert!(manual.contains(&projection));
    }
    for lexeme in Noun::ALL
        .into_iter()
        .map(Lexeme::Noun)
        .chain(Predicate::ALL.into_iter().map(Lexeme::Predicate))
    {
        assert!(manual.contains(&language.spelling(lexeme)));
    }
    assert!(manual.contains("尚未保存为项目"));
    assert!(manual.contains("不代表完整场景意义"));
    assert_eq!(
        language.analyze(&format!(" \t{}\n", u.surface())).unwrap(),
        u
    );
}
