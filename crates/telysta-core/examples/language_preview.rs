//! Local executable preview: prints a same-analysis Markdown language manual.
use std::{
    env,
    error::Error,
    io::{self, Write},
};
use telysta_core::preview::{
    Meaning, Noun, NounPhrase, Number, Polarity, Predicate, PreviewLanguage, SpeechAct, Tense,
};

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<_> = env::args().skip(1).collect();
    if arguments.is_empty()
        || arguments.len() > 2
        || arguments.get(1).is_some_and(|a| a != "--json")
    {
        return Err("usage: language_preview <u64 seed> [--json]".into());
    }
    let language = PreviewLanguage::generate(arguments[0].parse()?);
    let examples: Vec<_> = Predicate::ALL
        .into_iter()
        .flat_map(|predicate| {
            [Polarity::Positive, Polarity::Negative]
                .into_iter()
                .map(move |polarity| Meaning {
                    subject: NounPhrase {
                        noun: Noun::Hunter,
                        number: Number::Plural,
                    },
                    predicate,
                    object: predicate.is_transitive().then_some(NounPhrase {
                        noun: Noun::Child,
                        number: Number::Singular,
                    }),
                    polarity,
                    tense: Tense::Past,
                    speech_act: SpeechAct::Statement,
                })
        })
        .collect();
    // Exercise actual independent surface parsing before presenting examples.
    for meaning in &examples {
        let generated = language.realize(meaning)?;
        if language.analyze(&generated.surface())?.meaning() != meaning {
            return Err("preview round trip failed".into());
        }
    }
    let output = if arguments.len() == 2 {
        language.report_json()
    } else {
        language.manual(&examples)?
    };
    writeln!(io::stdout().lock(), "{output}")?;
    Ok(())
}
