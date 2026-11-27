//! Pure reference teaching example; declared points/Ref input, no project save.
//! cargo run --locked -p telysta-core --example reference_tutorial -- svo conservative manual
use telysta_core::{
    execution_identity::ProjectId,
    finite::{BranchId, HistoryHead, LanguageId},
    preview::{
        history::{BuiltinChange, SpellingMode},
        lexical::{reference::*, FormationPoint, LexemeId, LexicalLanguage},
        phonology::Segment,
        Polarity, Predicate, PreviewLanguage, ProfileId, SpeechAct, Tense,
    },
};

fn at(n: u8) -> FormationPoint {
    FormationPoint {
        head: HistoryHead::parse(format!("{n:064x}")).unwrap(),
        branch: BranchId::main(),
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 3 {
        return Err(
            "usage: reference_tutorial (sov|svo) (phonemic|conservative) (manual|json)".into(),
        );
    }
    let profile = match args[0].as_str() {
        "sov" => ProfileId::AgglutinativeV1,
        "svo" => ProfileId::IsolatingSvoV1,
        _ => return Err("unknown profile".into()),
    };
    let mode = match args[1].as_str() {
        "phonemic" => SpellingMode::Phonemic,
        "conservative" => SpellingMode::Conservative,
        _ => return Err("unknown spelling mode".into()),
    };
    if !["manual", "json"].contains(&args[2].as_str()) {
        return Err("unknown output format".into());
    }
    let project = ProjectId::new("reference-tutorial")?;
    let lexical = LexicalLanguage::enable(
        LanguageId::new("reference-tutorial")?,
        PreviewLanguage::generate_for(profile, 42),
        at(0),
    )?;
    let id = |key| LexemeId::new(lexical.language_id().clone(), key);
    let pair = DeicticWords {
        speaker: DeicticWordInput {
            id: id("speaker")?,
            phones: vec![Segment::A, Segment::L, Segment::A],
            animate: true,
        },
        addressee: DeicticWordInput {
            id: id("addressee")?,
            phones: vec![Segment::U, Segment::T, Segment::U],
            animate: true,
        },
    };
    let name = id("name-a")?;
    let language = ReferenceLanguage::enable(project.clone(), lexical, at(0), Some(pair))?
        .coin_name(
            at(1),
            CoinName {
                id: name.clone(),
                formation: NameFormation::Root {
                    phones: vec![Segment::A, Segment::P, Segment::A],
                },
                animate: true,
                label: "角色甲的名字词".into(),
                definition: "示例中明确提供的名字；此词不自动唯一绑定角色甲。".into(),
            },
        )?
        .evolve(&[BuiltinChange::IntervocalicVoicing], mode)?;
    let a = ReferentId::new(project.clone(), "actor-a")?;
    let b = ReferentId::new(project.clone(), "actor-b")?;
    let names = vec![NamingBinding {
        name: name.clone(),
        referent: a.clone(),
    }];
    let context_a = ReferenceContext::new(
        project.clone(),
        &[a.clone(), b.clone()],
        ContextInput {
            speaker: Some(a.clone()),
            addressee: Some(b.clone()),
            names: names.clone(),
        },
    )?;
    let context_b = ReferenceContext::new(
        project,
        &[a.clone(), b.clone()],
        ContextInput {
            speaker: Some(b),
            addressee: Some(a),
            names,
        },
    )?;
    let meaning = ReferenceMeaning {
        subject: Mention::Deictic {
            role: DeicticRole::Speaker,
        },
        predicate: language.lexical_component().predicate(Predicate::See),
        object: Some(Mention::Deictic {
            role: DeicticRole::Addressee,
        }),
        tense: Tense::Past,
        polarity: Polarity::Negative,
        speech_act: SpeechAct::Statement,
    };
    let named_meaning = ReferenceMeaning {
        subject: Mention::Named {
            name,
            referent: ReferentId::new(language.project_id().clone(), "actor-a")?,
        },
        ..meaning.clone()
    };
    let lines = [
        SceneLineInput {
            meaning: meaning.clone(),
            context: context_a.clone(),
            annotation: "角色甲：我没有看见你。".into(),
        },
        SceneLineInput {
            meaning,
            context: context_b,
            annotation: "角色乙：相同文字，换说话者和受话者。".into(),
        },
        SceneLineInput {
            meaning: named_meaning,
            context: context_a,
            annotation: "使用明确关联的名字作主语；名字的拼写与历史读音分别展示。".into(),
        },
    ];
    if args[2] == "json" {
        println!("{}", language.materialization_report(&lines)?.json());
    } else {
        print!("{}", language.teaching_content(&lines)?);
    }
    Ok(())
}
