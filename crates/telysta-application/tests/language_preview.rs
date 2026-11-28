use serde_json::{json, Value};
use telysta_application::preview::preview_language;

fn request() -> Value {
    json!({
        "schemaVersion": "telysta-language-preview-request.v1", "rootSeed": "42",
        "meaning": {
            "subject": {"noun":"Hunter", "number":"Plural"},
            "predicate":"See", "object":{"noun":"Child", "number":"Singular"},
            "polarity":"Negative", "tense":"Past", "speech_act":"Statement"
        }, "analyzeText": null
    })
}

#[test]
fn polar_questions_use_a_final_word_and_analyze_the_actual_clause_independently() {
    for profile in [
        "telysta-preview-agglutinative.v1",
        "telysta-isolating-svo.v1",
    ] {
        let mut input = request();
        input["schemaVersion"] = json!("telysta-language-preview-request.v5");
        input["profile"] = json!(profile);
        input["soundChanges"] = json!(["IntervocalicVoicing"]);
        input["spellingMode"] = json!("Conservative");
        let statement = preview_language(&input.to_string())
            .unwrap()
            .data
            .sentence
            .surface;
        input["meaning"]["speech_act"] = json!("Question");
        input["analyzeText"] = json!(statement);
        let report =
            serde_json::to_value(preview_language(&input.to_string()).unwrap().data).unwrap();
        assert_eq!(
            report["schemaVersion"],
            "telysta-language-preview-report.v5"
        );
        let question = format!("{statement} ma");
        assert_eq!(report["sentence"]["surface"], question);
        assert!(report["sentence"]["gloss"]
            .as_str()
            .unwrap()
            .ends_with(" Q"));
        assert_eq!(
            report["analyzed"]["sentence"]["analysis"]["meaning"]["speech_act"],
            "Statement"
        );
        assert!(report["manualMarkdown"]
            .as_str()
            .unwrap()
            .contains(&format!("**{statement}**")));

        input["meaning"]["polarity"] = json!("Positive");
        input["analyzeText"] = json!(question);
        let report =
            serde_json::to_value(preview_language(&input.to_string()).unwrap().data).unwrap();
        assert_eq!(report["analyzed"]["status"], "ok");
        assert_eq!(
            report["analyzed"]["sentence"]["analysis"]["meaning"]["speech_act"],
            "Question"
        );
        assert_eq!(
            report["analyzed"]["sentence"]["analysis"]["meaning"]["polarity"],
            "Negative"
        );
        input["analyzeText"] = json!(format!("{question} ma"));
        let report =
            serde_json::to_value(preview_language(&input.to_string()).unwrap().data).unwrap();
        assert_eq!(report["analyzed"]["status"], "gap");
    }
}

#[test]
fn report_uses_core_analysis_and_exports_the_same_sentence() {
    let first = preview_language(&request().to_string()).unwrap();
    assert_eq!(first.data.sentence.surface, "kimumi mati nu sutata");
    assert!(first
        .data
        .manual_markdown
        .contains(&first.data.sentence.surface));
    assert_eq!(first.data.lexicon.len(), 20);
    let mut input = request();
    input["analyzeText"] = json!("mati kimumi nu sutata");
    let second = serde_json::to_value(preview_language(&input.to_string()).unwrap()).unwrap();
    assert_eq!(second["data"]["analyzed"]["status"], "ok");
    assert_eq!(
        second["data"]["analyzed"]["sentence"]["analysis"]["meaning"]["subject"]["noun"],
        "Child"
    );
    assert_eq!(second["data"]["previewSha256"], first.data.preview_sha256);
    assert!(second["data"]["manualMarkdown"]
        .as_str()
        .unwrap()
        .contains("mati kimumi nu sutata"));
    input["analyzeText"] = json!("sutata kimumi mati");
    let failed = serde_json::to_value(preview_language(&input.to_string()).unwrap()).unwrap();
    assert_eq!(failed["data"]["analyzed"]["status"], "gap");
    assert_eq!(
        failed["data"]["sentence"]["surface"],
        first.data.sentence.surface
    );
}

#[test]
fn hostile_input_and_lossy_seed_forms_are_rejected() {
    for seed in [
        "",
        "01",
        "+1",
        " 1",
        "1.0",
        "1e2",
        "-1",
        "18446744073709551616",
    ] {
        let mut input = request();
        input["rootSeed"] = json!(seed);
        assert_eq!(
            preview_language(&input.to_string()).unwrap_err().code,
            "invalid_seed"
        );
    }
    for seed in ["0", "9007199254740993", "18446744073709551615"] {
        let mut input = request();
        input["rootSeed"] = json!(seed);
        assert_eq!(
            preview_language(&input.to_string()).unwrap().data.root_seed,
            seed
        );
    }
    let mut input = request();
    input["rootSeed"] = json!(42);
    assert_eq!(
        preview_language(&input.to_string()).unwrap_err().code,
        "invalid_request"
    );
    let raw = request().to_string().replacen(
        "\"rootSeed\":\"42\"",
        "\"rootSeed\":\"42\",\"rootSeed\":\"43\"",
        1,
    );
    assert_eq!(preview_language(&raw).unwrap_err().code, "invalid_request");
    let mut input = request();
    input["meaning"]["subject"]["injected"] = json!(true);
    assert_eq!(
        preview_language(&input.to_string()).unwrap_err().code,
        "invalid_request"
    );
    let mut input = request();
    input["schemaVersion"] = json!("old");
    assert_eq!(
        preview_language(&input.to_string()).unwrap_err().code,
        "unsupported_schema"
    );
    assert_eq!(
        preview_language(&" ".repeat(8193)).unwrap_err().code,
        "input_too_long"
    );
}

#[test]
fn domain_gaps_cannot_be_bypassed_by_the_client() {
    for (field, value, code) in [
        ("speech_act", json!("Question"), "unsupported_speech_act"),
        ("predicate", json!("Sleep"), "valency_mismatch"),
        (
            "subject",
            json!({"noun":"Stone", "number":"Singular"}),
            "animate_subject_required",
        ),
    ] {
        let mut input = request();
        input["meaning"][field] = value;
        assert_eq!(preview_language(&input.to_string()).unwrap_err().code, code);
    }
}

fn evolved_request() -> Value {
    let mut input = request();
    input["schemaVersion"] = json!("telysta-language-preview-request.v2");
    input["soundChanges"] = json!(["IntervocalicVoicing", "FinalFrontVowelLoss"]);
    input["spellingMode"] = json!("Conservative");
    input
}

#[test]
fn v2_reports_typed_history_current_pronunciation_and_same_source_export() {
    let output = preview_language(&evolved_request().to_string())
        .unwrap()
        .data;
    assert_eq!(output.schema_version, "telysta-language-preview-report.v2");
    assert_eq!(output.sentence.surface, "kimumi mati nu sutata");
    assert_eq!(output.sentence.phonemic, "kimum mad nu sudada");
    let history = output.history.unwrap();
    assert!(history.replay_verified);
    assert_eq!(history.rules.len(), 2);
    assert_eq!(history.trace.len(), 8);
    assert_eq!(history.ancestor_sentence.surface, output.sentence.surface);
    assert_ne!(history.ancestor_sha256, output.preview_sha256);
    assert!(output.manual_markdown.contains("suda-da"));
    assert!(output.manual_markdown.contains("词素 2 原音段位置 1"));
    assert!(output.manual_markdown.contains("当前拼写"));
    let again = preview_language(&evolved_request().to_string())
        .unwrap()
        .data;
    assert_eq!(output.preview_sha256, again.preview_sha256);
    assert_eq!(output.manual_markdown, again.manual_markdown);
}

#[test]
fn v2_is_closed_and_cannot_smuggle_rules_into_v1() {
    let mut input = evolved_request();
    input["schemaVersion"] = json!("telysta-language-preview-request.v1");
    assert_eq!(
        preview_language(&input.to_string()).unwrap_err().code,
        "invalid_request"
    );
    let mut input = evolved_request();
    input["soundChanges"] = json!(["future_rule"]);
    assert_eq!(
        preview_language(&input.to_string()).unwrap_err().code,
        "invalid_request"
    );
    let mut input = evolved_request();
    input["soundChanges"] = json!(vec!["IntervocalicVoicing"; 9]);
    assert_eq!(
        preview_language(&input.to_string()).unwrap_err().code,
        "invalid_history"
    );
    let mut input = evolved_request();
    input["spellingMode"] = json!("guess");
    assert_eq!(
        preview_language(&input.to_string()).unwrap_err().code,
        "invalid_request"
    );
    let raw = evolved_request().to_string().replacen(
        "\"soundChanges\":",
        "\"soundChanges\":[],\"soundChanges\":",
        1,
    );
    assert_eq!(preview_language(&raw).unwrap_err().code, "invalid_request");
}

#[test]
fn v2_ambiguity_is_reported_without_using_the_requested_target() {
    let mut input = evolved_request();
    input["rootSeed"] = json!("14");
    input["soundChanges"] = json!(["SibilantStopMerger"]);
    input["spellingMode"] = json!("Phonemic");
    let first = preview_language(&input.to_string()).unwrap().data;
    let sleep = first
        .lexicon
        .iter()
        .find(|e| e.gloss == "sleep")
        .unwrap()
        .spelling
        .clone();
    input["analyzeText"] = json!(format!("titu {sleep}"));
    let output = serde_json::to_value(preview_language(&input.to_string()).unwrap()).unwrap();
    assert_eq!(output["data"]["analyzed"]["code"], "ambiguous_surface");
    assert_eq!(output["data"]["analyzed"]["status"], "gap");
}

#[test]
fn v3_selects_a_closed_profile_without_reinterpreting_older_requests() {
    let mut input = evolved_request();
    input["schemaVersion"] = json!("telysta-language-preview-request.v3");
    input["profile"] = json!("telysta-isolating-svo.v1");
    let output = preview_language(&input.to_string()).unwrap().data;
    assert_eq!(output.schema_version, "telysta-language-preview-report.v3");
    assert_eq!(output.profile, "telysta-isolating-svo.v1");
    let words: Vec<_> = output.sentence.surface.split_whitespace().collect();
    assert_eq!(words.len(), 6);
    assert_eq!(&words[1..4], &["mu", "ta", "nu"]);
    assert!(output.history.as_ref().unwrap().replay_verified);
    assert!(output.manual_markdown.contains("当前读音"));
    input["analyzeText"] = json!(output.sentence.surface);
    let analyzed = serde_json::to_value(preview_language(&input.to_string()).unwrap()).unwrap();
    assert_eq!(analyzed["data"]["analyzed"]["status"], "ok");
    assert_eq!(
        analyzed["data"]["analyzed"]["sentence"]["analysis"]["meaning"],
        input["meaning"]
    );
    for version in [
        "telysta-language-preview-request.v1",
        "telysta-language-preview-request.v2",
    ] {
        input["schemaVersion"] = json!(version);
        assert_eq!(
            preview_language(&input.to_string()).unwrap_err().code,
            "invalid_request"
        );
    }
    input["schemaVersion"] = json!("telysta-language-preview-request.v3");
    for profile in [Value::Null, json!("unknown"), json!(0)] {
        input["profile"] = profile;
        assert_eq!(
            preview_language(&input.to_string()).unwrap_err().code,
            "invalid_request"
        );
    }
    input.as_object_mut().unwrap().remove("profile");
    assert_eq!(
        preview_language(&input.to_string()).unwrap_err().code,
        "invalid_request"
    );
    input["profile"] = json!("telysta-isolating-svo.v1");
    let duplicate = input.to_string().replacen(
        "\"profile\":",
        "\"profile\":\"telysta-preview-agglutinative.v1\",\"profile\":",
        1,
    );
    assert_eq!(
        preview_language(&duplicate).unwrap_err().code,
        "invalid_request"
    );
    input["profile"] = json!("telysta-preview-agglutinative.v1");
    let old = preview_language(&input.to_string()).unwrap().data;
    let baseline = preview_language(&evolved_request().to_string())
        .unwrap()
        .data;
    assert_eq!(old.sentence.surface, baseline.sentence.surface);
    assert_eq!(old.preview_sha256, baseline.preview_sha256);
}
