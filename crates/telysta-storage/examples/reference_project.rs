//! Create a real v6 language, two named people and a retained dialogue, then
//! rename metadata, confirm intent, evolve and reopen the same project.
//! cargo run --locked -p telysta-storage --example reference_project -- NEW_DIR svo
use std::path::PathBuf;
use telysta_core::{
    execution_identity::{OperationId, ProjectId, RunId},
    finite::*,
    preview::{
        history::{BuiltinChange, SpellingMode},
        lexical::{reference::*, *},
        phonology::Segment,
        Polarity, Predicate, ProfileId, SpeechAct, Tense,
    },
};
use telysta_storage::finite::{FiniteProjectStore, LoadedFiniteProject};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn edit(
    store: &FiniteProjectStore,
    p: &LoadedFiniteProject,
    key: &str,
    command: FiniteCommand,
) -> Result<LoadedFiniteProject> {
    Ok(store
        .submit(FiniteRequest::reference_request(
            &p.project,
            p.authority.clone(),
            key,
            OperationId::new(key)?,
            RunId::new(key)?,
            "作者保存示例",
            command,
        )?)?
        .loaded)
}
fn action(action: LanguageAction) -> FiniteCommand {
    FiniteCommand::Language {
        action,
        sample_changes: vec![],
    }
}
fn actor(p: &LoadedFiniteProject, key: &str) -> Result<ReferentId> {
    Ok(ReferentId::new(p.project.project_id().clone(), key)?)
}
fn word(p: &LoadedFiniteProject, key: &str) -> Result<LexemeId> {
    Ok(LexemeId::new(p.project.language_id().clone(), key)?)
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        return Err("usage: reference_project NEW_DIR (sov|svo)".into());
    }
    let path = PathBuf::from(&args[0]);
    if path.try_exists()? {
        return Err("example requires a new project directory".into());
    }
    let profile = match args[1].as_str() {
        "sov" => ProfileId::AgglutinativeV1,
        "svo" => ProfileId::IsolatingSvoV1,
        _ => return Err("unknown profile".into()),
    };
    let store = FiniteProjectStore::new(&path)?;
    let p = store
        .submit(FiniteRequest::new(
            ProjectId::new("reference-example")?,
            LanguageId::new("reference-example")?,
            "root",
            OperationId::new("root")?,
            RunId::new("root")?,
            None,
            None,
            "创建祖语",
            action(LanguageAction::CreateRoot {
                spec: RootSpec::for_profile(profile, 42, "双角色教学示例", SpellingMode::Phonemic)?,
            }),
        )?)?
        .loaded;
    let r = FiniteRequest::lexical_request(
        &p.project,
        p.authority.clone(),
        "lexicon",
        OperationId::new("lexicon")?,
        RunId::new("lexicon")?,
        "启用词汇",
        action(LanguageAction::EnableLexicon {
            spec: LexicalContract::current(),
        }),
    )?;
    let mut p = store.submit(r)?.loaded;
    p = edit(
        &store,
        &p,
        "reference",
        action(LanguageAction::EnableReference {
            spec: ReferenceContract::current(),
            pronouns: Some(DeicticWords {
                speaker: DeicticWordInput {
                    id: word(&p, "speaker")?,
                    phones: vec![Segment::A, Segment::L, Segment::A],
                    animate: true,
                },
                addressee: DeicticWordInput {
                    id: word(&p, "addressee")?,
                    phones: vec![Segment::U, Segment::L, Segment::U],
                    animate: true,
                },
            }),
        }),
    )?;
    for (key, label, phones) in [
        ("a", "旅人甲", vec![Segment::A, Segment::P, Segment::A]),
        ("b", "旅人乙", vec![Segment::U, Segment::T, Segment::U]),
    ] {
        p = edit(
            &store,
            &p,
            &format!("declare-{key}"),
            FiniteCommand::ReferenceWorkspace {
                action: ReferenceWorkspaceAction::DeclareReferent {
                    id: actor(&p, key)?,
                    label: label.into(),
                    definition: "示例世界中的一个独立人物".into(),
                },
            },
        )?;
        p = edit(
            &store,
            &p,
            &format!("name-{key}"),
            action(LanguageAction::CoinName {
                request: CoinName {
                    id: word(&p, &format!("name-{key}"))?,
                    formation: NameFormation::Root { phones },
                    animate: true,
                    label: format!("{label}使用的名字词"),
                    definition: "词形与人物身份分开；仅由明确Context建立使用关联".into(),
                },
            }),
        )?;
    }
    let names = ["a", "b"]
        .into_iter()
        .map(|key| {
            Ok(NamingBinding {
                name: word(&p, &format!("name-{key}"))?,
                referent: actor(&p, key)?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let scene_id = SceneId::new(p.project.project_id().clone(), "meeting")?;
    let lines = [("a", "b"), ("b", "a")]
        .into_iter()
        .map(|(speaker, other)| {
            Ok(SceneLineRequest {
                id: LineId::new(p.project.project_id().clone(), format!("line-{speaker}"))?,
                source: SceneSource::NewSource {
                    source: NewSceneSource {
                        id: format!("source-{speaker}"),
                        input: SampleInput::ReferenceMeaningRequest {
                            meaning: Box::new(ReferenceMeaning {
                                subject: Mention::Deictic {
                                    role: DeicticRole::Speaker,
                                },
                                predicate: p
                                    .project
                                    .lexical_component()
                                    .unwrap()
                                    .predicate(Predicate::See),
                                object: Some(Mention::Named {
                                    name: word(&p, &format!("name-{other}"))?,
                                    referent: actor(&p, other)?,
                                }),
                                tense: Tense::Past,
                                polarity: Polarity::Negative,
                                speech_act: SpeechAct::Statement,
                            }),
                            context: ContextInput {
                                speaker: Some(actor(&p, speaker)?),
                                addressee: Some(actor(&p, other)?),
                                names: names.clone(),
                            },
                        },
                        annotation: "我过去没有见到对方（使用明确名字词）。".into(),
                        source: SourceBinding::BindToResult,
                    },
                },
            })
        })
        .collect::<Result<Vec<_>>>()?;
    p = edit(
        &store,
        &p,
        "scene",
        FiniteCommand::ReferenceWorkspace {
            action: ReferenceWorkspaceAction::SaveScene {
                request: SaveScene {
                    id: scene_id.clone(),
                    expected_revision: None,
                    label: "相遇".into(),
                    annotation: "两人轮流说话，角色身份与代词词形分别保存".into(),
                    lines,
                },
            },
        },
    )?;
    let a = actor(&p, "a")?;
    let revision = p
        .project
        .reference_workspace()
        .unwrap()
        .referent(&a)?
        .id
        .clone();
    p = edit(
        &store,
        &p,
        "rename",
        FiniteCommand::ReferenceWorkspace {
            action: ReferenceWorkspaceAction::UpdateReferent {
                id: a,
                expected_revision: revision,
                label: "归来的旅人甲".into(),
                definition: "人物资料的新修订，不改过去台词的Context".into(),
            },
        },
    )?;
    let source = p.project.resolve_source_record("source-a")?.unwrap();
    let SampleInput::ReferenceMeaningRequest { meaning, context } = &source.input else {
        unreachable!()
    };
    p = edit(
        &store,
        &p,
        "confirm",
        FiniteCommand::CanonConfirm {
            id: CanonId::parse("first-line-intent")?,
            sample_id: source.id.clone(),
            expected_source_hash: canon_source_hash(source),
            binding: CanonBinding::ReferenceMeaning {
                meaning: meaning.clone(),
                context: context.clone(),
            },
        },
    )?;
    p = edit(
        &store,
        &p,
        "voice",
        action(LanguageAction::AppendSoundChanges {
            changes: vec![BuiltinChange::IntervocalicVoicing],
        }),
    )?;
    p = edit(
        &store,
        &p,
        "conservative",
        action(LanguageAction::SetSpelling {
            spelling: SpellingMode::Conservative,
        }),
    )?;
    let loaded = FiniteProjectStore::new(&path)?.load()?;
    assert_eq!(loaded.authority, p.authority);
    assert_eq!(loaded.project.objects(), p.project.objects());
    let workspace = loaded.project.reference_workspace().unwrap();
    let current_scene = workspace.scene(&scene_id).unwrap();
    let mut views = vec![];
    let mut teaching = vec![];
    for line in &current_scene.lines {
        let source = loaded
            .project
            .resolve_source_record(&line.source_id)?
            .unwrap();
        let SampleInput::ReferenceMeaningRequest { meaning, .. } = &source.input else {
            unreachable!()
        };
        let context = source
            .source_reference_context
            .as_ref()
            .unwrap()
            .context(loaded.project.project_id())?;
        teaching.push(SceneLineInput {
            meaning: *meaning.clone(),
            context,
            annotation: source.annotation.clone(),
        });
        views.push(serde_json::json!({"line":line,"source":source,"currentEvaluation":loaded.project.evaluate_source_at(&line.source_id, loaded.project.head())?}));
    }
    let language = loaded.project.reference_language().unwrap();
    let report = language.materialization_report(&teaching)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "schemaVersion":"telysta-reference-project-example.v1","projectDirectory":path,
            "projectId":loaded.project.project_id(),"languageId":loaded.project.language_id(),
            "historyHead":loaded.project.head(),"stateSemanticHash":loaded.project.state_hash(),"authority":loaded.authority,
            "reopenedExactly":true,"scene":current_scene,"lineViews":views,"workspace":workspace,"canon":loaded.project.canon(),
            "kernelReport":serde_json::from_str::<serde_json::Value>(report.json())?,
            "teachingMarkdown":language.teaching_content(&teaching)?,
        }))?
    );
    Ok(())
}
