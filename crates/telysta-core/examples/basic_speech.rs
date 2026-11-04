//! Local inspectable basic-speech experiment. Writes audio and its exact plan.
use std::{env, error::Error, fs, path::PathBuf};
use telysta_core::{
    preview::{
        history::{BuiltinChange, SpellingMode},
        Meaning, Noun, NounPhrase, Number, Polarity, Predicate, PreviewLanguage, SpeechAct, Tense,
    },
    speech::PronunciationPlan,
};
fn main() -> Result<(), Box<dyn Error>> {
    let path = PathBuf::from(
        env::args()
            .nth(1)
            .ok_or("usage: basic_speech <output.wav>")?,
    );
    let language = PreviewLanguage::generate(42).evolve(
        &[
            BuiltinChange::IntervocalicVoicing.rule(),
            BuiltinChange::FinalFrontVowelLoss.rule(),
        ],
        SpellingMode::Conservative,
    )?;
    let meaning = Meaning {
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
    };
    let utterance = language.realize(&meaning)?;
    let plan = PronunciationPlan::from_utterance(&utterance)?;
    let audio = plan.render();
    fs::write(&path, audio.wav())?;
    fs::write(
        path.with_extension("plan.json"),
        serde_json::to_vec_pretty(&plan)?,
    )?;
    println!(
        "{}\n/{} /\n{}\n{}",
        utterance.surface(),
        utterance.phonemic(),
        path.display(),
        audio.wav_sha256()
    );
    Ok(())
}
