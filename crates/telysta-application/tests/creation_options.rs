use telysta_application::creation::{language_creation_options, REQUEST_SCHEMA};
use telysta_core::preview::{
    phonology::Segment, sound_design, Lexeme, Noun, Predicate, PreviewLanguage,
};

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
fn revised_elven_preset_varies_root_shapes_and_initial_consonants() {
    let catalog = language_creation_options(&format!(r#"{{"schemaVersion":"{REQUEST_SCHEMA}"}}"#))
        .unwrap()
        .data;
    for profile in catalog.profiles {
        let measure = |id| {
            let preset = catalog
                .presets
                .iter()
                .find(|preset| preset.id == id)
                .unwrap();
            let (language, _) = PreviewLanguage::generate_configured_for(
                profile.id,
                42,
                preset.generation.clone(),
                4096,
            )
            .unwrap();
            let report = language.sound_design_report().unwrap();
            let shape_count = report
                .root_shape_counts
                .values()
                .filter(|&&count| count > 0)
                .count();
            let liquid_initials = Noun::ALL
                .into_iter()
                .map(Lexeme::Noun)
                .chain(Predicate::ALL.into_iter().map(Lexeme::Predicate))
                .filter(|&lexeme| {
                    matches!(language.root(lexeme).first(), Some(Segment::L | Segment::R))
                })
                .count();
            (shape_count, liquid_initials)
        };
        let original = measure("elven.v1");
        let revised = measure("elven.v2");
        assert_eq!(original.0, 2);
        assert_eq!(revised.0, 5);
        assert!(revised.1 < original.1);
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
