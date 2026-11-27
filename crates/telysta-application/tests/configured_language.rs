//! ADR-016 projections use the saved configured language, including its actual
//! ancestor, and do not infer canon/branch state from the highest schema.
#![cfg(target_os = "linux")]
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use telysta_application::{
    finite::{finite_project, FiniteProjectResponse},
    preview::preview_language,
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
use telysta_storage::finite::FiniteProjectStore;
static COUNTER: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!(
            "telysta-configured-app-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        )))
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
fn design() -> SoundDesign {
    let mut design = SoundDesign::all_sounds([(RootShape::Cvcv, 1), (RootShape::Cvc, 2)]);
    design
        .phonemes
        .insert(telysta_core::preview::phonology::Segment::L, 16);
    design
}
fn root(profile: ProfileId) -> FiniteRequest {
    FiniteRequest::new(
        ProjectId::new("configured-app").unwrap(),
        LanguageId::new("configured-app").unwrap(),
        "root",
        OperationId::new("root").unwrap(),
        RunId::new("root").unwrap(),
        None,
        None,
        "author chooses sounds",
        FiniteCommand::Language {
            action: LanguageAction::CreateRoot {
                spec: RootSpec::configured(
                    profile,
                    42,
                    "author origin",
                    SpellingMode::Phonemic,
                    design(),
                )
                .unwrap(),
            },
            sample_changes: vec![SampleChange::Add {
                id: "source".into(),
                input: SampleInput::SurfaceText {
                    text: "author-original".into(),
                },
                annotation: "含义未决".into(),
                source: SourceBinding::BindToResult,
            }],
        },
    )
    .unwrap()
}
fn call(path: &Path, schema: u8, mut action: Value, query: Value) -> FiniteProjectResponse {
    action["projectRoot"] = json!(path);
    finite_project(
        &json!({
            "schemaVersion":format!("telysta-finite-project-request.v{schema}"),
            "action":action, "query":query,
        })
        .to_string(),
    )
    .unwrap()
    .data
}
fn submit(path: &Path, request: &FiniteRequest) -> FiniteProjectResponse {
    call(
        path,
        1,
        json!({"kind":"submit", "request":request}),
        Value::Null,
    )
}
fn open(path: &Path) -> FiniteProjectResponse {
    call(
        path,
        1,
        json!({"kind":"open"}),
        json!({"meaning":meaning(), "analyzeText":null}),
    )
}
fn next(path: &Path, key: &str, command: FiniteCommand) -> FiniteRequest {
    let loaded = FiniteProjectStore::new(path).unwrap().load().unwrap();
    FiniteRequest::branch_request(
        &loaded.project,
        loaded.authority,
        key,
        OperationId::new(key).unwrap(),
        RunId::new(key).unwrap(),
        "author change",
        command,
    )
    .unwrap()
}
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn visit(root: &Path, at: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(root, &path, out);
            } else {
                out.insert(
                    path.strip_prefix(root).unwrap().into(),
                    fs::read(path).unwrap(),
                );
            }
        }
    }
    let mut out = BTreeMap::new();
    visit(root, root, &mut out);
    out
}
fn preview_request(profile: ProfileId) -> Value {
    json!({
        "schemaVersion":"telysta-language-preview-request.v4", "profile":profile,
        "rootSeed":"42", "meaning":meaning(), "analyzeText":null,
        "soundChanges":[], "spellingMode":"Phonemic", "generation":design(),
    })
}

#[test]
fn configured_preview_and_saved_query_share_roots_ancestor_and_actual_distribution() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        let preview = preview_language(&preview_request(profile).to_string())
            .unwrap()
            .data;
        assert_eq!(preview.schema_version, "telysta-language-preview-report.v4");
        let tmp = Temp::new();
        let created = submit(&tmp.0, &root(profile));
        assert_eq!(created.schema_version, "telysta-finite-project-response.v6");
        let context = created.write_context.unwrap();
        assert_eq!(context.command_schema, COMMAND_SCHEMA_V4);
        assert!(!context.has_canon_history);
        assert!(created.branch_context.is_none());
        assert!(created.author_canon.is_none());
        let snapshot = files(&tmp.0);
        let queried = open(&tmp.0);
        let actual = queried.preview.unwrap();
        assert_eq!(actual.preview_sha256, preview.preview_sha256);
        assert_eq!(actual.sentence.surface, preview.sentence.surface);
        assert_eq!(
            actual.history.as_ref().unwrap().ancestor_sha256,
            preview.preview_sha256
        );
        assert_eq!(
            serde_json::to_value(actual.sound_design).unwrap(),
            serde_json::to_value(&queried.sound_design).unwrap()
        );
        assert_eq!(
            serde_json::to_value(queried.sound_design).unwrap(),
            serde_json::to_value(preview.sound_design).unwrap()
        );
        assert_eq!(files(&tmp.0), snapshot);
        assert!(actual
            .manual_markdown
            .contains(created.history_head.as_ref().unwrap().as_str()));

        let proposed = next(
            &tmp.0,
            "voice",
            FiniteCommand::Language {
                action: LanguageAction::AppendSoundChanges {
                    changes: vec![BuiltinChange::IntervocalicVoicing],
                },
                sample_changes: vec![],
            },
        );
        let impact = call(
            &tmp.0,
            3,
            json!({"kind":"previewChange", "request":proposed, "meaning":meaning()}),
            Value::Null,
        );
        assert_eq!(impact.schema_version, "telysta-finite-project-response.v4");
        let impact = impact.impact.unwrap();
        assert_eq!(impact.schema_version, "telysta-change-impact.v1");
        assert!(impact.canon.is_none());
        assert_eq!(files(&tmp.0), snapshot);
        let saved = submit(&tmp.0, &proposed);
        assert_eq!(
            saved.history_head.as_ref(),
            Some(&impact.after.history_head)
        );
        assert_eq!(
            saved.state_semantic_hash.as_ref(),
            Some(&impact.after.state_semantic_hash)
        );
        let evolved = open(&tmp.0).preview.unwrap();
        assert_eq!(evolved.schema_version, "telysta-language-preview-report.v4");
        assert_eq!(evolved.sentence.surface, impact.after.sentence.surface);
        assert_eq!(
            evolved.history.as_ref().unwrap().ancestor_sha256,
            preview.preview_sha256
        );
        assert!(evolved.history.unwrap().replay_verified);
        assert_eq!(
            serde_json::to_value(evolved.sound_design.unwrap().configuration).unwrap(),
            json!(design())
        );
    }
}

#[test]
fn configured_canon_and_branches_keep_v6_writes_and_their_actual_read_only_envelopes() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        let tmp = Temp::new();
        let root = root(profile);
        submit(&tmp.0, &root);
        let loaded = FiniteProjectStore::new(&tmp.0).unwrap().load().unwrap();
        let request = FiniteRequest::canon_request(
            &loaded.project,
            loaded.authority,
            "confirm",
            OperationId::new("confirm").unwrap(),
            RunId::new("confirm").unwrap(),
            "preserve author's original",
            FiniteCommand::CanonConfirm {
                id: CanonId::parse("name").unwrap(),
                sample_id: "source".into(),
                expected_source_hash: canon_source_hash(&loaded.project.samples()[0]),
                binding: CanonBinding::UndecidedSpelling {},
            },
        )
        .unwrap();
        let confirmed = submit(&tmp.0, &request);
        assert_eq!(
            confirmed.schema_version,
            "telysta-finite-project-response.v6"
        );
        assert!(confirmed.write_context.as_ref().unwrap().has_canon_history);
        assert!(confirmed.branch_context.is_none());
        let snapshot = files(&tmp.0);
        let inspected = call(
            &tmp.0,
            4,
            json!({"kind":"inspectCanon", "expectedAuthority":confirmed.authority_hash}),
            Value::Null,
        );
        assert_eq!(
            inspected.schema_version,
            "telysta-finite-project-response.v5"
        );
        assert!(inspected.author_canon.is_some());
        let proposed = next(
            &tmp.0,
            "voice",
            FiniteCommand::Language {
                action: LanguageAction::AppendSoundChanges {
                    changes: vec![BuiltinChange::IntervocalicVoicing],
                },
                sample_changes: vec![],
            },
        );
        let impact = call(
            &tmp.0,
            3,
            json!({"kind":"previewChange", "request":proposed, "meaning":meaning()}),
            Value::Null,
        )
        .impact
        .unwrap();
        assert_eq!(impact.schema_version, "telysta-change-impact.v2");
        assert_eq!(impact.canon.unwrap().unresolved_confirmations, 1);
        assert_eq!(files(&tmp.0), snapshot);
        let fork = next(
            &tmp.0,
            "fork",
            FiniteCommand::ForkBranch {
                branch_id: BranchId::parse("north").unwrap(),
                label: "北方支".into(),
                source_branch: BranchId::main(),
                source_head: confirmed.history_head.unwrap(),
            },
        );
        let branched = submit(&tmp.0, &fork);
        assert_eq!(
            branched.schema_version,
            "telysta-finite-project-response.v6"
        );
        assert!(branched.branch_context.is_some());
        let snapshot = files(&tmp.0);
        let compared = call(
            &tmp.0,
            2,
            json!({"kind":"compareBranches", "expectedAuthority":branched.authority_hash,
            "otherBranch":"main", "meaning":meaning()}),
            Value::Null,
        );
        assert_eq!(
            compared.schema_version,
            "telysta-finite-project-response.v3"
        );
        assert!(compared.comparison.is_some());
        assert_eq!(files(&tmp.0), snapshot);
        let loaded = FiniteProjectStore::new(&tmp.0).unwrap().load().unwrap();
        let revoke = FiniteRequest::canon_request(
            &loaded.project,
            loaded.authority,
            "revoke",
            OperationId::new("revoke").unwrap(),
            RunId::new("revoke").unwrap(),
            "reconsider",
            FiniteCommand::CanonRevoke {
                id: CanonId::parse("name").unwrap(),
            },
        )
        .unwrap();
        let revoked = submit(&tmp.0, &revoke);
        assert!(revoked.write_context.as_ref().unwrap().has_canon_history);
        assert_eq!(revoked.schema_version, "telysta-finite-project-response.v6");
        let replay = submit(&tmp.0, &root);
        assert!(replay.replayed);
        assert_eq!(replay.authority_hash, revoked.authority_hash);
        assert_eq!(
            replay.write_context.unwrap().command_schema,
            COMMAND_SCHEMA_V4
        );
        assert_eq!(
            call(&tmp.0, 1, json!({"kind":"open"}), Value::Null).manual_markdown,
            replay.manual_markdown
        );
    }
}

#[test]
fn configured_preview_requires_explicit_new_schema_and_strict_parameters() {
    let request = preview_request(ProfileId::AgglutinativeV1);
    for version in 1..=3 {
        let mut bad = request.clone();
        bad["schemaVersion"] = json!(format!("telysta-language-preview-request.v{version}"));
        assert_eq!(
            preview_language(&bad.to_string()).unwrap_err().code,
            "invalid_request"
        );
    }
    let mut missing = request.clone();
    missing.as_object_mut().unwrap().remove("generation");
    assert_eq!(
        preview_language(&missing.to_string()).unwrap_err().code,
        "invalid_request"
    );
    let mut null = request.clone();
    null["generation"] = Value::Null;
    assert_eq!(
        preview_language(&null.to_string()).unwrap_err().code,
        "invalid_request"
    );
    let mut forbidden = request.clone();
    forbidden["generation"]["phonemes"]
        .as_object_mut()
        .unwrap()
        .remove("N");
    assert_eq!(
        preview_language(&forbidden.to_string()).unwrap_err().code,
        "invalid_sound_design"
    );
    let duplicate = request
        .to_string()
        .replacen("\"phonemes\":{", "\"phonemes\":{\"L\":1,", 1);
    assert_eq!(
        preview_language(&duplicate).unwrap_err().code,
        "invalid_request"
    );
    let mut legacy = request;
    legacy["schemaVersion"] = json!("telysta-language-preview-request.v3");
    legacy.as_object_mut().unwrap().remove("generation");
    let report = serde_json::to_value(preview_language(&legacy.to_string()).unwrap().data).unwrap();
    assert!(report.get("soundDesign").is_none());
}
