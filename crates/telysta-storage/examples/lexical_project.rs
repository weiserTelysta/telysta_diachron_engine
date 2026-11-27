//! Create a new real v5 project, add a word/sample/canon, evolve and reopen.
//! cargo run --locked -p telysta-storage --example lexical_project -- NEW_DIR svo
use std::path::PathBuf;
use telysta_core::{
    execution_identity::{OperationId, ProjectId, RunId},
    finite::*,
    preview::{
        history::{BuiltinChange, SpellingMode},
        lexical::*,
        phonology::Segment,
        Number, Polarity, Predicate, ProfileId, SpeechAct, Tense,
    },
};
use telysta_storage::finite::{FiniteProjectStore, LoadedFiniteProject};

fn edit(
    store: &FiniteProjectStore,
    prior: &LoadedFiniteProject,
    key: &str,
    command: FiniteCommand,
) -> Result<LoadedFiniteProject, Box<dyn std::error::Error>> {
    Ok(store
        .submit(FiniteRequest::lexical_request(
            &prior.project,
            prior.authority.clone(),
            key,
            OperationId::new(key)?,
            RunId::new(key)?,
            "作者示例明确提交",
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
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        return Err("usage: lexical_project NEW_DIR (sov|svo)".into());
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
            ProjectId::new("lexical-example")?,
            LanguageId::new("lexical-example")?,
            "root",
            OperationId::new("root")?,
            RunId::new("root")?,
            None,
            None,
            "作者创建祖语",
            FiniteCommand::Language {
                action: LanguageAction::CreateRoot {
                    spec: RootSpec::for_profile(profile, 42, "保存示例", SpellingMode::Phonemic)?,
                },
                sample_changes: vec![SampleChange::Add {
                    id: "original".into(),
                    input: SampleInput::SurfaceText {
                        text: "telysta".into(),
                    },
                    annotation: "原文保留；读音仍未定".into(),
                    source: SourceBinding::BindToResult,
                }],
            },
        )?)?
        .loaded;
    let p = edit(
        &store,
        &p,
        "enable",
        action(LanguageAction::EnableLexicon {
            spec: LexicalContract::current(),
        }),
    )?;
    let id = SenseId::new(p.project.language_id().clone(), "traveller")?;
    let p = edit(
        &store,
        &p,
        "coin",
        action(LanguageAction::CoinNoun {
            request: CoinNoun {
                lexeme_id: LexemeId::new(p.project.language_id().clone(), "traveller")?,
                sense_id: id.clone(),
                formation: Formation::Root {
                    phones: vec![Segment::A, Segment::T, Segment::I],
                    animate: true,
                },
                label: "远行者".into(),
                definition: "作者定义的有生名词义项".into(),
            },
        }),
    )?;
    let meaning = LexicalMeaning {
        subject: LexicalNounPhrase {
            nominal: NominalExpr::Sense {
                sense: SenseRef::Authored { id: id.clone() },
            },
            number: Number::Plural,
        },
        predicate: p
            .project
            .lexical_component()
            .expect("enabled")
            .predicate(Predicate::Sleep),
        object: None,
        polarity: Polarity::Negative,
        tense: Tense::Past,
        speech_act: SpeechAct::Statement,
    };
    let p = edit(
        &store,
        &p,
        "sample",
        FiniteCommand::Workspace {
            sample_changes: vec![SampleChange::Add {
                id: "sentence".into(),
                input: SampleInput::LexicalMeaningRequest {
                    meaning: Box::new(meaning),
                },
                annotation: "新增词参与实际句子".into(),
                source: SourceBinding::BindToResult,
            }],
        },
    )?;
    let p = edit(
        &store,
        &p,
        "confirm",
        FiniteCommand::CanonConfirm {
            id: CanonId::parse("intent")?,
            sample_id: "original".into(),
            expected_source_hash: canon_source_hash(&p.project.samples()[0]),
            binding: CanonBinding::Sense {
                id: SenseRef::Authored { id },
            },
        },
    )?;
    let p = edit(
        &store,
        &p,
        "loss",
        action(LanguageAction::AppendSoundChanges {
            changes: vec![BuiltinChange::FinalFrontVowelLoss],
        }),
    )?;
    let reopened = FiniteProjectStore::new(&path)?.load()?;
    assert_eq!(reopened.authority, p.authority);
    assert_eq!(reopened.project.objects(), p.project.objects());
    println!(
        "{}",
        serde_json::to_string_pretty(
            &serde_json::json!({"projectDirectory":path,"commandSchema":reopened.project.command_schema(),"historyHead":reopened.project.head(),"authority":reopened.authority,"reopenedExactly":true,"sourceSamples":reopened.project.samples(),"currentSamples":reopened.project.current_samples()?,"canon":reopened.project.canon()})
        )?
    );
    Ok(())
}
