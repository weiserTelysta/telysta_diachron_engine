//! Runnable pure-kernel teaching example, with no project writer or importer.
//! cargo run --locked -p telysta-core --example lexical_tutorial -- svo conservative
use telysta_core::{
    finite::{BranchId, HistoryHead, LanguageId},
    preview::{
        history::{BuiltinChange, SpellingMode},
        lexical::*,
        phonology::Segment,
        Noun, Number, Polarity, Predicate, PreviewLanguage, ProfileId, SpeechAct, Tense,
    },
};

fn at(step: u8) -> FormationPoint {
    // Declared demonstration context. Actual DAG verification belongs to the
    // upcoming finite transaction; these are not minted project history heads.
    FormationPoint {
        head: HistoryHead::parse(format!("{step:064x}")).unwrap(),
        branch: BranchId::parse("main").unwrap(),
    }
}
fn root(
    l: &LexicalLanguage,
    key: &str,
    label: &str,
    phones: Vec<Segment>,
) -> Result<(LexicalLanguage, SenseRef), LexicalError> {
    let id = SenseId::new(l.language_id().clone(), key)?;
    let next = l.coin_noun(
        at(1),
        CoinNoun {
            lexeme_id: LexemeId::new(l.language_id().clone(), key)?,
            sense_id: id.clone(),
            formation: Formation::Root {
                phones,
                animate: false,
            },
            label: label.into(),
            definition: format!("示例作者声明的{label}；标签不参与分析猜义。"),
        },
    )?;
    Ok((next, SenseRef::Authored { id }))
}
fn phrase(nominal: NominalExpr, number: Number) -> LexicalNounPhrase {
    LexicalNounPhrase { nominal, number }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        return Err("usage: lexical_tutorial (sov|svo) (phonemic|conservative)".into());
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
    let l = LexicalLanguage::enable(
        LanguageId::new("tutorial-example")?,
        PreviewLanguage::generate_for(profile, 42),
        at(0),
    )?;
    let (l, material) = root(
        &l,
        "material",
        "芦材",
        vec![Segment::M, Segment::A, Segment::T, Segment::I],
    )?;
    let (l, head) = root(&l, "hull", "舟体", vec![Segment::P, Segment::A])?;
    let compound = NominalExpr::MadeOf {
        head: head.clone(),
        material: material.clone(),
    };
    let old_sense = SenseId::new(l.language_id().clone(), "reed-hull")?;
    let l = l.coin_noun(
        at(2),
        CoinNoun {
            lexeme_id: LexemeId::new(l.language_id().clone(), "reed-hull")?,
            sense_id: old_sense.clone(),
            formation: Formation::MadeOf {
                head,
                material: material.clone(),
            },
            label: "芦材舟体".into(),
            definition: "中心为舟体，材料为芦材；形成早于本例的词末i删除。".into(),
        },
    )?;
    let l = l.evolve(&[BuiltinChange::FinalFrontVowelLoss], mode)?;
    let mut examples = vec![];
    for object in [
        NominalExpr::Sense {
            sense: SenseRef::Authored { id: old_sense },
        },
        compound,
        NominalExpr::Sense { sense: material },
    ] {
        examples.push(LexicalMeaning {
            subject: phrase(
                NominalExpr::Sense {
                    sense: l.noun(Noun::Person),
                },
                Number::Plural,
            ),
            predicate: l.predicate(Predicate::Carry),
            object: Some(phrase(object, Number::Plural)),
            polarity: Polarity::Negative,
            tense: Tense::Past,
            speech_act: SpeechAct::Statement,
        });
    }
    examples.push(LexicalMeaning {
        subject: phrase(
            NominalExpr::SubjectParticipantOf {
                predicate: l.predicate(Predicate::Carry),
            },
            Number::Singular,
        ),
        predicate: l.predicate(Predicate::Walk),
        object: None,
        polarity: Polarity::Positive,
        tense: Tense::Present,
        speech_act: SpeechAct::Statement,
    });
    print!("{}", l.manual(&examples)?);
    Ok(())
}
