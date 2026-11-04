use serde_json::Value;
use telysta_core::preview::{
    history::{BuiltinChange, SpellingMode},
    PreviewLanguage,
};

#[test]
fn proof_binds_every_slot_features_frames_and_actual_constructions() {
    let language = PreviewLanguage::generate_budgeted(42, 4096).unwrap().0;
    let before = language.report_json();
    let proof = language.materialization_proof().unwrap();
    let document: Value = serde_json::from_str(proof.json()).unwrap();
    let forms = document["paradigms"].as_array().unwrap();
    assert_eq!(forms.len(), 41);
    assert_eq!(document["nounFrames"].as_array().unwrap().len(), 16);
    assert_eq!(document["predicateFrames"].as_array().unwrap().len(), 4);
    assert_eq!(
        document["constructionWitnesses"].as_array().unwrap().len(),
        64
    );
    // Independently specified seed42 slots: Person SG/PL, See PRS/PST, NEG.
    for (surface, slot) in [
        ("mumi", "Singular"),
        ("mumimi", "Plural"),
        ("suta", "Present"),
        ("sutata", "Past"),
        ("nu", "Negation"),
    ] {
        assert!(forms
            .iter()
            .any(|f| f["surface"] == surface
                && f["slot"].as_array().unwrap().iter().any(|s| s == slot)));
    }
    assert!(proof.json().contains("\"segments\":[]"));
    assert!(
        !proof.json().contains("previewSha256"),
        "no utterance digest self-reference"
    );
    assert_eq!(language.report_json(), before);
    assert_eq!(
        proof,
        PreviewLanguage::generate(42)
            .materialization_proof()
            .unwrap()
    );
}

#[test]
fn proof_binds_pronunciation_trace_and_orthography_without_erasing_homophony() {
    let ancestor = PreviewLanguage::generate(14);
    let rule = BuiltinChange::SibilantStopMerger.rule();
    let changed = ancestor
        .evolve(&[rule.clone()], SpellingMode::Phonemic)
        .unwrap();
    let conservative = ancestor
        .evolve(&[rule], SpellingMode::Conservative)
        .unwrap();
    let a = ancestor.materialization_proof().unwrap();
    let b = changed.materialization_proof().unwrap();
    let c = conservative.materialization_proof().unwrap();
    assert_ne!(a.sha256(), b.sha256());
    assert_ne!(b.sha256(), c.sha256());
    let document: Value = serde_json::from_str(b.json()).unwrap();
    assert!(document["constructionWitnesses"]
        .as_array()
        .unwrap()
        .iter()
        .any(|w| w["reading"]["kind"] == "ambiguous"));
    assert!(b.json().contains("sourceOffset"));
    assert!(c.json().contains("conservative_spelling"));
    let unique: Value = serde_json::from_str(c.json()).unwrap();
    assert!(unique["constructionWitnesses"]
        .as_array()
        .unwrap()
        .iter()
        .all(|w| w["reading"]["kind"] == "unique"));
}

#[test]
fn proof_includes_definitions_used_only_in_intermediate_history() {
    use telysta_core::preview::{
        history::{Context, Effect, FeatureClass, SoundRule},
        phonology::Segment,
    };
    let clear = SoundRule::new(
        "clear-intermediate",
        FeatureClass::Any,
        Context::Any,
        Context::Vowel,
        Effect::Replace(Segment::P),
        "adversarial creative chain",
    )
    .unwrap();
    let changed = PreviewLanguage::generate(42)
        .evolve(
            &[BuiltinChange::IntervocalicVoicing.rule(), clear],
            SpellingMode::Phonemic,
        )
        .unwrap();
    let proof = changed.materialization_proof().unwrap();
    let document: Value = serde_json::from_str(proof.json()).unwrap();
    for (segment, symbol) in [("B", "b"), ("D", "d"), ("G", "g")] {
        assert!(document["segmentDefinitions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["segment"] == segment
                && d["symbol"] == symbol
                && d["features"]["Consonant"]["voiced"] == true));
        assert!(document["paradigms"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["analysis"]["traces"]
                .as_array()
                .unwrap()
                .iter()
                .any(|t| t["after"].as_array().unwrap().iter().any(|s| s == segment))));
        assert!(document["paradigms"]
            .as_array()
            .unwrap()
            .iter()
            .all(|f| !f["pronunciation"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s == segment)));
    }
}
