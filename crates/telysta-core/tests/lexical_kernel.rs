//! ADR-017 pure kernel tests. Declared formation points are fixtures, not a
//! claim that finite v5 transactions or project provenance are implemented.
use sha2::{Digest, Sha256};
use telysta_core::{
    finite::{BranchId, HistoryHead, LanguageId},
    preview::{
        history::{BuiltinChange, Context, Effect, FeatureClass, SoundRule, SpellingMode},
        lexical::*,
        phonology::Segment,
        Meaning, Noun, NounPhrase, Number, Polarity, Predicate, PreviewLanguage, ProfileId,
        SpeechAct, Tense,
    },
};

const PROFILES: [ProfileId; 2] = [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1];
const MODES: [SpellingMode; 2] = [SpellingMode::Phonemic, SpellingMode::Conservative];
fn at(step: usize) -> FormationPoint {
    FormationPoint {
        head: HistoryHead::parse(format!("{step:064x}")).unwrap(),
        branch: BranchId::parse("main").unwrap(),
    }
}
fn language(profile: ProfileId) -> LexicalLanguage {
    LexicalLanguage::enable(
        LanguageId::new("lexical-kernel-test").unwrap(),
        PreviewLanguage::generate_for(profile, 42),
        at(0),
    )
    .unwrap()
}
fn request(l: &LexicalLanguage, key: &str, formation: Formation) -> CoinNoun {
    CoinNoun {
        lexeme_id: LexemeId::new(l.language_id().clone(), key).unwrap(),
        sense_id: SenseId::new(l.language_id().clone(), key).unwrap(),
        formation,
        label: format!("label {key}"),
        definition: format!("author definition {key}"),
    }
}
fn coin(
    l: &LexicalLanguage,
    key: &str,
    phones: Vec<Segment>,
    animate: bool,
) -> (LexicalLanguage, SenseRef) {
    let req = request(l, key, Formation::Root { phones, animate });
    let sense = SenseRef::Authored {
        id: req.sense_id.clone(),
    };
    (l.coin_noun(at(1), req).unwrap(), sense)
}
fn np(sense: SenseRef, number: Number) -> LexicalNounPhrase {
    LexicalNounPhrase {
        nominal: NominalExpr::Sense { sense },
        number,
    }
}
fn form(l: &LexicalLanguage, sense: &SenseRef, number: Number) -> Vec<LexicalWord> {
    l.nominal(&np(sense.clone(), number)).unwrap()
}
fn sound(words: &[LexicalWord]) -> String {
    words
        .iter()
        .map(LexicalWord::phonemic)
        .collect::<Vec<_>>()
        .join(" ")
}
fn spelling(words: &[LexicalWord]) -> String {
    words
        .iter()
        .map(|w| w.spelling.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}
fn meaning(
    l: &LexicalLanguage,
    subject: LexicalNounPhrase,
    predicate: Predicate,
    object: Option<LexicalNounPhrase>,
) -> LexicalMeaning {
    LexicalMeaning {
        subject,
        predicate: l.predicate(predicate),
        object,
        polarity: Polarity::Positive,
        tense: Tense::Present,
        speech_act: SpeechAct::Statement,
    }
}
fn additional(l: &LexicalLanguage, key: &str, owner: LexemeRef, animate: bool) -> AddNounSense {
    AddNounSense {
        id: SenseId::new(l.language_id().clone(), key).unwrap(),
        owner,
        label: "independent sense".into(),
        definition: "author declaration".into(),
        animate,
    }
}

#[test]
fn complete_birth_paradigms_evolve_without_rebuilding_plural_from_current_singular() {
    for profile in PROFILES {
        let (l, sense) = coin(
            &language(profile),
            "ati",
            vec![Segment::A, Segment::T, Segment::I],
            true,
        );
        let after = l
            .evolve(
                &[BuiltinChange::FinalFrontVowelLoss],
                SpellingMode::Phonemic,
            )
            .unwrap();
        assert_eq!(sound(&form(&after, &sense, Number::Singular)), "at");
        assert_eq!(
            sound(&form(&after, &sense, Number::Plural)),
            if profile == ProfileId::AgglutinativeV1 {
                "atim"
            } else {
                "at mu"
            }
        );
        let words = form(&after, &sense, Number::Singular);
        assert!(matches!(words[0].origin, WordOrigin::Dictionary { .. }));
        assert_eq!(words[0].traces.len(), 1);
        assert_eq!(words[0].traces[0].step, 0);
        assert_eq!(sound(&form(&l, &sense, Number::Singular)), "ati");
        let conservative = after.evolve(&[], SpellingMode::Conservative).unwrap();
        assert_eq!(
            spelling(&form(&conservative, &sense, Number::Singular)),
            "ati"
        );
        assert_eq!(sound(&form(&conservative, &sense, Number::Singular)), "at");
    }
}

#[test]
fn late_roots_skip_earlier_rules_and_absolute_traces_start_at_birth_prefix() {
    for profile in PROFILES {
        let l = language(profile)
            .evolve(
                &[BuiltinChange::IntervocalicVoicing],
                SpellingMode::Phonemic,
            )
            .unwrap();
        let (l, sense) = coin(
            &l,
            "late-apa",
            vec![Segment::A, Segment::P, Segment::A],
            true,
        );
        let words = form(&l, &sense, Number::Singular);
        assert_eq!(sound(&words), "apa");
        assert!(words[0].traces.is_empty());
        let l = l
            .evolve(
                &[BuiltinChange::IntervocalicVoicing],
                SpellingMode::Phonemic,
            )
            .unwrap();
        let words = form(&l, &sense, Number::Singular);
        assert_eq!(sound(&words), "aba");
        assert_eq!(words[0].traces[0].step, 1);
    }
}

#[test]
fn old_compound_and_fresh_expression_diverge_while_conservative_bases_agree() {
    for profile in PROFILES {
        let (l, material) = coin(
            &language(profile),
            "mati",
            vec![Segment::M, Segment::A, Segment::T, Segment::I],
            false,
        );
        let (l, head) = coin(&l, "pa", vec![Segment::P, Segment::A], true);
        let expression = NominalExpr::MadeOf {
            head: head.clone(),
            material: material.clone(),
        };
        let req = request(&l, "old-compound", Formation::MadeOf { head, material });
        let old_sense = SenseRef::Authored {
            id: req.sense_id.clone(),
        };
        let l = l
            .coin_noun(at(2), req)
            .unwrap()
            .evolve(
                &[BuiltinChange::FinalFrontVowelLoss],
                SpellingMode::Phonemic,
            )
            .unwrap();
        let fresh = l
            .nominal(&LexicalNounPhrase {
                nominal: expression,
                number: Number::Singular,
            })
            .unwrap();
        let old = form(&l, &old_sense, Number::Singular);
        assert_eq!(sound(&old), "matipa");
        assert_eq!(sound(&fresh), "matpa");
        assert_eq!(old[0].canonical_spelling, "matipa");
        assert_eq!(old[0].canonical_spelling, fresh[0].canonical_spelling);
        assert_ne!(old[0].origin, fresh[0].origin);
        assert_eq!(fresh[0].parts.len(), 3);
        assert!(fresh[0].traces.is_empty());
    }
}

#[test]
fn coining_spelling_base_does_not_depend_on_display_mode_or_replay_old_voicing() {
    for profile in PROFILES {
        let (l, material) = coin(&language(profile), "a", vec![Segment::A], false);
        let (l, head) = coin(&l, "pa", vec![Segment::P, Segment::A], true);
        let before = request(
            &l,
            "before",
            Formation::MadeOf {
                head: head.clone(),
                material: material.clone(),
            },
        );
        let old = SenseRef::Authored {
            id: before.sense_id.clone(),
        };
        let l = l.coin_noun(at(2), before).unwrap();
        let l = l
            .evolve(
                &[BuiltinChange::IntervocalicVoicing],
                SpellingMode::Phonemic,
            )
            .unwrap();
        assert_eq!(sound(&form(&l, &old, Number::Singular)), "aba");
        let req = request(&l, "after", Formation::MadeOf { head, material });
        let new = SenseRef::Authored {
            id: req.sense_id.clone(),
        };
        let from_phonemic = l.coin_noun(at(3), req.clone()).unwrap();
        let from_conservative = l
            .evolve(&[], SpellingMode::Conservative)
            .unwrap()
            .coin_noun(at(3), req)
            .unwrap();
        assert_eq!(sound(&form(&from_phonemic, &new, Number::Singular)), "apa");
        assert_eq!(
            form(&from_phonemic, &new, Number::Singular)[0].canonical_spelling,
            "apa"
        );
        assert_eq!(
            from_phonemic
                .evolve(&[], SpellingMode::Conservative)
                .unwrap(),
            from_conservative
        );
    }
}

#[test]
fn both_profiles_realize_and_independently_read_new_roots_compounds_and_nominalizations() {
    let mut cases = 0;
    for profile in PROFILES {
        for mode in MODES {
            let (l, person) = coin(&language(profile), "le", vec![Segment::L, Segment::E], true);
            let (l, material) = coin(&l, "ro", vec![Segment::R, Segment::O], false);
            let l = l
                .evolve(&[BuiltinChange::IntervocalicVoicing], mode)
                .unwrap();
            let compound = NominalExpr::MadeOf {
                head: person.clone(),
                material: material.clone(),
            };
            let subjects = std::iter::once(NominalExpr::Sense {
                sense: person.clone(),
            })
            .chain(std::iter::once(compound.clone()))
            .chain(Predicate::ALL.into_iter().map(|p| {
                NominalExpr::SubjectParticipantOf {
                    predicate: l.predicate(p),
                }
            }));
            let objects = [
                NominalExpr::Sense { sense: material },
                NominalExpr::Sense {
                    sense: l.noun(Noun::House),
                },
                compound,
            ];
            for subject in subjects {
                for sn in [Number::Singular, Number::Plural] {
                    for predicate in Predicate::ALL {
                        let targets = if predicate.is_transitive() {
                            objects
                                .iter()
                                .cloned()
                                .flat_map(|nominal| {
                                    [Number::Singular, Number::Plural].map(move |number| {
                                        Some(LexicalNounPhrase {
                                            nominal: nominal.clone(),
                                            number,
                                        })
                                    })
                                })
                                .collect()
                        } else {
                            vec![None]
                        };
                        for object in targets {
                            for tense in [Tense::Present, Tense::Past] {
                                for polarity in [Polarity::Positive, Polarity::Negative] {
                                    let mut m = meaning(
                                        &l,
                                        LexicalNounPhrase {
                                            nominal: subject.clone(),
                                            number: sn,
                                        },
                                        predicate,
                                        object.clone(),
                                    );
                                    m.tense = tense;
                                    m.polarity = polarity;
                                    let output = l.realize(&m).unwrap();
                                    let parsed = l.analyze(&output.surface()).unwrap_or_else(|e| {
                                        panic!(
                                            "{profile:?}/{mode:?}: {} {m:?} => {e:?}",
                                            output.surface()
                                        )
                                    });
                                    assert_eq!(parsed.meaning, m);
                                    assert_eq!(parsed, output);
                                    assert!(output.words.len() <= 7);
                                    cases += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(cases, 2688);
}

#[test]
fn every_unlisted_builtin_compound_pair_is_productive_and_preserves_two_ordered_occurrences() {
    for profile in PROFILES {
        let l = language(profile);
        let before = l.clone();
        for material in Noun::ALL {
            for head in Noun::ALL {
                let expr = NominalExpr::MadeOf {
                    head: l.noun(head),
                    material: l.noun(material),
                };
                assert_eq!(l.animate(&expr).unwrap(), head.is_animate());
                let parts = l
                    .nominal(&LexicalNounPhrase {
                        nominal: expr.clone(),
                        number: Number::Singular,
                    })
                    .unwrap();
                assert_eq!(parts[0].parts.len(), 3);
                assert!(matches!(
                    parts[0].parts[0].contribution,
                    Contribution::Source {
                        role: SourceRole::Material,
                        ..
                    }
                ));
                assert!(matches!(
                    parts[0].parts[1].contribution,
                    Contribution::Source {
                        role: SourceRole::Head,
                        ..
                    }
                ));
                assert!(parts[0].parts[2].phones.is_empty());
                let m = meaning(
                    &l,
                    np(l.noun(Noun::Person), Number::Singular),
                    Predicate::Carry,
                    Some(LexicalNounPhrase {
                        nominal: expr,
                        number: Number::Plural,
                    }),
                );
                let surface = l.realize(&m).unwrap().surface();
                assert_eq!(l.analyze(&surface).unwrap().meaning, m);
            }
        }
        assert_eq!(l, before);
    }
}

#[test]
fn adding_senses_keeps_owner_forms_and_makes_actual_relation_ambiguous() {
    for profile in PROFILES {
        let l = language(profile);
        let m = meaning(
            &l,
            np(l.noun(Noun::Person), Number::Singular),
            Predicate::Sleep,
            None,
        );
        let surface = l.realize(&m).unwrap().surface();
        assert_eq!(l.analyze(&surface).unwrap().meaning, m);
        let extra = additional(&l, "person-extra", l.noun_owner(Noun::Person), true);
        let extra_ref = SenseRef::Authored {
            id: extra.id.clone(),
        };
        let l = l.add_noun_sense(at(1), extra).unwrap();
        assert_eq!(
            form(&l, &extra_ref, Number::Singular),
            form(&l, &l.noun(Noun::Person), Number::Singular)
        );
        assert_eq!(l.analyze(&surface), Err(LexicalError::AmbiguousSurface));
        assert_eq!(
            l.independent_reading(&surface),
            IndependentReading::Ambiguous
        );
        let extra = additional(&l, "person-inanimate", l.noun_owner(Noun::Person), false);
        let l = l.add_noun_sense(at(2), extra).unwrap();
        assert_eq!(l.analyze(&surface), Err(LexicalError::AmbiguousSurface));
    }
}

#[test]
fn coining_a_productive_expression_does_not_collapse_structured_and_dictionary_readings() {
    for profile in PROFILES {
        let l = language(profile);
        let expr = NominalExpr::MadeOf {
            head: l.noun(Noun::Person),
            material: l.noun(Noun::Stone),
        };
        let req = request(
            &l,
            "lexicalized",
            Formation::MadeOf {
                head: l.noun(Noun::Person),
                material: l.noun(Noun::Stone),
            },
        );
        let l = l.coin_noun(at(1), req).unwrap();
        let m = meaning(
            &l,
            LexicalNounPhrase {
                nominal: expr,
                number: Number::Singular,
            },
            Predicate::Sleep,
            None,
        );
        assert_eq!(
            l.analyze(&l.realize(&m).unwrap().surface()),
            Err(LexicalError::AmbiguousSurface)
        );
    }
}

#[test]
fn same_spelling_roots_remain_distinct_and_selection_filters_before_ambiguity() {
    for profile in PROFILES {
        let (l, s1) = coin(
            &language(profile),
            "first",
            vec![Segment::L, Segment::A],
            true,
        );
        let (l, s2) = coin(&l, "second", vec![Segment::L, Segment::A], false);
        assert_ne!(s1, s2);
        let m = meaning(&l, np(s1, Number::Singular), Predicate::Sleep, None);
        assert_eq!(
            l.analyze(&l.realize(&m).unwrap().surface())
                .unwrap()
                .meaning,
            m
        );
        let object = meaning(
            &l,
            np(l.noun(Noun::Person), Number::Singular),
            Predicate::Carry,
            Some(np(s2, Number::Singular)),
        );
        assert_eq!(
            l.analyze(&l.realize(&object).unwrap().surface()),
            Err(LexicalError::AmbiguousSurface)
        );
    }
}

#[test]
fn owner_depth_is_not_reset_by_an_additional_atomic_sense() {
    let (mut l, mut source) = coin(
        &language(PROFILES[0]),
        "depth1",
        vec![Segment::L, Segment::E],
        true,
    );
    for depth in 2..=8 {
        let key = format!("depth{depth}");
        let req = request(
            &l,
            &key,
            Formation::MadeOf {
                head: source,
                material: l.noun(Noun::Stone),
            },
        );
        source = SenseRef::Authored {
            id: req.sense_id.clone(),
        };
        l = l.coin_noun(at(depth), req).unwrap();
    }
    let SenseRef::Authored { id } = &source else {
        panic!()
    };
    let owner = l.senses().find(|s| &s.id == id).unwrap().owner.clone();
    let extra = additional(&l, "depth8-extra", owner, true);
    let extra_ref = SenseRef::Authored {
        id: extra.id.clone(),
    };
    l = l.add_noun_sense(at(9), extra).unwrap();
    let req = request(
        &l,
        "depth9",
        Formation::MadeOf {
            head: extra_ref,
            material: l.noun(Noun::Stone),
        },
    );
    let before = l.clone();
    assert_eq!(l.coin_noun(at(10), req), Err(LexicalError::FormationDepth));
    assert_eq!(l, before);
}

#[test]
fn invalid_or_missing_references_and_forward_cycles_are_rejected_without_mutation() {
    let l = language(PROFILES[0]);
    let before = l.clone();
    let foreign = LexicalLanguage::enable(
        LanguageId::new("foreign").unwrap(),
        PreviewLanguage::generate_for(PROFILES[0], 42),
        at(0),
    )
    .unwrap();
    assert_eq!(
        l.animate(&NominalExpr::Sense {
            sense: foreign.noun(Noun::Person)
        }),
        Err(LexicalError::ForeignReference)
    );
    let wrong_profile = language(PROFILES[1]).noun(Noun::Person);
    assert_eq!(
        l.animate(&NominalExpr::Sense {
            sense: wrong_profile
        }),
        Err(LexicalError::ForeignReference)
    );
    let pred = l.predicate(Predicate::Sleep).0;
    assert_eq!(
        l.animate(&NominalExpr::Sense {
            sense: SenseRef::Builtin { id: pred }
        }),
        Err(LexicalError::NounRequired)
    );
    let LexemeRef::Builtin { id: noun } = l.noun_owner(Noun::Person) else {
        panic!()
    };
    assert_eq!(
        l.animate(&NominalExpr::SubjectParticipantOf {
            predicate: PredicateRef(noun)
        }),
        Err(LexicalError::PredicateRequired)
    );
    let mut req = request(
        &l,
        "forward",
        Formation::Root {
            phones: vec![Segment::A],
            animate: true,
        },
    );
    let missing = SenseRef::Authored {
        id: req.sense_id.clone(),
    };
    req.formation = Formation::MadeOf {
        head: missing.clone(),
        material: l.noun(Noun::Stone),
    };
    assert_eq!(
        l.coin_noun(at(1), req),
        Err(LexicalError::SenseUnavailableAtHead(missing))
    );
    let missing_owner = LexemeRef::Authored {
        id: LexemeId::new(l.language_id().clone(), "unavailable").unwrap(),
    };
    assert_eq!(
        l.add_noun_sense(
            at(1),
            additional(&l, "bad-owner", missing_owner.clone(), true)
        ),
        Err(LexicalError::LexemeUnavailableAtHead(missing_owner))
    );
    assert_eq!(l, before);
}

#[test]
fn typed_wire_rejects_unknown_fields_wrong_id_kinds_and_domain_external_sounds() {
    let l = language(PROFILES[0]);
    let req = request(
        &l,
        "wire",
        Formation::Root {
            phones: vec![Segment::L, Segment::O],
            animate: true,
        },
    );
    let value = serde_json::to_value(&req).unwrap();
    assert_eq!(
        serde_json::from_value::<CoinNoun>(value.clone()).unwrap(),
        req
    );
    let mut unknown = value.clone();
    unknown["cachedBirth"] = serde_json::json!([]);
    assert!(serde_json::from_value::<CoinNoun>(unknown).is_err());
    let mut wrong_kind = value.clone();
    wrong_kind["senseId"]["id"] = wrong_kind["lexemeId"]["id"].clone();
    assert!(serde_json::from_value::<CoinNoun>(wrong_kind).is_err());
    let mut extra_sound = value;
    extra_sound["formation"]["phones"] = serde_json::json!(["X"]);
    assert!(serde_json::from_value::<CoinNoun>(extra_sound).is_err());
    assert!(LexemeId::new(l.language_id().clone(), "not a stable key").is_err());
    assert_ne!(req.lexeme_id.entity_id(), req.sense_id.entity_id());
}

#[test]
fn local_capacity_and_duplicate_reservations_are_atomic_and_do_not_reuse_ids() {
    let mut l = language(PROFILES[0]);
    let first = request(
        &l,
        "reserve0",
        Formation::Root {
            phones: vec![Segment::L, Segment::A],
            animate: false,
        },
    );
    l = l.coin_noun(at(1), first.clone()).unwrap();
    assert_eq!(l.coin_noun(at(2), first), Err(LexicalError::IdAlreadyUsed));
    for n in 1..128 {
        let req = request(
            &l,
            &format!("reserve{n}"),
            Formation::Root {
                phones: vec![Segment::L, Segment::A],
                animate: false,
            },
        );
        l = l.coin_noun(at(n), req).unwrap();
    }
    let before = l.clone();
    assert_eq!(
        l.coin_noun(
            at(129),
            request(
                &l,
                "overflow",
                Formation::Root {
                    phones: vec![Segment::A],
                    animate: false
                }
            )
        ),
        Err(LexicalError::Capacity)
    );
    assert_eq!(
        l.add_noun_sense(
            at(129),
            additional(&l, "overflow-sense", l.noun_owner(Noun::House), false)
        ),
        Err(LexicalError::Capacity)
    );
    assert_eq!(l, before);
    // The worst collision set still respects the advertised default inverse budget.
    let m = meaning(
        &l,
        np(l.noun(Noun::Person), Number::Singular),
        Predicate::Carry,
        Some(np(l.noun(Noun::House), Number::Singular)),
    );
    assert_eq!(
        l.analyze(&l.realize(&m).unwrap().surface())
            .unwrap()
            .meaning,
        m
    );
    let same = SenseRef::Authored {
        id: SenseId::new(l.language_id().clone(), "reserve0").unwrap(),
    };
    let m = meaning(
        &l,
        np(l.noun(Noun::Person), Number::Singular),
        Predicate::Carry,
        Some(LexicalNounPhrase {
            nominal: NominalExpr::MadeOf {
                head: same.clone(),
                material: same,
            },
            number: Number::Singular,
        }),
    );
    let surface = l.realize(&m).unwrap().surface();
    assert_eq!(l.analyze(&surface), Err(LexicalError::AmbiguousSurface));
    assert_eq!(
        l.analyze_with_budget(&surface, 1000),
        Err(LexicalError::AnalysisBudgetExhausted)
    );
}

#[test]
fn invalid_complete_forms_length_metadata_and_unsupported_history_fail_explicitly() {
    let l = language(PROFILES[0]);
    let before = l.clone();
    for phones in [vec![], vec![Segment::L], vec![Segment::A; 33]] {
        assert!(l
            .coin_noun(
                at(1),
                request(
                    &l,
                    "bad",
                    Formation::Root {
                        phones,
                        animate: true
                    }
                )
            )
            .is_err());
    }
    let mut req = request(
        &l,
        "bad-meta",
        Formation::Root {
            phones: vec![Segment::A],
            animate: true,
        },
    );
    req.label = "x".repeat(257);
    assert!(l.coin_noun(at(1), req.clone()).is_err());
    req.label = "  ".into();
    assert!(l.coin_noun(at(1), req.clone()).is_err());
    req.label = "valid".into();
    req.definition = "x".repeat(2049);
    assert!(l.coin_noun(at(1), req).is_err());
    let (vowel_l, _) = coin(&l, "vowelless-after-loss", vec![Segment::I], true);
    let vowel_before = vowel_l.clone();
    assert!(vowel_l
        .evolve(
            &[BuiltinChange::FinalFrontVowelLoss],
            SpellingMode::Phonemic
        )
        .is_err());
    assert_eq!(vowel_l, vowel_before);
    let custom = SoundRule::new(
        "custom-voicing",
        FeatureClass::VoicelessStop,
        Context::Vowel,
        Context::Vowel,
        Effect::VoiceStop,
        "test",
    )
    .unwrap();
    let base = PreviewLanguage::generate_for(PROFILES[0], 42)
        .evolve(&[custom], SpellingMode::Phonemic)
        .unwrap();
    assert_eq!(
        LexicalLanguage::enable(l.language_id().clone(), base, at(1)),
        Err(LexicalError::UnsupportedHistory)
    );
    assert_eq!(l, before);
}

#[test]
fn queries_are_pure_snapshot_bound_and_budget_failures_never_return_a_partial_reading() {
    for profile in PROFILES {
        let l = language(profile);
        let before = l.clone();
        let m = meaning(
            &l,
            np(l.noun(Noun::Person), Number::Singular),
            Predicate::Sleep,
            None,
        );
        let output = l.realize(&m).unwrap();
        assert_eq!(
            l.analyze_with_budget(&output.surface(), 0),
            Err(LexicalError::AnalysisBudgetExhausted)
        );
        assert_eq!(
            l.analyze(&"a".repeat(2049)),
            Err(LexicalError::InputTooLong)
        );
        assert_eq!(
            l.analyze("a b c d e f g h"),
            Err(LexicalError::MalformedSentence)
        );
        l.materialization_report(std::slice::from_ref(&m)).unwrap();
        l.manual(&[m]).unwrap();
        assert_eq!(l, before);
        assert_eq!(output.snapshot, l.fingerprint());
        let changed = l
            .add_noun_sense(
                at(2),
                additional(&l, "new", l.noun_owner(Noun::Stone), false),
            )
            .unwrap();
        assert_ne!(changed.fingerprint(), l.fingerprint());
        assert_ne!(
            changed.materialization_report(&[]).unwrap().sha256(),
            l.materialization_report(&[]).unwrap().sha256()
        );
    }
}

#[test]
fn tutorial_and_report_include_all_senses_full_forms_actual_readings_and_safe_metadata() {
    for profile in PROFILES {
        let l = language(profile);
        let mut req = request(
            &l,
            "tutorial",
            Formation::Root {
                phones: vec![Segment::L, Segment::E],
                animate: true,
            },
        );
        req.label = "```\n# not a heading\n```\n<script>".into();
        req.definition = "four ticks ```` and [unsafe](javascript:bad)".into();
        let s = SenseRef::Authored {
            id: req.sense_id.clone(),
        };
        let l = l.coin_noun(at(1), req).unwrap();
        let m = meaning(
            &l,
            np(s, Number::Plural),
            Predicate::Carry,
            Some(np(l.noun(Noun::Boat), Number::Plural)),
        );
        let report = l.materialization_report(std::slice::from_ref(&m)).unwrap();
        assert_eq!(
            report.sha256(),
            format!("{:x}", Sha256::digest(report.json().as_bytes()))
        );
        let v: serde_json::Value = serde_json::from_str(report.json()).unwrap();
        assert_eq!(v["schemaVersion"], REPORT_SCHEMA);
        assert_eq!(v["segmentDefinitions"].as_array().unwrap().len(), 16);
        assert_eq!(v["paradigms"].as_array().unwrap().len(), 17);
        assert_eq!(v["senses"].as_array().unwrap().len(), 1);
        assert_eq!(v["witnesses"][0]["reading"]["kind"], "unique");
        assert_eq!(
            v["entries"][0]["birth"]["at"],
            serde_json::to_value(at(1)).unwrap()
        );
        let manual = l.manual(std::slice::from_ref(&m)).unwrap();
        assert!(manual.contains(l.fingerprint()));
        assert!(manual.contains(report.sha256()));
        assert!(manual.contains("````\n```\n# not a heading"));
        assert!(manual.contains("`````\nfour ticks ````"));
        assert!(manual.contains("材料关系配方"));
        assert!(manual.contains("主语参与者配方"));
        assert!(manual.contains(&l.realize(&m).unwrap().surface()));
        assert!(manual.contains(&l.realize(&m).unwrap().segmentation()));
        assert!(manual.contains("实际独立读法"));
    }
}

#[test]
fn explicit_bootstrap_adaptation_uses_the_expanded_inverse_relation() {
    for profile in PROFILES {
        let l = language(profile);
        let old = Meaning {
            subject: NounPhrase {
                noun: Noun::Person,
                number: Number::Plural,
            },
            predicate: Predicate::See,
            object: Some(NounPhrase {
                noun: Noun::House,
                number: Number::Singular,
            }),
            polarity: Polarity::Negative,
            tense: Tense::Past,
            speech_act: SpeechAct::Statement,
        };
        let adapted = l.adapt_meaning(&old);
        let actual = l.realize(&adapted).unwrap();
        assert_eq!(
            actual.surface(),
            PreviewLanguage::generate_for(profile, 42)
                .realize(&old)
                .unwrap()
                .surface()
        );
        let l = l
            .add_noun_sense(
                at(1),
                additional(&l, "new-house-meaning", l.noun_owner(Noun::House), false),
            )
            .unwrap();
        assert_eq!(
            l.analyze(&actual.surface()),
            Err(LexicalError::AmbiguousSurface)
        );
        assert!(l.materialization_report(&[adapted]).is_ok());
    }
}

#[test]
fn long_conservative_productive_sentence_returns_gap_instead_of_unreadable_success() {
    for profile in PROFILES {
        let mut phones = vec![Segment::A];
        phones.extend([Segment::I; 8]);
        let (l, mut source) = coin(&language(profile), "long-base", phones, true);
        let mut l = l
            .evolve(
                &[BuiltinChange::FinalFrontVowelLoss; 8],
                SpellingMode::Conservative,
            )
            .unwrap();
        for depth in 2..=8 {
            let req = request(
                &l,
                &format!("double{depth}"),
                Formation::MadeOf {
                    head: source.clone(),
                    material: source,
                },
            );
            source = SenseRef::Authored {
                id: req.sense_id.clone(),
            };
            l = l.coin_noun(at(depth), req).unwrap();
        }
        let subject = LexicalNounPhrase {
            nominal: NominalExpr::MadeOf {
                head: source.clone(),
                material: source,
            },
            number: Number::Singular,
        };
        let m = meaning(&l, subject.clone(), Predicate::Sleep, None);
        let words = l.nominal(&subject).unwrap();
        assert_eq!(words[0].phones().len(), 256);
        assert_eq!(words[0].spelling.len(), 2304);
        assert_eq!(l.realize(&m), Err(LexicalError::InputTooLong));
    }
}

#[test]
fn tutorial_projects_bound_plural_in_complete_word_domain_after_final_i_loss() {
    for profile in PROFILES {
        for mode in MODES {
            let l = language(profile)
                .evolve(&[BuiltinChange::FinalFrontVowelLoss], mode)
                .unwrap();
            let manual = l.manual(&[]).unwrap();
            assert!(manual.contains("复数 PL 贡献"));
            assert!(manual.contains(if profile == ProfileId::AgglutinativeV1 {
                "音位 /m/"
            } else {
                "音位 /mu/"
            }));
        }
    }
}
