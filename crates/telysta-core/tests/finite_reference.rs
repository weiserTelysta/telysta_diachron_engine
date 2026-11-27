//! ADR-018 actual aggregate commands, source derivation and complete replay.
//! Filesystem lease/CAS and process exits belong to the storage tests.
use serde_json::Value;
use telysta_core::{
    execution_identity::{OperationId, ProjectId, RunId},
    finite::*,
    preview::{
        history::{BuiltinChange, SpellingMode},
        lexical::{reference::*, *},
        phonology::Segment,
        Polarity, Predicate, ProfileId, SpeechAct, Tense,
    },
};
#[test]
fn historical_context_preserves_unused_missing_names_and_global_ids_cross_branches() {
    for profile in PROFILES {
        let p = prepared(profile);
        let lexical_head = p
            .revisions()
            .iter()
            .find(|r| matches!(r.action, LanguageAction::EnableLexicon { .. }))
            .unwrap()
            .head
            .clone();
        let name = lexeme(&p, "reserved-name");
        let p = apply(
            &p,
            "coin-name",
            command(LanguageAction::CoinName {
                request: CoinName {
                    id: name.clone(),
                    formation: NameFormation::Root {
                        phones: vec![Segment::A, Segment::P, Segment::A],
                    },
                    animate: true,
                    label: "name".into(),
                    definition: "name".into(),
                },
            }),
        );
        let mut ctx = context(&p, "a");
        ctx.names.push(NamingBinding {
            name: name.clone(),
            referent: actor(&p, "a"),
        });
        let p = apply(
            &p,
            "source",
            FiniteCommand::Workspace {
                sample_changes: vec![SampleChange::Add {
                    id: "role-source".into(),
                    input: SampleInput::ReferenceMeaningRequest {
                        meaning: Box::new(meaning(&p)),
                        context: ctx.clone(),
                    },
                    annotation: "original".into(),
                    source: SourceBinding::BindToResult,
                }],
            },
        );
        let source = p
            .samples()
            .iter()
            .find(|s| s.id == "role-source")
            .unwrap()
            .clone();
        let p = apply(
            &p,
            "intent",
            FiniteCommand::CanonConfirm {
                id: CanonId::parse("role-intent").unwrap(),
                sample_id: "role-source".into(),
                expected_source_hash: canon_source_hash(&source),
                binding: CanonBinding::ReferenceMeaning {
                    meaning: Box::new(meaning(&p)),
                    context: ctx,
                },
            },
        );
        let p = apply(
            &p,
            "fork-old",
            FiniteCommand::ForkBranch {
                branch_id: BranchId::parse("old").unwrap(),
                label: "old".into(),
                source_branch: BranchId::main(),
                source_head: lexical_head,
            },
        );
        assert!(p.reference_language().is_none());
        assert_eq!(
            p.evaluate_source_at("role-source", p.head()).unwrap(),
            SampleEvaluation::Gap {
                code: SampleGap::ReferenceLayerNotEnabled
            }
        );
        let p = apply(
            &p,
            "revoke-old",
            FiniteCommand::CanonRevoke {
                id: CanonId::parse("role-intent").unwrap(),
            },
        );
        let p = apply(
            &p,
            "enable-other",
            command(LanguageAction::EnableReference {
                spec: ReferenceContract::current(),
                pronouns: Some(pair(&p, "other")),
            }),
        );
        assert_eq!(
            evidence(&p.evaluate_source_at("role-source", p.head()).unwrap())["subjectReferent"],
            serde_json::to_value(actor(&p, "a")).unwrap()
        );
        assert!(p.reference_language().unwrap().name_word(&name).is_err());
        let original_context = source
            .source_reference_context
            .as_ref()
            .unwrap()
            .input
            .clone();
        let p = apply(
            &p,
            "late-intent",
            FiniteCommand::CanonConfirm {
                id: CanonId::parse("late-role-intent").unwrap(),
                sample_id: "role-source".into(),
                expected_source_hash: canon_source_hash(&source),
                binding: CanonBinding::ReferenceMeaning {
                    meaning: Box::new(meaning(&p)),
                    context: original_context.clone(),
                },
            },
        );
        let confirmation = p.canon().unwrap().active()[0];
        assert_eq!(confirmation.source, source);
        assert_eq!(
            confirmation.intent_context_snapshot.as_ref().unwrap().input,
            original_context
        );
        let noun = CoinNoun {
            lexeme_id: name.clone(),
            sense_id: SenseId::new(p.language_id().clone(), "new-sense").unwrap(),
            formation: Formation::Root {
                phones: vec![Segment::A],
                animate: true,
            },
            label: "noun".into(),
            definition: "noun".into(),
        };
        assert!(FiniteTransaction::apply(
            &p,
            request(
                &p,
                "cross-class",
                command(LanguageAction::CoinNoun { request: noun })
            )
        )
        .is_err());
        assert!(FiniteTransaction::apply(
            &p,
            request(
                &p,
                "old-pair",
                command(LanguageAction::SetDeicticWords {
                    pair: Some(pair(&p, "initial"))
                })
            )
        )
        .is_err());
        let p = apply(
            &p,
            "disable",
            command(LanguageAction::SetDeicticWords { pair: None }),
        );
        assert_eq!(
            p.evaluate_source_at("role-source", p.head()).unwrap(),
            SampleEvaluation::Gap {
                code: SampleGap::DeicticWordsDisabled
            }
        );
        assert_eq!(
            p.samples().iter().find(|s| s.id == "role-source").unwrap(),
            &source
        );
        replay(&p);
    }
}

#[test]
fn canonical_pair_order_has_same_request_hash_retry_and_source_value() {
    let mut p = prepared(PROFILES[0]);
    let mut names = vec![];
    for (key, phones) in [
        ("first", vec![Segment::A, Segment::P, Segment::A]),
        ("second", vec![Segment::I, Segment::M, Segment::A]),
    ] {
        let name = lexeme(&p, key);
        p = apply(
            &p,
            &format!("name-{key}"),
            command(LanguageAction::CoinName {
                request: CoinName {
                    id: name.clone(),
                    formation: NameFormation::Root { phones },
                    animate: true,
                    label: key.into(),
                    definition: key.into(),
                },
            }),
        );
        names.push(NamingBinding {
            name,
            referent: actor(&p, "a"),
        });
    }
    let mut ctx = context(&p, "a");
    ctx.names = names.clone();
    let first = request(
        &p,
        "same-key",
        FiniteCommand::Workspace {
            sample_changes: vec![SampleChange::Add {
                id: "canonical".into(),
                input: SampleInput::ReferenceMeaningRequest {
                    meaning: Box::new(meaning(&p)),
                    context: ctx,
                },
                annotation: "same".into(),
                source: SourceBinding::BindToResult,
            }],
        },
    );
    let mut second = first.clone();
    if let FiniteCommand::Workspace { sample_changes } = &mut second.command {
        if let SampleChange::Add {
            input: SampleInput::ReferenceMeaningRequest { context, .. },
            ..
        } = &mut sample_changes[0]
        {
            context.names.reverse();
        }
    }
    assert_eq!(
        first.request_hash().unwrap(),
        second.request_hash().unwrap()
    );
    let p = FiniteTransaction::apply(&p, first).unwrap().into_project();
    let retry = FiniteTransaction::apply(&p, second).unwrap();
    assert!(retry.is_replay());
    assert_eq!(retry.project().objects(), p.objects());
    names.sort();
    assert_eq!(
        p.samples()
            .iter()
            .find(|s| s.id == "canonical")
            .unwrap()
            .source_reference_context
            .as_ref()
            .unwrap()
            .input
            .names,
        names
    );
    replay(&p);
}

#[test]
fn workspace_first_raw_context_can_remain_gap_and_unknown_source_heads_are_rejected() {
    let (p, _) = root(PROFILES[1]);
    let p = declare(&p, "a");
    let p = declare(&p, "b");
    let raw = SampleInput::ReferenceSurfaceText {
        text: "weiser mima".into(),
        context: context(&p, "a"),
    };
    let p = apply(
        &p,
        "raw-before-enable",
        FiniteCommand::Workspace {
            sample_changes: vec![SampleChange::Add {
                id: "early".into(),
                input: raw,
                annotation: "keep unknown".into(),
                source: SourceBinding::BindToResult,
            }],
        },
    );
    let original = p.samples().iter().find(|s| s.id == "early").unwrap();
    assert_eq!(
        original.original_evaluation,
        SampleEvaluation::Gap {
            code: SampleGap::ReferenceLayerNotEnabled
        }
    );
    assert!(original.source_reference_contract.is_none());
    assert!(original.source_reference_context.is_some());
    let p = enable(&p);
    assert_eq!(
        p.evaluate_source_at("early", p.head()).unwrap(),
        SampleEvaluation::Gap {
            code: SampleGap::UnknownWord
        }
    );
    let bad = FiniteCommand::Workspace {
        sample_changes: vec![SampleChange::Add {
            id: "bad-head".into(),
            input: input(&p, "a"),
            annotation: "".into(),
            source: SourceBinding::Existing {
                head: HistoryHead::parse("f".repeat(64)).unwrap(),
            },
        }],
    };
    assert!(FiniteTransaction::apply(&p, request(&p, "bad-head", bad)).is_err());
    let mut bad = serde_json::to_value(scene(&p, "not-cached", "a", None)).unwrap();
    bad["action"]["request"]["lines"][0]["source"]["source"]["originalEvaluation"] =
        serde_json::json!({"kind":"accepted","evidenceJson":"fake"});
    assert!(serde_json::from_value::<FiniteCommand>(bad).is_err());
    replay(&p);
}

#[test]
fn source_context_contract_and_world_revision_tampering_are_recomputed_not_imported() {
    let p = prepared(PROFILES[0]);
    let p = apply(&p, "scene", scene(&p, "source", "a", None));
    for field in ["sourceHead", "sourceLanguage", "sourceProfile"] {
        let mut objects = p.objects();
        let mut value: Value =
            serde_json::from_slice(objects.reference_workspace.as_ref().unwrap().bytes()).unwrap();
        value["sources"][0][field] = match field {
            "sourceHead" => "f".repeat(64),
            "sourceLanguage" => "telysta:language:foreign".into(),
            _ => "fake.v1".into(),
        }
        .into();
        objects.reference_workspace = Some(CanonicalObject::from_bytes(
            serde_json::to_vec(&value).unwrap(),
        ));
        assert!(FiniteProject::load_objects(&objects).is_err());
    }
    for change in ["metadata", "context", "evaluation", "contract"] {
        let mut objects = p.objects();
        let mut value: Value =
            serde_json::from_slice(objects.reference_workspace.as_ref().unwrap().bytes()).unwrap();
        match change {
            "metadata" => value["referents"][0]["label"] = "fake".into(),
            "context" => {
                value["sources"][0]["sourceReferenceContext"]["input"]["speaker"] =
                    serde_json::to_value(actor(&p, "b")).unwrap()
            }
            "evaluation" => {
                value["sources"][0]["originalEvaluation"] =
                    serde_json::json!({"kind":"accepted","evidenceJson":"fake"})
            }
            _ => value["sources"][0]["sourceReferenceContract"]["kernel"] = "fake.v1".into(),
        }
        objects.reference_workspace = Some(CanonicalObject::from_bytes(
            serde_json::to_vec(&value).unwrap(),
        ));
        assert!(FiniteProject::load_objects(&objects).is_err());
    }
    let mut missing = p.objects();
    missing.reference_workspace = None;
    assert!(FiniteProject::load_objects(&missing).is_err());
}

const PROFILES: [ProfileId; 2] = [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1];

#[test]
fn retired_deictic_ids_count_toward_project_capacity_across_sibling_branches() {
    let mut p = prepared(PROFILES[1]);
    let lexical_head = p
        .revisions()
        .iter()
        .find(|r| matches!(r.action, LanguageAction::EnableLexicon { .. }))
        .unwrap()
        .head
        .clone();
    for index in 1..32 {
        let key = format!("main-pair-{index}");
        p = apply(
            &p,
            &key,
            command(LanguageAction::SetDeicticWords {
                pair: Some(pair(&p, &key)),
            }),
        );
    }
    p = apply(
        &p,
        "capacity-fork",
        FiniteCommand::ForkBranch {
            branch_id: BranchId::parse("capacity-sibling").unwrap(),
            label: "兄弟支".into(),
            source_branch: BranchId::main(),
            source_head: lexical_head,
        },
    );
    p = apply(
        &p,
        "sibling-enable",
        command(LanguageAction::EnableReference {
            spec: ReferenceContract::current(),
            pronouns: Some(pair(&p, "sibling-initial")),
        }),
    );
    for index in 1..32 {
        let key = format!("sibling-pair-{index}");
        p = apply(
            &p,
            &key,
            command(LanguageAction::SetDeicticWords {
                pair: Some(pair(&p, &key)),
            }),
        );
    }
    // Neither head minted 128 words locally. Both sibling histories together
    // minted 64 pairs, and retiring/disabling words cannot reclaim identities.
    p = apply(
        &p,
        "capacity-disable",
        command(LanguageAction::SetDeicticWords { pair: None }),
    );
    let before = p.objects();
    assert!(FiniteTransaction::apply(
        &p,
        request(
            &p,
            "over-capacity",
            command(LanguageAction::SetDeicticWords {
                pair: Some(pair(&p, "one-too-many")),
            })
        )
    )
    .is_err());
    assert_eq!(p.objects(), before);
    replay(&p);
}

fn authority() -> FiniteAuthorityHash {
    FiniteAuthorityHash::parse("a".repeat(64)).unwrap()
}
fn root(profile: ProfileId) -> (FiniteProject, FiniteRequest) {
    let r = FiniteRequest::new(
        ProjectId::new("reference-save").unwrap(),
        LanguageId::new("reference-save").unwrap(),
        "root",
        OperationId::new("root").unwrap(),
        RunId::new("root").unwrap(),
        None,
        None,
        "root",
        FiniteCommand::Language {
            action: LanguageAction::CreateRoot {
                spec: RootSpec::for_profile(profile, 42, "reference test", SpellingMode::Phonemic)
                    .unwrap(),
            },
            sample_changes: vec![SampleChange::Add {
                id: "unknown".into(),
                input: SampleInput::SurfaceText {
                    text: "telysta".into(),
                },
                annotation: "original source".into(),
                source: SourceBinding::BindToResult,
            }],
        },
    )
    .unwrap();
    (
        FiniteTransaction::create(r.clone()).unwrap().into_project(),
        r,
    )
}
fn command(action: LanguageAction) -> FiniteCommand {
    FiniteCommand::Language {
        action,
        sample_changes: vec![],
    }
}
fn request(p: &FiniteProject, key: &str, c: FiniteCommand) -> FiniteRequest {
    FiniteRequest::reference_request(
        p,
        authority(),
        key,
        OperationId::new(key).unwrap(),
        RunId::new(key).unwrap(),
        "作者决定",
        c,
    )
    .unwrap()
}
fn apply(p: &FiniteProject, key: &str, c: FiniteCommand) -> FiniteProject {
    FiniteTransaction::apply(p, request(p, key, c))
        .unwrap()
        .into_project()
}
fn actor(p: &FiniteProject, key: &str) -> ReferentId {
    ReferentId::new(p.project_id().clone(), key).unwrap()
}
fn lexeme(p: &FiniteProject, key: &str) -> LexemeId {
    LexemeId::new(p.language_id().clone(), key).unwrap()
}
fn declare(p: &FiniteProject, key: &str) -> FiniteProject {
    apply(
        p,
        &format!("declare-{key}"),
        FiniteCommand::ReferenceWorkspace {
            action: ReferenceWorkspaceAction::DeclareReferent {
                id: actor(p, key),
                label: key.into(),
                definition: format!("资料{key}"),
            },
        },
    )
}
fn pair(p: &FiniteProject, key: &str) -> DeicticWords {
    DeicticWords {
        speaker: DeicticWordInput {
            id: lexeme(p, &format!("{key}-speaker")),
            phones: vec![Segment::A, Segment::L, Segment::A],
            animate: true,
        },
        addressee: DeicticWordInput {
            id: lexeme(p, &format!("{key}-addressee")),
            phones: vec![Segment::U, Segment::T, Segment::U],
            animate: true,
        },
    }
}
fn enable(p: &FiniteProject) -> FiniteProject {
    let r = FiniteRequest::lexical_request(
        p,
        authority(),
        "lexicon",
        OperationId::new("lexicon").unwrap(),
        RunId::new("lexicon").unwrap(),
        "enable lexicon",
        command(LanguageAction::EnableLexicon {
            spec: LexicalContract::current(),
        }),
    )
    .unwrap();
    let p = FiniteTransaction::apply(p, r).unwrap().into_project();
    apply(
        &p,
        "enable-reference",
        command(LanguageAction::EnableReference {
            spec: ReferenceContract::current(),
            pronouns: Some(pair(&p, "initial")),
        }),
    )
}
fn prepared(profile: ProfileId) -> FiniteProject {
    let (p, _) = root(profile);
    let p = enable(&p);
    let p = declare(&p, "a");
    declare(&p, "b")
}
fn context(p: &FiniteProject, speaker: &str) -> ContextInput {
    ContextInput {
        speaker: Some(actor(p, speaker)),
        addressee: Some(actor(p, if speaker == "a" { "b" } else { "a" })),
        names: vec![],
    }
}
fn meaning(p: &FiniteProject) -> ReferenceMeaning {
    ReferenceMeaning {
        subject: Mention::Deictic {
            role: DeicticRole::Speaker,
        },
        predicate: p.lexical_component().unwrap().predicate(Predicate::See),
        object: Some(Mention::Deictic {
            role: DeicticRole::Addressee,
        }),
        tense: Tense::Past,
        polarity: Polarity::Negative,
        speech_act: SpeechAct::Statement,
    }
}
fn input(p: &FiniteProject, speaker: &str) -> SampleInput {
    SampleInput::ReferenceMeaningRequest {
        meaning: Box::new(meaning(p)),
        context: context(p, speaker),
    }
}
fn scene(
    p: &FiniteProject,
    source: &str,
    speaker: &str,
    expected: Option<SceneRevisionId>,
) -> FiniteCommand {
    FiniteCommand::ReferenceWorkspace {
        action: ReferenceWorkspaceAction::SaveScene {
            request: SaveScene {
                id: SceneId::new(p.project_id().clone(), "scene").unwrap(),
                expected_revision: expected,
                label: "双角色".into(),
                annotation: "author notes".into(),
                lines: vec![SceneLineRequest {
                    id: LineId::new(p.project_id().clone(), "line").unwrap(),
                    source: SceneSource::NewSource {
                        source: NewSceneSource {
                            id: source.into(),
                            input: input(p, speaker),
                            annotation: "exact source".into(),
                            source: SourceBinding::BindToResult,
                        },
                    },
                }],
            },
        },
    }
}
fn replay(p: &FiniteProject) {
    let loaded = FiniteProject::load_objects(&p.objects()).unwrap();
    assert_eq!(loaded.objects(), p.objects());
    assert_eq!(
        loaded.current_samples().unwrap(),
        p.current_samples().unwrap()
    );
}
fn evidence(e: &SampleEvaluation) -> Value {
    match e {
        SampleEvaluation::Accepted { evidence_json } => {
            serde_json::from_str(evidence_json).unwrap()
        }
        e => panic!("{e:?}"),
    }
}

#[test]
fn workspace_first_upgrades_only_document_versions_and_old_exact_retry_keeps_current_graph() {
    for profile in PROFILES {
        let (p, old) = root(profile);
        let old_objects = p.objects();
        let old_source = p.samples()[0].clone();
        let current = declare(&p, "a");
        assert!(current.is_reference_format());
        assert!(!current.has_lexical_history());
        assert!(current.reference_language().is_none());
        assert_eq!(p.head(), current.head());
        assert_eq!(p.state_hash(), current.state_hash());
        assert_eq!(old_objects.proof, current.objects().proof);
        assert_eq!(old_objects.dependencies, current.objects().dependencies);
        assert_eq!(old_source, current.samples()[0]);
        assert_eq!(
            canon_source_hash(&old_source),
            canon_source_hash(&current.samples()[0])
        );
        for (o, schema) in [
            (&current.objects().history, HISTORY_SCHEMA_V5),
            (&current.objects().ledger, LEDGER_SCHEMA_V6),
            (&current.objects().samples, SAMPLES_SCHEMA_V4),
        ] {
            assert_eq!(
                serde_json::from_slice::<Value>(o.bytes()).unwrap()["schemaVersion"],
                schema
            );
        }
        let retry = FiniteTransaction::apply(&current, old.clone()).unwrap();
        assert!(retry.is_replay());
        assert_eq!(retry.project().objects(), current.objects());
        assert_eq!(retry.result(), &current.ledger()[0].result);
        let downgrade = FiniteRequest::new(
            current.project_id().clone(),
            current.language_id().clone(),
            "downgrade",
            OperationId::new("downgrade").unwrap(),
            RunId::new("downgrade").unwrap(),
            Some(authority()),
            Some(current.head().clone()),
            "downgrade",
            command(LanguageAction::SetSpelling {
                spelling: SpellingMode::Conservative,
            }),
        )
        .unwrap();
        assert!(FiniteTransaction::apply(&current, downgrade).is_err());
        replay(&current);
    }
}
#[test]
fn enable_requires_lexical_head_and_actual_reference_proof_and_birth_context_are_replayed() {
    for profile in PROFILES {
        let (p, _) = root(profile);
        let bad = request(
            &p,
            "bad",
            command(LanguageAction::EnableReference {
                spec: ReferenceContract::current(),
                pronouns: None,
            }),
        );
        assert!(FiniteTransaction::apply(&p, bad).is_err());
        let p = enable(&p);
        assert!(p.reference_language().is_some());
        assert_eq!(
            serde_json::from_slice::<Value>(p.objects().proof.bytes()).unwrap()["schemaVersion"],
            PROOF_SCHEMA_V5
        );
        let parent = p.head().clone();
        let branch = p.active_branch();
        let id = lexeme(&p, "name");
        let p = apply(
            &p,
            "name",
            command(LanguageAction::CoinName {
                request: CoinName {
                    id: id.clone(),
                    formation: NameFormation::Root {
                        phones: vec![Segment::A, Segment::P, Segment::A],
                    },
                    animate: true,
                    label: "名字".into(),
                    definition: "definition".into(),
                },
            }),
        );
        let word = p.reference_language().unwrap().name_word(&id).unwrap();
        assert_eq!(word.birth.at.head, parent);
        assert_eq!(word.birth.at.branch, branch);
        let p = apply(
            &p,
            "voice",
            command(LanguageAction::AppendSoundChanges {
                changes: vec![BuiltinChange::IntervocalicVoicing],
            }),
        );
        assert_eq!(
            p.reference_language()
                .unwrap()
                .name_word(&id)
                .unwrap()
                .spelling,
            "aba"
        );
        replay(&p);
    }
}
#[test]
fn scene_context_only_edit_creates_fresh_source_and_preserves_original_line_history() {
    for profile in PROFILES {
        let p = prepared(profile);
        let language_head = p.head().clone();
        let state = p.state_hash().clone();
        let first = apply(&p, "save-a", scene(&p, "source-a", "a", None));
        let w = first.reference_workspace().unwrap();
        let old = w.scene_revisions()[0].clone();
        let source_a = w.source("source-a").unwrap().clone();
        assert_eq!(source_a.source_head, language_head);
        assert!(source_a.source_reference_contract.is_some());
        assert!(source_a.source_reference_context.is_some());
        assert_eq!(
            evidence(&source_a.original_evaluation)["subjectReferent"],
            serde_json::to_value(actor(&p, "a")).unwrap()
        );
        let second = apply(
            &first,
            "save-b",
            scene(&first, "source-b", "b", Some(old.id.clone())),
        );
        let w = second.reference_workspace().unwrap();
        assert_eq!(w.scene_revisions()[0], old);
        assert_eq!(w.source("source-a").unwrap(), &source_a);
        assert_eq!(first.head(), second.head());
        assert_eq!(second.state_hash(), &state);
        let source_b = w.source("source-b").unwrap();
        assert_ne!(canon_source_hash(&source_a), canon_source_hash(source_b));
        let a = evidence(
            &second
                .evaluate_source_at("source-a", second.head())
                .unwrap(),
        );
        let b = evidence(
            &second
                .evaluate_source_at("source-b", second.head())
                .unwrap(),
        );
        assert_eq!(a["words"], b["words"]);
        assert_ne!(a["subjectReferent"], b["subjectReferent"]);
        assert_eq!(
            b["subjectReferent"],
            serde_json::to_value(actor(&p, "b")).unwrap()
        );
        replay(&second);
    }
}
#[test]
fn metadata_update_changes_display_snapshot_but_canon_cannot_change_typed_context() {
    let p = prepared(PROFILES[1]);
    let p = apply(&p, "save", scene(&p, "typed-a", "a", None));
    let original = p
        .reference_workspace()
        .unwrap()
        .source("typed-a")
        .unwrap()
        .clone();
    let id = actor(&p, "a");
    let expected = p
        .reference_workspace()
        .unwrap()
        .referent(&id)
        .unwrap()
        .id
        .clone();
    let p = apply(
        &p,
        "rename",
        FiniteCommand::ReferenceWorkspace {
            action: ReferenceWorkspaceAction::UpdateReferent {
                id,
                expected_revision: expected,
                label: "新显示名".into(),
                definition: "新版资料".into(),
            },
        },
    );
    assert_eq!(
        p.reference_workspace().unwrap().source("typed-a").unwrap(),
        &original
    );
    let confirm = |context| FiniteCommand::CanonConfirm {
        id: CanonId::parse("intent").unwrap(),
        sample_id: "typed-a".into(),
        expected_source_hash: canon_source_hash(&original),
        binding: CanonBinding::ReferenceMeaning {
            meaning: Box::new(meaning(&p)),
            context,
        },
    };
    assert!(FiniteTransaction::apply(&p, request(&p, "bad", confirm(context(&p, "b")))).is_err());
    let p = apply(&p, "confirm", confirm(context(&p, "a")));
    let c = p.canon().unwrap().active()[0];
    assert_eq!(c.source, original);
    assert_eq!(
        c.intent_context_snapshot.as_ref().unwrap().referents[0].label,
        "新显示名"
    );
    assert_eq!(
        c.source
            .source_reference_context
            .as_ref()
            .unwrap()
            .referents[0]
            .label,
        "a"
    );
    replay(&p);
}
#[test]
fn raw_source_and_explicit_intent_keep_different_contexts_and_never_feed_intent_to_parser() {
    let p = prepared(PROFILES[0]);
    let generated = evidence(&p.evaluate(&input(&p, "a")).unwrap());
    let surface = generated["words"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["word"]["spelling"].as_str().unwrap())
        .collect::<Vec<_>>()
        .join(" ");
    let p = apply(
        &p,
        "raw",
        FiniteCommand::Workspace {
            sample_changes: vec![SampleChange::Add {
                id: "raw".into(),
                input: SampleInput::ReferenceSurfaceText {
                    text: surface,
                    context: context(&p, "a"),
                },
                annotation: "raw".into(),
                source: SourceBinding::BindToResult,
            }],
        },
    );
    let source = p.samples().iter().find(|s| s.id == "raw").unwrap().clone();
    let p = apply(
        &p,
        "intent-b",
        FiniteCommand::CanonConfirm {
            id: CanonId::parse("raw-intent").unwrap(),
            sample_id: "raw".into(),
            expected_source_hash: canon_source_hash(&source),
            binding: CanonBinding::ReferenceMeaning {
                meaning: Box::new(meaning(&p)),
                context: context(&p, "b"),
            },
        },
    );
    assert_eq!(
        evidence(&p.evaluate_source_at("raw", p.head()).unwrap())["subjectReferent"],
        serde_json::to_value(actor(&p, "a")).unwrap()
    );
    let c = p.canon().unwrap().active()[0];
    let ctx = c
        .intent_context_snapshot
        .as_ref()
        .unwrap()
        .context(p.project_id())
        .unwrap();
    assert_eq!(
        p.reference_language()
            .unwrap()
            .realize(&meaning(&p), &ctx)
            .unwrap()
            .subject_referent,
        Some(actor(&p, "b"))
    );
    assert_eq!(c.source, source);
    replay(&p);
}
#[test]
fn retained_scene_sources_can_be_confirmed_after_working_removal_but_active_canon_still_protects_removal(
) {
    let p = prepared(PROFILES[0]);
    let p = apply(
        &p,
        "sample",
        FiniteCommand::Workspace {
            sample_changes: vec![SampleChange::Add {
                id: "working".into(),
                input: input(&p, "a"),
                annotation: "source".into(),
                source: SourceBinding::BindToResult,
            }],
        },
    );
    let source = p
        .samples()
        .iter()
        .find(|s| s.id == "working")
        .unwrap()
        .clone();
    let retain = FiniteCommand::ReferenceWorkspace {
        action: ReferenceWorkspaceAction::SaveScene {
            request: SaveScene {
                id: SceneId::new(p.project_id().clone(), "keep").unwrap(),
                expected_revision: None,
                label: "keep".into(),
                annotation: "".into(),
                lines: vec![SceneLineRequest {
                    id: LineId::new(p.project_id().clone(), "working-line").unwrap(),
                    source: SceneSource::UseExistingSource {
                        source_id: "working".into(),
                        expected_source_hash: canon_source_hash(&source),
                    },
                }],
            },
        },
    };
    let p = apply(&p, "retain", retain);
    let binding = CanonBinding::ReferenceMeaning {
        meaning: Box::new(meaning(&p)),
        context: context(&p, "a"),
    };
    let p = apply(
        &p,
        "confirm",
        FiniteCommand::CanonConfirm {
            id: CanonId::parse("first").unwrap(),
            sample_id: "working".into(),
            expected_source_hash: canon_source_hash(&source),
            binding: binding.clone(),
        },
    );
    let remove = FiniteCommand::Workspace {
        sample_changes: vec![SampleChange::Remove {
            id: "working".into(),
        }],
    };
    assert!(FiniteTransaction::apply(&p, request(&p, "bad-remove", remove.clone())).is_err());
    let p = apply(
        &p,
        "revoke",
        FiniteCommand::CanonRevoke {
            id: CanonId::parse("first").unwrap(),
        },
    );
    let p = apply(&p, "remove", remove);
    assert!(!p.samples().iter().any(|s| s.id == "working"));
    assert_eq!(p.resolve_source_record("working").unwrap(), Some(&source));
    let p = apply(
        &p,
        "late-confirm",
        FiniteCommand::CanonConfirm {
            id: CanonId::parse("second").unwrap(),
            sample_id: "working".into(),
            expected_source_hash: canon_source_hash(&source),
            binding,
        },
    );
    replay(&p);
}
