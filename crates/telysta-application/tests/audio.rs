use serde_json::json;
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
use telysta_application::audio::{render_speech, REQUEST_SCHEMA};
use telysta_core::{
    execution_identity::{OperationId, ProjectId, RunId},
    finite::*,
    preview::{
        history::{BuiltinChange, SpellingMode},
        Meaning, Noun, NounPhrase, Number, Polarity, Predicate, SpeechAct, Tense,
    },
};
use telysta_storage::finite::{FiniteProjectStore, LoadedFiniteProject};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!(
            "telysta-audio-{}-{}",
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
fn root(temp: &Temp, seed: u64) -> LoadedFiniteProject {
    temp.store()
        .submit(
            FiniteRequest::new(
                ProjectId::new("audio").unwrap(),
                LanguageId::new("audio").unwrap(),
                "root",
                OperationId::new("root").unwrap(),
                RunId::new("root").unwrap(),
                None,
                None,
                "author root",
                FiniteCommand::Language {
                    action: LanguageAction::CreateRoot {
                        spec: RootSpec::new(seed, "creative", SpellingMode::Phonemic).unwrap(),
                    },
                    sample_changes: vec![],
                },
            )
            .unwrap(),
        )
        .unwrap()
        .loaded
}
fn change(
    temp: &Temp,
    prior: &LoadedFiniteProject,
    key: &str,
    action: LanguageAction,
) -> LoadedFiniteProject {
    temp.store()
        .submit(
            FiniteRequest::new(
                prior.project.project_id().clone(),
                prior.project.language_id().clone(),
                key,
                OperationId::new(key).unwrap(),
                RunId::new(key).unwrap(),
                Some(prior.authority.clone()),
                Some(prior.project.head().clone()),
                "author change",
                FiniteCommand::Language {
                    action,
                    sample_changes: vec![],
                },
            )
            .unwrap(),
        )
        .unwrap()
        .loaded
}
fn request(temp: &Temp, p: &LoadedFiniteProject) -> serde_json::Value {
    json!({"schemaVersion":REQUEST_SCHEMA,"projectRoot":temp.0,"projectId":p.project.project_id(),"languageId":p.project.language_id(),"historyHead":p.project.head(),"stateSemanticHash":p.project.state_hash(),"input":{"kind":"meaningRequest","meaning":meaning()}})
}
#[test]
fn saved_revision_audio_is_read_only_and_old_head_keeps_its_own_phones() {
    let temp = Temp::new();
    let old = root(&temp, 42);
    let initial = render_speech(&request(&temp, &old).to_string())
        .unwrap()
        .data;
    let current = change(
        &temp,
        &old,
        "changes",
        LanguageAction::AppendSoundChanges {
            changes: vec![
                BuiltinChange::IntervocalicVoicing,
                BuiltinChange::FinalFrontVowelLoss,
            ],
        },
    );
    let primary = fs::read(temp.0.join("project.json")).unwrap();
    let now = render_speech(&request(&temp, &current).to_string())
        .unwrap()
        .data;
    let again = render_speech(&request(&temp, &old).to_string())
        .unwrap()
        .data;
    assert_eq!(initial.wav_bytes, again.wav_bytes);
    assert_eq!(again.history_head, *old.project.head());
    assert_ne!(initial.wav_bytes, now.wav_bytes);
    assert!(now.plan.total_samples() < initial.plan.total_samples());
    assert_eq!(fs::read(temp.0.join("project.json")).unwrap(), primary);
    assert_eq!(temp.store().load().unwrap().project.ledger().len(), 2);
    assert_eq!(&now.wav_bytes[..4], b"RIFF");
}
#[test]
fn orthography_only_revision_preserves_audio_and_source_hash_is_checked() {
    let temp = Temp::new();
    let old = root(&temp, 42);
    let current = change(
        &temp,
        &old,
        "changes",
        LanguageAction::AppendSoundChanges {
            changes: vec![BuiltinChange::FinalFrontVowelLoss],
        },
    );
    let first = render_speech(&request(&temp, &current).to_string())
        .unwrap()
        .data;
    let conservative = change(
        &temp,
        &current,
        "spelling",
        LanguageAction::SetSpelling {
            spelling: SpellingMode::Conservative,
        },
    );
    let second = render_speech(&request(&temp, &conservative).to_string())
        .unwrap()
        .data;
    assert_ne!(first.sentence.surface, second.sentence.surface);
    assert_eq!(first.wav_bytes, second.wav_bytes);
    let mut bad = request(&temp, &conservative);
    bad["stateSemanticHash"] = json!("a".repeat(64));
    assert_eq!(
        render_speech(&bad.to_string()).unwrap_err().code,
        "source_mismatch"
    );
}
#[test]
fn unsupported_raw_names_and_ambiguous_text_are_not_guessed() {
    let temp = Temp::new();
    let old = root(&temp, 14);
    let current = change(
        &temp,
        &old,
        "merge",
        LanguageAction::AppendSoundChanges {
            changes: vec![BuiltinChange::SibilantStopMerger],
        },
    );
    let mut query = request(&temp, &current);
    for raw in [
        "telysta".to_owned(),
        current
            .project
            .bootstrap_language()
            .realize(&meaning())
            .unwrap()
            .surface(),
    ] {
        query["input"] = json!({"kind":"surfaceText","text":raw});
        assert_eq!(
            render_speech(&query.to_string()).unwrap_err().code,
            "unpronounceable_input"
        );
    }
}
#[test]
fn speech_boundary_is_closed_and_never_creates_a_missing_project() {
    let temp = Temp::new();
    let loaded = root(&temp, 42);
    let request = request(&temp, &loaded);
    let text = request.to_string();
    let duplicate = format!("{{\"schemaVersion\":\"{REQUEST_SCHEMA}\",{}", &text[1..]);
    assert_eq!(
        render_speech(&duplicate).unwrap_err().code,
        "invalid_request"
    );
    let mut unknown = request.clone();
    unknown["renderer"] = json!("guess-from-spelling");
    assert_eq!(
        render_speech(&unknown.to_string()).unwrap_err().code,
        "invalid_request"
    );
    let mut absent = request;
    let path = temp.0.join("absent");
    absent["projectRoot"] = json!(path);
    assert!(render_speech(&absent.to_string()).is_err());
    assert!(!path.exists());
}
