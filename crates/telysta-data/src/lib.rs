//! Audited read-only linguistic reference metadata and starter concept lists.
//!
//! External dataset upgrades must never silently mutate author-defined phonemes
//! or lexemes inside a `.telysta` project.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataManifestSummary {
    pub schema_version: String,
    pub id: String,
    pub title: String,
    pub version: String,
    pub license: String,
}

const CONCEPTICON_MANIFEST: &str = include_str!("../assets/manifests/concepticon-3.4.0.json");
const GRAMBANK_MANIFEST: &str = include_str!("../assets/manifests/grambank-1.0.3.json");
const PHOIBLE_MANIFEST: &str = include_str!("../assets/manifests/phoible-2.0.json");

/// Returns the audited reference manifest headers bundled with this crate.
pub fn bundled_manifests() -> Vec<DataManifestSummary> {
    [CONCEPTICON_MANIFEST, GRAMBANK_MANIFEST, PHOIBLE_MANIFEST]
        .into_iter()
        .map(|raw| serde_json::from_str(raw).expect("valid bundled manifest json"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_manifests_parse_with_explicit_licenses() {
        let manifests = bundled_manifests();
        assert_eq!(manifests.len(), 3);
        assert!(manifests.iter().all(|m| !m.license.trim().is_empty()));
    }
}
