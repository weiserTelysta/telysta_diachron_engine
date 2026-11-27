use telysta_application::creation::{language_creation_options, REQUEST_SCHEMA};
use telysta_core::preview::{sound_design, PreviewLanguage};

#[test]
fn catalog_presets_generate_valid_full_grammars_for_both_profiles() {
    let catalog = language_creation_options(&format!(r#"{{"schemaVersion":"{REQUEST_SCHEMA}"}}"#))
        .unwrap()
        .data;
    assert_eq!(catalog.sounds.len(), 16);
    for profile in &catalog.profiles {
        assert_eq!(
            profile.grammar_requirements,
            sound_design::grammar_requirements(profile.id)
        );
        for generation in catalog
            .presets
            .iter()
            .map(|preset| &preset.generation)
            .chain(std::iter::once(&catalog.default_generation))
        {
            let (language, draws) =
                PreviewLanguage::generate_configured_for(profile.id, 42, generation.clone(), 4096)
                    .unwrap();
            assert!(draws >= 20);
            let report = language.sound_design_report().unwrap();
            for sound in report.ancestral_paradigm_phone_counts.keys() {
                if report.ancestral_paradigm_phone_counts[sound] > 0 {
                    assert!(generation.phonemes.contains_key(sound));
                }
            }
            let mut edited = generation.clone();
            edited
                .phonemes
                .remove(profile.grammar_requirements.keys().next().unwrap());
            assert!(
                PreviewLanguage::generate_configured_for(profile.id, 42, edited, 4096).is_err()
            );
        }
    }
}

#[test]
fn stateless_catalog_rejects_paths_overrides_duplicates_and_unknown_versions() {
    for raw in [
        format!(r#"{{"schemaVersion":"{REQUEST_SCHEMA}","projectRoot":"/world"}}"#),
        format!(r#"{{"schemaVersion":"{REQUEST_SCHEMA}","generation":{{}}}}"#),
        format!(r#"{{"schemaVersion":"{REQUEST_SCHEMA}","schemaVersion":"{REQUEST_SCHEMA}"}}"#),
        r#"{"schemaVersion":null}"#.into(),
        "{}".into(),
    ] {
        assert_eq!(
            language_creation_options(&raw).unwrap_err().code,
            "invalid_request"
        );
    }
    assert_eq!(
        language_creation_options(r#"{"schemaVersion":"future"}"#)
            .unwrap_err()
            .code,
        "unsupported_schema"
    );
    assert_eq!(
        language_creation_options(&" ".repeat(257))
            .unwrap_err()
            .code,
        "input_too_long"
    );
}
