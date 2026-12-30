//! Application service layer for Telysta v3.0 (scaffolded in F01).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineInfo {
    pub version: String,
    pub storage_format: u32,
    pub bundled_manifest_count: usize,
}

pub fn engine_info() -> EngineInfo {
    EngineInfo {
        version: telysta_core::ENGINE_VERSION.to_owned(),
        storage_format: telysta_storage::STORAGE_FORMAT_EXPERIMENT,
        bundled_manifest_count: telysta_data::bundled_manifests().len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_info_reports_workspace_metadata() {
        let info = engine_info();
        assert!(!info.version.is_empty());
        assert_eq!(info.bundled_manifest_count, 3);
    }
}
