//! Actual closed JSON use cases over real saved projects; no mock evaluator.
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use telysta_application::finite::{
    finite_project, FiniteApplicationError, REQUEST_SCHEMA, REQUEST_SCHEMA_V5, REQUEST_SCHEMA_V6,
    RESPONSE_SCHEMA_V8,
};
use telysta_core::{
    execution_identity::{OperationId, ProjectId, RunId},
    finite::*,
    preview::{
        history::{BuiltinChange, SpellingMode},
        lexical::{reference::*, *},
        sound_design::{RootShape, SoundDesign},
        Polarity, Predicate, ProfileId, SpeechAct, Tense,
    },
};
use telysta_storage::finite::{FiniteProjectStore, LoadedFiniteProject};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!(
            "telysta-reference-rpc-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )))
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
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, path: &Path, result: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(path).unwrap() {
            let p = entry.unwrap().path();
            if p.is_dir() {
                walk(root, &p, result);
            } else {
                result.insert(p.strip_prefix(root).unwrap().into(), fs::read(p).unwrap());
            }
        }
    }
    let mut result = BTreeMap::new();
    walk(root, root, &mut result);
    result
}
fn invoke(value: Value) -> Result<Value, FiniteApplicationError> {
    finite_project(&value.to_string()).map(|r| serde_json::to_value(r.data).unwrap())
}
fn envelope(t: &Temp, p: &LoadedFiniteProject, action: Value) -> Value {
    json!({"schemaVersion":REQUEST_SCHEMA_V6,"projectRoot":t.0,"projectId":p.project.project_id(),"languageId":p.project.language_id(),"expectedAuthority":p.authority,"action":action})
}
fn read(t: &Temp, action: Value) -> Value {
    invoke(envelope(t, &t.store().load().unwrap(), action)).unwrap()
}
fn submit(t: &Temp, request: &FiniteRequest) -> Value {
    invoke(json!({"schemaVersion":REQUEST_SCHEMA,"query":null,"action":{"kind":"submit","projectRoot":t.0,"request":request}})).unwrap()
}
fn command_request(t: &Temp, key: &str, command: FiniteCommand) -> FiniteRequest {
    let p = t.store().load().unwrap();
    FiniteRequest::reference_request(
        &p.project,
        p.authority,
        key,
        OperationId::new(key).unwrap(),
        RunId::new(key).unwrap(),
        "作者明确提交",
        command,
    )
    .unwrap()
}
fn commit(t: &Temp, key: &str, command: FiniteCommand) -> Value {
    submit(t, &command_request(t, key, command))
}
fn draft(t: &Temp, action: Value) -> FiniteCommand {
    serde_json::from_value(read(t, action)["reference"]["preparedCommand"].clone()).unwrap()
}
fn root(t: &Temp, profile: ProfileId, configured: bool) -> FiniteRequest {
    let spec = if configured {
        RootSpec::configured(
            profile,
            53,
            "reference rpc",
            SpellingMode::Phonemic,
            SoundDesign::all_sounds([(RootShape::Cvcv, 1)]),
        )
        .unwrap()
    } else {
        RootSpec::for_profile(profile, 53, "reference rpc", SpellingMode::Phonemic).unwrap()
    };
    let request = FiniteRequest::new(
        ProjectId::new("reference-rpc").unwrap(),
        LanguageId::new("reference-rpc").unwrap(),
        "root",
        OperationId::new("root").unwrap(),
        RunId::new("root").unwrap(),
        None,
        None,
        "创建祖语",
        FiniteCommand::Language {
            action: LanguageAction::CreateRoot { spec },
            sample_changes: vec![SampleChange::Add {
                id: "original".into(),
                input: SampleInput::SurfaceText {
                    text: "weiser".into(),
                },
                annotation: "原拼写，未决定读音".into(),
                source: SourceBinding::BindToResult,
            }],
        },
    )
    .unwrap();
    submit(t, &request);
    request
}
fn actor(p: &FiniteProject, key: &str) -> ReferentId {
    ReferentId::new(p.project_id().clone(), key).unwrap()
}
fn name(p: &FiniteProject, key: &str) -> LexemeId {
    LexemeId::new(p.language_id().clone(), key).unwrap()
}
fn context(p: &FiniteProject, speaker: &str) -> ContextInput {
    ContextInput {
        speaker: Some(actor(p, speaker)),
        addressee: Some(actor(p, if speaker == "a" { "b" } else { "a" })),
        names: vec![
            NamingBinding {
                name: name(p, "name-b"),
                referent: actor(p, "b"),
            },
            NamingBinding {
                name: name(p, "name-a"),
                referent: actor(p, "a"),
            },
        ],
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
fn role(key: &str, phones: Value) -> Value {
    json!({"stableKey":key,"phones":phones,"animate":true})
}
fn pair(prefix: &str) -> Value {
    json!({"speaker":role(&format!("{prefix}-speaker"),json!(["A","L","A"])),"addressee":role(&format!("{prefix}-addressee"),json!(["U","L","U"]))})
}
fn prepare(t: &Temp, profile: ProfileId, configured: bool) -> (FiniteRequest, HistoryHead) {
    let original = root(t, profile, configured);
    let before = files(&t.0);
    let catalog = read(t, json!({"kind":"catalog"}));
    assert_eq!(catalog["schemaVersion"], RESPONSE_SCHEMA_V8);
    assert_eq!(catalog["reference"]["isReferenceFormat"], false);
    assert_eq!(files(&t.0), before);
    for key in ["a", "b"] {
        let c = draft(
            t,
            json!({"kind":"prepareReferent","stableKey":key,"label":"相同显示名","definition":format!("独立角色{key}")}),
        );
        commit(t, &format!("declare-{key}"), c);
    }
    let p = t.store().load().unwrap();
    assert!(p.project.reference_language().is_none());
    assert!(!p.project.has_lexical_history());
    let proof = p.project.objects().proof;
    let report = read(t, json!({"kind":"catalog"}));
    assert_eq!(report["writeContext"]["commandSchema"], COMMAND_SCHEMA_V6);
    assert_eq!(report["writeContext"]["referenceEnabled"], false);
    assert_eq!(p.project.objects().proof, proof);
    commit(
        t,
        "lexicon",
        FiniteCommand::Language {
            action: LanguageAction::EnableLexicon {
                spec: LexicalContract::current(),
            },
            sample_changes: vec![],
        },
    );
    let lexical_head = t.store().load().unwrap().project.head().clone();
    let c = draft(
        t,
        json!({"kind":"prepareEnableReference","pronouns":pair("initial")}),
    );
    commit(t, "enable-reference", c);
    for (key, phones, definition) in [
        ("name-a", json!(["A", "P", "A"]), "第一个定义"),
        (
            "name-b",
            json!(["U", "T", "U"]),
            "第二个定义\n````\n# forged heading\n<script>unsafe</script>",
        ),
    ] {
        let c = draft(
            t,
            json!({"kind":"prepareName","stableKey":key,"formation":{"kind":"root","phones":phones},"animate":true,"label":"同名词项 ```","definition":definition}),
        );
        let request = command_request(t, key, c);
        let before = files(&t.0);
        let impact = read(
            t,
            json!({"kind":"previewChange","request":request,"witness":null}),
        );
        assert_eq!(
            impact["reference"]["impact"]["requestHash"],
            serde_json::to_value(request.request_hash().unwrap()).unwrap()
        );
        assert_eq!(files(&t.0), before);
        submit(t, &request);
    }
    (original, lexical_head)
}
fn subject(view: &Value) -> &Value {
    &view["sentence"]["plan"]["utterance"]["subjectReferent"]
}
fn saved_workflow(profile: ProfileId, configured: bool) {
    let t = Temp::new();
    let (old_root, lexical_head) = prepare(&t, profile, configured);
    let p = t.store().load().unwrap();
    let m = meaning(&p.project);
    let ctx_a = context(&p.project, "a");
    let ctx_b = context(&p.project, "b");
    let input_a = SampleInput::ReferenceMeaningRequest {
        meaning: Box::new(m.clone()),
        context: ctx_a.clone(),
    };
    let input_b = SampleInput::ReferenceMeaningRequest {
        meaning: Box::new(m.clone()),
        context: ctx_b.clone(),
    };
    let query = read(
        &t,
        json!({"kind":"evaluate","head":p.project.head(),"input":input_a}),
    );
    assert_eq!(query["reference"]["query"]["reading"]["kind"], "reference");
    let text = query["reference"]["query"]["sentence"]["surface"]
        .as_str()
        .unwrap();
    let raw_a = SampleInput::ReferenceSurfaceText {
        text: text.into(),
        context: ctx_a,
    };
    let no_context = read(
        &t,
        json!({"kind":"evaluate","head":p.project.head(),"input":{"kind":"surfaceText","text":text}}),
    );
    assert_eq!(
        no_context["reference"]["query"]["evaluation"]["kind"],
        "gap"
    );
    let c = draft(
        &t,
        json!({"kind":"prepareScene","stableKey":"dialogue","expectedRevision":null,"label":"两角色场景","annotation":"相同词形，独立语境","lines":[
            {"stableKey":"one","source":{"kind":"newSource","source":{"id":"source-a","input":raw_a,"annotation":"原始台词 ```","source":{"kind":"bindToResult"}}}},
            {"stableKey":"two","source":{"kind":"newSource","source":{"id":"source-b","input":input_b,"annotation":"第二台词","source":{"kind":"bindToResult"}}}}
        ]}),
    );
    let saved = commit(&t, "scene", c);
    assert_eq!(saved["schemaVersion"], RESPONSE_SCHEMA_V8);
    let p = t.store().load().unwrap();
    let source = p
        .project
        .resolve_source_record("source-a")
        .unwrap()
        .unwrap()
        .clone();
    let a = actor(&p.project, "a");
    let b = actor(&p.project, "b");
    let sa = saved["reference"]["sources"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["source"]["id"] == "source-a")
        .unwrap();
    let sb = saved["reference"]["sources"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["source"]["id"] == "source-b")
        .unwrap();
    assert_eq!(
        subject(&sa["currentView"]),
        &serde_json::to_value(&a).unwrap()
    );
    assert_eq!(
        subject(&sb["currentView"]),
        &serde_json::to_value(&b).unwrap()
    );
    assert_eq!(
        sa["currentView"]["sentence"]["surface"],
        sb["currentView"]["sentence"]["surface"]
    );
    let revision = p
        .project
        .reference_workspace()
        .unwrap()
        .referent(&a)
        .unwrap()
        .id
        .clone();
    let rename = command_request(
        &t,
        "rename",
        FiniteCommand::ReferenceWorkspace {
            action: ReferenceWorkspaceAction::UpdateReferent {
                id: a.clone(),
                expected_revision: revision,
                label: "新版角色甲".into(),
                definition: "新资料".into(),
            },
        },
    );
    let before = files(&t.0);
    let impact = read(
        &t,
        json!({"kind":"previewChange","request":rename,"witness":null}),
    );
    assert_eq!(impact["reference"]["impact"]["changedReferents"], 1);
    assert_eq!(impact["reference"]["impact"]["changedSources"], 0);
    assert_eq!(
        impact["reference"]["impact"]["before"]["stateSemanticHash"],
        impact["reference"]["impact"]["after"]["stateSemanticHash"]
    );
    assert_eq!(files(&t.0), before);
    submit(&t, &rename);
    let p = t.store().load().unwrap();
    commit(
        &t,
        "intent-b",
        FiniteCommand::CanonConfirm {
            id: CanonId::parse("intent-b").unwrap(),
            sample_id: source.id.clone(),
            expected_source_hash: canon_source_hash(&source),
            binding: CanonBinding::ReferenceMeaning {
                meaning: Box::new(m.clone()),
                context: ctx_b.clone(),
            },
        },
    );
    let report = read(&t, json!({"kind":"inspectCanon"}));
    let canon = &report["reference"]["canon"]["active"][0];
    assert_eq!(
        subject(&canon["currentSource"]),
        &serde_json::to_value(&a).unwrap()
    );
    assert_eq!(
        subject(&canon["intent"]["value"]),
        &serde_json::to_value(&b).unwrap()
    );
    assert_eq!(
        canon["confirmation"]["source"]["sourceReferenceContext"]["referents"][0]["label"],
        "相同显示名"
    );
    assert_eq!(
        canon["confirmation"]["intentContextSnapshot"]["referents"][0]["label"],
        "新版角色甲"
    );
    let scene_id = SceneId::new(p.project.project_id().clone(), "dialogue").unwrap();
    let first_revision = p
        .project
        .reference_workspace()
        .unwrap()
        .scene(&scene_id)
        .unwrap()
        .id
        .clone();
    let c = draft(
        &t,
        json!({"kind":"prepareScene","stableKey":"dialogue","expectedRevision":first_revision,"label":"改过语境","annotation":"保留同Line","lines":[{"stableKey":"one","source":{"kind":"newSource","source":{"id":"source-a2","input":input_b,"annotation":"新语境","source":{"kind":"bindToResult"}}}}]}),
    );
    let changed = commit(&t, "context-edit", c);
    assert_eq!(
        changed["reference"]["sceneHistory"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let old = read(
        &t,
        json!({"kind":"evaluateSource","head":t.store().load().unwrap().project.head(),"sourceId":"source-a"}),
    );
    assert_eq!(
        subject(&old["reference"]["query"]),
        &serde_json::to_value(&a).unwrap()
    );
    let historical = read(
        &t,
        json!({"kind":"inspectScene","id":scene_id,"revision":first_revision}),
    );
    assert_eq!(
        historical["reference"]["selectedScene"]["lines"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let p = t.store().load().unwrap();
    let head = p.project.head().clone();
    commit(
        &t,
        "voice",
        FiniteCommand::Language {
            action: LanguageAction::AppendSoundChanges {
                changes: vec![BuiltinChange::IntervocalicVoicing],
            },
            sample_changes: vec![],
        },
    );
    let older = read(
        &t,
        json!({"kind":"evaluateSource","head":head,"sourceId":"source-a"}),
    );
    assert_eq!(
        older["reference"]["query"]["evaluation"],
        serde_json::to_value(&source.original_evaluation).unwrap()
    );
    commit(
        &t,
        "old-branch",
        FiniteCommand::ForkBranch {
            branch_id: BranchId::parse("old").unwrap(),
            label: "旧词汇分支".into(),
            source_branch: BranchId::main(),
            source_head: lexical_head,
        },
    );
    let disabled = read(&t, json!({"kind":"catalog"}));
    assert_eq!(disabled["writeContext"]["commandSchema"], COMMAND_SCHEMA_V6);
    assert_eq!(disabled["writeContext"]["referenceEnabled"], false);
    assert_eq!(
        disabled["reference"]["canon"]["active"][0]["currentSource"]["evaluation"]["code"],
        "referenceLayerNotEnabled"
    );
    let c = draft(
        &t,
        json!({"kind":"prepareEnableReference","pronouns":pair("sibling")}),
    );
    commit(&t, "sibling-enable", c);
    let before = files(&t.0);
    let compared = read(
        &t,
        json!({"kind":"compareBranches","otherBranch":BranchId::main(),"input":input_a}),
    );
    assert_eq!(
        compared["reference"]["comparison"]["ancestor"]["snapshot"]["referenceEnabled"],
        false
    );
    assert_eq!(
        compared["reference"]["comparison"]["current"]["sentence"]["evaluation"]["kind"],
        "accepted"
    );
    assert_eq!(
        compared["reference"]["comparison"]["other"]["sentence"]["evaluation"]["kind"],
        "accepted"
    );
    assert_eq!(files(&t.0), before);
    let retry = submit(&t, &old_root);
    assert_eq!(retry["replayed"], true);
    assert_eq!(retry["schemaVersion"], RESPONSE_SCHEMA_V8);
    assert!(retry["projectionError"].is_null());
    assert_eq!(
        retry["originalResult"],
        serde_json::to_value(&t.store().load().unwrap().project.ledger()[0].result).unwrap()
    );
    assert_eq!(files(&t.0), before);
    let manual = retry["manualMarkdown"].as_str().unwrap();
    assert!(manual.contains("已保存语言使用手册") && manual.contains("独立的作者意图"));
    assert!(
        !manual.contains("这是纯内核教学篇") && !manual.contains("非权威内存预览；尚未保存为项目")
    );
    let quoted = read(&t, json!({"kind":"catalog"}));
    let manual = quoted["manualMarkdown"].as_str().unwrap();
    // Definitions with arbitrary Markdown remain inside dynamic fences.
    // Names are absent on this old branch; main branch will retain them.
    assert!(manual.contains("保存的短场景"));
}
#[test]
fn rpc_v8_two_profiles_save_context_intent_history_compare_and_exact_retry() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        saved_workflow(profile, false);
    }
}
#[test]
fn rpc_v8_configured_profiles_save_context_intent_history_compare_and_exact_retry() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        saved_workflow(profile, true);
    }
}
#[test]
fn rpc_v8_closed_boundary_stale_authority_and_reads_never_create_or_publish() {
    let t = Temp::new();
    root(&t, ProfileId::AgglutinativeV1, false);
    let p = t.store().load().unwrap();
    let before = files(&t.0);
    let mut invalid = envelope(&t, &p, json!({"kind":"catalog"}));
    invalid["extra"] = true.into();
    assert_eq!(invoke(invalid).unwrap_err().code, "invalid_reference_query");
    let mut invalid = envelope(&t, &p, json!({"kind":"catalog","input":null}));
    assert_eq!(
        invoke(invalid.clone()).unwrap_err().code,
        "invalid_reference_query"
    );
    invalid["action"] = json!({"kind":"previewChange","request":p.project.ledger()[0].request});
    assert_eq!(invoke(invalid).unwrap_err().code, "invalid_reference_query");
    for action in [
        json!({"kind":"prepareEnableReference"}),
        json!({"kind":"prepareDeicticWords"}),
        json!({"kind":"inspectScene","id":SceneId::new(p.project.project_id().clone(),"missing").unwrap()}),
    ] {
        assert_eq!(
            invoke(envelope(&t, &p, action)).unwrap_err().code,
            "invalid_reference_query"
        );
    }
    assert_eq!(files(&t.0), before);
    let c = draft(
        &t,
        json!({"kind":"prepareReferent","stableKey":"a","label":"a","definition":"a"}),
    );
    commit(&t, "declare", c);
    assert_eq!(
        invoke(envelope(&t, &p, json!({"kind":"catalog"})))
            .unwrap_err()
            .code,
        "stale_project"
    );
    let p = t.store().load().unwrap();
    let mut foreign = envelope(&t, &p, json!({"kind":"catalog"}));
    foreign["languageId"] = serde_json::to_value(LanguageId::new("foreign").unwrap()).unwrap();
    assert_eq!(invoke(foreign).unwrap_err().code, "source_mismatch");
    let old = json!({"schemaVersion":REQUEST_SCHEMA_V5,"projectRoot":t.0,"projectId":p.project.project_id(),"languageId":p.project.language_id(),"expectedAuthority":p.authority,"action":{"kind":"catalog"}});
    assert_eq!(
        invoke(old).unwrap_err().code,
        "unsupported_reference_protocol"
    );
    let absent = Temp::new();
    let mut missing = envelope(&t, &p, json!({"kind":"catalog"}));
    missing["projectRoot"] = serde_json::to_value(&absent.0).unwrap();
    assert!(invoke(missing).is_err());
    assert!(!absent.0.exists());
}
