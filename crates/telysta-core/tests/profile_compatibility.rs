//! Frozen before the D5 profile extension: test actual old output bytes, rather
//! than comparing two wrappers that could drift together.
use serde::Deserialize;
use sha2::{Digest, Sha256};
use telysta_core::preview::{
    history::{BuiltinChange, SpellingMode},
    PreviewLanguage, ProfileId,
};
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Baseline {
    seed: String,
    changed: bool,
    report_sha256: String,
    manual_sha256: String,
    materialization_sha256: String,
}
fn hash(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}
#[test]
fn frozen_agglutinative_report_manual_and_proof_bytes_are_preserved() {
    let cases: Vec<Baseline> =
        serde_json::from_str(include_str!("fixtures/profile_compatibility_v1.json")).unwrap();
    assert_eq!(cases.len(), 6);
    for case in cases {
        let ancestor = PreviewLanguage::generate(case.seed.parse().unwrap());
        let language = if case.changed {
            ancestor
                .evolve(
                    &[
                        BuiltinChange::IntervocalicVoicing.rule(),
                        BuiltinChange::FinalFrontVowelLoss.rule(),
                    ],
                    SpellingMode::Conservative,
                )
                .unwrap()
        } else {
            ancestor
        };
        assert_eq!(
            hash(&language.report_json()),
            case.report_sha256,
            "report {}",
            case.seed
        );
        assert_eq!(
            hash(&language.manual(&[]).unwrap()),
            case.manual_sha256,
            "manual {}",
            case.seed
        );
        assert_eq!(
            language.materialization_proof().unwrap().sha256(),
            case.materialization_sha256,
            "proof {}",
            case.seed
        );
    }
}
#[test]
fn profile_identity_is_closed_and_algorithm_locks_are_distinct() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        assert_eq!(
            serde_json::from_str::<ProfileId>(&serde_json::to_string(&profile).unwrap()).unwrap(),
            profile
        );
        assert_eq!(serde_json::to_value(profile).unwrap(), profile.as_str());
    }
    assert!(serde_json::from_str::<ProfileId>("\"custom-unversioned\"").is_err());
    assert_ne!(
        ProfileId::AgglutinativeV1.lexicon_rng_path(),
        ProfileId::IsolatingSvoV1.lexicon_rng_path()
    );
    assert_ne!(
        ProfileId::AgglutinativeV1.materialization_schema(),
        ProfileId::IsolatingSvoV1.materialization_schema()
    );
}
