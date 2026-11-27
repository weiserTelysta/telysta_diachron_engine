//! Pure ADR-018 relation checks. Formation points and known Ref declarations are
//! fixture inputs, not proof of a formal registry, DAG, Scene or v6 writer.
use sha2::{Digest, Sha256};
use telysta_core::{
    execution_identity::ProjectId,
    finite::{BranchId, HistoryHead, LanguageId},
    identity::EntityId,
    preview::{
        history::{BuiltinChange, SpellingMode},
        lexical::{reference::*, *},
        phonology::Segment,
        Noun, Number, Polarity, Predicate, PreviewLanguage, ProfileId, SpeechAct, Tense,
    },
};
const PROFILES: [ProfileId; 2] = [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1];
fn point(n: usize) -> FormationPoint {
    FormationPoint {
        head: HistoryHead::parse(format!("{n:064x}")).unwrap(),
        branch: BranchId::main(),
    }
}
fn project() -> ProjectId {
    ProjectId::new("reference-kernel").unwrap()
}
fn referent(key: &str) -> ReferentId {
    ReferentId::new(project(), key).unwrap()
}
fn lexical(profile: ProfileId, seed: u64) -> LexicalLanguage {
    LexicalLanguage::enable(
        LanguageId::new("reference-kernel").unwrap(),
        PreviewLanguage::generate_for(profile, seed),
        point(0),
    )
    .unwrap()
}
fn id(language: &LexicalLanguage, key: &str) -> LexemeId {
    LexemeId::new(language.language_id().clone(), key).unwrap()
}
fn pair(language: &LexicalLanguage, key: &str) -> DeicticWords {
    DeicticWords {
        speaker: DeicticWordInput {
            id: id(language, &format!("{key}-speaker")),
            phones: vec![Segment::A, Segment::L, Segment::A],
            animate: true,
        },
        addressee: DeicticWordInput {
            id: id(language, &format!("{key}-addressee")),
            phones: vec![Segment::U, Segment::T, Segment::U],
            animate: true,
        },
    }
}
fn language(profile: ProfileId) -> ReferenceLanguage {
    let base = lexical(profile, 42);
    let words = pair(&base, "initial");
    ReferenceLanguage::enable(project(), base, point(0), Some(words)).unwrap()
}
fn context(names: Vec<NamingBinding>) -> ReferenceContext {
    ReferenceContext::new(
        project(),
        &[referent("a"), referent("b")],
        ContextInput {
            speaker: Some(referent("a")),
            addressee: Some(referent("b")),
            names,
        },
    )
    .unwrap()
}
fn name_request(
    language: &ReferenceLanguage,
    key: &str,
    phones: Vec<Segment>,
    animate: bool,
) -> CoinName {
    CoinName {
        id: id(language.lexical_component(), key),
        formation: NameFormation::Root { phones },
        animate,
        label: format!("名字 {key}"),
        definition: format!("作者定义 {key}"),
    }
}
fn add_name(
    language: &ReferenceLanguage,
    key: &str,
    phones: Vec<Segment>,
    animate: bool,
) -> (ReferenceLanguage, LexemeId) {
    let request = name_request(language, key, phones, animate);
    let id = request.id.clone();
    (language.coin_name(point(1), request).unwrap(), id)
}
fn named(id: &LexemeId, who: &str) -> Mention {
    Mention::Named {
        name: id.clone(),
        referent: referent(who),
    }
}
fn role(role: DeicticRole) -> Mention {
    Mention::Deictic { role }
}
fn clause(language: &ReferenceLanguage, subject: Mention) -> ReferenceMeaning {
    ReferenceMeaning {
        subject,
        predicate: language.lexical_component().predicate(Predicate::Sleep),
        object: None,
        tense: Tense::Present,
        polarity: Polarity::Positive,
        speech_act: SpeechAct::Statement,
    }
}
fn common(language: &ReferenceLanguage, noun: Noun, number: Number) -> Mention {
    Mention::Common {
        phrase: LexicalNounPhrase {
            nominal: NominalExpr::Sense {
                sense: language.lexical_component().noun(noun),
            },
            number,
        },
    }
}

#[test]
fn proper_name_is_not_an_ordinary_sense_and_roundtrips_both_profiles() {
    for profile in PROFILES {
        let initial = language(profile);
        let old_component = initial
            .lexical_component()
            .materialization_report(&[])
            .unwrap();
        let (language, id) = add_name(
            &initial,
            "name-a",
            vec![Segment::A, Segment::P, Segment::A],
            true,
        );
        assert_eq!(
            language
                .lexical_component()
                .materialization_report(&[])
                .unwrap(),
            old_component
        );
        let context = context(vec![NamingBinding {
            name: id.clone(),
            referent: referent("a"),
        }]);
        let meaning = clause(&language, named(&id, "a"));
        let utterance = language.realize(&meaning, &context).unwrap();
        assert_eq!(utterance.subject_referent, Some(referent("a")));
        assert_eq!(
            language.analyze(&utterance.surface(), &context).unwrap(),
            utterance
        );
        assert!(initial.names().next().is_none());
    }
}
#[test]
fn same_i_has_same_word_but_changes_referent_when_speaker_changes() {
    for profile in PROFILES {
        let language = language(profile);
        let first = context(vec![]);
        let mut second = first.input().clone();
        std::mem::swap(&mut second.speaker, &mut second.addressee);
        let second =
            ReferenceContext::new(project(), &[referent("a"), referent("b")], second).unwrap();
        let meaning = clause(&language, role(DeicticRole::Speaker));
        let a = language.realize(&meaning, &first).unwrap();
        let b = language.realize(&meaning, &second).unwrap();
        assert_eq!(a.surface(), b.surface());
        assert_eq!(a.subject_referent, Some(referent("a")));
        assert_eq!(b.subject_referent, Some(referent("b")));
        assert_eq!(language.analyze(&a.surface(), &first).unwrap(), a);
        assert_eq!(language.analyze(&b.surface(), &second).unwrap(), b);
    }
}
#[test]
fn context_normalizes_pair_order_but_rejects_duplicates_foreign_and_unknown_refs() {
    let language = language(PROFILES[0]);
    let a = NamingBinding {
        name: id(language.lexical_component(), "n"),
        referent: referent("a"),
    };
    let b = NamingBinding {
        name: a.name.clone(),
        referent: referent("b"),
    };
    assert_eq!(
        context(vec![a.clone(), b.clone()]),
        context(vec![b, a.clone()])
    );
    assert!(ReferenceContext::new(
        project(),
        &[referent("a")],
        ContextInput {
            speaker: None,
            addressee: None,
            names: vec![a.clone(), a],
        }
    )
    .is_err());
    assert!(matches!(
        ReferenceContext::new(
            project(),
            &[],
            ContextInput {
                speaker: Some(referent("a")),
                addressee: None,
                names: vec![],
            }
        ),
        Err(ReferenceError::ReferentUnavailable(_))
    ));
    let foreign = ReferentId::new(ProjectId::new("elsewhere").unwrap(), "a").unwrap();
    assert_eq!(
        ReferenceContext::new(
            project(),
            &[foreign],
            ContextInput {
                speaker: None,
                addressee: None,
                names: vec![],
            }
        ),
        Err(ReferenceError::ForeignReference)
    );
}
#[test]
fn dto_shapes_are_closed_and_optional_roles_are_required_nullable_fields() {
    let r = referent("a");
    let value = serde_json::to_value(&r).unwrap();
    assert_eq!(
        serde_json::from_value::<ReferentId>(value.clone()).unwrap(),
        r
    );
    let mut extra = value;
    extra["label"] = "not identity".into();
    assert!(serde_json::from_value::<ReferentId>(extra).is_err());
    assert!(ReferentId::new(project(), "非法键").is_err());
    assert!(ReferentId::new(project(), "").is_err());
    assert!(EntityId::parse("telysta:referent:a").is_err());
    assert!(serde_json::from_str::<ContextInput>(r#"{"speaker":null,"names":[]}"#).is_err());
    assert!(serde_json::from_str::<ContextInput>(
        r#"{"speaker":null,"addressee":null,"names":[],"guess":true}"#
    )
    .is_err());
    assert!(serde_json::from_str::<ContextInput>(
        r#"{"speaker":null,"addressee":null,"names":[]}"#
    )
    .is_ok());
    assert!(serde_json::from_str::<Mention>(
        r#"{"kind":"deictic","role":"speaker","referent":"a"}"#
    )
    .is_err());
}
#[test]
fn same_name_for_two_people_is_ambiguous_and_target_never_resolves_it() {
    for profile in PROFILES {
        let (language, id) = add_name(
            &language(profile),
            "shared",
            vec![Segment::A, Segment::P, Segment::A],
            true,
        );
        let ctx = context(vec![
            NamingBinding {
                name: id.clone(),
                referent: referent("a"),
            },
            NamingBinding {
                name: id.clone(),
                referent: referent("b"),
            },
        ]);
        let a = language
            .realize(&clause(&language, named(&id, "a")), &ctx)
            .unwrap();
        let b = language
            .realize(&clause(&language, named(&id, "b")), &ctx)
            .unwrap();
        assert_eq!(a.surface(), b.surface());
        assert_eq!(
            language.analyze(&a.surface(), &ctx),
            Err(ReferenceError::AmbiguousSurface)
        );
    }
}
#[test]
fn homophonic_names_for_same_person_still_have_distinct_structural_readings() {
    for profile in PROFILES {
        let (l, a) = add_name(
            &language(profile),
            "a1",
            vec![Segment::A, Segment::P, Segment::A],
            true,
        );
        let (l, b) = add_name(&l, "a2", vec![Segment::A, Segment::P, Segment::A], true);
        let ctx = context(vec![
            NamingBinding {
                name: a.clone(),
                referent: referent("a"),
            },
            NamingBinding {
                name: b,
                referent: referent("a"),
            },
        ]);
        let utterance = l.realize(&clause(&l, named(&a, "a")), &ctx).unwrap();
        assert_eq!(
            l.analyze(&utterance.surface(), &ctx),
            Err(ReferenceError::AmbiguousSurface)
        );
    }
}
#[test]
fn distinct_names_for_one_person_are_both_valid_without_coalescing_identity() {
    let (l, a) = add_name(
        &language(PROFILES[1]),
        "a1",
        vec![Segment::A, Segment::P, Segment::A],
        true,
    );
    let (l, b) = add_name(&l, "a2", vec![Segment::I, Segment::M, Segment::A], true);
    let ctx = context(vec![
        NamingBinding {
            name: a.clone(),
            referent: referent("a"),
        },
        NamingBinding {
            name: b.clone(),
            referent: referent("a"),
        },
    ]);
    for id in [a, b] {
        let u = l.realize(&clause(&l, named(&id, "a")), &ctx).unwrap();
        assert_eq!(u.subject_referent, Some(referent("a")));
        assert_eq!(l.analyze(&u.surface(), &ctx).unwrap(), u);
    }
}
#[test]
fn common_to_name_is_explicit_and_missing_binding_cannot_give_false_unique_common_reading() {
    for profile in PROFILES {
        let l = language(profile);
        let expression = NominalExpr::Sense {
            sense: l.lexical_component().noun(Noun::Person),
        };
        let mut request = name_request(&l, "converted", vec![Segment::A], true);
        request.formation = NameFormation::FromNominal { expression };
        let id = request.id.clone();
        let l = l.coin_name(point(1), request).unwrap();
        let ctx = context(vec![]);
        let u = l
            .realize(
                &clause(&l, common(&l, Noun::Person, Number::Singular)),
                &ctx,
            )
            .unwrap();
        assert_eq!(
            l.analyze(&u.surface(), &ctx),
            Err(ReferenceError::MissingContext)
        );
        let ctx = context(vec![NamingBinding {
            name: id,
            referent: referent("a"),
        }]);
        assert_eq!(
            l.analyze(&u.surface(), &ctx),
            Err(ReferenceError::AmbiguousSurface)
        );
    }
}
#[test]
fn pronoun_name_collision_and_same_person_two_roles_are_not_deduplicated() {
    for profile in PROFILES {
        let l = language(profile);
        let (l, id) = add_name(
            &l,
            "same-as-i",
            vec![Segment::A, Segment::L, Segment::A],
            true,
        );
        let ctx = context(vec![NamingBinding {
            name: id,
            referent: referent("a"),
        }]);
        let u = l
            .realize(&clause(&l, role(DeicticRole::Speaker)), &ctx)
            .unwrap();
        assert_eq!(
            l.analyze(&u.surface(), &ctx),
            Err(ReferenceError::AmbiguousSurface)
        );
        let base = lexical(profile, 42);
        let mut words = pair(&base, "same");
        words.addressee.phones = words.speaker.phones.clone();
        let l = ReferenceLanguage::enable(project(), base, point(0), Some(words)).unwrap();
        let ctx = ReferenceContext::new(
            project(),
            &[referent("a")],
            ContextInput {
                speaker: Some(referent("a")),
                addressee: Some(referent("a")),
                names: vec![],
            },
        )
        .unwrap();
        let u = l
            .realize(&clause(&l, role(DeicticRole::Speaker)), &ctx)
            .unwrap();
        assert_eq!(
            l.analyze(&u.surface(), &ctx),
            Err(ReferenceError::AmbiguousSurface)
        );
    }
}
#[test]
fn missing_role_and_disabled_words_are_explicit_gaps_without_fallback() {
    let l = language(PROFILES[0]);
    let ctx = ReferenceContext::new(
        project(),
        &[],
        ContextInput {
            speaker: None,
            addressee: None,
            names: vec![],
        },
    )
    .unwrap();
    let meaning = clause(&l, role(DeicticRole::Speaker));
    assert_eq!(
        l.realize(&meaning, &ctx),
        Err(ReferenceError::MissingRole(DeicticRole::Speaker))
    );
    let text = l.realize(&meaning, &context(vec![])).unwrap().surface();
    assert_eq!(l.analyze(&text, &ctx), Err(ReferenceError::MissingContext));
    let disabled = l.set_deictic_words(point(1), None).unwrap();
    assert_eq!(
        disabled.realize(&meaning, &context(vec![])),
        Err(ReferenceError::DeicticWordsDisabled)
    );
    assert_eq!(
        disabled.set_deictic_words(point(2), None),
        Err(ReferenceError::NoChange)
    );
}
#[test]
fn unused_missing_name_context_is_allowed_only_for_reevaluation() {
    let l = language(PROFILES[0]);
    let missing = id(l.lexical_component(), "later-name");
    let ctx = context(vec![NamingBinding {
        name: missing.clone(),
        referent: referent("a"),
    }]);
    assert_eq!(
        l.validate_source_context(&ctx),
        Err(ReferenceError::NameUnavailable(missing.clone()))
    );
    let meaning = clause(&l, role(DeicticRole::Speaker));
    let u = l.realize(&meaning, &ctx).unwrap();
    assert_eq!(l.analyze(&u.surface(), &ctx).unwrap(), u);
    assert_eq!(
        l.realize(&clause(&l, named(&missing, "a")), &ctx),
        Err(ReferenceError::NameUnavailable(missing))
    );
}
#[test]
fn impossible_unbound_name_path_does_not_poison_valid_negation() {
    for profile in PROFILES {
        let l = language(profile);
        let (l, _) = add_name(&l, "name-nu", vec![Segment::N, Segment::U], true);
        let mut meaning = clause(&l, common(&l, Noun::Person, Number::Singular));
        meaning.polarity = Polarity::Negative;
        let u = l.realize(&meaning, &context(vec![])).unwrap();
        assert_eq!(l.analyze(&u.surface(), &context(vec![])).unwrap(), u);
    }
}
#[test]
fn later_born_names_use_only_future_rules_and_absolute_traces() {
    for profile in PROFILES {
        let l = language(profile)
            .evolve(
                &[BuiltinChange::IntervocalicVoicing],
                SpellingMode::Phonemic,
            )
            .unwrap();
        let (l, id) = add_name(&l, "late", vec![Segment::A, Segment::P, Segment::A], true);
        assert_eq!(l.name_word(&id).unwrap().spelling, "apa");
        let l = l
            .evolve(
                &[BuiltinChange::IntervocalicVoicing],
                SpellingMode::Conservative,
            )
            .unwrap();
        let word = l.name_word(&id).unwrap();
        assert_eq!(word.spelling, "apa");
        assert_eq!(
            word.parts.concat(),
            vec![Segment::A, Segment::B, Segment::A]
        );
        assert_eq!(word.traces.len(), 1);
        assert_eq!(word.traces[0].step, 1);
        assert_eq!(word.birth.rule_prefix.len(), 1);
    }
}
#[test]
fn invalid_complete_name_or_pronoun_rejects_whole_future_candidate() {
    for profile in PROFILES {
        let l = language(profile);
        let (l, id) = add_name(&l, "vowel-i", vec![Segment::I], true);
        let before = l.fingerprint().to_owned();
        assert!(l
            .evolve(
                &[BuiltinChange::FinalFrontVowelLoss],
                SpellingMode::Phonemic
            )
            .is_err());
        assert_eq!(l.fingerprint(), before);
        assert_eq!(l.name_word(&id).unwrap().spelling, "i");
        let base = lexical(profile, 42);
        let mut words = pair(&base, "invalid-future");
        words.speaker.phones = vec![Segment::I];
        let l = ReferenceLanguage::enable(project(), base, point(0), Some(words)).unwrap();
        assert!(l
            .evolve(
                &[BuiltinChange::FinalFrontVowelLoss],
                SpellingMode::Phonemic
            )
            .is_err());
        assert_eq!(l.deictic_word(DeicticRole::Speaker).unwrap().spelling, "i");
    }
}
#[test]
fn animacy_is_declared_by_language_word_not_world_label_or_role() {
    let l = language(PROFILES[0]);
    let (l, id) = add_name(
        &l,
        "talking-stone",
        vec![Segment::A, Segment::P, Segment::A],
        true,
    );
    let ctx = context(vec![NamingBinding {
        name: id.clone(),
        referent: referent("a"),
    }]);
    assert!(l.realize(&clause(&l, named(&id, "a")), &ctx).is_ok());
    let (l, id) = add_name(
        &l,
        "inanimate-person",
        vec![Segment::I, Segment::M, Segment::A],
        false,
    );
    let ctx = context(vec![NamingBinding {
        name: id.clone(),
        referent: referent("a"),
    }]);
    assert_eq!(
        l.realize(&clause(&l, named(&id, "a")), &ctx),
        Err(ReferenceError::AnimateSubjectRequired)
    );
    let mut words = pair(l.lexical_component(), "new");
    words.speaker.animate = false;
    let l = l.set_deictic_words(point(2), Some(words)).unwrap();
    assert_eq!(
        l.realize(&clause(&l, role(DeicticRole::Speaker)), &ctx),
        Err(ReferenceError::AnimateSubjectRequired)
    );
}
#[test]
fn identity_collision_checks_cover_nouns_names_active_and_retired_pronouns() {
    let l = language(PROFILES[0]);
    let old = pair(l.lexical_component(), "initial").speaker.id;
    let disabled = l.set_deictic_words(point(1), None).unwrap();
    let mut req = name_request(&l, "ignored", vec![Segment::A], true);
    req.id = old.clone();
    assert_eq!(
        disabled.coin_name(point(2), req),
        Err(ReferenceError::IdAlreadyUsed)
    );
    let noun = CoinNoun {
        lexeme_id: old,
        sense_id: SenseId::new(l.language_id().clone(), "noun").unwrap(),
        formation: Formation::Root {
            phones: vec![Segment::A],
            animate: true,
        },
        label: "noun".into(),
        definition: "noun".into(),
    };
    assert_eq!(
        disabled.coin_noun(point(2), noun),
        Err(ReferenceError::IdAlreadyUsed)
    );
    let (l, id) = add_name(&disabled, "new-name", vec![Segment::A], true);
    let mut words = pair(l.lexical_component(), "new");
    words.speaker.id = id;
    assert_eq!(
        l.set_deictic_words(point(3), Some(words)),
        Err(ReferenceError::IdAlreadyUsed)
    );
}
#[test]
fn local_pronoun_capacity_is_cumulative_and_pair_creation_is_atomic() {
    let mut l = language(PROFILES[0]);
    for i in 1..64 {
        let words = pair(l.lexical_component(), &format!("pair-{i}"));
        l = l.set_deictic_words(point(i), Some(words)).unwrap();
    }
    let before = l.fingerprint().to_owned();
    assert_eq!(
        l.set_deictic_words(point(65), Some(pair(l.lexical_component(), "over"))),
        Err(ReferenceError::Capacity)
    );
    let disabled = l.set_deictic_words(point(65), None).unwrap();
    assert_eq!(
        disabled.set_deictic_words(point(66), Some(pair(l.lexical_component(), "over"))),
        Err(ReferenceError::Capacity)
    );
    assert_eq!(l.fingerprint(), before);
    let l = language(PROFILES[0]);
    let mut words = pair(l.lexical_component(), "bad-pair");
    words.addressee.phones = vec![Segment::P];
    assert_eq!(
        l.set_deictic_words(point(1), Some(words)),
        Err(ReferenceError::InvalidCompleteWord)
    );
    assert_eq!(
        l.deictic_word(DeicticRole::Speaker).unwrap().spelling,
        "ala"
    );
}
#[test]
fn bounded_input_foreign_scope_and_unknown_word_fail_without_partial_unique_answer() {
    let l = language(PROFILES[0]);
    let ctx = context(vec![]);
    let u = l
        .realize(&clause(&l, role(DeicticRole::Speaker)), &ctx)
        .unwrap();
    assert_eq!(
        l.analyze_with_budget(&u.surface(), &ctx, 0),
        Err(ReferenceError::AnalysisBudgetExhausted)
    );
    assert_eq!(
        l.analyze_with_budget(&u.surface(), &ctx, 40),
        Err(ReferenceError::AnalysisBudgetExhausted)
    );
    assert!(
        matches!(l.analyze("weiser mima", &ctx), Err(ReferenceError::UnknownWord(word)) if word=="weiser")
    );
    assert_eq!(
        l.analyze(&"a".repeat(2049), &ctx),
        Err(ReferenceError::InputTooLong)
    );
    let foreign = ReferenceContext::new(
        ProjectId::new("elsewhere").unwrap(),
        &[],
        ContextInput {
            speaker: None,
            addressee: None,
            names: vec![],
        },
    )
    .unwrap();
    assert_eq!(
        l.analyze(&u.surface(), &foreign),
        Err(ReferenceError::ForeignReference)
    );
}
#[test]
fn full_relation_preserves_existing_common_plural_past_negation_and_productive_nps() {
    for profile in PROFILES {
        let l = language(profile)
            .evolve(
                &[
                    BuiltinChange::IntervocalicVoicing,
                    BuiltinChange::FinalFrontVowelLoss,
                    BuiltinChange::SibilantStopMerger,
                ],
                SpellingMode::Conservative,
            )
            .unwrap();
        let ctx = context(vec![]);
        for predicate in Predicate::ALL {
            for tense in [Tense::Present, Tense::Past] {
                for polarity in [Polarity::Positive, Polarity::Negative] {
                    for number in [Number::Singular, Number::Plural] {
                        let mut meaning = clause(&l, common(&l, Noun::Person, number));
                        meaning.predicate = l.lexical_component().predicate(predicate);
                        meaning.object = predicate
                            .is_transitive()
                            .then(|| common(&l, Noun::House, number));
                        meaning.tense = tense;
                        meaning.polarity = polarity;
                        let u = l.realize(&meaning, &ctx).unwrap();
                        match l.analyze(&u.surface(), &ctx) {
                            Ok(parsed) => assert_eq!(parsed, u),
                            Err(ReferenceError::AmbiguousSurface) => {}
                            Err(gap) => panic!("{profile:?} {meaning:?}: {gap:?}"),
                        }
                        assert_eq!(u.subject_referent, None);
                    }
                }
            }
        }
        for nominal in [
            NominalExpr::MadeOf {
                head: l.lexical_component().noun(Noun::Person),
                material: l.lexical_component().noun(Noun::Stone),
            },
            NominalExpr::SubjectParticipantOf {
                predicate: l.lexical_component().predicate(Predicate::Walk),
            },
        ] {
            let mut meaning = clause(
                &l,
                Mention::Common {
                    phrase: LexicalNounPhrase {
                        nominal,
                        number: Number::Plural,
                    },
                },
            );
            meaning.polarity = Polarity::Negative;
            meaning.tense = Tense::Past;
            let u = l.realize(&meaning, &ctx).unwrap();
            assert_eq!(l.analyze(&u.surface(), &ctx).unwrap(), u);
        }
    }
}
#[test]
fn report_and_teaching_use_actual_two_turn_readings_and_never_put_context_in_language_hash() {
    let l = language(PROFILES[1]);
    let first = context(vec![]);
    let second = ReferenceContext::new(
        project(),
        &[referent("a"), referent("b")],
        ContextInput {
            speaker: Some(referent("b")),
            addressee: Some(referent("a")),
            names: vec![],
        },
    )
    .unwrap();
    let meaning = clause(&l, role(DeicticRole::Speaker));
    let lines = vec![
        SceneLineInput {
            meaning: meaning.clone(),
            context: first,
            annotation: "第一人说：```\n## 不执行注释".into(),
        },
        SceneLineInput {
            meaning,
            context: second,
            annotation: "换说话者".into(),
        },
    ];
    let fingerprint = l.fingerprint().to_owned();
    let report = l.materialization_report(&lines).unwrap();
    assert_eq!(
        report.sha256(),
        format!("{:x}", Sha256::digest(report.json().as_bytes()))
    );
    let doc: serde_json::Value = serde_json::from_str(report.json()).unwrap();
    assert_eq!(
        doc["witnesses"][0]["utterance"]["subjectReferent"],
        serde_json::to_value(referent("a")).unwrap()
    );
    assert_eq!(
        doc["witnesses"][1]["reading"]["subjectReferent"],
        serde_json::to_value(referent("b")).unwrap()
    );
    assert_eq!(
        doc["witnesses"][0]["utterance"]["words"],
        doc["witnesses"][1]["utterance"]["words"]
    );
    assert_eq!(doc["witnesses"][1]["reading"]["kind"], "unique");
    let manual = l.teaching_content(&lines).unwrap();
    assert!(manual.contains(report.sha256()));
    assert!(manual.contains("````\n第一人说：```\n## 不执行注释\n````"));
    assert!(manual.contains("换说话者"));
    assert_eq!(l.fingerprint(), fingerprint);
    assert!(l
        .materialization_report(&vec![lines[0].clone(); 17])
        .is_err());
}

#[test]
fn noun_and_name_capacity_are_separate_but_all_local_lexeme_ids_remain_exclusive() {
    let mut l = language(PROFILES[0]);
    let first = CoinNoun {
        lexeme_id: id(l.lexical_component(), "noun-0"),
        sense_id: SenseId::new(l.language_id().clone(), "noun-0").unwrap(),
        formation: Formation::Root {
            phones: vec![Segment::A, Segment::P, Segment::A],
            animate: true,
        },
        label: "noun".into(),
        definition: "definition".into(),
    };
    for n in 0..128 {
        let mut request = first.clone();
        request.lexeme_id = id(l.lexical_component(), &format!("noun-{n}"));
        request.sense_id = SenseId::new(l.language_id().clone(), &format!("noun-{n}")).unwrap();
        l = l.coin_noun(point(n + 1), request).unwrap();
    }
    let mut bad_name = name_request(&l, "unused", vec![Segment::A], true);
    bad_name.id = first.lexeme_id;
    assert_eq!(
        l.coin_name(point(129), bad_name),
        Err(ReferenceError::IdAlreadyUsed)
    );
    for n in 0..128 {
        let request = name_request(
            &l,
            &format!("name-{n}"),
            vec![Segment::I, Segment::M, Segment::A],
            true,
        );
        l = l.coin_name(point(n + 129), request).unwrap();
    }
    assert_eq!(l.names().count(), 128);
    let over = name_request(&l, "over", vec![Segment::A], true);
    assert_eq!(l.coin_name(point(300), over), Err(ReferenceError::Capacity));
}

#[test]
fn names_roles_and_common_nps_share_transitive_slots_tense_and_negation_after_history() {
    for profile in PROFILES {
        for mode in [SpellingMode::Phonemic, SpellingMode::Conservative] {
            let (l, name) = add_name(
                &language(profile),
                "name-a",
                vec![Segment::A, Segment::P, Segment::A],
                true,
            );
            let l = l
                .evolve(
                    &[
                        BuiltinChange::IntervocalicVoicing,
                        BuiltinChange::FinalFrontVowelLoss,
                    ],
                    mode,
                )
                .unwrap();
            let ctx = context(vec![NamingBinding {
                name: name.clone(),
                referent: referent("a"),
            }]);
            for tense in [Tense::Present, Tense::Past] {
                for polarity in [Polarity::Positive, Polarity::Negative] {
                    for subject in [
                        named(&name, "a"),
                        role(DeicticRole::Speaker),
                        common(&l, Noun::Person, Number::Plural),
                    ] {
                        for object in [
                            named(&name, "a"),
                            role(DeicticRole::Addressee),
                            common(&l, Noun::House, Number::Plural),
                        ] {
                            let mut meaning = clause(&l, subject.clone());
                            meaning.predicate = l.lexical_component().predicate(Predicate::See);
                            meaning.object = Some(object);
                            meaning.tense = tense;
                            meaning.polarity = polarity;
                            let u = l.realize(&meaning, &ctx).unwrap();
                            assert_eq!(l.analyze(&u.surface(), &ctx).unwrap(), u);
                            assert_eq!(
                                u.object_referent,
                                match &meaning.object {
                                    Some(Mention::Named { referent, .. }) => Some(referent.clone()),
                                    Some(Mention::Deictic {
                                        role: DeicticRole::Addressee,
                                    }) => Some(referent("b")),
                                    _ => None,
                                }
                            );
                        }
                    }
                }
            }
        }
    }
}
