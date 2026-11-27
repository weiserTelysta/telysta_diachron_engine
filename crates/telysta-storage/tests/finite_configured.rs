//! Real v4 saves under ADR-016; byte compatibility is checked separately using
//! the captured pre-implementation archives, never regenerated expectations.
#![cfg(target_os = "linux")]
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use telysta_core::{
    execution_identity::{OperationId, ProjectId, RunId},
    finite::*,
    preview::{
        history::{BuiltinChange, SpellingMode},
        sound_design::{RootShape, SoundDesign},
        Meaning, Noun, NounPhrase, Number, Polarity, Predicate, ProfileId, SpeechAct, Tense,
    },
};
use telysta_storage::finite::{FiniteProjectStore, LoadedFiniteProject, MANIFEST_SCHEMA_V4};
static COUNTER: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "telysta-configured-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn meaning() -> Meaning {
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
fn root(profile: ProfileId, shape: RootShape) -> FiniteRequest {
    FiniteRequest::new(
        ProjectId::new("configured-save").unwrap(),
        LanguageId::new("configured-save").unwrap(),
        "root",
        OperationId::new("root").unwrap(),
        RunId::new("root").unwrap(),
        None,
        None,
        "作者创建带声音设计的祖语",
        FiniteCommand::Language {
            action: LanguageAction::CreateRoot {
                spec: RootSpec::configured(
                    profile,
                    42,
                    "explicit configured root",
                    SpellingMode::Phonemic,
                    SoundDesign::all_sounds([(shape, 1)]),
                )
                .unwrap(),
            },
            sample_changes: vec![
                SampleChange::Add {
                    id: "source".into(),
                    input: SampleInput::SurfaceText {
                        text: "author-original".into(),
                    },
                    annotation: "原文未决".into(),
                    source: SourceBinding::BindToResult,
                },
                SampleChange::Add {
                    id: "meaning".into(),
                    input: SampleInput::MeaningRequest { meaning: meaning() },
                    annotation: "same-version request".into(),
                    source: SourceBinding::BindToResult,
                },
            ],
        },
    )
    .unwrap()
}
fn next(prior: &LoadedFiniteProject, key: &str, command: FiniteCommand) -> FiniteRequest {
    FiniteRequest::branch_request(
        &prior.project,
        prior.authority.clone(),
        key,
        OperationId::new(key).unwrap(),
        RunId::new(key).unwrap(),
        "显式作者修改",
        command,
    )
    .unwrap()
}
fn language(action: LanguageAction) -> FiniteCommand {
    FiniteCommand::Language {
        action,
        sample_changes: vec![],
    }
}
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn visit(root: &Path, at: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(at).unwrap() {
            let entry = entry.unwrap();
            let p = entry.path();
            if p.is_dir() {
                visit(root, &p, out);
            } else {
                out.insert(
                    p.strip_prefix(root).unwrap().to_owned(),
                    fs::read(p).unwrap(),
                );
            }
        }
    }
    let mut out = BTreeMap::new();
    visit(root, root, &mut out);
    out
}
fn document(object: &CanonicalObject) -> Value {
    serde_json::from_slice(object.bytes()).unwrap()
}
fn assert_v4(root: &Path, loaded: &LoadedFiniteProject) {
    let p = &loaded.project;
    let o = p.objects();
    assert!(p.is_configured());
    assert_eq!(p.command_schema(), COMMAND_SCHEMA_V4);
    assert_eq!(
        p.root_spec().generation(),
        p.bootstrap_language().generation()
    );
    assert_eq!(document(&o.history)["schemaVersion"], HISTORY_SCHEMA_V3);
    assert_eq!(document(&o.ledger)["schemaVersion"], LEDGER_SCHEMA_V4);
    assert_eq!(document(&o.proof)["schemaVersion"], PROOF_SCHEMA_V3);
    let proof: Value =
        serde_json::from_str(document(&o.proof)["materialization"].as_str().unwrap()).unwrap();
    assert_eq!(
        proof["schemaVersion"],
        "telysta-finite-materialization-proof.v3"
    );
    assert_eq!(proof["segmentDefinitions"].as_array().unwrap().len(), 16);
    assert_eq!(
        document(&o.dependencies)["schemaVersion"],
        DEPENDENCIES_SCHEMA_V2
    );
    assert_eq!(
        document(&o.samples)["schemaVersion"],
        if p.has_canon_history() {
            SAMPLES_SCHEMA_V2
        } else {
            SAMPLES_SCHEMA
        }
    );
    let manifest: Value =
        serde_json::from_slice(&fs::read(root.join("project.json")).unwrap()).unwrap();
    assert_eq!(manifest["schemaVersion"], MANIFEST_SCHEMA_V4);
    assert!(p
        .ledger()
        .iter()
        .all(|entry| entry.request.command_schema == COMMAND_SCHEMA_V4));
    let reopened = FiniteProjectStore::new(root).unwrap().load().unwrap();
    assert_eq!(reopened.project.objects(), o);
    assert_eq!(reopened.authority, loaded.authority);
}

#[test]
fn configured_language_survives_workspace_branches_canon_and_old_receipt_retry() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        let tmp = Temp::new();
        let store = FiniteProjectStore::new(&tmp.0).unwrap();
        let original = root(profile, RootShape::Cvcv);
        assert_eq!(original.command_schema, COMMAND_SCHEMA_V4);
        assert!(original.expected_branch.is_none());
        let saved = store.submit(original.clone()).unwrap();
        let receipt = saved.original_result.clone();
        let mut prior = saved.loaded;
        let root_head = prior.project.head().clone();
        let sources = prior.project.samples().to_vec();
        let root_language = prior.project.bootstrap_language().clone();
        assert_eq!(
            prior.project.ledger()[0].run_evidence.rng_stream.as_deref(),
            Some(telysta_core::preview::sound_design::rng_path(profile))
        );
        assert!(prior.project.ledger()[0].run_evidence.consumed_raw_draws >= 20);
        assert_v4(&tmp.0, &prior);
        for (key, command) in [
            (
                "workspace",
                FiniteCommand::Workspace {
                    sample_changes: vec![SampleChange::Add {
                        id: "other".into(),
                        input: SampleInput::SurfaceText {
                            text: "unresolved-other".into(),
                        },
                        annotation: "workspace input".into(),
                        source: SourceBinding::BindToResult,
                    }],
                },
            ),
            (
                "fork",
                FiniteCommand::ForkBranch {
                    branch_id: BranchId::parse("north").unwrap(),
                    label: "北方".into(),
                    source_branch: BranchId::main(),
                    source_head: root_head.clone(),
                },
            ),
            (
                "voice",
                language(LanguageAction::AppendSoundChanges {
                    changes: vec![BuiltinChange::IntervocalicVoicing],
                }),
            ),
            (
                "main",
                FiniteCommand::SelectBranch {
                    branch_id: BranchId::main(),
                },
            ),
            (
                "spelling",
                language(LanguageAction::SetSpelling {
                    spelling: SpellingMode::Conservative,
                }),
            ),
        ] {
            let request = next(&prior, key, command);
            assert_eq!(request.command_schema, COMMAND_SCHEMA_V4);
            let saved = store.submit(request).unwrap();
            saved
                .loaded
                .project
                .verify_extension_of(&prior.project)
                .unwrap();
            prior = saved.loaded;
            assert_v4(&tmp.0, &prior);
        }
        let source = prior
            .project
            .samples()
            .iter()
            .find(|s| s.id == "source")
            .unwrap();
        let confirm = FiniteRequest::canon_request(
            &prior.project,
            prior.authority.clone(),
            "confirm",
            OperationId::new("confirm").unwrap(),
            RunId::new("confirm").unwrap(),
            "仅确认原拼写",
            FiniteCommand::CanonConfirm {
                id: CanonId::parse("intent").unwrap(),
                sample_id: "source".into(),
                expected_source_hash: canon_source_hash(source),
                binding: CanonBinding::UndecidedSpelling {},
            },
        )
        .unwrap();
        assert_eq!(confirm.command_schema, COMMAND_SCHEMA_V4);
        prior = store.submit(confirm).unwrap().loaded;
        assert_v4(&tmp.0, &prior);
        let head = prior.project.head().clone();
        let previous_authority = prior.authority.clone();
        let revoke = next(
            &prior,
            "revoke",
            FiniteCommand::CanonRevoke {
                id: CanonId::parse("intent").unwrap(),
            },
        );
        prior = store.submit(revoke).unwrap().loaded;
        assert_v4(&tmp.0, &prior);
        assert_eq!(&head, prior.project.head());
        assert_ne!(previous_authority, prior.authority);
        assert!(prior.project.canon().unwrap().active().is_empty());
        assert!(prior.project.has_canon_history());
        assert_eq!(&prior.project.samples()[..2], sources.as_slice());
        assert_eq!(
            prior.project.bootstrap_language_at(&root_head).unwrap(),
            &root_language
        );
        let before = files(&tmp.0);
        let mut retry = original;
        retry.operation_id = OperationId::new("retry-op").unwrap();
        retry.run_id = RunId::new("retry-run").unwrap();
        let replayed = store.submit(retry).unwrap();
        assert!(replayed.replayed);
        assert_eq!(replayed.original_result, receipt);
        assert_eq!(replayed.loaded.project.objects(), prior.project.objects());
        assert_eq!(files(&tmp.0), before);
    }
}

#[test]
fn configured_protocol_rejects_wrong_versions_nulls_and_implicit_upgrades_without_writes() {
    let tmp = Temp::new();
    let store = FiniteProjectStore::new(&tmp.0).unwrap();
    let correct = root(ProfileId::AgglutinativeV1, RootShape::Cvcv);
    let raw = serde_json::to_value(&correct).unwrap();
    let mut null = raw.clone();
    null["command"]["action"]["spec"]["generation"] = Value::Null;
    assert!(serde_json::from_value::<FiniteRequest>(null).is_err());
    for schema in [COMMAND_SCHEMA, COMMAND_SCHEMA_V2, COMMAND_SCHEMA_V3] {
        let mut invalid = correct.clone();
        invalid.command_schema = schema.into();
        if schema != COMMAND_SCHEMA {
            invalid.expected_branch = Some(BranchId::main());
        }
        assert!(invalid.validate().is_err());
        assert!(store.submit(invalid).is_err());
        assert!(files(&tmp.0).is_empty());
    }
    let mut missing = raw.clone();
    missing["command"]["action"]["spec"]
        .as_object_mut()
        .unwrap()
        .remove("generation");
    let invalid: FiniteRequest = serde_json::from_value(missing).unwrap();
    assert!(store.submit(invalid).is_err());
    assert!(files(&tmp.0).is_empty());
    let prior = store.submit(correct).unwrap().loaded;
    let before = files(&tmp.0);
    for schema in [COMMAND_SCHEMA, COMMAND_SCHEMA_V2, COMMAND_SCHEMA_V3] {
        let mut invalid = next(
            &prior,
            "downgrade",
            language(LanguageAction::SetSpelling {
                spelling: SpellingMode::Conservative,
            }),
        );
        invalid.command_schema = schema.into();
        if schema == COMMAND_SCHEMA {
            invalid.expected_branch = None;
        }
        assert!(store.submit(invalid).is_err());
        assert_eq!(files(&tmp.0), before);
    }
    let legacy_tmp = Temp::new();
    let legacy_store = FiniteProjectStore::new(&legacy_tmp.0).unwrap();
    let mut old = raw;
    old["commandSchema"] = json!(COMMAND_SCHEMA);
    old["command"]["action"]["spec"]
        .as_object_mut()
        .unwrap()
        .remove("generation");
    let old: FiniteRequest = serde_json::from_value(old).unwrap();
    let old = legacy_store.submit(old).unwrap().loaded;
    let old_files = files(&legacy_tmp.0);
    let mut upgrade = next(
        &old,
        "upgrade",
        language(LanguageAction::SetSpelling {
            spelling: SpellingMode::Conservative,
        }),
    );
    upgrade.command_schema = COMMAND_SCHEMA_V4.into();
    assert!(legacy_store.submit(upgrade).is_err());
    assert_eq!(files(&legacy_tmp.0), old_files);
}

#[test]
fn configured_full_replay_rejects_changed_parameters_dependencies_receipts_and_inactive_state() {
    let tmp = Temp::new();
    let store = FiniteProjectStore::new(&tmp.0).unwrap();
    let mut prior = store
        .submit(root(ProfileId::IsolatingSvoV1, RootShape::Cvcv))
        .unwrap()
        .loaded;
    let origin = prior.project.head().clone();
    prior = store
        .submit(next(
            &prior,
            "fork",
            FiniteCommand::ForkBranch {
                branch_id: BranchId::parse("north").unwrap(),
                label: "north".into(),
                source_branch: BranchId::main(),
                source_head: origin,
            },
        ))
        .unwrap()
        .loaded;
    prior = store
        .submit(next(
            &prior,
            "voice",
            language(LanguageAction::AppendSoundChanges {
                changes: vec![BuiltinChange::IntervocalicVoicing],
            }),
        ))
        .unwrap()
        .loaded;
    prior = store
        .submit(next(
            &prior,
            "main",
            FiniteCommand::SelectBranch {
                branch_id: BranchId::main(),
            },
        ))
        .unwrap()
        .loaded;
    let original = prior.project.objects();
    for area in ["history", "dependencies", "ledger", "proof"] {
        let mut objects = original.clone();
        let object = match area {
            "history" => &mut objects.history,
            "dependencies" => &mut objects.dependencies,
            "ledger" => &mut objects.ledger,
            _ => &mut objects.proof,
        };
        let mut value = document(object);
        match area {
            "history" => {
                value["revisions"][0]["action"]["spec"]["generation"]["phonemes"]["R"] = json!(2)
            }
            "dependencies" => value["generation"]["algorithm"] = json!("unlocked-other-algorithm"),
            "ledger" => value["entries"][0]["runEvidence"]["consumedRawDraws"] = json!(0),
            _ => value["materialization"] = json!("{}"),
        }
        *object = CanonicalObject::from_bytes(serde_json::to_vec(&value).unwrap());
        let error = FiniteProject::load_objects(&objects).unwrap_err();
        assert_ne!(
            error,
            FiniteError::ReplayMismatch("noncanonical object bytes")
        );
    }
    assert_eq!(store.load().unwrap().project.objects(), original);
}

#[test]
fn rejected_vowelless_change_and_same_head_stale_canon_request_do_not_publish() {
    let tmp = Temp::new();
    let store = FiniteProjectStore::new(&tmp.0).unwrap();
    let prior = store
        .submit(root(ProfileId::AgglutinativeV1, RootShape::Cv))
        .unwrap()
        .loaded;
    let before = files(&tmp.0);
    let invalid = next(
        &prior,
        "invalid-loss",
        language(LanguageAction::AppendSoundChanges {
            changes: vec![BuiltinChange::FinalFrontVowelLoss],
        }),
    );
    assert!(store.submit(invalid).is_err());
    assert_eq!(files(&tmp.0), before);
    let stale = next(
        &prior,
        "stale",
        language(LanguageAction::SetSpelling {
            spelling: SpellingMode::Conservative,
        }),
    );
    let source = prior
        .project
        .samples()
        .iter()
        .find(|s| s.id == "source")
        .unwrap();
    let confirmed = store
        .submit(next(
            &prior,
            "confirm",
            FiniteCommand::CanonConfirm {
                id: CanonId::parse("c").unwrap(),
                sample_id: "source".into(),
                expected_source_hash: canon_source_hash(source),
                binding: CanonBinding::UndecidedSpelling {},
            },
        ))
        .unwrap()
        .loaded;
    assert_eq!(confirmed.project.head(), prior.project.head());
    assert_ne!(confirmed.authority, prior.authority);
    let before = files(&tmp.0);
    assert!(store.submit(stale).is_err());
    assert_eq!(files(&tmp.0), before);
}
