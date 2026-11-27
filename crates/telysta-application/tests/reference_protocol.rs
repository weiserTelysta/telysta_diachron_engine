//! Legacy control envelopes route v6 projects to the complete v8 report. The
//! old lexical-only read and audio protocols still reject incomplete views.
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use telysta_application::{
    audio,
    finite::{
        finite_project, FiniteApplicationError, REQUEST_SCHEMA, REQUEST_SCHEMA_V2,
        REQUEST_SCHEMA_V4, REQUEST_SCHEMA_V5,
    },
};
use telysta_core::{
    execution_identity::{OperationId, ProjectId, RunId},
    finite::*,
    preview::{
        history::SpellingMode, lexical::reference::ReferentId, Meaning, Noun, NounPhrase, Number,
        Polarity, Predicate, ProfileId, SpeechAct, Tense,
    },
};
use telysta_storage::finite::{FiniteProjectStore, LoadedFiniteProject};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!(
            "telysta-reference-app-{}-{}",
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
    fn walk(root: &Path, path: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                out.insert(
                    path.strip_prefix(root).unwrap().into(),
                    fs::read(path).unwrap(),
                );
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}
fn invoke(value: Value) -> Result<Value, FiniteApplicationError> {
    finite_project(&value.to_string()).map(|r| serde_json::to_value(r.data).unwrap())
}
fn request(p: &LoadedFiniteProject, key: &str, command: FiniteCommand) -> FiniteRequest {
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
fn language(action: LanguageAction) -> FiniteCommand {
    FiniteCommand::Language {
        action,
        sample_changes: vec![],
    }
}
fn root(t: &Temp, profile: ProfileId) -> (LoadedFiniteProject, FiniteRequest) {
    let r = FiniteRequest::new(
        ProjectId::new("reference-app").unwrap(),
        LanguageId::new("reference-app").unwrap(),
        "root",
        OperationId::new("root").unwrap(),
        RunId::new("root").unwrap(),
        None,
        None,
        "root",
        language(LanguageAction::CreateRoot {
            spec: RootSpec::for_profile(profile, 42, "reference", SpellingMode::Phonemic).unwrap(),
        }),
    )
    .unwrap();
    (t.store().submit(r.clone()).unwrap().loaded, r)
}
fn meaning() -> Meaning {
    Meaning {
        subject: NounPhrase {
            noun: Noun::Hunter,
            number: Number::Singular,
        },
        predicate: Predicate::Sleep,
        object: None,
        polarity: Polarity::Positive,
        tense: Tense::Present,
        speech_act: SpeechAct::Statement,
    }
}
fn assert_legacy_controls_complete_and_old_component_reads_rejected(
    t: &Temp,
    p: &LoadedFiniteProject,
) {
    let before = files(&t.0);
    let actions = [
        json!({"schemaVersion":REQUEST_SCHEMA,"query":null,"action":{"kind":"open","projectRoot":t.0}}),
        json!({"schemaVersion":REQUEST_SCHEMA_V4,"query":null,"action":{"kind":"inspectCanon","projectRoot":t.0,"expectedAuthority":p.authority}}),
        json!({"schemaVersion":REQUEST_SCHEMA_V2,"query":null,"action":{"kind":"compareBranches","projectRoot":t.0,"expectedAuthority":p.authority,"otherBranch":BranchId::main(),"meaning":meaning()}}),
        json!({"schemaVersion":REQUEST_SCHEMA_V5,"projectRoot":t.0,"projectId":p.project.project_id(),"languageId":p.project.language_id(),"expectedAuthority":p.authority,"action":{"kind":"catalog"}}),
    ];
    for (index, action) in actions.into_iter().enumerate() {
        if index < 3 {
            let data = invoke(action).unwrap();
            assert_eq!(data["schemaVersion"], "telysta-finite-project-response.v8");
            assert!(!data["reference"].is_null());
            assert!(data["projectionError"].is_null());
        } else {
            assert_eq!(
                invoke(action).unwrap_err().code,
                "unsupported_reference_protocol"
            );
        }
    }
    let audio = json!({"schemaVersion":audio::REQUEST_SCHEMA,"projectRoot":t.0,"projectId":p.project.project_id(),"languageId":p.project.language_id(),"historyHead":p.project.head(),"stateSemanticHash":p.project.state_hash(),"input":{"kind":"meaningRequest","meaning":meaning()}});
    assert_eq!(
        audio::render_speech(&audio.to_string()).unwrap_err().code,
        "unsupported_reference_protocol"
    );
    assert_eq!(files(&t.0), before);
}

#[test]
fn controls_project_workspace_first_and_inactive_branch_without_writing() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        let t = Temp::new();
        let (p, root) = root(&t, profile);
        let r = request(
            &p,
            "declare",
            FiniteCommand::ReferenceWorkspace {
                action: ReferenceWorkspaceAction::DeclareReferent {
                    id: ReferentId::new(p.project.project_id().clone(), "a").unwrap(),
                    label: "a".into(),
                    definition: "角色".into(),
                },
            },
        );
        let p = t.store().submit(r).unwrap().loaded;
        assert!(!p.project.has_lexical_history());
        assert_legacy_controls_complete_and_old_component_reads_rejected(&t, &p);
        let p = t
            .store()
            .submit(request(
                &p,
                "lexicon",
                language(LanguageAction::EnableLexicon {
                    spec: LexicalContract::current(),
                }),
            ))
            .unwrap()
            .loaded;
        let p = t
            .store()
            .submit(request(
                &p,
                "reference",
                language(LanguageAction::EnableReference {
                    spec: ReferenceContract::current(),
                    pronouns: None,
                }),
            ))
            .unwrap()
            .loaded;
        let p = t
            .store()
            .submit(request(
                &p,
                "old-branch",
                FiniteCommand::ForkBranch {
                    branch_id: BranchId::parse("old").unwrap(),
                    label: "旧支".into(),
                    source_branch: BranchId::main(),
                    source_head: p.project.revisions()[0].head.clone(),
                },
            ))
            .unwrap()
            .loaded;
        assert!(p.project.has_lexical_history());
        assert!(p.project.reference_language().is_none());
        assert_legacy_controls_complete_and_old_component_reads_rejected(&t, &p);
        let before = files(&t.0);
        let retry = invoke(json!({"schemaVersion":REQUEST_SCHEMA,"query":null,"action":{"kind":"submit","projectRoot":t.0,"request":root}})).unwrap();
        assert_eq!(retry["replayed"], true);
        assert_eq!(
            retry["originalResult"],
            serde_json::to_value(&p.project.ledger()[0].result).unwrap()
        );
        assert_eq!(
            retry["authorityHash"],
            serde_json::to_value(&p.authority).unwrap()
        );
        assert!(retry["projectionError"].is_null());
        assert!(retry["manualMarkdown"].is_string());
        assert!(!retry["reference"].is_null());
        assert!(retry["lexical"].is_null());
        let recovered = invoke(json!({"schemaVersion":REQUEST_SCHEMA,"query":null,"action":{"kind":"recover","projectRoot":t.0}})).unwrap();
        assert_eq!(recovered["recovery"], "noPendingPublication");
        assert_eq!(recovered["authorityHash"], retry["authorityHash"]);
        assert!(recovered["projectionError"].is_null());
        assert_eq!(files(&t.0), before);
    }
}

#[test]
fn command6_requires_existing_project_before_creating_target_directory() {
    let t = Temp::new();
    let (p, _) = root(&t, ProfileId::AgglutinativeV1);
    let req = request(
        &p,
        "declare",
        FiniteCommand::ReferenceWorkspace {
            action: ReferenceWorkspaceAction::DeclareReferent {
                id: ReferentId::new(p.project.project_id().clone(), "a").unwrap(),
                label: "a".into(),
                definition: "角色".into(),
            },
        },
    );
    req.validate().unwrap();
    let absent = Temp::new();
    let error = invoke(json!({"schemaVersion":REQUEST_SCHEMA,"query":null,"action":{"kind":"submit","projectRoot":absent.0,"request":req}})).unwrap_err();
    assert_eq!(error.code, "invalid_project");
    assert!(!absent.0.exists());
}
