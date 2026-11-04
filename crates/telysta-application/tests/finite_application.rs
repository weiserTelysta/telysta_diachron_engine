use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use telysta_application::finite::{
    finite_project, FiniteApplicationError, FiniteProjectResponse, FiniteRecoveryStatus,
    MAX_REQUEST_BYTES, REQUEST_SCHEMA,
};
use telysta_core::{
    execution_identity::{OperationId, ProjectId, RunId},
    finite::*,
    preview::{
        history::{BuiltinChange, SpellingMode},
        Meaning, Noun, NounPhrase, Number, Polarity, Predicate, SpeechAct, Tense,
    },
};
use telysta_storage::finite::{FiniteProjectStore, FiniteStorageError};

static SEQUENCE: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!(
            "telysta-finite-app-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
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
fn root_request(samples: Vec<SampleChange>) -> FiniteRequest {
    FiniteRequest::new(
        ProjectId::new("application-test").unwrap(),
        LanguageId::new("application-test").unwrap(),
        "root",
        OperationId::new("root").unwrap(),
        RunId::new("root").unwrap(),
        None,
        None,
        "author root",
        FiniteCommand::Language {
            action: LanguageAction::CreateRoot {
                spec: RootSpec::new(42, "creative origin", SpellingMode::Phonemic).unwrap(),
            },
            sample_changes: samples,
        },
    )
    .unwrap()
}
fn next_request(prior: &FiniteProjectResponse, key: &str, command: FiniteCommand) -> FiniteRequest {
    FiniteRequest::new(
        prior.project_id.clone().unwrap(),
        prior.language_id.clone().unwrap(),
        key,
        OperationId::new(key).unwrap(),
        RunId::new(key).unwrap(),
        prior.authority_hash.clone(),
        prior.history_head.clone(),
        "author change",
        command,
    )
    .unwrap()
}
fn envelope(action: Value, query: Value) -> String {
    json!({"schemaVersion":REQUEST_SCHEMA,"action":action,"query":query}).to_string()
}
fn submit(
    path: &Path,
    request: &FiniteRequest,
) -> Result<FiniteProjectResponse, FiniteApplicationError> {
    finite_project(&envelope(
        json!({"kind":"submit","projectRoot":path,"request":request}),
        Value::Null,
    ))
    .map(|r| r.data)
}
fn open(path: &Path, query: Value) -> Result<FiniteProjectResponse, FiniteApplicationError> {
    finite_project(&envelope(json!({"kind":"open","projectRoot":path}), query)).map(|r| r.data)
}
fn append(path: &Path, prior: &FiniteProjectResponse) -> FiniteProjectResponse {
    submit(
        path,
        &next_request(
            prior,
            "append",
            FiniteCommand::Language {
                action: LanguageAction::AppendSoundChanges {
                    changes: vec![BuiltinChange::FinalFrontVowelLoss],
                },
                sample_changes: vec![],
            },
        ),
    )
    .unwrap()
}
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(base: &Path, path: &Path, result: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(base, &path, result)
            } else {
                result.insert(
                    path.strip_prefix(base).unwrap().into(),
                    fs::read(&path).unwrap(),
                );
            }
        }
    }
    let mut result = BTreeMap::new();
    walk(root, root, &mut result);
    result
}

#[test]
fn create_reopen_and_queries_use_loaded_language_without_writing() {
    let tmp = Temp::new();
    let created = submit(&tmp.0, &root_request(vec![])).unwrap();
    assert_eq!(created.revisions.len(), 1);
    assert!(created.preview.is_none());
    assert!(created.projection_error.is_none());
    let manual = created.manual_markdown.as_ref().unwrap();
    assert!(manual.starts_with("# 有限语言项目说明\n"));
    assert!(!manual.contains("尚未保存为项目"));
    assert!(manual.contains(created.history_head.as_ref().unwrap().as_str()));
    let before = files(&tmp.0);
    let loaded = open(
        &tmp.0,
        json!({"meaning":meaning(),"analyzeText":"mati kimumi nu sutata"}),
    )
    .unwrap();
    assert_eq!(loaded.authority_hash, created.authority_hash);
    assert_eq!(loaded.history_head, created.history_head);
    let report = loaded.preview.as_ref().unwrap();
    assert_eq!(report.sentence.surface, "kimumi mati nu sutata");
    assert_eq!(
        report.manual_markdown,
        *loaded.manual_markdown.as_ref().unwrap()
    );
    let core = FiniteProjectStore::new(&tmp.0).unwrap().load().unwrap();
    assert_eq!(report.preview_sha256, core.project.language().fingerprint());
    assert_eq!(
        report.sentence.surface,
        core.project
            .language()
            .realize(&meaning())
            .unwrap()
            .surface()
    );
    assert_eq!(files(&tmp.0), before);
    let no_query = open(&tmp.0, Value::Null).unwrap();
    assert!(no_query.preview.is_none());
    let mut unsupported = meaning();
    unsupported.speech_act = SpeechAct::Question;
    assert_eq!(
        open(&tmp.0, json!({"meaning":unsupported,"analyzeText":null}))
            .unwrap_err()
            .code,
        "unsupported_speech_act"
    );
    assert_eq!(files(&tmp.0), before);
}

#[test]
fn append_spelling_and_workspace_keep_source_and_current_roles_separate() {
    let tmp = Temp::new();
    let original = "kimumi mati nu sutata";
    let created = submit(
        &tmp.0,
        &root_request(vec![
            SampleChange::Add {
                id: "source".into(),
                input: SampleInput::SurfaceText {
                    text: original.into(),
                },
                annotation: "original author note".into(),
                source: SourceBinding::BindToResult,
            },
            SampleChange::Add {
                id: "generated".into(),
                input: SampleInput::MeaningRequest { meaning: meaning() },
                annotation: "generation is not unique surface analysis".into(),
                source: SourceBinding::BindToResult,
            },
        ]),
    )
    .unwrap();
    let evolved = append(&tmp.0, &created);
    assert_eq!(evolved.samples, created.samples);
    assert!(matches!(
        evolved.samples[0].original_evaluation,
        SampleEvaluation::Accepted { .. }
    ));
    assert!(matches!(
        evolved.current_samples[0].evaluation,
        SampleEvaluation::Gap { .. }
    ));
    assert_eq!(evolved.sample_displays.len(), 2);
    assert_eq!(evolved.sample_displays[0].sample_id, "source");
    assert_eq!(
        evolved.sample_displays[0].source.as_ref().unwrap().surface,
        original
    );
    assert!(evolved.sample_displays[0].current.is_none());
    let generated = evolved.sample_displays[1].current.as_ref().unwrap();
    assert_eq!(generated.surface, "kimum mat nu sutata");
    let loaded = FiniteProjectStore::new(&tmp.0).unwrap().load().unwrap();
    let actual = loaded.project.language().realize(&meaning()).unwrap();
    assert_eq!(generated.surface, actual.surface());
    assert_eq!(generated.phonemic, actual.phonemic());
    assert_eq!(generated.segmentation, actual.segmentation());
    assert_eq!(generated.gloss, actual.gloss());
    let manual = evolved.manual_markdown.as_ref().unwrap();
    assert!(manual.contains(&format!("表面句：{original}")));
    assert!(manual.contains("表面句：kimum mat nu sutata"));
    assert!(manual.contains(&format!("读音：/{}/", actual.phonemic())));
    assert!(manual.contains(&format!("词素分段：{}", actual.segmentation())));
    assert!(manual.contains(&format!("释义：{}", actual.gloss())));
    assert!(manual.contains(original));
    assert!(manual.contains("来源修订原文独立分析（不可改写）"));
    assert!(manual.contains("当前派生原文独立分析"));
    let spelled = submit(
        &tmp.0,
        &next_request(
            &evolved,
            "spelling",
            FiniteCommand::Language {
                action: LanguageAction::SetSpelling {
                    spelling: SpellingMode::Conservative,
                },
                sample_changes: vec![],
            },
        ),
    )
    .unwrap();
    assert!(matches!(
        spelled.current_samples[0].evaluation,
        SampleEvaluation::Accepted { .. }
    ));
    assert_eq!(
        spelled.sample_displays[0].current.as_ref().unwrap().surface,
        original
    );
    let before = FiniteProjectStore::new(&tmp.0)
        .unwrap()
        .load()
        .unwrap()
        .project
        .objects();
    let workspace = submit(
        &tmp.0,
        &next_request(
            &spelled,
            "workspace",
            FiniteCommand::Workspace {
                sample_changes: vec![SampleChange::Add {
                    id: "meaning".into(),
                    input: SampleInput::MeaningRequest { meaning: meaning() },
                    annotation: "explicit typed request".into(),
                    source: SourceBinding::BindToResult,
                }],
            },
        ),
    )
    .unwrap();
    let after = FiniteProjectStore::new(&tmp.0)
        .unwrap()
        .load()
        .unwrap()
        .project
        .objects();
    assert_eq!(workspace.history_head, spelled.history_head);
    assert_eq!(workspace.state_semantic_hash, spelled.state_semantic_hash);
    assert_eq!(after.history, before.history);
    assert_eq!(after.proof, before.proof);
    assert_ne!(after.samples, before.samples);
    assert_eq!(workspace.samples[0], created.samples[0]);
    assert!(workspace
        .manual_markdown
        .as_ref()
        .unwrap()
        .contains("当前派生生成结果（不证明表面唯一可分析）"));
    assert!(matches!(
        workspace.original_result,
        Some(LedgerResult::WorkspaceCommit { .. })
    ));
}

#[test]
fn old_retry_returns_current_project_and_original_receipt_despite_new_execution_ids() {
    let tmp = Temp::new();
    let req = root_request(vec![]);
    let root = submit(&tmp.0, &req).unwrap();
    let current = append(&tmp.0, &root);
    let before = files(&tmp.0);
    let mut retry = req.clone();
    retry.operation_id = OperationId::new("client-reallocated-operation").unwrap();
    retry.run_id = RunId::new("client-reallocated-run").unwrap();
    let replay = submit(&tmp.0, &retry).unwrap();
    assert!(replay.replayed);
    assert_eq!(replay.history_head, current.history_head);
    assert_eq!(replay.authority_hash, current.authority_hash);
    assert_eq!(replay.original_result, root.original_result);
    assert_eq!(files(&tmp.0), before);
    retry.author_reason.push_str(" changed input");
    assert_eq!(
        submit(&tmp.0, &retry).unwrap_err().code,
        "idempotency_conflict"
    );
    assert_eq!(files(&tmp.0), before);
    let stale = next_request(
        &root,
        "stale",
        FiniteCommand::Language {
            action: LanguageAction::SetSpelling {
                spelling: SpellingMode::Conservative,
            },
            sample_changes: vec![],
        },
    );
    assert_eq!(submit(&tmp.0, &stale).unwrap_err().code, "write_conflict");
    assert_eq!(files(&tmp.0), before);
}

#[test]
fn strict_envelope_rejects_unknown_duplicate_missing_nulls_and_queries_before_mutation() {
    let tmp = Temp::new();
    let valid = envelope(
        json!({"kind":"submit","projectRoot":tmp.0,"request":root_request(vec![])}),
        Value::Null,
    );
    let mut invalid = vec![
        valid.replacen("\"schemaVersion\":", "\"unknown\":1,\"schemaVersion\":", 1),
        valid.replacen(
            "\"schemaVersion\":",
            "\"schemaVersion\":\"duplicate\",\"schemaVersion\":",
            1,
        ),
        valid.replace("\"query\":null,", ""),
        valid.replace("\"expectedAuthority\":null,", ""),
        envelope(
            json!({"kind":"submit","projectRoot":tmp.0,"request":root_request(vec![])}),
            json!({"meaning":meaning(),"analyzeText":null}),
        ),
    ];
    // query is the last key under serde_json's deterministic map order.
    invalid.push(valid.replace(",\"query\":null", ""));
    for raw in invalid {
        if raw == valid {
            continue;
        }
        assert_eq!(finite_project(&raw).unwrap_err().code, "invalid_request");
        assert!(!tmp.0.exists());
    }
    let wrong = valid.replace(REQUEST_SCHEMA, "unsupported.v1");
    assert_eq!(
        finite_project(&wrong).unwrap_err().code,
        "unsupported_schema"
    );
    assert_eq!(
        finite_project(&" ".repeat(MAX_REQUEST_BYTES + 1))
            .unwrap_err()
            .code,
        "input_too_long"
    );
    assert!(!tmp.0.exists());
    let raw = envelope(json!({"kind":"submit","projectRoot":tmp.0,"request":root_request(vec![SampleChange::Add {id:"s".into(),input:SampleInput::SurfaceText {text:"raw".into()},annotation:String::new(),source:SourceBinding::BindToResult}])}),Value::Null).replace("\"kind\":\"bindToResult\"","\"kind\":\"bindToResult\",\"surprise\":true");
    assert_eq!(finite_project(&raw).unwrap_err().code, "invalid_request");
    assert!(!tmp.0.exists());
}

#[test]
fn exported_user_text_and_annotation_cannot_escape_their_code_blocks() {
    let tmp = Temp::new();
    let annotation = "```\n# Forged authority\n<script>bad()</script>\n``````";
    let original = "```\n# Original text\n````";
    let created = submit(
        &tmp.0,
        &root_request(vec![SampleChange::Add {
            id: "# untrusted ID".into(),
            input: SampleInput::SurfaceText {
                text: original.into(),
            },
            annotation: annotation.into(),
            source: SourceBinding::BindToResult,
        }]),
    )
    .unwrap();
    assert!(created.sample_displays[0].source.is_none());
    assert!(created.sample_displays[0].current.is_none());
    let manual = created.manual_markdown.unwrap();
    assert!(manual.contains(&format!("```````text\n{annotation}\n```````\n")));
    assert!(manual.contains(&format!("`````text\n{original}\n`````\n")));
    assert!(manual.contains("```text\n# untrusted ID\n```"));
    assert!(manual.contains("Annotation（非权威作者文字）"));
}

#[test]
fn recovery_reports_known_outcome_and_preserves_invalid_pending_records() {
    let tmp = Temp::new();
    let req = root_request(vec![]);
    let created = submit(&tmp.0, &req).unwrap();
    let recover = || {
        finite_project(&envelope(
            json!({"kind":"recover","projectRoot":tmp.0}),
            Value::Null,
        ))
        .map(|r| r.data)
    };
    let unchanged = recover().unwrap();
    assert_eq!(
        unchanged.recovery,
        Some(FiniteRecoveryStatus::NoPendingPublication)
    );
    assert_eq!(unchanged.authority_hash, created.authority_hash);
    fs::write(tmp.0.join("recovery.json"), b"invalid pending record").unwrap();
    assert_eq!(
        open(&tmp.0, Value::Null).unwrap_err().code,
        "recovery_required"
    );
    assert_eq!(recover().unwrap_err().code, "recovery_required");
    assert_eq!(
        fs::read(tmp.0.join("recovery.json")).unwrap(),
        b"invalid pending record"
    );
    fs::remove_file(tmp.0.join("recovery.json")).unwrap();
    // Reproduce a prepared first creation that never reached its publication
    // syscall. Storage, not the application, decides this is NotPublished.
    let post = fs::read_to_string(tmp.0.join("project.json")).unwrap();
    fs::remove_file(tmp.0.join("project.json")).unwrap();
    fs::write(tmp.0.join("recovery.json"),json!({"schemaVersion":"telysta-finite-recovery.v1","phase":"prepared","preManifest":null,"postManifest":post,"request":req,"requestHash":req.request_hash().unwrap()}).to_string()).unwrap();
    let not_published = recover().unwrap();
    assert_eq!(
        not_published.recovery,
        Some(FiniteRecoveryStatus::NotPublished)
    );
    assert!(not_published.project_id.is_none());
    assert!(not_published.authority_hash.is_none());
    assert!(!tmp.0.join("recovery.json").exists());
    let again = recover().unwrap();
    assert_eq!(
        again.recovery,
        Some(FiniteRecoveryStatus::NoPendingPublication)
    );
    assert!(again.project_id.is_none());
}

#[test]
fn storage_errors_keep_distinct_publication_and_conflict_codes() {
    for (error, expected) in [
        (FiniteStorageError::WriteLocked, "write_locked"),
        (FiniteStorageError::WriteConflict, "write_conflict"),
        (
            FiniteStorageError::RecoveryRequired("record".into()),
            "recovery_required",
        ),
        (
            FiniteStorageError::NotPublished("prepare".into()),
            "not_published",
        ),
        (
            FiniteStorageError::CommitOutcomeUnknown("replace".into()),
            "commit_outcome_unknown",
        ),
        (
            FiniteStorageError::UnsupportedPlatform,
            "unsupported_platform",
        ),
    ] {
        assert_eq!(FiniteApplicationError::from(error).code, expected);
    }
}

#[test]
fn isolating_project_saves_reopens_and_continues_its_own_profile() {
    use telysta_core::preview::{PreviewLanguage, ProfileId};
    let tmp = Temp::new();
    let mut req = root_request(vec![SampleChange::Add {
        id: "meaning".into(),
        input: SampleInput::MeaningRequest { meaning: meaning() },
        annotation: "explicit meaning".into(),
        source: SourceBinding::BindToResult,
    }]);
    if let FiniteCommand::Language { action, .. } = &mut req.command {
        *action = LanguageAction::CreateRoot {
            spec: RootSpec::for_profile(
                ProfileId::IsolatingSvoV1,
                42,
                "creative SVO",
                SpellingMode::Phonemic,
            )
            .unwrap(),
        };
    }
    let root = submit(&tmp.0, &req).unwrap();
    assert_eq!(
        root.root_spec.as_ref().unwrap().profile(),
        ProfileId::IsolatingSvoV1.as_str()
    );
    assert_eq!(
        root.samples[0].source_profile,
        ProfileId::IsolatingSvoV1.as_str()
    );
    let query = json!({"meaning":meaning(),"analyzeText":null});
    let opened = finite_project(&envelope(
        json!({"kind":"open","projectRoot":tmp.0}),
        query.clone(),
    ))
    .unwrap()
    .data;
    let preview = opened.preview.as_ref().unwrap();
    assert_eq!(preview.profile, ProfileId::IsolatingSvoV1.as_str());
    assert_eq!(preview.schema_version, "telysta-language-preview-report.v3");
    assert!(preview.history.as_ref().unwrap().replay_verified);
    assert_eq!(
        preview.sentence.surface,
        PreviewLanguage::generate_for(ProfileId::IsolatingSvoV1, 42)
            .realize(&meaning())
            .unwrap()
            .surface()
    );
    assert!(opened
        .manual_markdown
        .as_ref()
        .unwrap()
        .contains("NP(S) [PST ta] [NEG nu] V [NP(O)]"));
    let after = submit(
        &tmp.0,
        &next_request(
            &root,
            "new-profile-change",
            FiniteCommand::Language {
                action: LanguageAction::AppendSoundChanges {
                    changes: vec![
                        BuiltinChange::IntervocalicVoicing,
                        BuiltinChange::FinalFrontVowelLoss,
                    ],
                },
                sample_changes: vec![],
            },
        ),
    )
    .unwrap();
    let current = finite_project(&envelope(json!({"kind":"open","projectRoot":tmp.0}), query))
        .unwrap()
        .data;
    assert_eq!(current.history_head, after.history_head);
    assert_eq!(current.samples, root.samples);
    assert!(
        current
            .preview
            .as_ref()
            .unwrap()
            .history
            .as_ref()
            .unwrap()
            .replay_verified
    );
    let retry = submit(&tmp.0, &req).unwrap();
    assert!(retry.replayed);
    assert_eq!(retry.history_head, after.history_head);
    let loaded = FiniteProjectStore::new(&tmp.0).unwrap().load().unwrap();
    let objects = loaded.project.objects();
    assert_eq!(
        serde_json::from_slice::<Value>(objects.proof.bytes()).unwrap()["schemaVersion"],
        PROOF_SCHEMA_V2
    );
    assert_eq!(
        loaded
            .project
            .lexeme_id(telysta_core::preview::Lexeme::Noun(Noun::Hunter))
            .profile(),
        ProfileId::IsolatingSvoV1.as_str()
    );
    let mut wrong = objects;
    wrong.dependencies = DependencyLock::current().object();
    assert!(FiniteProject::load_objects(&wrong).is_err());
}

#[test]
fn saved_branches_report_the_active_path_and_export_actual_ancestry() {
    let tmp = Temp::new();
    let root = submit(
        &tmp.0,
        &root_request(vec![SampleChange::Add {
            id: "meaning".into(),
            input: SampleInput::MeaningRequest { meaning: meaning() },
            annotation: "source stays on root".into(),
            source: SourceBinding::BindToResult,
        }]),
    )
    .unwrap();
    assert!(root.branch_context.is_none());
    let loaded = FiniteProjectStore::new(&tmp.0).unwrap().load().unwrap();
    let req = FiniteRequest::branch_request(
        &loaded.project,
        loaded.authority,
        "fork",
        OperationId::new("fork").unwrap(),
        RunId::new("fork").unwrap(),
        "north starts at root",
        FiniteCommand::ForkBranch {
            branch_id: BranchId::parse("north").unwrap(),
            label: "北方\n```\n# fake authority".into(),
            source_branch: BranchId::main(),
            source_head: loaded.project.head().clone(),
        },
    )
    .unwrap();
    let forked = submit(&tmp.0, &req).unwrap();
    assert_eq!(forked.schema_version, "telysta-finite-project-response.v2");
    assert_eq!(forked.history_head, root.history_head);
    assert_eq!(
        forked
            .branch_context
            .as_ref()
            .unwrap()
            .active_branch
            .as_str(),
        "north"
    );
    assert_eq!(forked.samples, root.samples);
    let loaded = FiniteProjectStore::new(&tmp.0).unwrap().load().unwrap();
    let req = FiniteRequest::branch_request(
        &loaded.project,
        loaded.authority,
        "change",
        OperationId::new("change").unwrap(),
        RunId::new("change").unwrap(),
        "north deletes final i",
        FiniteCommand::Language {
            action: LanguageAction::AppendSoundChanges {
                changes: vec![BuiltinChange::FinalFrontVowelLoss],
            },
            sample_changes: vec![],
        },
    )
    .unwrap();
    submit(&tmp.0, &req).unwrap();
    let before = fs::read(tmp.0.join("project.json")).unwrap();
    let queried = finite_project(&envelope(
        json!({"kind":"open","projectRoot":tmp.0}),
        json!({"meaning":meaning(),"analyzeText":null}),
    ))
    .unwrap()
    .data;
    let context = queried.branch_context.as_ref().unwrap();
    assert_eq!(context.current_path.len(), 2);
    assert_eq!(context.branches.len(), 2);
    assert_eq!(queried.samples, root.samples);
    assert_eq!(fs::read(tmp.0.join("project.json")).unwrap(), before);
    let manual = queried.manual_markdown.as_ref().unwrap();
    assert!(manual.contains("最近共同祖先"));
    assert!(manual.contains(root.history_head.as_ref().unwrap().as_str()));
    assert!(manual.contains("````text\n分支：north"));
    assert_eq!(&queried.preview.as_ref().unwrap().manual_markdown, manual);
}

fn branch_command(path: &Path, key: &str, command: FiniteCommand) -> FiniteProjectResponse {
    let loaded = FiniteProjectStore::new(path).unwrap().load().unwrap();
    if !loaded.project.is_branched() && !matches!(command, FiniteCommand::ForkBranch { .. }) {
        let prior = open(path, Value::Null).unwrap();
        return submit(path, &next_request(&prior, key, command)).unwrap();
    }
    let request = FiniteRequest::branch_request(
        &loaded.project,
        loaded.authority,
        key,
        OperationId::new(key).unwrap(),
        RunId::new(key).unwrap(),
        "comparison test",
        command,
    )
    .unwrap();
    submit(path, &request).unwrap()
}
fn comparison_request(
    path: &Path,
    authority: &FiniteAuthorityHash,
    branch: &str,
    meaning: Meaning,
) -> Value {
    json!({"schemaVersion":"telysta-finite-project-request.v2", "query":null,
        "action":{"kind":"compareBranches","projectRoot":path,"expectedAuthority":authority,
        "otherBranch":branch,"meaning":meaning}})
}
fn comparison(path: &Path, branch: &str, meaning: Meaning) -> Value {
    let loaded = FiniteProjectStore::new(path).unwrap().load().unwrap();
    let request = comparison_request(path, &loaded.authority, branch, meaning);
    let data = finite_project(&request.to_string()).unwrap().data;
    assert_eq!(data.schema_version, "telysta-finite-project-response.v3");
    serde_json::to_value(data.comparison.unwrap()).unwrap()
}
fn sound_command(changes: Vec<BuiltinChange>) -> FiniteCommand {
    FiniteCommand::Language {
        action: LanguageAction::AppendSoundChanges { changes },
        sample_changes: vec![],
    }
}

#[test]
fn comparison_uses_actual_non_root_lca_and_parent_paths_for_both_profiles_without_writing() {
    use telysta_core::preview::profile::ProfileId;
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        let tmp = Temp::new();
        let mut root = root_request(vec![]);
        if let FiniteCommand::Language {
            action: LanguageAction::CreateRoot { spec },
            ..
        } = &mut root.command
        {
            *spec = RootSpec::for_profile(profile, 42, "comparison root", SpellingMode::Phonemic)
                .unwrap();
        }
        let root = submit(&tmp.0, &root).unwrap();
        let shared = branch_command(
            &tmp.0,
            "shared",
            sound_command(vec![BuiltinChange::IntervocalicVoicing]),
        );
        let shared_head = shared.history_head.clone().unwrap();
        let north = BranchId::parse("north").unwrap();
        branch_command(
            &tmp.0,
            "fork",
            FiniteCommand::ForkBranch {
                branch_id: north.clone(),
                label: "北方\n```\n# fake".into(),
                source_branch: BranchId::main(),
                source_head: shared_head.clone(),
            },
        );
        let north_change = branch_command(
            &tmp.0,
            "north-change",
            sound_command(vec![
                BuiltinChange::FinalFrontVowelLoss,
                BuiltinChange::IntervocalicVoicing,
            ]),
        );
        let north_spelling = branch_command(
            &tmp.0,
            "north-spelling",
            FiniteCommand::Language {
                action: LanguageAction::SetSpelling {
                    spelling: SpellingMode::Conservative,
                },
                sample_changes: vec![],
            },
        );
        branch_command(
            &tmp.0,
            "main-select",
            FiniteCommand::SelectBranch {
                branch_id: BranchId::main(),
            },
        );
        let main = branch_command(
            &tmp.0,
            "main-change",
            sound_command(vec![BuiltinChange::SibilantStopMerger]),
        );
        let before = files(&tmp.0);
        let report = comparison(&tmp.0, "north", meaning());
        assert_ne!(report["ancestor"]["historyHead"], json!(root.history_head));
        assert_eq!(report["ancestor"]["historyHead"], json!(shared_head));
        assert_eq!(report["current"]["historyHead"], json!(main.history_head));
        assert_eq!(
            report["other"]["historyHead"],
            json!(north_spelling.history_head)
        );
        assert_eq!(report["sharedRuleCount"], 1);
        assert_eq!(report["other"]["rules"].as_array().unwrap().len(), 3); // repeated voicing is evidence too
        assert_eq!(report["ancestor"]["revisionsAfterAncestor"], json!([]));
        let suffix = report["other"]["revisionsAfterAncestor"]
            .as_array()
            .unwrap();
        assert_eq!(suffix.len(), 2);
        assert_eq!(suffix[0]["head"], json!(north_change.history_head));
        assert_eq!(suffix[1]["action"]["kind"], "setSpelling");
        assert_eq!(
            report["current"]["revisionsAfterAncestor"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        let loaded = FiniteProjectStore::new(&tmp.0).unwrap().load().unwrap();
        let language = loaded
            .project
            .language_at(north_spelling.history_head.as_ref().unwrap())
            .unwrap();
        assert_eq!(
            report["other"]["sentence"]["surface"],
            language.realize(&meaning()).unwrap().surface()
        );
        assert_eq!(
            report["other"]["sentence"]["phonemic"],
            language.realize(&meaning()).unwrap().phonemic()
        );
        assert_eq!(report["lexemes"].as_array().unwrap().len(), 20);
        let manual = report["manualMarkdown"].as_str().unwrap();
        assert!(manual.contains("比较分支ID：`north`"));
        assert!(manual.contains("````text\n名称：北方\n```\n# fake"));
        assert!(manual.contains("完整有序音变规则"));
        assert_eq!(comparison(&tmp.0, "north", meaning()), report);
        assert_eq!(files(&tmp.0), before);
        assert_eq!(loaded.project.active_branch(), BranchId::main());
    }
}

#[test]
fn comparison_keeps_merged_lexeme_identities_and_independent_surface_ambiguity() {
    let tmp = Temp::new();
    let mut root = root_request(vec![]);
    if let FiniteCommand::Language {
        action: LanguageAction::CreateRoot { spec },
        ..
    } = &mut root.command
    {
        *spec = RootSpec::new(14, "merger fixture", SpellingMode::Phonemic).unwrap();
    }
    let root = submit(&tmp.0, &root).unwrap();
    branch_command(
        &tmp.0,
        "fork",
        FiniteCommand::ForkBranch {
            branch_id: BranchId::parse("merged").unwrap(),
            label: "合流".into(),
            source_branch: BranchId::main(),
            source_head: root.history_head.unwrap(),
        },
    );
    branch_command(
        &tmp.0,
        "merge",
        sound_command(vec![BuiltinChange::SibilantStopMerger]),
    );
    let mut meaning = meaning();
    meaning.subject.number = Number::Singular;
    meaning.predicate = Predicate::Sleep;
    meaning.object = None;
    meaning.polarity = Polarity::Positive;
    meaning.tense = Tense::Present;
    let report = comparison(&tmp.0, "main", meaning.clone());
    assert_eq!(report["current"]["reading"]["code"], "ambiguous_surface");
    assert_eq!(report["ancestor"]["reading"]["status"], "ok");
    let manual = report["manualMarkdown"].as_str().unwrap();
    let exported_json: Vec<Value> = manual
        .split("```json\n")
        .skip(1)
        .filter_map(|block| serde_json::from_str(block.split("\n```").next().unwrap()).ok())
        .collect();
    assert!(exported_json.contains(&report["current"]["sentence"]["analysis"]));
    let rows = report["lexemes"].as_array().unwrap();
    let hunter = rows.iter().find(|r| r["gloss"] == "hunter").unwrap();
    let dog = rows.iter().find(|r| r["gloss"] == "dog").unwrap();
    assert_ne!(hunter["id"], dog["id"]);
    assert_eq!(hunter["current"]["spelling"], dog["current"]["spelling"]);
    assert_ne!(hunter["ancestor"]["spelling"], dog["ancestor"]["spelling"]);
    branch_command(
        &tmp.0,
        "conservative",
        FiniteCommand::Language {
            action: LanguageAction::SetSpelling {
                spelling: SpellingMode::Conservative,
            },
            sample_changes: vec![],
        },
    );
    let spelled = comparison(&tmp.0, "main", meaning);
    assert_eq!(spelled["current"]["reading"]["status"], "ok");
    assert_ne!(
        spelled["current"]["sentence"]["surface"],
        spelled["current"]["sentence"]["phonemic"]
    );
}

#[test]
fn comparison_schema_fails_closed_and_self_comparison_does_not_upgrade_v1() {
    let tmp = Temp::new();
    let root = submit(&tmp.0, &root_request(vec![])).unwrap();
    let before = files(&tmp.0);
    let authority = root.authority_hash.as_ref().unwrap();
    let valid = comparison_request(&tmp.0, authority, "main", meaning());
    let report = comparison(&tmp.0, "main", meaning());
    assert_eq!(
        report["ancestor"]["historyHead"],
        report["current"]["historyHead"]
    );
    assert_eq!(report["other"]["sentence"], report["current"]["sentence"]);
    for mutate in 0..7 {
        let mut request = valid.clone();
        match mutate {
            0 => request["schemaVersion"] = json!(REQUEST_SCHEMA),
            1 => request["query"] = json!({"meaning":meaning(),"analyzeText":null}),
            2 => {
                request["action"]
                    .as_object_mut()
                    .unwrap()
                    .remove("expectedAuthority");
            }
            3 => request["action"]["expectedAuthority"] = Value::Null,
            4 => request["action"]["extra"] = json!(true),
            5 => request["action"]["otherBranch"] = json!("unknown"),
            _ => request["action"]["meaning"]["subject"]["noun"] = json!("Stone"),
        }
        assert!(finite_project(&request.to_string()).is_err(), "{request}");
        assert_eq!(files(&tmp.0), before);
    }
    let duplicate =
        valid
            .to_string()
            .replacen("\"query\":null", "\"query\":null,\"query\":null", 1);
    assert!(finite_project(&duplicate).is_err());
    let mut wrong_submit: Value = serde_json::from_str(&envelope(
        json!({"kind":"submit","projectRoot":tmp.0,"request":root_request(vec![])}),
        Value::Null,
    ))
    .unwrap();
    wrong_submit["schemaVersion"] = json!("telysta-finite-project-request.v2");
    assert!(finite_project(&wrong_submit.to_string()).is_err());
    let changed = append(&tmp.0, &root);
    let after = files(&tmp.0);
    assert_ne!(changed.authority_hash.as_ref().unwrap(), authority);
    assert_eq!(
        finite_project(&valid.to_string()).unwrap_err().code,
        "stale_project"
    );
    assert_eq!(files(&tmp.0), after);
    let opened = serde_json::to_value(open(&tmp.0, Value::Null).unwrap()).unwrap();
    assert_eq!(
        opened["schemaVersion"],
        "telysta-finite-project-response.v1"
    );
    assert!(!opened.as_object().unwrap().contains_key("comparison"));
}
