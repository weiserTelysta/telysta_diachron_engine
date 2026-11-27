//! The actual v6 writer, seventh root and recovery-v2 publication boundaries.
use super::*;
use telysta_core::preview::{
    lexical::{reference::*, *},
    phonology::Segment,
    Polarity, Predicate, SpeechAct, Tense,
};

fn language(action: LanguageAction) -> FiniteCommand {
    FiniteCommand::Language {
        action,
        sample_changes: vec![],
    }
}
fn actor(p: &LoadedFiniteProject, key: &str) -> ReferentId {
    ReferentId::new(p.project.project_id().clone(), key).unwrap()
}
fn pair(p: &LoadedFiniteProject, key: &str) -> DeicticWords {
    let word = |suffix: &str, phones| DeicticWordInput {
        id: LexemeId::new(p.project.language_id().clone(), &format!("{key}-{suffix}")).unwrap(),
        phones,
        animate: true,
    };
    DeicticWords {
        speaker: word("speaker", vec![Segment::A, Segment::L, Segment::A]),
        addressee: word("addressee", vec![Segment::U, Segment::T, Segment::U]),
    }
}
fn meaning(p: &LoadedFiniteProject) -> ReferenceMeaning {
    ReferenceMeaning {
        subject: Mention::Deictic {
            role: DeicticRole::Speaker,
        },
        predicate: p
            .project
            .lexical_component()
            .unwrap()
            .predicate(Predicate::See),
        object: Some(Mention::Deictic {
            role: DeicticRole::Addressee,
        }),
        polarity: Polarity::Negative,
        tense: Tense::Past,
        speech_act: SpeechAct::Statement,
    }
}
fn input(p: &LoadedFiniteProject, speaker: &str) -> SampleInput {
    SampleInput::ReferenceMeaningRequest {
        meaning: Box::new(meaning(p)),
        context: ContextInput {
            speaker: Some(actor(p, speaker)),
            addressee: Some(actor(p, if speaker == "a" { "b" } else { "a" })),
            names: vec![],
        },
    }
}
fn scene(p: &LoadedFiniteProject, mode: &str) -> FiniteCommand {
    let id = SceneId::new(p.project.project_id().clone(), "dialogue").unwrap();
    let prior = p.project.reference_workspace().and_then(|w| w.scene(&id));
    let line = |key: &str, source_id: &str, input| SceneLineRequest {
        id: LineId::new(p.project.project_id().clone(), key).unwrap(),
        source: SceneSource::NewSource {
            source: NewSceneSource {
                id: source_id.into(),
                input,
                annotation: "原始台词".into(),
                source: SourceBinding::BindToResult,
            },
        },
    };
    let lines = match mode {
        "scene-first" => vec![line(
            "one",
            "early-source",
            SampleInput::ReferenceSurfaceText {
                text: "weiser".into(),
                context: ContextInput {
                    speaker: None,
                    addressee: None,
                    names: vec![],
                },
            },
        )],
        // Keep the Line identity, change only Context, and remove the other line.
        "scene-edit" => vec![line("one", "revised-source", input(p, "b"))],
        _ => vec![
            line("one", "source-a", input(p, "a")),
            line("two", "source-b", input(p, "b")),
        ],
    };
    FiniteCommand::ReferenceWorkspace {
        action: ReferenceWorkspaceAction::SaveScene {
            request: SaveScene {
                id,
                expected_revision: prior.map(|r| r.id.clone()),
                label: "双角色场景".into(),
                annotation: "资料不决定句子含义".into(),
                lines,
            },
        },
    }
}
fn typed_request(p: &LoadedFiniteProject, key: &str, command: FiniteCommand) -> FiniteRequest {
    FiniteRequest::reference_request(
        &p.project,
        p.authority.clone(),
        key,
        OperationId::new(key).unwrap(),
        RunId::new(key).unwrap(),
        "作者明确提交",
        command,
    )
    .unwrap()
}
pub(super) fn request(p: &LoadedFiniteProject, mode: &str) -> FiniteRequest {
    let command = match mode {
        "declare" => FiniteCommand::ReferenceWorkspace {
            action: ReferenceWorkspaceAction::DeclareReferent {
                id: actor(p, "a"),
                label: "角色a".into(),
                definition: "独立个体".into(),
            },
        },
        "enable" | "enable-configured" | "enable-old" => {
            language(LanguageAction::EnableReference {
                spec: ReferenceContract::current(),
                pronouns: Some(pair(p, mode)),
            })
        }
        "metadata" => {
            let id = actor(p, "a");
            FiniteCommand::ReferenceWorkspace {
                action: ReferenceWorkspaceAction::UpdateReferent {
                    expected_revision: p
                        .project
                        .reference_workspace()
                        .unwrap()
                        .referent(&id)
                        .unwrap()
                        .id
                        .clone(),
                    id,
                    label: "新显示名".into(),
                    definition: "资料修订".into(),
                },
            }
        }
        "scene-first" | "scene" | "scene-edit" => scene(p, mode),
        "name" => language(LanguageAction::CoinName {
            request: CoinName {
                id: LexemeId::new(p.project.language_id().clone(), "name").unwrap(),
                formation: NameFormation::Root {
                    phones: vec![Segment::A, Segment::P, Segment::A],
                },
                animate: true,
                label: "角色名字".into(),
                definition: "独立名字词项".into(),
            },
        }),
        "deictic" => language(LanguageAction::SetDeicticWords {
            pair: Some(pair(p, "replacement")),
        }),
        "append" => language(LanguageAction::AppendSoundChanges {
            changes: vec![BuiltinChange::IntervocalicVoicing],
        }),
        "workspace" => FiniteCommand::Workspace {
            sample_changes: vec![SampleChange::Add {
                id: "working-source".into(),
                input: input(p, "a"),
                annotation: "工作样例".into(),
                source: SourceBinding::BindToResult,
            }],
        },
        "confirm" => {
            let source = p
                .project
                .reference_workspace()
                .unwrap()
                .source("source-a")
                .unwrap();
            let SampleInput::ReferenceMeaningRequest { meaning, context } = &source.input else {
                panic!()
            };
            FiniteCommand::CanonConfirm {
                id: CanonId::parse("intent").unwrap(),
                sample_id: source.id.clone(),
                expected_source_hash: canon_source_hash(source),
                binding: CanonBinding::ReferenceMeaning {
                    meaning: meaning.clone(),
                    context: context.clone(),
                },
            }
        }
        "revoke" => FiniteCommand::CanonRevoke {
            id: CanonId::parse("intent").unwrap(),
        },
        "fork" => FiniteCommand::ForkBranch {
            branch_id: BranchId::parse("old").unwrap(),
            label: "旧词汇支".into(),
            source_branch: BranchId::main(),
            source_head: p
                .project
                .revisions()
                .iter()
                .find(|r| matches!(r.action, LanguageAction::EnableLexicon { .. }))
                .unwrap()
                .head
                .clone(),
        },
        "select" => FiniteCommand::SelectBranch {
            branch_id: BranchId::main(),
        },
        _ => panic!("unknown Reference mode {mode}"),
    };
    typed_request(p, &format!("reference-{mode}"), command)
}
fn prepared(store: &FiniteProjectStore, profile: ProfileId, mode: &str) -> LoadedFiniteProject {
    let root = if mode == "enable-configured" {
        configured_root_request(profile)
    } else {
        root_with_canon_sources(profile)
    };
    let mut p = store.submit(root).unwrap().loaded;
    if ["declare", "scene-first"].contains(&mode) {
        return p;
    }
    p = store.submit(lexical::request(&p, "enable")).unwrap().loaded;
    if ["enable", "enable-configured"].contains(&mode) {
        return p;
    }
    p = store.submit(request(&p, "enable")).unwrap().loaded;
    for key in ["a", "b"] {
        let command = FiniteCommand::ReferenceWorkspace {
            action: ReferenceWorkspaceAction::DeclareReferent {
                id: actor(&p, key),
                label: key.into(),
                definition: "独立角色".into(),
            },
        };
        p = store
            .submit(typed_request(&p, &format!("prepare-{key}"), command))
            .unwrap()
            .loaded;
    }
    if ["scene-edit", "confirm", "revoke"].contains(&mode) {
        p = store.submit(request(&p, "scene")).unwrap().loaded;
    }
    if mode == "revoke" {
        p = store.submit(request(&p, "confirm")).unwrap().loaded;
    }
    if ["select", "enable-old"].contains(&mode) {
        p = store.submit(request(&p, "fork")).unwrap().loaded;
    }
    p
}

const MODES: [&str; 16] = [
    "declare",
    "scene-first",
    "enable",
    "enable-configured",
    "metadata",
    "name",
    "deictic",
    "scene",
    "scene-edit",
    "confirm",
    "revoke",
    "fork",
    "select",
    "enable-old",
    "append",
    "workspace",
];
const BOUNDARIES: [Boundary; 12] = [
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
];

#[test]
fn reference_v6_mutations_survive_384_real_process_exits() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        for mode in MODES {
            for point in BOUNDARIES {
                let tmp = Temp::new();
                let store = tmp.store();
                let prior = prepared(&store, profile, mode);
                let req = request(&prior, mode);
                let candidate = FiniteTransaction::apply(&prior.project, req.clone())
                    .unwrap()
                    .into_project();
                let output = child(&tmp)
                    .env("TELYSTA_FINITE_REFERENCE_MODE", mode)
                    .env("TELYSTA_FINITE_CRASH_AT", format!("{point:?}"))
                    .output()
                    .unwrap();
                assert_eq!(
                    output.status.code(),
                    Some(77),
                    "{profile:?}/{mode}/{point:?}: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                let cleaned = matches!(point, Boundary::RecoveryRemoved | Boundary::CleanupSynced);
                if !cleaned {
                    let recovery: Recovery =
                        parse(&fs::read(store.path(FINITE_RECOVERY_FILE_NAME)).unwrap()).unwrap();
                    assert_eq!(recovery.schema_version, RECOVERY_SCHEMA_V2);
                    let (_, post) = recovery.validate().unwrap();
                    assert!(post.roots.reference_workspace.is_some());
                }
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
                assert_eq!(
                    store.recover().unwrap(),
                    if cleaned {
                        RecoveryOutcome::NoPendingPublication
                    } else if committed {
                        RecoveryOutcome::Committed
                    } else {
                        RecoveryOutcome::NotPublished
                    }
                );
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
                assert_eq!(
                    store.recover().unwrap(),
                    RecoveryOutcome::NoPendingPublication
                );
            }
            eprintln!("Reference exits complete: {profile:?}/{mode}/12");
        }
    }
}

#[test]
fn reference_missing_corrupt_foreign_or_downgraded_recovery_preserves_material() {
    for fault in [
        "missing-root",
        "corrupt-root",
        "foreign-primary",
        "downgraded-recovery",
    ] {
        let tmp = Temp::new();
        let store = tmp.store();
        let p = prepared(&store, ProfileId::IsolatingSvoV1, "metadata");
        let result = store.submit_with_hook(request(&p, "metadata"), |point| {
            if point == Boundary::Renamed {
                Err(FiniteStorageError::Io("after rename".into()))
            } else {
                Ok(())
            }
        });
        assert!(matches!(
            result,
            Err(FiniteStorageError::CommitOutcomeUnknown(_))
        ));
        let manifest = Manifest::decode(&fs::read(store.path(PROJECT_FILE_NAME)).unwrap()).unwrap();
        let object = store
            .path("objects")
            .join(manifest.roots.reference_workspace.unwrap().as_str());
        match fault {
            "missing-root" => fs::remove_file(object).unwrap(),
            "corrupt-root" => fs::write(object, b"corrupt Reference root").unwrap(),
            "foreign-primary" => {
                fs::write(store.path(PROJECT_FILE_NAME), b"foreign primary").unwrap()
            }
            _ => {
                let path = store.path(FINITE_RECOVERY_FILE_NAME);
                let mut recovery: Recovery = parse(&fs::read(&path).unwrap()).unwrap();
                recovery.schema_version = RECOVERY_SCHEMA.into();
                fs::write(path, json(&recovery).unwrap()).unwrap();
            }
        }
        let primary = fs::read(store.path(PROJECT_FILE_NAME)).unwrap();
        let recovery = fs::read(store.path(FINITE_RECOVERY_FILE_NAME)).unwrap();
        assert!(matches!(
            store.recover(),
            Err(FiniteStorageError::RecoveryRequired(_))
        ));
        assert_eq!(fs::read(store.path(PROJECT_FILE_NAME)).unwrap(), primary);
        assert_eq!(
            fs::read(store.path(FINITE_RECOVERY_FILE_NAME)).unwrap(),
            recovery
        );
    }
}

#[test]
fn reference_oversized_scene_request_is_rejected_before_objects_or_recovery() {
    let tmp = Temp::new();
    let store = tmp.store();
    let p = store.submit(root_request()).unwrap().loaded;
    let before = fs::read(store.path(PROJECT_FILE_NAME)).unwrap();
    let mut req = request(&p, "scene-first");
    if let FiniteCommand::ReferenceWorkspace {
        action: ReferenceWorkspaceAction::SaveScene { request },
    } = &mut req.command
    {
        // Each field is valid on its own, but JSON escaping makes the full
        // recovery record exceed 128 KiB. Exercise storage preflight itself.
        let template = request.lines[0].clone();
        request.lines = (0..16)
            .map(|index| {
                let mut line = template.clone();
                line.id =
                    LineId::new(p.project.project_id().clone(), format!("large-{index}")).unwrap();
                let SceneSource::NewSource { source } = &mut line.source else {
                    panic!()
                };
                source.id = format!("large-{index}");
                source.annotation = "\"".repeat(2048);
                let SampleInput::ReferenceSurfaceText { text, .. } = &mut source.input else {
                    panic!()
                };
                *text = "\"".repeat(2048);
                line
            })
            .collect();
    } else {
        panic!()
    }
    let objects = fs::read_dir(store.path("objects")).unwrap().count();
    assert!(matches!(
        store.submit(req),
        Err(FiniteStorageError::Invalid(_))
    ));
    assert_eq!(fs::read(store.path(PROJECT_FILE_NAME)).unwrap(), before);
    assert_eq!(
        fs::read_dir(store.path("objects")).unwrap().count(),
        objects
    );
    assert!(!store.path(FINITE_PREPARE_FILE_NAME).exists());
    assert!(!store.path(FINITE_RECOVERY_FILE_NAME).exists());
}
