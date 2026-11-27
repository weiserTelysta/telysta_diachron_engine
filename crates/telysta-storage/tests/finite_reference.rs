#![cfg(target_os = "linux")]
//! Actual v6 publications and reloads. Process-exit hooks live in the private
//! storage tests and run only after their executable has been frozen.
use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};
use telysta_core::{
    execution_identity::{OperationId, ProjectId, RunId},
    finite::*,
    preview::{
        history::{BuiltinChange, SpellingMode},
        lexical::{reference::*, *},
        phonology::Segment,
        sound_design::{RootShape, SoundDesign},
        Polarity, Predicate, ProfileId, SpeechAct, Tense,
    },
};
use telysta_storage::finite::{
    FiniteProjectStore, FiniteStorageError, LoadedFiniteProject, RecoveryOutcome,
};
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!(
                "telysta-reference-save-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            )))
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn action(action: LanguageAction) -> FiniteCommand {
    FiniteCommand::Language {
        action,
        sample_changes: vec![],
    }
}
fn request(p: &LoadedFiniteProject, key: &str, c: FiniteCommand) -> FiniteRequest {
    FiniteRequest::reference_request(
        &p.project,
        p.authority.clone(),
        key,
        OperationId::new(key).unwrap(),
        RunId::new(key).unwrap(),
        "作者提交",
        c,
    )
    .unwrap()
}
fn edit(
    store: &FiniteProjectStore,
    p: &LoadedFiniteProject,
    key: &str,
    c: FiniteCommand,
) -> LoadedFiniteProject {
    store.submit(request(p, key, c)).unwrap().loaded
}
fn root(
    store: &FiniteProjectStore,
    profile: ProfileId,
    configured: bool,
) -> (LoadedFiniteProject, FiniteRequest) {
    let spec = if configured {
        RootSpec::configured(
            profile,
            42,
            "reference disk",
            SpellingMode::Phonemic,
            SoundDesign::all_sounds([(RootShape::Cvcv, 1)]),
        )
        .unwrap()
    } else {
        RootSpec::for_profile(profile, 42, "reference disk", SpellingMode::Phonemic).unwrap()
    };
    let r = FiniteRequest::new(
        ProjectId::new("reference-disk").unwrap(),
        LanguageId::new("reference-disk").unwrap(),
        "root",
        OperationId::new("root").unwrap(),
        RunId::new("root").unwrap(),
        None,
        None,
        "root",
        FiniteCommand::Language {
            action: LanguageAction::CreateRoot { spec },
            sample_changes: vec![SampleChange::Add {
                id: "old-source".into(),
                input: SampleInput::SurfaceText {
                    text: "telysta".into(),
                },
                annotation: "old exact source".into(),
                source: SourceBinding::BindToResult,
            }],
        },
    )
    .unwrap();
    (store.submit(r.clone()).unwrap().loaded, r)
}
fn actor(p: &LoadedFiniteProject, key: &str) -> ReferentId {
    ReferentId::new(p.project.project_id().clone(), key).unwrap()
}
fn declare(store: &FiniteProjectStore, p: &LoadedFiniteProject, key: &str) -> LoadedFiniteProject {
    edit(
        store,
        p,
        &format!("declare-{key}"),
        FiniteCommand::ReferenceWorkspace {
            action: ReferenceWorkspaceAction::DeclareReferent {
                id: actor(p, key),
                label: key.into(),
                definition: format!("角色{key}"),
            },
        },
    )
}
fn enable(store: &FiniteProjectStore, p: &LoadedFiniteProject) -> LoadedFiniteProject {
    let r = FiniteRequest::lexical_request(
        &p.project,
        p.authority.clone(),
        "enable-lex",
        OperationId::new("enable-lex").unwrap(),
        RunId::new("enable-lex").unwrap(),
        "lexical",
        action(LanguageAction::EnableLexicon {
            spec: LexicalContract::current(),
        }),
    )
    .unwrap();
    let p = store.submit(r).unwrap().loaded;
    let id = |key| LexemeId::new(p.project.language_id().clone(), key).unwrap();
    let pair = DeicticWords {
        speaker: DeicticWordInput {
            id: id("speaker"),
            phones: vec![Segment::A, Segment::L, Segment::A],
            animate: true,
        },
        addressee: DeicticWordInput {
            id: id("addressee"),
            phones: vec![Segment::U, Segment::T, Segment::U],
            animate: true,
        },
    };
    edit(
        store,
        &p,
        "enable-reference",
        action(LanguageAction::EnableReference {
            spec: ReferenceContract::current(),
            pronouns: Some(pair),
        }),
    )
}
fn context(p: &LoadedFiniteProject, key: &str) -> ContextInput {
    ContextInput {
        speaker: Some(actor(p, key)),
        addressee: Some(actor(p, if key == "a" { "b" } else { "a" })),
        names: vec![],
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
        tense: Tense::Past,
        polarity: Polarity::Negative,
        speech_act: SpeechAct::Statement,
    }
}
fn dialogue(p: &LoadedFiniteProject) -> FiniteCommand {
    FiniteCommand::ReferenceWorkspace {
        action: ReferenceWorkspaceAction::SaveScene {
            request: SaveScene {
                id: SceneId::new(p.project.project_id().clone(), "scene").unwrap(),
                expected_revision: None,
                label: "双角色场景".into(),
                annotation: "说明不是解析提示".into(),
                lines: ["a", "b"]
                    .into_iter()
                    .map(|key| SceneLineRequest {
                        id: LineId::new(p.project.project_id().clone(), format!("line-{key}"))
                            .unwrap(),
                        source: SceneSource::NewSource {
                            source: NewSceneSource {
                                id: format!("source-{key}"),
                                input: SampleInput::ReferenceMeaningRequest {
                                    meaning: Box::new(meaning(p)),
                                    context: context(p, key),
                                },
                                annotation: "原始台词".into(),
                                source: SourceBinding::BindToResult,
                            },
                        },
                    })
                    .collect(),
            },
        },
    }
}
fn evidence(e: SampleEvaluation) -> Value {
    match e {
        SampleEvaluation::Accepted { evidence_json } => {
            serde_json::from_str(&evidence_json).unwrap()
        }
        e => panic!("{e:?}"),
    }
}
fn files(path: &std::path::Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = vec![];
    fn walk(root: &std::path::Path, path: &std::path::Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
        for e in fs::read_dir(path).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                out.push((
                    p.strip_prefix(root).unwrap().to_path_buf(),
                    fs::read(p).unwrap(),
                ));
            }
        }
    }
    walk(path, path, &mut out);
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

#[test]
fn actual_v6_two_profiles_and_root_modes_publish_seven_roots_and_reload_both_roles() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        for configured in [false, true] {
            let dir = Temp::new();
            let store = FiniteProjectStore::new(&dir.0).unwrap();
            let (p, old_request) = root(&store, profile, configured);
            let old = p.project.samples()[0].clone();
            let old_proof = p.project.objects().proof;
            let old_dep = p.project.objects().dependencies;
            let p = declare(&store, &p, "a");
            assert_eq!(p.project.objects().proof, old_proof);
            assert!(p.project.reference_language().is_none());
            let p = declare(&store, &p, "b");
            let p = enable(&store, &p);
            let p = edit(&store, &p, "scene", dialogue(&p));
            let manifest: Value =
                serde_json::from_slice(&fs::read(dir.0.join("project.json")).unwrap()).unwrap();
            assert_eq!(manifest["schemaVersion"], "telysta-finite-project.v6");
            assert_eq!(
                manifest["authorityHashSchema"],
                "telysta-finite-project-authority.v6"
            );
            assert_eq!(manifest["roots"].as_object().unwrap().len(), 7);
            assert_eq!(p.project.objects().dependencies, old_dep);
            assert_eq!(p.project.samples()[0], old);
            assert_eq!(
                manifest["roots"]["referenceWorkspace"],
                serde_json::to_value(
                    p.project
                        .objects()
                        .reference_workspace
                        .as_ref()
                        .unwrap()
                        .hash()
                )
                .unwrap()
            );
            let a = evidence(
                p.project
                    .evaluate_source_at("source-a", p.project.head())
                    .unwrap(),
            );
            let b = evidence(
                p.project
                    .evaluate_source_at("source-b", p.project.head())
                    .unwrap(),
            );
            assert_eq!(a["words"], b["words"]);
            assert_ne!(a["subjectReferent"], b["subjectReferent"]);
            let p = edit(
                &store,
                &p,
                "voice",
                action(LanguageAction::AppendSoundChanges {
                    changes: vec![BuiltinChange::IntervocalicVoicing],
                }),
            );
            let p = edit(
                &store,
                &p,
                "spelling",
                action(LanguageAction::SetSpelling {
                    spelling: SpellingMode::Conservative,
                }),
            );
            let reopened = store.load().unwrap();
            assert_eq!(reopened.authority, p.authority);
            assert_eq!(reopened.project.objects(), p.project.objects());
            assert_eq!(
                evidence(
                    reopened
                        .project
                        .evaluate_source_at("source-a", reopened.project.head())
                        .unwrap()
                )["subjectReferent"],
                serde_json::to_value(actor(&p, "a")).unwrap()
            );
            let before = files(&dir.0);
            let retry = store.submit(old_request).unwrap();
            assert!(retry.replayed);
            assert_eq!(retry.loaded.authority, p.authority);
            assert_eq!(retry.original_result, p.project.ledger()[0].result);
            assert_eq!(files(&dir.0), before);
            assert_eq!(
                store.recover().unwrap(),
                RecoveryOutcome::NoPendingPublication
            );
        }
    }
}

#[test]
fn metadata_changes_cas_authority_without_changing_language_and_invalid_source_publishes_nothing() {
    let dir = Temp::new();
    let store = FiniteProjectStore::new(&dir.0).unwrap();
    let (p, _) = root(&store, ProfileId::IsolatingSvoV1, false);
    let p = enable(&store, &p);
    let p = declare(&store, &p, "a");
    let p = declare(&store, &p, "b");
    let p = edit(&store, &p, "scene", dialogue(&p));
    let source = p
        .project
        .reference_workspace()
        .unwrap()
        .source("source-a")
        .unwrap()
        .clone();
    let id = actor(&p, "a");
    let revision = p
        .project
        .reference_workspace()
        .unwrap()
        .referent(&id)
        .unwrap()
        .id
        .clone();
    let stale = request(
        &p,
        "stale",
        FiniteCommand::ReferenceWorkspace {
            action: ReferenceWorkspaceAction::UpdateReferent {
                id: id.clone(),
                expected_revision: revision.clone(),
                label: "stale".into(),
                definition: "".into(),
            },
        },
    );
    let next = edit(
        &store,
        &p,
        "rename",
        FiniteCommand::ReferenceWorkspace {
            action: ReferenceWorkspaceAction::UpdateReferent {
                id,
                expected_revision: revision,
                label: "new A".into(),
                definition: "updated".into(),
            },
        },
    );
    assert_eq!(p.project.head(), next.project.head());
    assert_eq!(p.project.state_hash(), next.project.state_hash());
    assert_eq!(p.project.objects().proof, next.project.objects().proof);
    assert_ne!(p.authority, next.authority);
    assert_eq!(
        next.project
            .reference_workspace()
            .unwrap()
            .source("source-a")
            .unwrap(),
        &source
    );
    assert!(matches!(
        store.submit(stale),
        Err(FiniteStorageError::WriteConflict)
    ));
    let before = files(&dir.0);
    let bad = FiniteCommand::Workspace {
        sample_changes: vec![SampleChange::Add {
            id: "bad-source".into(),
            input: SampleInput::ReferenceMeaningRequest {
                meaning: Box::new(meaning(&next)),
                context: context(&next, "a"),
            },
            annotation: "".into(),
            source: SourceBinding::Existing {
                head: HistoryHead::parse("f".repeat(64)).unwrap(),
            },
        }],
    };
    assert!(store.submit(request(&next, "bad-source", bad)).is_err());
    assert_eq!(files(&dir.0), before);
    assert_eq!(store.load().unwrap().authority, next.authority);
}
