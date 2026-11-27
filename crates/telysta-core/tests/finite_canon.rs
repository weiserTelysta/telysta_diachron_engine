use serde_json::{json, Value};
use telysta_core::{
    execution_identity::{OperationId, ProjectId, RunId},
    finite::*,
    preview::{
        history::{BuiltinChange, SpellingMode},
        ProfileId,
    },
};

fn root(profile: ProfileId) -> (FiniteProject, FiniteRequest) {
    let request = FiniteRequest::new(
        ProjectId::new("canon-test").unwrap(),
        LanguageId::new("canon-test").unwrap(),
        "root",
        OperationId::new("root").unwrap(),
        RunId::new("root").unwrap(),
        None,
        None,
        "作者创建祖语",
        FiniteCommand::Language {
            action: LanguageAction::CreateRoot {
                spec: RootSpec::for_profile(profile, 42, "canon tests", SpellingMode::Phonemic)
                    .unwrap(),
            },
            sample_changes: ["telysta", "weiser"]
                .into_iter()
                .map(|name| SampleChange::Add {
                    id: name.into(),
                    input: SampleInput::SurfaceText { text: name.into() },
                    annotation: "含义/读音未定".into(),
                    source: SourceBinding::BindToResult,
                })
                .collect(),
        },
    )
    .unwrap();
    (
        FiniteTransaction::create(request.clone())
            .unwrap()
            .into_project(),
        request,
    )
}
fn authority() -> FiniteAuthorityHash {
    FiniteAuthorityHash::parse("a".repeat(64)).unwrap()
}
fn request(project: &FiniteProject, key: &str, command: FiniteCommand) -> FiniteRequest {
    FiniteRequest::canon_request(
        project,
        authority(),
        key,
        OperationId::new(key).unwrap(),
        RunId::new(key).unwrap(),
        "作者明确决定",
        command,
    )
    .unwrap()
}
fn confirm(project: &FiniteProject, id: &str, sample: &str) -> FiniteCommand {
    FiniteCommand::CanonConfirm {
        id: CanonId::parse(id).unwrap(),
        sample_id: sample.into(),
        expected_source_hash: canon_source_hash(
            project.samples().iter().find(|s| s.id == sample).unwrap(),
        ),
        binding: CanonBinding::UndecidedSpelling {},
    }
}
fn apply(project: &FiniteProject, key: &str, command: FiniteCommand) -> FiniteProject {
    FiniteTransaction::apply(project, request(project, key, command))
        .unwrap()
        .into_project()
}
fn fork(project: &FiniteProject) -> FiniteProject {
    let command = FiniteCommand::ForkBranch {
        branch_id: BranchId::parse("north").unwrap(),
        label: "北方".into(),
        source_branch: project.active_branch(),
        source_head: project.head().clone(),
    };
    let request = if project.has_canon_history() {
        request(project, "fork", command)
    } else {
        FiniteRequest::branch_request(
            project,
            authority(),
            "fork",
            OperationId::new("fork").unwrap(),
            RunId::new("fork").unwrap(),
            "独立分支",
            command,
        )
        .unwrap()
    };
    FiniteTransaction::apply(project, request)
        .unwrap()
        .into_project()
}

#[test]
fn confirmation_and_revocation_are_workspace_only_and_replay_every_decision() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        let (root, _) = root(profile);
        let original = root.objects();
        let confirmed = apply(&root, "confirm", confirm(&root, "name", "telysta"));
        assert!(confirmed.has_canon_history());
        assert!(!confirmed.is_branched());
        let objects = confirmed.objects();
        assert_eq!(objects.history, original.history);
        assert_eq!(objects.proof, original.proof);
        assert_eq!(objects.dependencies, original.dependencies);
        assert_ne!(objects.ledger, original.ledger);
        assert_ne!(objects.samples, original.samples);
        assert_eq!(confirmed.samples(), root.samples());
        let doc: Value = serde_json::from_slice(objects.samples.bytes()).unwrap();
        assert_eq!(doc["schemaVersion"], SAMPLES_SCHEMA_V2);
        assert_eq!(
            serde_json::from_slice::<Value>(objects.ledger.bytes()).unwrap()["schemaVersion"],
            LEDGER_SCHEMA_V3
        );
        assert_eq!(
            confirmed.canon().unwrap().active()[0].source,
            root.samples()[0]
        );
        assert!(matches!(
            confirmed.canon().unwrap().active()[0]
                .source
                .original_evaluation,
            SampleEvaluation::Gap { .. }
        ));
        assert_eq!(
            FiniteProject::load_objects(&objects).unwrap().objects(),
            objects
        );
        let revoked = apply(
            &confirmed,
            "revoke",
            FiniteCommand::CanonRevoke {
                id: CanonId::parse("name").unwrap(),
            },
        );
        assert!(revoked.has_canon_history());
        assert!(revoked.canon().unwrap().active().is_empty());
        assert_eq!(revoked.canon().unwrap().decisions().len(), 2);
        assert!(revoked
            .canon()
            .unwrap()
            .decisions()
            .starts_with(confirmed.canon().unwrap().decisions()));
        assert_eq!(revoked.objects().history, original.history);
        assert_eq!(
            FiniteProject::load_objects(&revoked.objects())
                .unwrap()
                .objects(),
            revoked.objects()
        );
    }
}

#[test]
fn active_sources_cannot_be_deleted_even_in_a_language_commit() {
    let (root, _) = root(ProfileId::AgglutinativeV1);
    let project = apply(&root, "confirm", confirm(&root, "name", "telysta"));
    for command in [
        FiniteCommand::Workspace {
            sample_changes: vec![SampleChange::Remove {
                id: "telysta".into(),
            }],
        },
        FiniteCommand::Language {
            action: LanguageAction::AppendSoundChanges {
                changes: vec![BuiltinChange::IntervocalicVoicing],
            },
            sample_changes: vec![SampleChange::Remove {
                id: "telysta".into(),
            }],
        },
    ] {
        assert!(FiniteTransaction::apply(&project, request(&project, "remove", command)).is_err());
    }
    let revoked = apply(
        &project,
        "revoke",
        FiniteCommand::CanonRevoke {
            id: CanonId::parse("name").unwrap(),
        },
    );
    let removed = apply(
        &revoked,
        "remove",
        FiniteCommand::Workspace {
            sample_changes: vec![SampleChange::Remove {
                id: "telysta".into(),
            }],
        },
    );
    assert_eq!(removed.samples().len(), 1);
    assert_eq!(
        removed.canon().unwrap().decisions(),
        revoked.canon().unwrap().decisions()
    );
    assert_eq!(
        FiniteProject::load_objects(&removed.objects())
            .unwrap()
            .objects(),
        removed.objects()
    );
    let reuse = FiniteCommand::Workspace {
        sample_changes: vec![SampleChange::Add {
            id: "telysta".into(),
            input: SampleInput::SurfaceText {
                text: "different".into(),
            },
            annotation: String::new(),
            source: SourceBinding::BindToResult,
        }],
    };
    assert!(FiniteTransaction::apply(&removed, request(&removed, "reuse", reuse)).is_err());
}

#[test]
fn canon_and_branch_versions_are_independent_in_both_activation_orders() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        for branch_first in [false, true] {
            let (root, _) = root(profile);
            let mut project = if branch_first {
                fork(&root)
            } else {
                root.clone()
            };
            project = apply(&project, "confirm", confirm(&project, "name", "telysta"));
            let at = project.canon().unwrap().active()[0].at.clone();
            if !branch_first {
                project = fork(&project);
            }
            project = apply(
                &project,
                "voice",
                FiniteCommand::Language {
                    action: LanguageAction::AppendSoundChanges {
                        changes: vec![BuiltinChange::IntervocalicVoicing],
                    },
                    sample_changes: vec![],
                },
            );
            project = apply(
                &project,
                "main",
                FiniteCommand::SelectBranch {
                    branch_id: BranchId::main(),
                },
            );
            assert!(project.has_canon_history());
            assert!(project.is_branched());
            assert_eq!(project.canon().unwrap().active()[0].at, at);
            assert_eq!(
                project.canon().unwrap().active()[0].source,
                root.samples()[0]
            );
            let objects = project.objects();
            assert_eq!(
                serde_json::from_slice::<Value>(objects.history.bytes()).unwrap()["schemaVersion"],
                HISTORY_SCHEMA_V2
            );
            assert_eq!(
                serde_json::from_slice::<Value>(objects.ledger.bytes()).unwrap()["schemaVersion"],
                LEDGER_SCHEMA_V3
            );
            assert_eq!(
                FiniteProject::load_objects(&objects).unwrap().objects(),
                objects
            );
        }
    }
}

#[test]
fn exact_old_retries_precede_version_checks_and_never_roll_back_canon() {
    let (root, old_root) = root(ProfileId::AgglutinativeV1);
    let first = request(&root, "confirm", confirm(&root, "name", "telysta"));
    let confirmed = FiniteTransaction::apply(&root, first.clone())
        .unwrap()
        .into_project();
    let current = apply(&confirmed, "second", confirm(&confirmed, "other", "weiser"));
    for retry in [old_root, first.clone()] {
        let tx = FiniteTransaction::apply(&current, retry).unwrap();
        assert!(tx.is_replay());
        assert_eq!(tx.project().objects(), current.objects());
    }
    let mut conflict = first;
    conflict.author_reason = "different".into();
    assert_eq!(
        FiniteTransaction::apply(&current, conflict).unwrap_err(),
        FiniteError::IdempotencyConflict
    );
    let command = FiniteCommand::Language {
        action: LanguageAction::SetSpelling {
            spelling: SpellingMode::Conservative,
        },
        sample_changes: vec![],
    };
    assert!(FiniteTransaction::apply(&root, request(&root, "implicit", command.clone())).is_err());
    for schema in [COMMAND_SCHEMA, COMMAND_SCHEMA_V2] {
        let mut input = request(&current, "old-version", command.clone());
        input.command_schema = schema.into();
        if schema == COMMAND_SCHEMA {
            input.expected_branch = None;
        }
        assert!(FiniteTransaction::apply(&current, input).is_err());
    }
}

#[test]
fn loader_reconstructs_revoked_history_and_rejects_canon_and_version_tampering() {
    let (root, _) = root(ProfileId::AgglutinativeV1);
    let confirmed = apply(&root, "confirm", confirm(&root, "name", "telysta"));
    let project = apply(
        &confirmed,
        "revoke",
        FiniteCommand::CanonRevoke {
            id: CanonId::parse("name").unwrap(),
        },
    );
    for index in 0..7 {
        let mut objects = project.objects();
        let mut samples: Value = serde_json::from_slice(objects.samples.bytes()).unwrap();
        match index {
            0 => samples["schemaVersion"] = json!(SAMPLES_SCHEMA),
            1 => samples["canon"] = Value::Null,
            2 => {
                samples["canon"]["decisions"][0]["confirmation"]["source"]["input"]["text"] =
                    json!("forged")
            }
            3 => samples["canon"]["decisions"][1]["id"] = json!("foreign"),
            4 => samples["canon"]["decisions"]
                .as_array_mut()
                .unwrap()
                .pop()
                .map(|_| ())
                .unwrap(),
            5 => {
                let mut ledger: Value = serde_json::from_slice(objects.ledger.bytes()).unwrap();
                ledger["schemaVersion"] = json!(LEDGER_SCHEMA);
                objects.ledger = CanonicalObject::from_bytes(serde_json::to_vec(&ledger).unwrap());
            }
            _ => {
                samples["canon"]["decisions"][0]["confirmation"]["binding"]["pronunciation"] =
                    json!("invented")
            }
        }
        if index != 5 {
            objects.samples = CanonicalObject::from_bytes(serde_json::to_vec(&samples).unwrap());
        }
        assert!(
            FiniteProject::load_objects(&objects).is_err(),
            "tamper {index}"
        );
    }
}
