use super::*;
use std::{
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};
use telysta_core::{
    execution_identity::{OperationId, RunId},
    finite::{canon_source_hash, CanonBinding, CanonId, SampleChange, SampleInput, SourceBinding},
    preview::{
        history::{BuiltinChange, SpellingMode},
        ProfileId,
    },
};
static COUNTER: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "telysta-finite-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn store(&self) -> FiniteProjectStore {
        FiniteProjectStore::new(&self.0).unwrap()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn root_request() -> FiniteRequest {
    root_request_for(ProfileId::AgglutinativeV1)
}
fn root_request_for(profile: ProfileId) -> FiniteRequest {
    FiniteRequest::new(
        ProjectId::new("storage-test").unwrap(),
        LanguageId::new("storage-test").unwrap(),
        "root",
        OperationId::new("root").unwrap(),
        RunId::new("root").unwrap(),
        None,
        None,
        "author root",
        FiniteCommand::Language {
            action: LanguageAction::CreateRoot {
                spec: RootSpec::for_profile(profile, 42, "creative test", SpellingMode::Phonemic)
                    .unwrap(),
            },
            sample_changes: vec![],
        },
    )
    .unwrap()
}
fn append_request(p: &LoadedFiniteProject, key: &str) -> FiniteRequest {
    FiniteRequest::new(
        p.project.project_id().clone(),
        p.project.language_id().clone(),
        key,
        OperationId::new(key).unwrap(),
        RunId::new(key).unwrap(),
        Some(p.authority.clone()),
        Some(p.project.head().clone()),
        "author change",
        FiniteCommand::Language {
            action: LanguageAction::AppendSoundChanges {
                changes: vec![BuiltinChange::FinalFrontVowelLoss],
            },
            sample_changes: vec![],
        },
    )
    .unwrap()
}
fn branch_request(p: &LoadedFiniteProject, mode: &str) -> FiniteRequest {
    let command = match mode {
        "fork" => FiniteCommand::ForkBranch {
            branch_id: BranchId::parse("north").unwrap(),
            label: "北方".into(),
            source_branch: BranchId::main(),
            source_head: p.project.revisions()[0].head.clone(),
        },
        "append" => FiniteCommand::Language {
            action: LanguageAction::AppendSoundChanges {
                changes: vec![BuiltinChange::FinalFrontVowelLoss],
            },
            sample_changes: vec![],
        },
        "select" => FiniteCommand::SelectBranch {
            branch_id: BranchId::main(),
        },
        _ => panic!("unknown branch test mode"),
    };
    let key = format!("branch-{mode}");
    FiniteRequest::branch_request(
        &p.project,
        p.authority.clone(),
        &key,
        OperationId::new(&key).unwrap(),
        RunId::new(&key).unwrap(),
        "explicit branch test",
        command,
    )
    .unwrap()
}
fn root_with_canon_sources(profile: ProfileId) -> FiniteRequest {
    let mut request = root_request_for(profile);
    if let FiniteCommand::Language { sample_changes, .. } = &mut request.command {
        *sample_changes = ["telysta", "weiser"]
            .into_iter()
            .map(|name| SampleChange::Add {
                id: name.into(),
                input: SampleInput::SurfaceText { text: name.into() },
                annotation: "原拼写保留，含义/读音未定".into(),
                source: SourceBinding::BindToResult,
            })
            .collect();
    }
    request
}
fn canon_request(p: &LoadedFiniteProject, mode: &str) -> FiniteRequest {
    let command = if mode == "revoke" {
        FiniteCommand::CanonRevoke {
            id: CanonId::parse("confirmed-telysta").unwrap(),
        }
    } else {
        let sample_id = if mode == "append" {
            "weiser"
        } else {
            "telysta"
        };
        FiniteCommand::CanonConfirm {
            id: CanonId::parse(format!("confirmed-{sample_id}")).unwrap(),
            sample_id: sample_id.into(),
            expected_source_hash: canon_source_hash(
                p.project
                    .samples()
                    .iter()
                    .find(|s| s.id == sample_id)
                    .unwrap(),
            ),
            binding: CanonBinding::UndecidedSpelling {},
        }
    };
    let key = format!("canon-{mode}");
    FiniteRequest::canon_request(
        &p.project,
        p.authority.clone(),
        &key,
        OperationId::new(&key).unwrap(),
        RunId::new(&key).unwrap(),
        "作者明确确认或撤销",
        command,
    )
    .unwrap()
}
#[test]
fn create_reopen_append_and_old_retry_keep_current_authority() {
    let tmp = Temp::new();
    let store = tmp.store();
    let first = store.submit(root_request()).unwrap();
    assert!(!first.replayed);
    let reopened = tmp.store().load().unwrap();
    assert_eq!(first.loaded.project.objects(), reopened.project.objects());
    assert_eq!(first.loaded.authority, reopened.authority);
    let req = append_request(&reopened, "append");
    let second = store.submit(req.clone()).unwrap();
    assert_ne!(second.loaded.authority, first.loaded.authority);
    assert_eq!(second.loaded.project.revisions().len(), 2);
    let bytes = fs::read(store.path(PROJECT_FILE_NAME)).unwrap();
    let retry = store.submit(root_request()).unwrap();
    assert!(retry.replayed);
    assert_eq!(retry.loaded.authority, second.loaded.authority);
    assert_eq!(retry.original_result, first.original_result);
    assert_eq!(bytes, fs::read(store.path(PROJECT_FILE_NAME)).unwrap());
    assert!(store.submit(req).unwrap().replayed);
    let mut conflicting = root_request();
    conflicting.author_reason = "different author input".into();
    assert!(matches!(
        store.submit(conflicting),
        Err(FiniteStorageError::Core(FiniteError::IdempotencyConflict))
    ));
}
#[test]
fn stale_authority_never_replaces_primary() {
    let tmp = Temp::new();
    let store = tmp.store();
    let root = store.submit(root_request()).unwrap().loaded;
    let a = append_request(&root, "a");
    let b = append_request(&root, "b");
    store.submit(a).unwrap();
    let bytes = fs::read(store.path(PROJECT_FILE_NAME)).unwrap();
    assert_eq!(
        store.submit(b).unwrap_err(),
        FiniteStorageError::WriteConflict
    );
    assert_eq!(fs::read(store.path(PROJECT_FILE_NAME)).unwrap(), bytes);
}
#[test]
fn read_missing_directory_has_no_side_effects() {
    let tmp = Temp::new();
    let absent = tmp.0.join("absent");
    assert!(FiniteProjectStore::new(&absent).unwrap().load().is_err());
    assert!(!absent.exists());
}
#[test]
fn raw_object_corruption_and_closed_manifest_are_rejected() {
    let tmp = Temp::new();
    let store = tmp.store();
    store.submit(root_request()).unwrap();
    let bytes = fs::read(store.path(PROJECT_FILE_NAME)).unwrap();
    let m = Manifest::decode(&bytes).unwrap();
    let object = store.path("objects").join(m.roots.proof.as_str());
    let original = fs::read(&object).unwrap();
    let mut corrupted = original.clone();
    corrupted.push(b' ');
    fs::write(&object, corrupted).unwrap();
    assert!(matches!(store.load(), Err(FiniteStorageError::Core(_))));
    fs::write(object, original).unwrap();
    let mut text = String::from_utf8(bytes.clone()).unwrap();
    text.insert_str(1, "\"schemaVersion\":\"telysta-finite-project.v1\",");
    fs::write(store.path(PROJECT_FILE_NAME), text).unwrap();
    assert!(store.load().is_err());
    let mut value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    value["unexpected"] = serde_json::Value::String("rejected".into());
    fs::write(
        store.path(PROJECT_FILE_NAME),
        serde_json::to_vec(&value).unwrap(),
    )
    .unwrap();
    assert!(store.load().is_err());
}
#[test]
fn every_manifest_field_participates_in_authority() {
    let p = FiniteTransaction::create(root_request())
        .unwrap()
        .into_project();
    let manifest = Manifest::new(&p, &p.objects()).unwrap();
    fn leaves(value: &mut serde_json::Value, path: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
        match value {
            serde_json::Value::Object(m) => {
                for (k, v) in m {
                    path.push(k.clone());
                    leaves(v, path, out);
                    path.pop();
                }
            }
            _ => out.push(path.clone()),
        }
    }
    let mut value = serde_json::to_value(&manifest).unwrap();
    let mut paths = vec![];
    leaves(&mut value, &mut vec![], &mut paths);
    for path in paths {
        if path == ["projectAuthorityHash"] {
            continue;
        }
        let mut modified = value.clone();
        let mut leaf = &mut modified;
        for k in &path {
            leaf = &mut leaf[k];
        }
        // Keep typed IDs/hash strings valid so this actually exercises authority
        // coverage, not merely parsing rejection.
        let s = leaf.as_str().unwrap();
        *leaf = serde_json::Value::String(
            if s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()) {
                if s == "a".repeat(64) {
                    "b".repeat(64)
                } else {
                    "a".repeat(64)
                }
            } else if s.starts_with("telysta:project:") {
                "telysta:project:other".into()
            } else if s.starts_with("telysta:language:") {
                "telysta:language:other".into()
            } else {
                format!("{s}-changed")
            },
        );
        let changed: Manifest = serde_json::from_value(modified).unwrap();
        assert_ne!(
            changed.authority().unwrap(),
            manifest.project_authority_hash,
            "{path:?}"
        );
    }
}
#[test]
fn foreign_primary_during_prepare_is_preserved() {
    let tmp = Temp::new();
    let store = tmp.store();
    let first = store.submit(root_request()).unwrap().loaded;
    let error = store
        .submit_with_hook(append_request(&first, "append"), |boundary| {
            if boundary == Boundary::Prepared {
                fs::write(store.path(PROJECT_FILE_NAME), b"foreign primary").unwrap();
            }
            Ok(())
        })
        .unwrap_err();
    assert!(matches!(error, FiniteStorageError::RecoveryRequired(_)));
    assert_eq!(
        fs::read(store.path(PROJECT_FILE_NAME)).unwrap(),
        b"foreign primary"
    );
    assert!(matches!(
        store.recover(),
        Err(FiniteStorageError::RecoveryRequired(_))
    ));
    assert!(store.path(FINITE_RECOVERY_FILE_NAME).exists());
}

#[test]
fn late_foreign_primary_is_never_overwritten_by_first_publication() {
    let tmp = Temp::new();
    let store = tmp.store();
    let error = store
        .submit_with_hook(root_request(), |point| {
            if point == Boundary::Attempting {
                fs::write(store.path(PROJECT_FILE_NAME), b"late foreign primary").unwrap();
            }
            Ok(())
        })
        .unwrap_err();
    assert!(matches!(error, FiniteStorageError::CommitOutcomeUnknown(_)));
    assert_eq!(
        fs::read(store.path(PROJECT_FILE_NAME)).unwrap(),
        b"late foreign primary"
    );
    assert!(matches!(
        store.recover(),
        Err(FiniteStorageError::RecoveryRequired(_))
    ));
    assert!(store.path(FINITE_RECOVERY_FILE_NAME).exists());
}

#[test]
fn oversized_recovery_input_is_rejected_before_preparation() {
    let tmp = Temp::new();
    let store = tmp.store();
    let mut request = root_request();
    if let FiniteCommand::Language { sample_changes, .. } = &mut request.command {
        sample_changes.push(SampleChange::Add {
            id: "large".into(),
            input: SampleInput::SurfaceText {
                text: "x".repeat(200_000),
            },
            annotation: "".into(),
            source: SourceBinding::BindToResult,
        });
    }
    assert!(matches!(
        store.submit(request),
        Err(FiniteStorageError::Invalid(_))
    ));
    for name in [
        PROJECT_FILE_NAME,
        FINITE_RECOVERY_FILE_NAME,
        FINITE_PREPARE_FILE_NAME,
        "objects",
    ] {
        assert!(!store.path(name).exists());
    }
}

#[test]
fn known_commit_remains_successful_when_housekeeping_fails() {
    for point in [
        Boundary::BeforeCleanup,
        Boundary::CandidateRemoved,
        Boundary::RecoveryRemoved,
        Boundary::CleanupSynced,
    ] {
        let tmp = Temp::new();
        let store = tmp.store();
        let result = store
            .submit_with_hook(root_request(), |at| {
                if at == point {
                    Err(FiniteStorageError::Io("injected housekeeping error".into()))
                } else {
                    Ok(())
                }
            })
            .unwrap();
        assert!(result.cleanup_warning.is_some());
        store.recover().unwrap();
        assert_eq!(store.load().unwrap().authority, result.loaded.authority);
        assert!(store.submit(root_request()).unwrap().replayed);
    }
}

#[test]
fn corrupt_post_graph_and_missing_pre_primary_preserve_recovery() {
    for missing in [true, false] {
        let tmp = Temp::new();
        let store = tmp.store();
        let root = store.submit(root_request()).unwrap().loaded;
        let result = store.submit_with_hook(append_request(&root, "append"), |point| {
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
        if missing {
            fs::remove_file(store.path(PROJECT_FILE_NAME)).unwrap();
        } else {
            let manifest =
                Manifest::decode(&fs::read(store.path(PROJECT_FILE_NAME)).unwrap()).unwrap();
            fs::remove_file(store.path("objects").join(manifest.roots.proof.as_str())).unwrap();
        }
        assert!(matches!(
            store.recover(),
            Err(FiniteStorageError::RecoveryRequired(_))
        ));
        assert!(store.path(FINITE_RECOVERY_FILE_NAME).exists());
    }
}
#[test]
fn legacy_artifacts_and_candidate_without_record_block_creation() {
    for name in [
        PROJECT_RECOVERY_FILE_NAME,
        PROJECT_MIGRATION_JOURNAL_FILE_NAME,
        FINITE_PREPARE_FILE_NAME,
    ] {
        let tmp = Temp::new();
        let store = tmp.store();
        fs::write(store.path(name), b"keep").unwrap();
        assert!(store.submit(root_request()).is_err());
        assert_eq!(fs::read(store.path(name)).unwrap(), b"keep");
        assert!(!store.path(PROJECT_FILE_NAME).exists());
    }
}
#[cfg(unix)]
#[test]
fn links_to_authority_objects_and_root_are_rejected() {
    use std::os::unix::fs::symlink;
    let tmp = Temp::new();
    let store = tmp.store();
    store.submit(root_request()).unwrap();
    let primary = store.path(PROJECT_FILE_NAME);
    let elsewhere = tmp.0.join("elsewhere");
    fs::rename(&primary, &elsewhere).unwrap();
    symlink(&elsewhere, &primary).unwrap();
    assert!(store.load().is_err());
    fs::remove_file(&primary).unwrap();
    fs::rename(&elsewhere, &primary).unwrap();
    let m = Manifest::decode(&fs::read(&primary).unwrap()).unwrap();
    let object = store.path("objects").join(m.roots.history.as_str());
    fs::rename(&object, &elsewhere).unwrap();
    symlink(&elsewhere, &object).unwrap();
    assert!(store.load().is_err());
    let rootlink = tmp.0.with_extension("link");
    symlink(&tmp.0, &rootlink).unwrap();
    assert!(FiniteProjectStore::new(&rootlink).unwrap().load().is_err());
    fs::remove_file(rootlink).unwrap();
}
#[test]
fn crash_child() {
    let Ok(root) = std::env::var("TELYSTA_FINITE_CRASH_ROOT") else {
        return;
    };
    let store = FiniteProjectStore::new(root).unwrap();
    if std::env::var("TELYSTA_FINITE_CHILD_LOCK").is_ok() {
        assert_eq!(store.load().unwrap_err(), FiniteStorageError::WriteLocked);
        return;
    }
    let at = std::env::var("TELYSTA_FINITE_CRASH_AT").unwrap();
    let request = if let Ok(mode) = std::env::var("TELYSTA_FINITE_REFERENCE_MODE") {
        reference::request(&store.load().unwrap(), &mode)
    } else if let Ok(mode) = std::env::var("TELYSTA_FINITE_LEXICAL_MODE") {
        lexical::request(&store.load().unwrap(), &mode)
    } else if let Ok(mode) = std::env::var("TELYSTA_FINITE_CONFIGURED_MODE") {
        if mode == "create" {
            configured_root_request(
                ProfileId::parse(&std::env::var("TELYSTA_FINITE_PROFILE").unwrap()).unwrap(),
            )
        } else {
            configured_request(&store.load().unwrap(), &mode)
        }
    } else if let Ok(mode) = std::env::var("TELYSTA_FINITE_CANON_MODE") {
        canon_request(&store.load().unwrap(), &mode)
    } else if let Ok(mode) = std::env::var("TELYSTA_FINITE_BRANCH_MODE") {
        branch_request(&store.load().unwrap(), &mode)
    } else if std::env::var("TELYSTA_FINITE_CHILD_APPEND").is_ok() {
        append_request(&store.load().unwrap(), "append")
    } else {
        root_request_for(
            ProfileId::parse(&std::env::var("TELYSTA_FINITE_PROFILE").unwrap()).unwrap(),
        )
    };
    store
        .submit_with_hook(request, |point| {
            if format!("{point:?}") == at {
                std::process::exit(77);
            }
            Ok(())
        })
        .unwrap();
    panic!("fault boundary was not reached");
}

mod lexical;
mod reference;

fn configured_root_request(profile: ProfileId) -> FiniteRequest {
    use telysta_core::preview::sound_design::{RootShape, SoundDesign};
    let mut request = root_with_canon_sources(profile);
    if let FiniteCommand::Language {
        action: LanguageAction::CreateRoot { spec },
        ..
    } = &mut request.command
    {
        *spec = RootSpec::configured(
            profile,
            42,
            "configured crash fixture",
            SpellingMode::Phonemic,
            SoundDesign::all_sounds([(RootShape::Cvcv, 1)]),
        )
        .unwrap();
    }
    request.command_schema = COMMAND_SCHEMA_V4.into();
    request.validate().unwrap();
    request
}
fn configured_request(prior: &LoadedFiniteProject, mode: &str) -> FiniteRequest {
    if ["confirm", "revoke"].contains(&mode) {
        return canon_request(prior, mode);
    }
    if ["fork", "select"].contains(&mode) {
        return branch_request(prior, mode);
    }
    let command = if mode == "append" {
        FiniteCommand::Language {
            action: LanguageAction::AppendSoundChanges {
                changes: vec![BuiltinChange::IntervocalicVoicing],
            },
            sample_changes: vec![],
        }
    } else if mode == "workspace" {
        FiniteCommand::Workspace {
            sample_changes: vec![SampleChange::Add {
                id: "configured-workspace".into(),
                input: SampleInput::SurfaceText {
                    text: "unresolved addition".into(),
                },
                annotation: "saved sample".into(),
                source: SourceBinding::BindToResult,
            }],
        }
    } else {
        panic!("unknown configured crash mode")
    };
    let key = format!("configured-{mode}");
    FiniteRequest::branch_request(
        &prior.project,
        prior.authority.clone(),
        &key,
        OperationId::new(&key).unwrap(),
        RunId::new(&key).unwrap(),
        "configured publication check",
        command,
    )
    .unwrap()
}

#[test]
fn configured_v4_creation_and_all_commit_kinds_survive_real_process_exits() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        for mode in [
            "create",
            "append",
            "workspace",
            "fork",
            "select",
            "confirm",
            "revoke",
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
                let mut prior = if mode == "create" {
                    None
                } else {
                    Some(
                        store
                            .submit(configured_root_request(profile))
                            .unwrap()
                            .loaded,
                    )
                };
                if mode == "select" {
                    let before = prior.as_ref().unwrap();
                    prior = Some(
                        store
                            .submit(configured_request(before, "fork"))
                            .unwrap()
                            .loaded,
                    );
                }
                if mode == "revoke" {
                    let before = prior.as_ref().unwrap();
                    prior = Some(
                        store
                            .submit(configured_request(before, "confirm"))
                            .unwrap()
                            .loaded,
                    );
                }
                let request = prior.as_ref().map_or_else(
                    || configured_root_request(profile),
                    |p| configured_request(p, mode),
                );
                assert_eq!(request.command_schema, COMMAND_SCHEMA_V4);
                let candidate = if let Some(p) = &prior {
                    FiniteTransaction::apply(&p.project, request.clone()).unwrap()
                } else {
                    FiniteTransaction::create(request.clone()).unwrap()
                }
                .into_project();
                let output = child(&tmp)
                    .env("TELYSTA_FINITE_CONFIGURED_MODE", mode)
                    .env("TELYSTA_FINITE_PROFILE", profile.as_str())
                    .env("TELYSTA_FINITE_CRASH_AT", format!("{point:?}"))
                    .output()
                    .unwrap();
                assert_eq!(
                    output.status.code(),
                    Some(77),
                    "{profile:?}/{mode}/{point:?}: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                // The first publication may have been interrupted around the
                // no-replace link. Preserve this existing unknown-outcome
                // contract rather than guessing that absence proves failure.
                if mode == "create" && point == Boundary::Attempting {
                    assert!(matches!(
                        store.recover(),
                        Err(FiniteStorageError::RecoveryRequired(_))
                    ));
                    assert!(!store.path(PROJECT_FILE_NAME).exists());
                    assert!(store.path(FINITE_RECOVERY_FILE_NAME).exists());
                    assert!(matches!(
                        store.submit(request),
                        Err(FiniteStorageError::RecoveryRequired(_))
                    ));
                    continue;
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
                    if matches!(point, Boundary::RecoveryRemoved | Boundary::CleanupSynced) {
                        RecoveryOutcome::NoPendingPublication
                    } else if committed {
                        RecoveryOutcome::Committed
                    } else {
                        RecoveryOutcome::NotPublished
                    }
                );
                if committed {
                    let loaded = store.load().unwrap();
                    assert_eq!(loaded.project.objects(), candidate.objects());
                } else if let Some(p) = &prior {
                    let loaded = store.load().unwrap();
                    assert_eq!(loaded.project.objects(), p.project.objects());
                    assert_eq!(loaded.authority, p.authority);
                } else {
                    assert!(!tmp.0.join(PROJECT_FILE_NAME).exists());
                }
                let retry = store.submit(request).unwrap();
                assert_eq!(retry.replayed, committed);
                assert_eq!(retry.loaded.project.objects(), candidate.objects());
                assert!(retry.loaded.project.is_configured());
                assert_eq!(store.load().unwrap().project.objects(), candidate.objects());
            }
        }
    }
}
fn child(tmp: &Temp) -> Command {
    let mut cmd = Command::new(std::env::current_exe().unwrap());
    cmd.args(["--exact", "finite::tests::crash_child", "--nocapture"])
        .env("TELYSTA_FINITE_CRASH_ROOT", &tmp.0);
    cmd
}
#[test]
fn real_process_exit_at_every_publication_boundary_preserves_known_or_unknown_outcome() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        for append in [false, true] {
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
                let before = if append {
                    Some(store.submit(root_request_for(profile)).unwrap().loaded)
                } else {
                    None
                };
                let mut cmd = child(&tmp);
                cmd.env("TELYSTA_FINITE_PROFILE", profile.as_str());
                cmd.env("TELYSTA_FINITE_CRASH_AT", format!("{point:?}"));
                if append {
                    cmd.env("TELYSTA_FINITE_CHILD_APPEND", "1");
                }
                let output = cmd.output().unwrap();
                assert_eq!(
                    output.status.code(),
                    Some(77),
                    "{point:?}: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                if !append && point == Boundary::Attempting {
                    assert!(matches!(
                        store.recover(),
                        Err(FiniteStorageError::RecoveryRequired(_))
                    ));
                    assert!(!store.path(PROJECT_FILE_NAME).exists());
                    assert!(store.path(FINITE_RECOVERY_FILE_NAME).exists());
                    continue;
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
                    if matches!(point, Boundary::RecoveryRemoved | Boundary::CleanupSynced) {
                        RecoveryOutcome::NoPendingPublication
                    } else if committed {
                        RecoveryOutcome::Committed
                    } else {
                        RecoveryOutcome::NotPublished
                    },
                    "{point:?} append={append}"
                );
                if append || committed {
                    let loaded = store.load().unwrap();
                    assert_eq!(
                        loaded.project.revisions().len(),
                        if append && committed { 2 } else { 1 }
                    );
                    if !committed {
                        assert_eq!(loaded.authority, before.as_ref().unwrap().authority);
                    }
                    if committed {
                        let req = if append {
                            append_request(before.as_ref().unwrap(), "append")
                        } else {
                            root_request_for(profile)
                        };
                        assert!(store.submit(req).unwrap().replayed);
                    }
                } else {
                    assert!(!store.path(PROJECT_FILE_NAME).exists());
                    assert!(!store.submit(root_request_for(profile)).unwrap().replayed);
                }
            }
        }
    }
}

#[test]
fn shared_lease_is_enforced_across_real_processes() {
    let tmp = Temp::new();
    let store = tmp.store();
    store.submit(root_request()).unwrap();
    let lock_path = store.path(crate::PROJECT_WRITE_LOCK_FILE_NAME);
    let lease = store.lease().unwrap();
    let output = child(&tmp)
        .env("TELYSTA_FINITE_CHILD_LOCK", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    drop(lease);
    assert!(store.load().is_ok());
    assert!(lock_path.is_file());
}

#[test]
fn branch_upgrade_append_and_selection_survive_every_real_process_exit_boundary() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        for mode in ["fork", "append", "select"] {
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
                let mut prior = store.submit(root_request_for(profile)).unwrap().loaded;
                if mode == "fork" {
                    prior = store
                        .submit(append_request(&prior, "old-change"))
                        .unwrap()
                        .loaded;
                } else {
                    prior = store.submit(branch_request(&prior, "fork")).unwrap().loaded;
                    if mode == "select" {
                        prior = store
                            .submit(branch_request(&prior, "append"))
                            .unwrap()
                            .loaded;
                    }
                }
                let req = branch_request(&prior, mode);
                let candidate = FiniteTransaction::apply(&prior.project, req.clone())
                    .unwrap()
                    .into_project();
                let output = child(&tmp)
                    .env("TELYSTA_FINITE_BRANCH_MODE", mode)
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
                let outcome = store.recover().unwrap();
                assert_eq!(
                    outcome,
                    if matches!(point, Boundary::RecoveryRemoved | Boundary::CleanupSynced) {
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
                assert_eq!(loaded.project.is_branched(), mode != "fork" || committed);
                let retry = store.submit(req).unwrap();
                assert_eq!(retry.replayed, committed);
                assert_eq!(retry.loaded.project.objects(), candidate.objects());
            }
        }
    }
}

#[test]
fn same_head_branch_selection_still_conflicts_on_authority_and_v2_version_is_bound() {
    let tmp = Temp::new();
    let store = tmp.store();
    let root = store.submit(root_request()).unwrap().loaded;
    let north = store.submit(branch_request(&root, "fork")).unwrap().loaded;
    let stale = branch_request(&north, "append");
    let main = store
        .submit(branch_request(&north, "select"))
        .unwrap()
        .loaded;
    assert_eq!(main.project.head(), north.project.head());
    assert_ne!(main.authority, north.authority);
    let before = fs::read(store.path(PROJECT_FILE_NAME)).unwrap();
    assert_eq!(
        store.submit(stale).unwrap_err(),
        FiniteStorageError::WriteConflict
    );
    assert_eq!(fs::read(store.path(PROJECT_FILE_NAME)).unwrap(), before);
    let mut manifest = Manifest::decode(&before).unwrap();
    assert_eq!(manifest.schema_version, MANIFEST_SCHEMA_V2);
    manifest.schema_version = MANIFEST_SCHEMA.into();
    manifest.authority_hash_schema = AUTHORITY_SCHEMA.into();
    manifest.origin.schema_version = MANIFEST_SCHEMA.into();
    manifest.project_authority_hash = manifest.authority().unwrap();
    fs::write(store.path(PROJECT_FILE_NAME), json(&manifest).unwrap()).unwrap();
    assert!(store.load().is_err());
}

#[test]
fn canon_upgrades_reopens_and_uses_authority_even_when_language_head_is_unchanged() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        for branched in [false, true] {
            let tmp = Temp::new();
            let store = tmp.store();
            let root_request = root_with_canon_sources(profile);
            let root = store.submit(root_request.clone()).unwrap();
            let mut prior = root.loaded.clone();
            if branched {
                prior = store.submit(branch_request(&prior, "fork")).unwrap().loaded;
            }
            let first_request = canon_request(&prior, "confirm");
            let first = store.submit(first_request.clone()).unwrap().loaded;
            assert_eq!(first.project.head(), prior.project.head());
            assert_eq!(first.project.state_hash(), prior.project.state_hash());
            assert_ne!(first.authority, prior.authority);
            assert_eq!(first.project.objects().proof, prior.project.objects().proof);
            assert_eq!(first.project.samples(), prior.project.samples());
            let manifest_bytes = fs::read(store.path(PROJECT_FILE_NAME)).unwrap();
            let manifest = Manifest::decode(&manifest_bytes).unwrap();
            assert_eq!(manifest.schema_version, MANIFEST_SCHEMA_V3);
            assert_eq!(manifest.authority_hash_schema, AUTHORITY_SCHEMA_V3);
            assert_eq!(
                store
                    .load()
                    .unwrap()
                    .project
                    .canon()
                    .unwrap()
                    .active()
                    .len(),
                1
            );
            let retry = store.submit(root_request).unwrap();
            assert!(retry.replayed);
            assert_eq!(retry.original_result, root.original_result);
            assert_eq!(retry.loaded.authority, first.authority);
            let stale = canon_request(&prior, "append");
            assert_eq!(
                store.submit(stale).unwrap_err(),
                FiniteStorageError::WriteConflict
            );
            let mut remove = canon_request(&first, "remove");
            remove.command = FiniteCommand::Workspace {
                sample_changes: vec![SampleChange::Remove {
                    id: "telysta".into(),
                }],
            };
            assert!(store.submit(remove).is_err());
            assert_eq!(
                fs::read(store.path(PROJECT_FILE_NAME)).unwrap(),
                manifest_bytes
            );
            let revoked = store
                .submit(canon_request(&first, "revoke"))
                .unwrap()
                .loaded;
            let retry = store.submit(first_request).unwrap();
            assert!(retry.replayed);
            assert!(retry.loaded.project.canon().unwrap().active().is_empty());
            assert_eq!(retry.loaded.authority, revoked.authority);
            let mut removed = canon_request(&revoked, "remove");
            removed.command = FiniteCommand::Workspace {
                sample_changes: vec![SampleChange::Remove {
                    id: "telysta".into(),
                }],
            };
            let removed = store.submit(removed).unwrap().loaded;
            assert_eq!(removed.project.samples().len(), 1);
            assert_eq!(
                store
                    .load()
                    .unwrap()
                    .project
                    .canon()
                    .unwrap()
                    .decisions()
                    .len(),
                2
            );
            let mut downgraded =
                Manifest::decode(&fs::read(store.path(PROJECT_FILE_NAME)).unwrap()).unwrap();
            downgraded.schema_version = if branched {
                MANIFEST_SCHEMA_V2
            } else {
                MANIFEST_SCHEMA
            }
            .into();
            downgraded.authority_hash_schema = if branched {
                AUTHORITY_SCHEMA_V2
            } else {
                AUTHORITY_SCHEMA
            }
            .into();
            downgraded.origin.schema_version = downgraded.schema_version.clone();
            downgraded.project_authority_hash = downgraded.authority().unwrap();
            fs::write(store.path(PROJECT_FILE_NAME), json(&downgraded).unwrap()).unwrap();
            assert!(store.load().is_err());
        }
    }
}

#[test]
fn canon_v1_v2_upgrades_appends_and_revocations_survive_real_process_exits() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        for mode in ["upgrade-linear", "upgrade-branched", "append", "revoke"] {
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
                let mut prior = store
                    .submit(root_with_canon_sources(profile))
                    .unwrap()
                    .loaded;
                if mode == "upgrade-branched" {
                    prior = store.submit(branch_request(&prior, "fork")).unwrap().loaded;
                }
                if ["append", "revoke"].contains(&mode) {
                    prior = store
                        .submit(canon_request(&prior, "confirm"))
                        .unwrap()
                        .loaded;
                }
                let req = canon_request(&prior, mode);
                let candidate = FiniteTransaction::apply(&prior.project, req.clone())
                    .unwrap()
                    .into_project();
                let output = child(&tmp)
                    .env("TELYSTA_FINITE_CANON_MODE", mode)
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
                assert_eq!(
                    store.recover().unwrap(),
                    if matches!(point, Boundary::RecoveryRemoved | Boundary::CleanupSynced) {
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
                assert_eq!(
                    loaded.project.has_canon_history(),
                    prior.project.has_canon_history() || committed
                );
                if !committed {
                    assert_eq!(loaded.authority, prior.authority);
                }
                let retry = store.submit(req).unwrap();
                assert_eq!(retry.replayed, committed);
                assert_eq!(retry.loaded.project.objects(), candidate.objects());
            }
        }
    }
}
