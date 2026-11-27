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

#[test]
fn v5_submit_open_and_old_key_retry_return_full_v7_without_an_alternate_writer() {
    let existing = Temp::new();
    let store = FiniteProjectStore::new(&existing.0).unwrap();
    let root = root_request(vec![]);
    let base = store.submit(root.clone()).unwrap().loaded;
    let enable = FiniteRequest::lexical_request(
        &base.project,
        base.authority.clone(),
        "enable",
        OperationId::new("enable").unwrap(),
        RunId::new("enable").unwrap(),
        "explicit",
        FiniteCommand::Language {
            action: LanguageAction::EnableLexicon {
                spec: LexicalContract::current(),
            },
            sample_changes: vec![],
        },
    )
    .unwrap();
    let saved = submit(&existing.0, &enable).unwrap();
    assert_eq!(saved.schema_version, "telysta-finite-project-response.v7");
    assert!(saved.lexical.as_ref().unwrap().snapshot.lexical_enabled);
    assert!(saved.projection_error.is_none());
    let before = files(&existing.0);
    let reopened = open(&existing.0, Value::Null).unwrap();
    assert_eq!(reopened.authority_hash, saved.authority_hash);
    assert_eq!(files(&existing.0), before);
    let retry = submit(&existing.0, &root).unwrap();
    assert!(retry.replayed);
    assert_eq!(retry.authority_hash, saved.authority_hash);
    assert!(retry.lexical.is_some());
    assert_eq!(
        store.load().unwrap().project.head(),
        saved.history_head.as_ref().unwrap()
    );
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
    assert_eq!(
        report.preview_sha256,
        core.project.bootstrap_language().fingerprint()
    );
    assert_eq!(
        report.sentence.surface,
        core.project
            .bootstrap_language()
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
    let actual = loaded
        .project
        .bootstrap_language()
        .realize(&meaning())
        .unwrap();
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
    if !loaded.project.is_branched()
        && !loaded.project.has_canon_history()
        && !matches!(command, FiniteCommand::ForkBranch { .. })
    {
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
            .bootstrap_language_at(north_spelling.history_head.as_ref().unwrap())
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

fn impact_request(path: &Path, request: &FiniteRequest, meaning: Meaning) -> Value {
    json!({"schemaVersion":"telysta-finite-project-request.v3", "query":null,
        "action":{"kind":"previewChange","projectRoot":path,"request":request,"meaning":meaning}})
}

#[test]
fn impact_is_read_only_and_exact_candidate_can_be_committed_for_both_profiles() {
    use telysta_core::preview::ProfileId;
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        let tmp = Temp::new();
        let mut root = root_request(vec![]);
        if let FiniteCommand::Language {
            action: LanguageAction::CreateRoot { spec },
            ..
        } = &mut root.command
        {
            *spec =
                RootSpec::for_profile(profile, 42, "impact test", SpellingMode::Phonemic).unwrap();
        }
        let root = submit(&tmp.0, &root).unwrap();
        let source = FiniteProjectStore::new(&tmp.0)
            .unwrap()
            .load()
            .unwrap()
            .project
            .bootstrap_language()
            .realize(&meaning())
            .unwrap()
            .surface();
        let samples = ["telysta", "weiser", &source]
            .into_iter()
            .enumerate()
            .map(|(i, text)| SampleChange::Add {
                id: format!("text-{i}"),
                input: SampleInput::SurfaceText { text: text.into() },
                annotation: "原拼写；```\n# 未确认的注释 <script>".into(),
                source: SourceBinding::BindToResult,
            })
            .chain(std::iter::once(SampleChange::Add {
                id: "meaning".into(),
                input: SampleInput::MeaningRequest { meaning: meaning() },
                annotation: "意义生成不证明唯一分析".into(),
                source: SourceBinding::BindToResult,
            }))
            .collect();
        let prior = submit(
            &tmp.0,
            &next_request(
                &root,
                "samples",
                FiniteCommand::Workspace {
                    sample_changes: samples,
                },
            ),
        )
        .unwrap();
        let operation = next_request(
            &prior,
            "impact",
            sound_command(vec![
                BuiltinChange::IntervocalicVoicing,
                BuiltinChange::FinalFrontVowelLoss,
            ]),
        );
        let before = files(&tmp.0);
        let data = finite_project(&impact_request(&tmp.0, &operation, meaning()).to_string())
            .unwrap()
            .data;
        assert_eq!(data.schema_version, "telysta-finite-project-response.v4");
        assert_eq!(data.history_head, prior.history_head);
        assert_eq!(data.authority_hash, prior.authority_hash);
        let report = data.impact.unwrap();
        assert_eq!(report.schema_version, "telysta-change-impact.v1");
        assert!(serde_json::to_value(&report)
            .unwrap()
            .get("canon")
            .is_none());
        assert_eq!(report.proposed_request, operation);
        assert_eq!(report.request_hash, operation.request_hash().unwrap());
        assert_eq!(report.samples.len(), 4);
        assert_eq!(report.lexemes.len(), 20);
        for (i, item) in report.samples.iter().take(2).enumerate() {
            assert_eq!(
                item.sample.input,
                SampleInput::SurfaceText {
                    text: ["telysta", "weiser"][i].into()
                }
            );
            assert!(matches!(
                item.after.evaluation,
                SampleEvaluation::Gap { .. }
            ));
            assert!(item.changes.is_empty());
            assert!(item.after.sentence.is_none());
        }
        assert!(report.changed_lexemes > 0);
        assert!(report.manual_markdown.contains("telysta"));
        assert!(report.manual_markdown.contains("weiser"));
        assert!(report.manual_markdown.contains("````json\n"));
        assert!(report.manual_markdown.contains("完整候选请求与分析证据"));
        assert_eq!(files(&tmp.0), before);
        // Submit the exact inspected request through the real storage writer.
        let saved = submit(&tmp.0, &operation).unwrap();
        assert_eq!(
            saved.history_head.as_ref(),
            Some(&report.after.history_head)
        );
        assert_eq!(
            saved.state_semantic_hash.as_ref(),
            Some(&report.after.state_semantic_hash)
        );
        assert_eq!(saved.samples, prior.samples);
        let current = open(&tmp.0, json!({"meaning":meaning(), "analyzeText":null})).unwrap();
        assert_eq!(
            current.preview.unwrap().sentence.surface,
            report.after.sentence.surface
        );
        for (sample, predicted) in saved.current_samples.iter().zip(&report.samples) {
            assert_eq!(sample.evaluation, predicted.after.evaluation);
        }
    }
}

#[test]
fn impact_distinguishes_lost_reading_conservative_pronunciation_and_no_hit_rules() {
    let tmp = Temp::new();
    let samples = vec![
        SampleChange::Add {
            id: "original".into(),
            input: SampleInput::SurfaceText {
                text: "kimumi mati nu sutata".into(),
            },
            annotation: "祖语原文".into(),
            source: SourceBinding::BindToResult,
        },
        SampleChange::Add {
            id: "meaning".into(),
            input: SampleInput::MeaningRequest { meaning: meaning() },
            annotation: String::new(),
            source: SourceBinding::BindToResult,
        },
    ];
    let prior = submit(&tmp.0, &root_request(samples)).unwrap();
    let operation = next_request(
        &prior,
        "loss",
        sound_command(vec![BuiltinChange::FinalFrontVowelLoss]),
    );
    let report = serde_json::to_value(
        finite_project(&impact_request(&tmp.0, &operation, meaning()).to_string())
            .unwrap()
            .data
            .impact
            .unwrap(),
    )
    .unwrap();
    assert_eq!(report["samples"][0]["changes"], json!(["analysis"]));
    assert_eq!(
        report["samples"][0]["before"]["evaluation"]["kind"],
        "accepted"
    );
    assert_eq!(report["samples"][0]["after"]["evaluation"]["kind"], "gap");
    assert_eq!(
        report["after"]["sentence"]["surface"],
        "kimum mat nu sutata"
    );
    let changed = submit(&tmp.0, &operation).unwrap();
    // Repeating this deletion changes provenance, with no changed expression.
    let no_hit = next_request(
        &changed,
        "no-hit",
        sound_command(vec![BuiltinChange::FinalFrontVowelLoss]),
    );
    let report = finite_project(&impact_request(&tmp.0, &no_hit, meaning()).to_string())
        .unwrap()
        .data
        .impact
        .unwrap();
    assert_eq!(report.changed_samples, 0);
    assert_eq!(report.changed_lexemes, 0);
    assert_ne!(report.before.history_head, report.after.history_head);
    let spelling = next_request(
        &changed,
        "spelling",
        FiniteCommand::Language {
            action: LanguageAction::SetSpelling {
                spelling: SpellingMode::Conservative,
            },
            sample_changes: vec![],
        },
    );
    let spelled = submit(&tmp.0, &spelling).unwrap();
    let voicing = next_request(
        &spelled,
        "voice",
        sound_command(vec![BuiltinChange::IntervocalicVoicing]),
    );
    let report = serde_json::to_value(
        finite_project(&impact_request(&tmp.0, &voicing, meaning()).to_string())
            .unwrap()
            .data
            .impact
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        report["before"]["sentence"]["surface"],
        report["after"]["sentence"]["surface"]
    );
    assert_ne!(
        report["before"]["sentence"]["phonemic"],
        report["after"]["sentence"]["phonemic"]
    );
    assert!(report["lexemes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|l| l["changes"] == json!(["pronunciation"])));
}

#[test]
fn impact_preserves_lexeme_identity_and_exposes_new_ambiguity() {
    let tmp = Temp::new();
    let mut root = root_request(vec![]);
    if let FiniteCommand::Language {
        action: LanguageAction::CreateRoot { spec },
        ..
    } = &mut root.command
    {
        *spec = RootSpec::new(14, "merger", SpellingMode::Phonemic).unwrap();
    }
    let root = submit(&tmp.0, &root).unwrap();
    let mut meaning = meaning();
    meaning.subject.number = Number::Singular;
    meaning.predicate = Predicate::Sleep;
    meaning.object = None;
    meaning.polarity = Polarity::Positive;
    meaning.tense = Tense::Present;
    let operation = next_request(
        &root,
        "merger",
        sound_command(vec![BuiltinChange::SibilantStopMerger]),
    );
    let report = serde_json::to_value(
        finite_project(&impact_request(&tmp.0, &operation, meaning).to_string())
            .unwrap()
            .data
            .impact
            .unwrap(),
    )
    .unwrap();
    assert_eq!(report["before"]["reading"]["status"], "ok");
    assert_eq!(report["after"]["reading"]["code"], "ambiguous_surface");
    let rows = report["lexemes"].as_array().unwrap();
    let hunter = rows.iter().find(|l| l["gloss"] == "hunter").unwrap();
    let dog = rows.iter().find(|l| l["gloss"] == "dog").unwrap();
    assert_eq!(hunter["after"]["spelling"], dog["after"]["spelling"]);
    assert_ne!(hunter["id"], dog["id"]);
}

#[test]
fn impact_rejects_wrong_protocol_stale_authority_and_workspace_edits_without_writes() {
    let tmp = Temp::new();
    let prior = submit(&tmp.0, &root_request(vec![])).unwrap();
    let operation = next_request(
        &prior,
        "impact",
        sound_command(vec![BuiltinChange::FinalFrontVowelLoss]),
    );
    let valid = impact_request(&tmp.0, &operation, meaning());
    let before = files(&tmp.0);
    for mutation in 0..10 {
        let mut input = valid.clone();
        match mutation {
            0 => input["schemaVersion"] = json!(REQUEST_SCHEMA),
            1 => input["schemaVersion"] = json!("telysta-finite-project-request.v2"),
            2 => input["query"] = json!({"meaning":meaning(),"analyzeText":null}),
            3 => input["action"]["extra"] = json!(true),
            4 => input["action"]["request"]["expectedAuthority"] = Value::Null,
            5 => input["action"]["request"]["expectedHistory"] = Value::Null,
            6 => input["action"]["request"]["projectId"] = json!("telysta:project:other"),
            7 => {
                input["action"]["request"]["command"] =
                    json!({"kind":"workspace","sampleChanges":[]})
            }
            8 => {
                input["action"]["request"]["command"]["sampleChanges"] =
                    json!([{"kind":"remove","id":"missing"}])
            }
            _ => input["action"]["meaning"]["speechAct"] = json!("Question"),
        }
        assert!(finite_project(&input.to_string()).is_err(), "{input}");
        assert_eq!(files(&tmp.0), before);
    }
    let duplicate =
        valid
            .to_string()
            .replacen("\"query\":null", "\"query\":null,\"query\":null", 1);
    assert!(finite_project(&duplicate).is_err());
    append(&tmp.0, &prior);
    let saved = files(&tmp.0);
    assert_eq!(
        finite_project(&valid.to_string()).unwrap_err().code,
        "stale_project"
    );
    assert_eq!(files(&tmp.0), saved);
    let opened = serde_json::to_value(open(&tmp.0, Value::Null).unwrap()).unwrap();
    assert!(!opened.as_object().unwrap().contains_key("impact"));
    assert_eq!(
        opened["schemaVersion"],
        "telysta-finite-project-response.v1"
    );
}

#[test]
fn impact_is_bound_to_active_branch_and_submit_rejects_a_same_head_branch_switch() {
    let tmp = Temp::new();
    let root = submit(&tmp.0, &root_request(vec![])).unwrap();
    branch_command(
        &tmp.0,
        "fork",
        FiniteCommand::ForkBranch {
            branch_id: BranchId::parse("north").unwrap(),
            label: "北方".into(),
            source_branch: BranchId::main(),
            source_head: root.history_head.unwrap(),
        },
    );
    let loaded = FiniteProjectStore::new(&tmp.0).unwrap().load().unwrap();
    let operation = FiniteRequest::branch_request(
        &loaded.project,
        loaded.authority,
        "preview-north",
        OperationId::new("preview-north").unwrap(),
        RunId::new("preview-north").unwrap(),
        "北方音变",
        sound_command(vec![BuiltinChange::IntervocalicVoicing]),
    )
    .unwrap();
    let before = files(&tmp.0);
    let report = finite_project(&impact_request(&tmp.0, &operation, meaning()).to_string())
        .unwrap()
        .data
        .impact
        .unwrap();
    assert_eq!(report.active_branch.as_str(), "north");
    assert_eq!(files(&tmp.0), before);
    let mut wrong_branch = operation.clone();
    wrong_branch.expected_branch = Some(BranchId::main());
    assert!(finite_project(&impact_request(&tmp.0, &wrong_branch, meaning()).to_string()).is_err());
    branch_command(
        &tmp.0,
        "select",
        FiniteCommand::SelectBranch {
            branch_id: BranchId::main(),
        },
    );
    let switched = files(&tmp.0);
    assert_eq!(
        open(&tmp.0, Value::Null).unwrap().history_head.as_ref(),
        Some(&report.before.history_head)
    );
    assert_eq!(
        submit(&tmp.0, &operation).unwrap_err().code,
        "write_conflict"
    );
    assert_eq!(files(&tmp.0), switched);
}

fn inspect_canon(path: &Path) -> FiniteProjectResponse {
    let loaded = FiniteProjectStore::new(path).unwrap().load().unwrap();
    finite_project(
        &json!({"schemaVersion":"telysta-finite-project-request.v4","query":null,
        "action":{"kind":"inspectCanon","projectRoot":path,"expectedAuthority":loaded.authority}})
        .to_string(),
    )
    .unwrap()
    .data
}
fn canon_operation(path: &Path, key: &str, command: FiniteCommand) -> FiniteRequest {
    let loaded = FiniteProjectStore::new(path).unwrap().load().unwrap();
    FiniteRequest::canon_request(
        &loaded.project,
        loaded.authority,
        key,
        OperationId::new(key).unwrap(),
        RunId::new(key).unwrap(),
        "作者明确保留；```\n# 这只是作者原因 <script>",
        command,
    )
    .unwrap()
}

fn confirm_sample(path: &Path, sample_id: &str, binding: CanonBinding) {
    let catalog = inspect_canon(path).author_canon.unwrap();
    let source = catalog
        .sources
        .iter()
        .find(|s| s.sample.id == sample_id)
        .unwrap();
    submit(
        path,
        &canon_operation(
            path,
            sample_id,
            FiniteCommand::CanonConfirm {
                id: CanonId::parse(sample_id).unwrap(),
                sample_id: sample_id.into(),
                expected_source_hash: source.source_hash.clone(),
                binding,
            },
        ),
    )
    .unwrap();
}

#[test]
fn confirmed_intent_impact_keeps_unknown_sources_separate_and_checks_merger_partners() {
    use telysta_core::preview::{Lexeme, ProfileId};
    for (profile, seed, unchanged, changed) in [
        (ProfileId::AgglutinativeV1, 14, Noun::Dog, Noun::Hunter),
        (ProfileId::IsolatingSvoV1, 16, Noun::Hunter, Noun::Dog),
    ] {
        for spelling in [SpellingMode::Phonemic, SpellingMode::Conservative] {
            let tmp = Temp::new();
            let mut bound = meaning();
            bound.subject = NounPhrase {
                noun: changed,
                number: Number::Singular,
            };
            bound.predicate = Predicate::Sleep;
            bound.object = None;
            bound.tense = Tense::Present;
            bound.polarity = Polarity::Positive;
            let mut root = root_request(
                [
                    ("unresolved", "telysta"),
                    ("lexical", "weiser"),
                    ("intent", "original ```\n# source"),
                ]
                .into_iter()
                .map(|(id, text)| SampleChange::Add {
                    id: id.into(),
                    input: SampleInput::SurfaceText { text: text.into() },
                    annotation: "作者原文；不自动释读".into(),
                    source: SourceBinding::BindToResult,
                })
                .chain(std::iter::once(SampleChange::Add {
                    id: "typed".into(),
                    input: SampleInput::MeaningRequest {
                        meaning: bound.clone(),
                    },
                    annotation: "意义不消除表面歧义".into(),
                    source: SourceBinding::BindToResult,
                }))
                .collect(),
            );
            if let FiniteCommand::Language {
                action: LanguageAction::CreateRoot { spec },
                ..
            } = &mut root.command
            {
                *spec = RootSpec::for_profile(profile, seed, "intent impact", spelling).unwrap();
            }
            submit(&tmp.0, &root).unwrap();
            let loaded = FiniteProjectStore::new(&tmp.0).unwrap().load().unwrap();
            let target = loaded.project.lexeme_id(Lexeme::Noun(unchanged));
            let partner = loaded.project.lexeme_id(Lexeme::Noun(changed));
            confirm_sample(&tmp.0, "unresolved", CanonBinding::UndecidedSpelling {});
            confirm_sample(
                &tmp.0,
                "lexical",
                CanonBinding::Lexeme { id: target.clone() },
            );
            confirm_sample(
                &tmp.0,
                "intent",
                CanonBinding::Meaning {
                    meaning: bound.clone(),
                },
            );
            confirm_sample(
                &tmp.0,
                "typed",
                CanonBinding::Meaning {
                    meaning: bound.clone(),
                },
            );
            let original = inspect_canon(&tmp.0).author_canon.unwrap().active;
            let request = canon_operation(
                &tmp.0,
                "merge",
                sound_command(vec![BuiltinChange::SibilantStopMerger]),
            );
            let before = files(&tmp.0);
            let report = serde_json::to_value(
                finite_project(&impact_request(&tmp.0, &request, meaning()).to_string())
                    .unwrap()
                    .data
                    .impact
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(files(&tmp.0), before);
            assert_eq!(report["schemaVersion"], "telysta-change-impact.v2");
            let canon = &report["canon"];
            assert_eq!(canon["unresolvedConfirmations"], 1);
            let rows = canon["confirmations"].as_array().unwrap();
            assert_eq!(rows.len(), 4);
            for (row, confirmation) in rows.iter().zip(&original) {
                assert_eq!(
                    row["confirmation"],
                    serde_json::to_value(confirmation).unwrap()
                );
                if confirmation.source.id != "typed" {
                    assert_eq!(row["sourceBefore"]["evaluation"]["kind"], "gap");
                    assert_eq!(row["sourceAfter"]["sentence"], Value::Null);
                    assert_eq!(row["sourceChanges"], json!([]));
                }
            }
            assert_eq!(rows[0]["intent"], json!({"kind":"undecidedSpelling"}));
            let lexical = &rows[1]["intent"];
            assert_eq!(lexical["id"], serde_json::to_value(&target).unwrap());
            assert_eq!(
                lexical["before"]["form"]["spelling"],
                lexical["after"]["form"]["spelling"]
            );
            assert_eq!(
                lexical["before"]["form"]["phonemic"],
                lexical["after"]["form"]["phonemic"]
            );
            assert_eq!(lexical["changes"], json!(["analysis"]));
            assert!(!lexical["before"]["homophones"]
                .as_array()
                .unwrap()
                .contains(&serde_json::to_value(&partner).unwrap()));
            assert!(lexical["after"]["homophones"]
                .as_array()
                .unwrap()
                .contains(&serde_json::to_value(&partner).unwrap()));
            assert_eq!(
                lexical["after"]["homographs"]
                    .as_array()
                    .unwrap()
                    .contains(&serde_json::to_value(&partner).unwrap()),
                spelling == SpellingMode::Phonemic
            );
            for index in [2, 3] {
                let linked = &rows[index]["intent"];
                assert_eq!(linked["meaning"], serde_json::to_value(&bound).unwrap());
                assert_ne!(linked["meaning"], report["meaning"]);
                assert_eq!(linked["before"]["reading"]["status"], "ok");
                assert_ne!(
                    linked["before"]["sentence"]["phonemic"],
                    linked["after"]["sentence"]["phonemic"]
                );
                if spelling == SpellingMode::Phonemic {
                    assert_eq!(linked["after"]["reading"]["code"], "ambiguous_surface");
                } else {
                    assert_eq!(
                        linked["before"]["sentence"]["surface"],
                        linked["after"]["sentence"]["surface"]
                    );
                    assert_eq!(linked["after"]["reading"]["status"], "ok");
                    assert!(!linked["changes"]
                        .as_array()
                        .unwrap()
                        .contains(&json!("spelling")));
                }
            }
            let other_global = serde_json::to_value(
                finite_project(&impact_request(&tmp.0, &request, bound.clone()).to_string())
                    .unwrap()
                    .data
                    .impact
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(other_global["canon"], report["canon"]);
            assert!(report["manualMarkdown"]
                .as_str()
                .unwrap()
                .contains("````json\n"));
            let saved = submit(&tmp.0, &request).unwrap();
            assert_eq!(saved.author_canon.as_ref().unwrap().active, original);
            assert_eq!(
                serde_json::to_value(saved.history_head).unwrap(),
                report["after"]["historyHead"]
            );
            assert_eq!(
                open(&tmp.0, Value::Null)
                    .unwrap()
                    .author_canon
                    .unwrap()
                    .active,
                original
            );
            let repeated = canon_operation(
                &tmp.0,
                "no-hit",
                sound_command(vec![BuiltinChange::SibilantStopMerger]),
            );
            let unchanged =
                finite_project(&impact_request(&tmp.0, &repeated, bound.clone()).to_string())
                    .unwrap()
                    .data
                    .impact
                    .unwrap();
            assert_eq!(unchanged.canon.unwrap().changed_confirmations, 0);
        }
    }
}

#[test]
fn revoked_deleted_sources_do_not_reappear_as_active_impact_and_empty_canon_stays_versioned() {
    let tmp = Temp::new();
    submit(
        &tmp.0,
        &root_request(
            ["telysta", "weiser"]
                .into_iter()
                .map(|name| SampleChange::Add {
                    id: name.into(),
                    input: SampleInput::SurfaceText { text: name.into() },
                    annotation: "未决".into(),
                    source: SourceBinding::BindToResult,
                })
                .collect(),
        ),
    )
    .unwrap();
    confirm_sample(&tmp.0, "telysta", CanonBinding::UndecidedSpelling {});
    confirm_sample(&tmp.0, "weiser", CanonBinding::UndecidedSpelling {});
    for (index, name) in ["telysta", "weiser"].into_iter().enumerate() {
        submit(
            &tmp.0,
            &canon_operation(
                &tmp.0,
                &format!("revoke-{name}"),
                FiniteCommand::CanonRevoke {
                    id: CanonId::parse(name).unwrap(),
                },
            ),
        )
        .unwrap();
        branch_command(
            &tmp.0,
            &format!("delete-{name}"),
            FiniteCommand::Workspace {
                sample_changes: vec![SampleChange::Remove { id: name.into() }],
            },
        );
        let operation = canon_operation(
            &tmp.0,
            &format!("preview-{name}"),
            sound_command(vec![BuiltinChange::IntervocalicVoicing]),
        );
        let before = files(&tmp.0);
        let report = serde_json::to_value(
            finite_project(&impact_request(&tmp.0, &operation, meaning()).to_string())
                .unwrap()
                .data
                .impact
                .unwrap(),
        )
        .unwrap();
        assert_eq!(files(&tmp.0), before);
        assert_eq!(report["schemaVersion"], "telysta-change-impact.v2");
        assert_eq!(
            report["canon"]["confirmations"].as_array().unwrap().len(),
            1 - index
        );
        assert_eq!(report["canon"]["changedConfirmations"], 0);
        assert_eq!(
            open(&tmp.0, Value::Null)
                .unwrap()
                .author_canon
                .unwrap()
                .decisions
                .len(),
            3 + index
        );
    }
}

#[test]
fn canon_inspection_is_read_only_and_does_not_enable_or_upgrade_old_projects() {
    let tmp = Temp::new();
    let source = SampleChange::Add {
        id: "name".into(),
        input: SampleInput::SurfaceText {
            text: "telysta".into(),
        },
        annotation: "含义和读音未定".into(),
        source: SourceBinding::BindToResult,
    };
    let original = submit(&tmp.0, &root_request(vec![source])).unwrap();
    let before = files(&tmp.0);
    let inspected = inspect_canon(&tmp.0);
    assert_eq!(
        inspected.schema_version,
        "telysta-finite-project-response.v5"
    );
    let report = inspected.author_canon.unwrap();
    assert!(!report.has_canon_history);
    assert!(report.active.is_empty());
    assert!(report.decisions.is_empty());
    assert_eq!(report.sources.len(), 1);
    assert_eq!(report.lexemes.len(), 20);
    assert_eq!(report.sources[0].sample, original.samples[0]);
    assert_eq!(
        report.sources[0].source_hash,
        canon_source_hash(&original.samples[0])
    );
    assert!(matches!(
        report.sources[0].current_evaluation,
        SampleEvaluation::Gap { .. }
    ));
    assert!(report.sources[0].current_sentence.is_none());
    assert_eq!(files(&tmp.0), before);
    let opened = serde_json::to_value(open(&tmp.0, Value::Null).unwrap()).unwrap();
    assert_eq!(
        opened["schemaVersion"],
        "telysta-finite-project-response.v1"
    );
    assert!(!opened.as_object().unwrap().contains_key("authorCanon"));
}

#[test]
fn canon_confirms_reopens_changes_and_revokes_with_same_revision_manual_evidence() {
    use telysta_core::preview::ProfileId;
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        let tmp = Temp::new();
        let mut input = root_request(
            ["telysta", "weiser"]
                .into_iter()
                .map(|name| SampleChange::Add {
                    id: name.into(),
                    input: SampleInput::SurfaceText { text: name.into() },
                    annotation: "原拼写保留，含义/读音未定".into(),
                    source: SourceBinding::BindToResult,
                })
                .collect(),
        );
        if let FiniteCommand::Language {
            action: LanguageAction::CreateRoot { spec },
            ..
        } = &mut input.command
        {
            *spec = RootSpec::for_profile(profile, 42, "author canon test", SpellingMode::Phonemic)
                .unwrap();
        }
        let created = submit(&tmp.0, &input).unwrap();
        for name in ["telysta", "weiser"] {
            let report = inspect_canon(&tmp.0).author_canon.unwrap();
            let source = report.sources.iter().find(|s| s.sample.id == name).unwrap();
            let operation = canon_operation(
                &tmp.0,
                name,
                FiniteCommand::CanonConfirm {
                    id: CanonId::parse(name).unwrap(),
                    sample_id: name.into(),
                    expected_source_hash: source.source_hash.clone(),
                    binding: CanonBinding::UndecidedSpelling {},
                },
            );
            let saved = submit(&tmp.0, &operation).unwrap();
            assert_eq!(saved.schema_version, "telysta-finite-project-response.v5");
            assert_eq!(saved.history_head, created.history_head);
            assert_eq!(saved.state_semantic_hash, created.state_semantic_hash);
        }
        let changed = branch_command(
            &tmp.0,
            "voice",
            sound_command(vec![BuiltinChange::IntervocalicVoicing]),
        );
        assert_eq!(changed.author_canon.as_ref().unwrap().active.len(), 2);
        assert_ne!(changed.history_head, created.history_head);
        assert_eq!(changed.samples, created.samples);
        let report = changed.author_canon.as_ref().unwrap();
        assert!(report.sources.iter().all(|s| s.current_sentence.is_none()));
        assert_eq!(
            report.active[0].source.source_head,
            created.history_head.clone().unwrap()
        );
        assert_eq!(
            report.active[0].at.head,
            created.history_head.clone().unwrap()
        );
        let before = files(&tmp.0);
        let reopened = open(&tmp.0, Value::Null).unwrap();
        assert_eq!(files(&tmp.0), before);
        assert_eq!(reopened.manual_markdown, changed.manual_markdown);
        let manual = reopened.manual_markdown.unwrap();
        assert!(manual.contains("## 作者确认与撤销"));
        assert!(manual.contains("telysta"));
        assert!(manual.contains("weiser"));
        assert!(manual.contains("完整作者决定证据"));
        assert!(manual.contains("````json\n"));
        let revoked = submit(
            &tmp.0,
            &canon_operation(
                &tmp.0,
                "revoke",
                FiniteCommand::CanonRevoke {
                    id: CanonId::parse("telysta").unwrap(),
                },
            ),
        )
        .unwrap();
        let report = revoked.author_canon.unwrap();
        assert_eq!(report.active.len(), 1);
        assert_eq!(report.decisions.len(), 3);
        assert!(revoked.manual_markdown.unwrap().contains("后来已撤销"));
        let retry = submit(&tmp.0, &input).unwrap();
        assert!(retry.replayed);
        assert_eq!(retry.author_canon.unwrap().active.len(), 1);
    }
}

#[test]
fn canon_inspection_and_association_protocols_fail_closed_without_changing_files() {
    let tmp = Temp::new();
    let root = submit(
        &tmp.0,
        &root_request(vec![SampleChange::Add {
            id: "name".into(),
            input: SampleInput::SurfaceText {
                text: "telysta".into(),
            },
            annotation: String::new(),
            source: SourceBinding::BindToResult,
        }]),
    )
    .unwrap();
    let valid = json!({"schemaVersion":"telysta-finite-project-request.v4","query":null,
        "action":{"kind":"inspectCanon","projectRoot":tmp.0,"expectedAuthority":root.authority_hash}});
    let before = files(&tmp.0);
    for index in 0..4 {
        let mut request = valid.clone();
        match index {
            0 => request["schemaVersion"] = json!(REQUEST_SCHEMA),
            1 => request["query"] = json!({"meaning":meaning(),"analyzeText":null}),
            2 => request["action"]["extra"] = json!(true),
            _ => request["action"]["expectedAuthority"] = json!("0".repeat(64)),
        }
        assert!(finite_project(&request.to_string()).is_err());
        assert_eq!(files(&tmp.0), before);
    }
    let report = inspect_canon(&tmp.0).author_canon.unwrap();
    let source = &report.sources[0];
    let operation = canon_operation(
        &tmp.0,
        "false-association",
        FiniteCommand::CanonConfirm {
            id: CanonId::parse("name").unwrap(),
            sample_id: "name".into(),
            expected_source_hash: source.source_hash.clone(),
            binding: CanonBinding::Lexeme {
                id: report.lexemes[0].id.clone(),
            },
        },
    );
    let mut forged = serde_json::to_value(&operation).unwrap();
    forged["command"]["binding"]["id"]["languageId"] = json!("telysta:language:foreign");
    let forged: FiniteRequest = serde_json::from_value(forged).unwrap();
    assert!(submit(&tmp.0, &forged).is_err());
    assert_eq!(files(&tmp.0), before);
    let mut unknown = serde_json::to_value(&operation).unwrap();
    unknown["command"]["binding"]["pronunciation"] = json!("guessed");
    assert!(serde_json::from_value::<FiniteRequest>(unknown).is_err());
    assert_eq!(files(&tmp.0), before);
}
