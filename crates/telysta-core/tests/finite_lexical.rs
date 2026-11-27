//! Formal ADR-017 replay, context and global identity invariants.
use serde_json::{json, Value};
use telysta_core::{
    execution_identity::{OperationId, ProjectId, RunId},
    finite::*,
    preview::{
        history::{BuiltinChange, SpellingMode},
        lexical::*,
        phonology::Segment,
        sound_design::{RootShape, SoundDesign},
        Noun, Number, Polarity, Predicate, ProfileId, SpeechAct, Tense,
    },
};
const PROFILES: [ProfileId; 2] = [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1];
fn authority() -> FiniteAuthorityHash {
    FiniteAuthorityHash::parse("a".repeat(64)).unwrap()
}
fn root(profile: ProfileId, configured: bool) -> (FiniteProject, FiniteRequest) {
    let spec = if configured {
        RootSpec::configured(
            profile,
            42,
            "lexical test",
            SpellingMode::Phonemic,
            SoundDesign::all_sounds([(RootShape::Cvcv, 1)]),
        )
        .unwrap()
    } else {
        RootSpec::for_profile(profile, 42, "lexical test", SpellingMode::Phonemic).unwrap()
    };
    let r = FiniteRequest::new(
        ProjectId::new("lexical-save").unwrap(),
        LanguageId::new("lexical-save").unwrap(),
        "root",
        OperationId::new("root").unwrap(),
        RunId::new("root").unwrap(),
        None,
        None,
        "root",
        FiniteCommand::Language {
            action: LanguageAction::CreateRoot { spec },
            sample_changes: vec![sample(
                "original",
                SampleInput::SurfaceText {
                    text: "telysta".into(),
                },
                SourceBinding::BindToResult,
            )],
        },
    )
    .unwrap();
    (
        FiniteTransaction::create(r.clone()).unwrap().into_project(),
        r,
    )
}
fn request(p: &FiniteProject, key: &str, command: FiniteCommand) -> FiniteRequest {
    FiniteRequest::lexical_request(
        p,
        authority(),
        key,
        OperationId::new(key).unwrap(),
        RunId::new(key).unwrap(),
        "作者决定",
        command,
    )
    .unwrap()
}
fn apply(p: &FiniteProject, key: &str, command: FiniteCommand) -> FiniteProject {
    FiniteTransaction::apply(p, request(p, key, command))
        .unwrap()
        .into_project()
}
fn action(action: LanguageAction) -> FiniteCommand {
    FiniteCommand::Language {
        action,
        sample_changes: vec![],
    }
}
fn enable(p: &FiniteProject, key: &str) -> FiniteProject {
    apply(
        p,
        key,
        action(LanguageAction::EnableLexicon {
            spec: LexicalContract::current(),
        }),
    )
}
fn coin_request(p: &FiniteProject, key: &str, phones: Vec<Segment>) -> CoinNoun {
    CoinNoun {
        lexeme_id: LexemeId::new(p.language_id().clone(), key).unwrap(),
        sense_id: SenseId::new(p.language_id().clone(), key).unwrap(),
        formation: Formation::Root {
            phones,
            animate: true,
        },
        label: key.into(),
        definition: format!("作者释义 {key}"),
    }
}
fn sense(p: &FiniteProject, key: &str) -> SenseRef {
    SenseRef::Authored {
        id: SenseId::new(p.language_id().clone(), key).unwrap(),
    }
}
fn phrase(sense: SenseRef) -> LexicalNounPhrase {
    LexicalNounPhrase {
        nominal: NominalExpr::Sense { sense },
        number: Number::Singular,
    }
}
fn meaning(p: &FiniteProject, key: &str) -> LexicalMeaning {
    LexicalMeaning {
        subject: phrase(sense(p, key)),
        predicate: p.lexical_component().unwrap().predicate(Predicate::Sleep),
        object: None,
        polarity: Polarity::Negative,
        tense: Tense::Past,
        speech_act: SpeechAct::Statement,
    }
}
fn sample(id: &str, input: SampleInput, source: SourceBinding) -> SampleChange {
    SampleChange::Add {
        id: id.into(),
        input,
        annotation: "作者注释".into(),
        source,
    }
}
fn fork(p: &FiniteProject, key: &str, id: &str, head: &HistoryHead) -> FiniteProject {
    apply(
        p,
        key,
        FiniteCommand::ForkBranch {
            branch_id: BranchId::parse(id).unwrap(),
            label: id.into(),
            source_branch: BranchId::main(),
            source_head: head.clone(),
        },
    )
}
fn replay(p: &FiniteProject) {
    let loaded = FiniteProject::load_objects(&p.objects()).unwrap();
    assert_eq!(loaded.objects(), p.objects());
    assert_eq!(
        loaded.current_samples().unwrap(),
        p.current_samples().unwrap()
    );
}

#[test]
fn explicit_enable_and_coin_replay_real_parent_branch_contract_and_complete_forms() {
    for profile in PROFILES {
        for configured in [false, true] {
            let (base, old_request) = root(profile, configured);
            let dep = base.objects().dependencies;
            let old_sample = base.samples()[0].clone();
            let enabled = enable(&base, "enable");
            assert!(enabled.has_lexical_history());
            assert!(!enabled.has_canon_history());
            assert!(!enabled.is_branched());
            assert_eq!(enabled.command_schema(), COMMAND_SCHEMA_V5);
            assert_eq!(enabled.objects().dependencies, dep);
            assert_eq!(enabled.samples()[0], old_sample);
            assert_eq!(
                enabled.revisions()[..base.revisions().len()],
                *base.revisions()
            );
            let req = coin_request(&enabled, "ati", vec![Segment::A, Segment::T, Segment::I]);
            let coined = apply(
                &enabled,
                "coin",
                action(LanguageAction::CoinNoun { request: req }),
            );
            let evolved = apply(
                &coined,
                "loss",
                action(LanguageAction::AppendSoundChanges {
                    changes: vec![BuiltinChange::FinalFrontVowelLoss],
                }),
            );
            let lexical = evolved.lexical_component().unwrap();
            let sg = lexical.nominal(&phrase(sense(&evolved, "ati"))).unwrap();
            assert_eq!(sg[0].phonemic(), "at");
            let WordOrigin::Dictionary { birth, .. } = &sg[0].origin else {
                panic!()
            };
            assert_eq!(birth.at.head, *enabled.head());
            assert_eq!(birth.at.branch, BranchId::main());
            assert!(birth.rule_prefix.is_empty());
            let pl = lexical
                .nominal(&LexicalNounPhrase {
                    nominal: NominalExpr::Sense {
                        sense: sense(&evolved, "ati"),
                    },
                    number: Number::Plural,
                })
                .unwrap();
            assert_eq!(
                pl.iter()
                    .map(LexicalWord::phonemic)
                    .collect::<Vec<_>>()
                    .join(" "),
                if profile == ProfileId::AgglutinativeV1 {
                    "atim"
                } else {
                    "at mu"
                }
            );
            let docs = evolved.objects();
            for (doc, version) in [
                (&docs.history, HISTORY_SCHEMA_V4),
                (&docs.ledger, LEDGER_SCHEMA_V5),
                (&docs.samples, SAMPLES_SCHEMA_V3),
                (&docs.proof, PROOF_SCHEMA_V4),
            ] {
                assert_eq!(
                    serde_json::from_slice::<Value>(doc.bytes()).unwrap()["schemaVersion"],
                    version
                );
            }
            let proof: Value = serde_json::from_slice(docs.proof.bytes()).unwrap();
            let mat: Value =
                serde_json::from_str(proof["materialization"].as_str().unwrap()).unwrap();
            assert_eq!(
                mat["lexicalContract"],
                serde_json::to_value(LexicalContract::current()).unwrap()
            );
            let retry = FiniteTransaction::apply(&evolved, old_request).unwrap();
            assert!(retry.is_replay());
            assert_eq!(retry.project().objects(), docs);
            replay(&evolved);
        }
    }
}

#[test]
fn legacy_branch_remains_unactivated_and_missing_senses_are_projection_gaps_not_corruption() {
    for profile in PROFILES {
        let (base, _) = root(profile, false);
        let root_head = base.head().clone();
        let root_state = base.state_hash().clone();
        let enabled = enable(&base, "enable");
        let req = coin_request(&enabled, "new", vec![Segment::L, Segment::E]);
        let coined = apply(
            &enabled,
            "coin",
            action(LanguageAction::CoinNoun { request: req }),
        );
        let m = meaning(&coined, "new");
        let saved = apply(
            &coined,
            "samples",
            FiniteCommand::Workspace {
                sample_changes: vec![sample(
                    "lexical",
                    SampleInput::LexicalMeaningRequest {
                        meaning: Box::new(m.clone()),
                    },
                    SourceBinding::BindToResult,
                )],
            },
        );
        let confirmed = apply(
            &saved,
            "confirm",
            FiniteCommand::CanonConfirm {
                id: CanonId::parse("sense").unwrap(),
                sample_id: "original".into(),
                expected_source_hash: canon_source_hash(&saved.samples()[0]),
                binding: CanonBinding::Sense {
                    id: sense(&saved, "new"),
                },
            },
        );
        let branch = fork(&confirmed, "fork-old", "old", &root_head);
        assert!(branch.has_lexical_history());
        assert!(branch.lexical_component().is_none());
        assert_eq!(branch.state_hash(), &root_state);
        assert_eq!(
            branch.current_samples().unwrap()[1].evaluation,
            SampleEvaluation::Gap {
                code: SampleGap::LexicalLayerNotEnabled
            }
        );
        assert_eq!(branch.canon().unwrap().active().len(), 1);
        replay(&branch);
        let other = enable(&branch, "enable-old");
        assert_eq!(
            other.current_samples().unwrap()[1].evaluation,
            SampleEvaluation::Gap {
                code: SampleGap::SenseUnavailableAtHead
            }
        );
        assert_eq!(other.samples(), confirmed.samples());
        replay(&other);
        assert_eq!(
            serde_json::from_slice::<Value>(branch.objects().proof.bytes()).unwrap()
                ["schemaVersion"],
            if profile == ProfileId::AgglutinativeV1 {
                PROOF_SCHEMA
            } else {
                PROOF_SCHEMA_V2
            }
        );
    }
}

#[test]
fn project_global_ids_remain_reserved_across_branches_and_sibling_refs_cannot_be_adopted() {
    let (base, _) = root(PROFILES[0], false);
    let enabled = enable(&base, "enable");
    let shared = enabled.head().clone();
    let req = coin_request(&enabled, "unique", vec![Segment::L, Segment::E]);
    let a = apply(
        &enabled,
        "coin",
        action(LanguageAction::CoinNoun {
            request: req.clone(),
        }),
    );
    let b = fork(&a, "fork", "other", &shared);
    assert_eq!(
        FiniteTransaction::apply(
            &b,
            request(
                &b,
                "reuse",
                action(LanguageAction::CoinNoun { request: req })
            )
        )
        .unwrap_err(),
        FiniteError::Lexical(LexicalError::IdAlreadyUsed)
    );
    let unknown = CoinNoun {
        formation: Formation::MadeOf {
            head: sense(&b, "unique"),
            material: b.lexical_component().unwrap().noun(Noun::Stone),
        },
        ..coin_request(&b, "borrow-sibling", vec![Segment::A])
    };
    assert!(matches!(
        FiniteTransaction::apply(
            &b,
            request(
                &b,
                "foreign-source",
                action(LanguageAction::CoinNoun { request: unknown })
            )
        ),
        Err(FiniteError::Lexical(LexicalError::SenseUnavailableAtHead(
            _
        )))
    ));
    replay(&b);
}

#[test]
fn source_head_uses_its_own_contract_and_full_relation_without_rewriting_old_evidence() {
    let (base, _) = root(PROFILES[0], false);
    let old = base.samples()[0].clone();
    let enabled = enable(&base, "enable");
    let lexical = enabled.lexical_component().unwrap();
    let base_surface = lexical
        .realize(&LexicalMeaning {
            subject: phrase(lexical.noun(Noun::Person)),
            predicate: lexical.predicate(Predicate::Sleep),
            object: None,
            polarity: Polarity::Positive,
            tense: Tense::Present,
            speech_act: SpeechAct::Statement,
        })
        .unwrap()
        .surface();
    let source = apply(
        &enabled,
        "source",
        FiniteCommand::Workspace {
            sample_changes: vec![
                sample(
                    "text",
                    SampleInput::SurfaceText { text: base_surface },
                    SourceBinding::BindToResult,
                ),
                sample(
                    "old-again",
                    SampleInput::SurfaceText {
                        text: "telysta".into(),
                    },
                    SourceBinding::Existing {
                        head: base.head().clone(),
                    },
                ),
            ],
        },
    );
    assert_eq!(source.samples()[0], old);
    assert!(source.samples()[2].source_lexical_contract.is_none());
    assert_eq!(
        source.samples()[1].source_lexical_contract,
        Some(LexicalContract::current())
    );
    let add = AddNounSense {
        id: SenseId::new(source.language_id().clone(), "polysemy").unwrap(),
        owner: source.lexical_component().unwrap().noun_owner(Noun::Person),
        label: "another person sense".into(),
        definition: "作者声明".into(),
        animate: true,
    };
    let changed = apply(
        &source,
        "add",
        action(LanguageAction::AddNounSense { request: add }),
    );
    assert_eq!(changed.samples(), source.samples());
    assert_eq!(
        changed.current_samples().unwrap()[1].evaluation,
        SampleEvaluation::Gap {
            code: SampleGap::AmbiguousSurface
        }
    );
    assert_eq!(
        changed.samples()[1].source_dependencies,
        *base.objects().dependencies.hash()
    );
    replay(&changed);
}

#[test]
fn closed_commands_versions_and_contracts_cannot_implicitly_activate_or_downgrade() {
    let (base, _) = root(PROFILES[0], false);
    let direct = request(
        &base,
        "coin-before",
        action(LanguageAction::CoinNoun {
            request: coin_request(&base, "invalid", vec![Segment::A]),
        }),
    );
    assert!(FiniteTransaction::apply(&base, direct).is_err());
    let mut enable_request = request(
        &base,
        "enable",
        action(LanguageAction::EnableLexicon {
            spec: LexicalContract::current(),
        }),
    );
    let original = serde_json::to_value(&enable_request).unwrap();
    for version in [
        COMMAND_SCHEMA,
        COMMAND_SCHEMA_V2,
        COMMAND_SCHEMA_V3,
        COMMAND_SCHEMA_V4,
    ] {
        enable_request.command_schema = version.into();
        assert!(enable_request.validate().is_err());
    }
    let mut altered = original.clone();
    altered["command"]["action"]["spec"]["maxDepth"] = json!(9);
    let altered: FiniteRequest = serde_json::from_value(altered).unwrap();
    assert!(FiniteTransaction::apply(&base, altered).is_err());
    let mut cached = original;
    cached["command"]["action"]["birthCache"] = json!([]);
    assert!(serde_json::from_value::<FiniteRequest>(cached).is_err());
    let enabled = enable(&base, "enable");
    assert!(FiniteTransaction::apply(
        &enabled,
        request(
            &enabled,
            "again",
            action(LanguageAction::EnableLexicon {
                spec: LexicalContract::current()
            })
        )
    )
    .is_err());
    let mut downgraded = request(
        &enabled,
        "new-write",
        action(LanguageAction::SetSpelling {
            spelling: SpellingMode::Conservative,
        }),
    );
    downgraded.command_schema = COMMAND_SCHEMA_V3.into();
    assert!(FiniteTransaction::apply(&enabled, downgraded).is_err());
    let mut stale = request(
        &enabled,
        "branch",
        action(LanguageAction::SetSpelling {
            spelling: SpellingMode::Conservative,
        }),
    );
    stale.expected_branch = Some(BranchId::parse("other").unwrap());
    assert!(FiniteTransaction::apply(&enabled, stale).is_err());
}

#[test]
fn entire_graph_replay_rejects_changed_birth_actions_locks_paradigms_and_old_source_evidence() {
    let (base, _) = root(PROFILES[0], true);
    let enabled = enable(&base, "enable");
    let req = coin_request(&enabled, "word", vec![Segment::L, Segment::E]);
    let coined = apply(
        &enabled,
        "coin",
        action(LanguageAction::CoinNoun { request: req }),
    );
    for artifact in ["history", "ledger", "proof", "samples"] {
        let mut objects = coined.objects();
        let target = match artifact {
            "history" => &mut objects.history,
            "ledger" => &mut objects.ledger,
            "proof" => &mut objects.proof,
            _ => &mut objects.samples,
        };
        let mut doc: Value = serde_json::from_slice(target.bytes()).unwrap();
        match artifact {
            "history" => {
                doc["revisions"][2]["action"]["request"]["formation"]["phones"] = json!(["A"])
            }
            "ledger" => {
                doc["entries"][1]["request"]["command"]["action"]["spec"]["kernel"] =
                    json!("forged")
            }
            "proof" => doc["materialization"] = json!("{}"),
            _ => {
                doc["samples"][0]["originalEvaluation"] =
                    json!({"kind":"gap","code":"ambiguousSurface"})
            }
        }
        *target = CanonicalObject::from_bytes(serde_json::to_vec(&doc).unwrap());
        assert!(FiniteProject::load_objects(&objects).is_err(), "{artifact}");
    }
}

#[test]
fn generic_evaluation_uses_full_relation_after_polysemy_while_bootstrap_is_explicitly_scoped() {
    let (base, _) = root(PROFILES[0], false);
    let enabled = enable(&base, "enable");
    let l = enabled.lexical_component().unwrap();
    let m = LexicalMeaning {
        subject: phrase(l.noun(Noun::Person)),
        predicate: l.predicate(Predicate::Sleep),
        object: None,
        polarity: Polarity::Positive,
        tense: Tense::Present,
        speech_act: SpeechAct::Statement,
    };
    let text = l.realize(&m).unwrap().surface();
    let added = apply(
        &enabled,
        "polysemy",
        action(LanguageAction::AddNounSense {
            request: AddNounSense {
                id: SenseId::new(enabled.language_id().clone(), "other-person").unwrap(),
                owner: l.noun_owner(Noun::Person),
                label: "another".into(),
                definition: "independent person sense".into(),
                animate: true,
            },
        }),
    );
    assert!(added.bootstrap_language().analyze(&text).is_ok());
    assert_eq!(
        added
            .evaluate(&SampleInput::SurfaceText { text: text.clone() })
            .unwrap(),
        SampleEvaluation::Gap {
            code: SampleGap::AmbiguousSurface
        }
    );
    assert_eq!(
        added
            .evaluate_at(enabled.head(), &SampleInput::SurfaceText { text })
            .unwrap(),
        enabled
            .evaluate(&SampleInput::LexicalMeaningRequest {
                meaning: Box::new(m)
            })
            .unwrap()
    );
}

#[test]
fn typed_lexical_canon_cannot_reinterpret_request_and_can_be_revoked_on_legacy_branch() {
    let (base, _) = root(PROFILES[1], false);
    let enabled = enable(&base, "enable");
    let coined = apply(
        &enabled,
        "coin",
        action(LanguageAction::CoinNoun {
            request: coin_request(&enabled, "new", vec![Segment::L, Segment::E]),
        }),
    );
    let m = meaning(&coined, "new");
    let saved = apply(
        &coined,
        "sample",
        FiniteCommand::Workspace {
            sample_changes: vec![sample(
                "typed",
                SampleInput::LexicalMeaningRequest {
                    meaning: Box::new(m.clone()),
                },
                SourceBinding::BindToResult,
            )],
        },
    );
    let confirm = |meaning: LexicalMeaning| FiniteCommand::CanonConfirm {
        id: CanonId::parse("typed-intent").unwrap(),
        sample_id: "typed".into(),
        expected_source_hash: canon_source_hash(&saved.samples()[1]),
        binding: CanonBinding::LexicalMeaning {
            meaning: Box::new(meaning),
        },
    };
    let mut wrong = m.clone();
    wrong.polarity = Polarity::Positive;
    assert!(FiniteTransaction::apply(&saved, request(&saved, "wrong", confirm(wrong))).is_err());
    let confirmed = apply(&saved, "confirm", confirm(m));
    let old = fork(&confirmed, "fork", "old", base.head());
    let revoked = apply(
        &old,
        "revoke",
        FiniteCommand::CanonRevoke {
            id: CanonId::parse("typed-intent").unwrap(),
        },
    );
    assert!(revoked.canon().unwrap().active().is_empty());
    assert!(revoked.has_canon_history());
    assert!(revoked.has_lexical_history());
    replay(&revoked);
}

#[test]
fn global_sense_capacity_counts_both_branches_instead_of_only_current_dictionary() {
    let (base, _) = root(PROFILES[0], false);
    let mut p = enable(&base, "enable");
    let shared = p.head().clone();
    for n in 0..128 {
        if n == 64 {
            p = fork(&p, "fork", "second", &shared);
        }
        let id = SenseId::new(p.language_id().clone(), &format!("sense{n}")).unwrap();
        let owner = p.lexical_component().unwrap().noun_owner(Noun::Person);
        p = apply(
            &p,
            &format!("add{n}"),
            action(LanguageAction::AddNounSense {
                request: AddNounSense {
                    id,
                    owner,
                    label: "declared".into(),
                    definition: "independent meaning".into(),
                    animate: false,
                },
            }),
        );
    }
    assert_eq!(p.lexical_component().unwrap().senses().count(), 64);
    let extra = AddNounSense {
        id: SenseId::new(p.language_id().clone(), "overflow").unwrap(),
        owner: p.lexical_component().unwrap().noun_owner(Noun::Person),
        label: "overflow".into(),
        definition: "must not be added".into(),
        animate: false,
    };
    assert_eq!(
        FiniteTransaction::apply(
            &p,
            request(
                &p,
                "overflow",
                action(LanguageAction::AddNounSense { request: extra })
            )
        )
        .unwrap_err(),
        FiniteError::Lexical(LexicalError::Capacity)
    );
    replay(&p);
}
