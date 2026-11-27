use super::*;
use telysta_core::preview::{
    lexical::*, phonology::Segment, Number, Polarity, Predicate, SpeechAct, Tense,
};

pub(super) fn request(p: &LoadedFiniteProject, mode: &str) -> FiniteRequest {
    let language = p.project.language_id().clone();
    let command = match mode {
        "enable" | "enable-configured" => FiniteCommand::Language {
            action: LanguageAction::EnableLexicon {
                spec: LexicalContract::current(),
            },
            sample_changes: vec![],
        },
        "coin" => FiniteCommand::Language {
            action: LanguageAction::CoinNoun {
                request: CoinNoun {
                    lexeme_id: LexemeId::new(language.clone(), "word").unwrap(),
                    sense_id: SenseId::new(language, "word").unwrap(),
                    formation: Formation::Root {
                        phones: vec![Segment::A, Segment::T, Segment::I],
                        animate: true,
                    },
                    label: "word".into(),
                    definition: "author definition".into(),
                },
            },
            sample_changes: vec![],
        },
        "sense" => FiniteCommand::Language {
            action: LanguageAction::AddNounSense {
                request: AddNounSense {
                    id: SenseId::new(language.clone(), "extra").unwrap(),
                    owner: LexemeRef::Authored {
                        id: LexemeId::new(language, "word").unwrap(),
                    },
                    label: "second sense".into(),
                    definition: "second definition".into(),
                    animate: false,
                },
            },
            sample_changes: vec![],
        },
        "append" => FiniteCommand::Language {
            action: LanguageAction::AppendSoundChanges {
                changes: vec![BuiltinChange::FinalFrontVowelLoss],
            },
            sample_changes: vec![],
        },
        "workspace" => FiniteCommand::Workspace {
            sample_changes: vec![SampleChange::Add {
                id: "lexical-sentence".into(),
                input: SampleInput::LexicalMeaningRequest {
                    meaning: Box::new(LexicalMeaning {
                        subject: LexicalNounPhrase {
                            nominal: NominalExpr::Sense {
                                sense: SenseRef::Authored {
                                    id: SenseId::new(language, "word").unwrap(),
                                },
                            },
                            number: Number::Plural,
                        },
                        predicate: p
                            .project
                            .lexical_component()
                            .unwrap()
                            .predicate(Predicate::Sleep),
                        object: None,
                        polarity: Polarity::Negative,
                        tense: Tense::Past,
                        speech_act: SpeechAct::Statement,
                    }),
                },
                annotation: "new lexical meaning".into(),
                source: SourceBinding::BindToResult,
            }],
        },
        "confirm" => FiniteCommand::CanonConfirm {
            id: CanonId::parse("word-confirmation").unwrap(),
            sample_id: "telysta".into(),
            expected_source_hash: canon_source_hash(&p.project.samples()[0]),
            binding: CanonBinding::Sense {
                id: SenseRef::Authored {
                    id: SenseId::new(language, "word").unwrap(),
                },
            },
        },
        "revoke" => FiniteCommand::CanonRevoke {
            id: CanonId::parse("word-confirmation").unwrap(),
        },
        "fork" => FiniteCommand::ForkBranch {
            branch_id: BranchId::parse("old").unwrap(),
            label: "old unactivated".into(),
            source_branch: BranchId::main(),
            source_head: p.project.revisions()[0].head.clone(),
        },
        "select" => FiniteCommand::SelectBranch {
            branch_id: BranchId::main(),
        },
        _ => panic!("unknown lexical test mode"),
    };
    let key = format!("lexical-{mode}");
    FiniteRequest::lexical_request(
        &p.project,
        p.authority.clone(),
        &key,
        OperationId::new(&key).unwrap(),
        RunId::new(&key).unwrap(),
        "explicit lexical edit",
        command,
    )
    .unwrap()
}

fn prepared(store: &FiniteProjectStore, profile: ProfileId, mode: &str) -> LoadedFiniteProject {
    let root = if mode == "enable-configured" {
        configured_root_request(profile)
    } else {
        root_with_canon_sources(profile)
    };
    let mut p = store.submit(root).unwrap().loaded;
    if !mode.starts_with("enable") {
        p = store.submit(request(&p, "enable")).unwrap().loaded;
    }
    if !["enable", "enable-configured", "coin"].contains(&mode) {
        p = store.submit(request(&p, "coin")).unwrap().loaded;
    }
    p
}

#[test]
fn lexical_save_reopen_branch_canon_retry_and_same_head_cas_use_v5_authority() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        let tmp = Temp::new();
        let store = tmp.store();
        let p = prepared(&store, profile, "coin");
        let old = p.project.ledger()[0].request.clone();
        let coin = request(&p, "coin");
        let p = store.submit(coin.clone()).unwrap().loaded;
        let stale = request(&p, "workspace");
        let confirmed = store.submit(request(&p, "confirm")).unwrap().loaded;
        assert_eq!(confirmed.project.head(), p.project.head());
        assert_ne!(confirmed.authority, p.authority);
        assert_eq!(
            store.submit(stale).unwrap_err(),
            FiniteStorageError::WriteConflict
        );
        let with_sentence = store
            .submit(request(&confirmed, "workspace"))
            .unwrap()
            .loaded;
        let pre_fork = with_sentence.project.objects();
        let branch = store
            .submit(request(&with_sentence, "fork"))
            .unwrap()
            .loaded;
        assert!(branch.project.lexical_component().is_none());
        assert!(branch.project.has_lexical_history());
        assert_eq!(
            branch
                .project
                .current_samples()
                .unwrap()
                .last()
                .unwrap()
                .evaluation,
            SampleEvaluation::Gap {
                code: SampleGap::LexicalLayerNotEnabled
            }
        );
        assert_eq!(
            store.load().unwrap().project.objects(),
            branch.project.objects()
        );
        let selected = store.submit(request(&branch, "select")).unwrap().loaded;
        assert!(selected.project.lexical_component().is_some());
        assert_eq!(selected.project.samples(), with_sentence.project.samples());
        assert_eq!(selected.project.objects().proof, pre_fork.proof);
        let revoked = store.submit(request(&selected, "revoke")).unwrap().loaded;
        assert!(revoked.project.canon().unwrap().active().is_empty());
        assert!(revoked.project.has_canon_history());
        for old in [old, coin] {
            let retry = store.submit(old).unwrap();
            assert!(retry.replayed);
            assert_eq!(retry.loaded.authority, revoked.authority);
            assert_eq!(retry.loaded.project.objects(), revoked.project.objects());
        }
        let bytes = fs::read(store.path(PROJECT_FILE_NAME)).unwrap();
        let manifest = Manifest::decode(&bytes).unwrap();
        assert_eq!(manifest.schema_version, MANIFEST_SCHEMA_V5);
        assert_eq!(manifest.authority_hash_schema, AUTHORITY_SCHEMA_V5);
        let mut downgraded = manifest;
        downgraded.schema_version = MANIFEST_SCHEMA_V3.into();
        downgraded.authority_hash_schema = AUTHORITY_SCHEMA_V3.into();
        downgraded.origin.schema_version = MANIFEST_SCHEMA_V3.into();
        downgraded.project_authority_hash = downgraded.authority().unwrap();
        fs::write(store.path(PROJECT_FILE_NAME), json(&downgraded).unwrap()).unwrap();
        assert!(store.load().is_err());
    }
}

#[test]
fn lexical_v5_mutations_survive_192_real_process_exits() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        for mode in [
            "enable",
            "enable-configured",
            "coin",
            "sense",
            "append",
            "workspace",
            "confirm",
            "fork",
        ] {
            for point in [
                Boundary::RecoveryRegistered,
                Boundary::ObjectsSynced,
                Boundary::CandidateSynced,
                Boundary::Prepared,
                Boundary::Attempting,
                Boundary::Renamed,
                Boundary::DirectorySynced,
                Boundary::Reloaded,
                Boundary::BeforeCleanup,
                Boundary::CandidateRemoved,
                Boundary::RecoveryRemoved,
                Boundary::CleanupSynced,
            ] {
                let tmp = Temp::new();
                let store = tmp.store();
                let prior = prepared(&store, profile, mode);
                let req = request(&prior, mode);
                let candidate = FiniteTransaction::apply(&prior.project, req.clone())
                    .unwrap()
                    .into_project();
                let output = child(&tmp)
                    .env("TELYSTA_FINITE_LEXICAL_MODE", mode)
                    .env("TELYSTA_FINITE_CRASH_AT", format!("{point:?}"))
                    .output()
                    .unwrap();
                assert_eq!(
                    output.status.code(),
                    Some(77),
                    "{profile:?}/{mode}/{point:?}: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                let committed = matches!(
                    point,
                    Boundary::Renamed
                        | Boundary::DirectorySynced
                        | Boundary::Reloaded
                        | Boundary::BeforeCleanup
                        | Boundary::CandidateRemoved
                        | Boundary::RecoveryRemoved
                        | Boundary::CleanupSynced
                );
                let expected =
                    if matches!(point, Boundary::RecoveryRemoved | Boundary::CleanupSynced) {
                        RecoveryOutcome::NoPendingPublication
                    } else if committed {
                        RecoveryOutcome::Committed
                    } else {
                        RecoveryOutcome::NotPublished
                    };
                assert_eq!(store.recover().unwrap(), expected);
                let loaded = store.load().unwrap();
                assert_eq!(
                    loaded.project.objects(),
                    if committed {
                        candidate.objects()
                    } else {
                        prior.project.objects()
                    }
                );
                if !committed {
                    assert_eq!(loaded.authority, prior.authority);
                }
                let retry = store.submit(req).unwrap();
                assert_eq!(retry.replayed, committed);
                assert_eq!(retry.loaded.project.objects(), candidate.objects());
                assert_eq!(store.load().unwrap().project.objects(), candidate.objects());
            }
        }
    }
}
