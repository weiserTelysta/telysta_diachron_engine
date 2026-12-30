//! Structured, locale-neutral diagnostics rendered by the UI layer.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticSeverity {
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticCode {
    ProjectLockedReadOnly,
    StaleRevisionConflict,
    IdempotentKeyPayloadMismatch,
    UnknownNewerFormat,
    StorageIoError,
    InvalidInput,
    TimelineCycleDetected,
    AnchorNeedsReanchor,
    StalePreviewRejected,
    ConflictingInputOverride,
    CannotErasePublishedRevision,
    NothingToUndo,
    NothingToRedo,
}

impl DiagnosticCode {
    pub const ALL: [Self; 13] = [
        Self::ProjectLockedReadOnly,
        Self::StaleRevisionConflict,
        Self::IdempotentKeyPayloadMismatch,
        Self::UnknownNewerFormat,
        Self::StorageIoError,
        Self::InvalidInput,
        Self::TimelineCycleDetected,
        Self::AnchorNeedsReanchor,
        Self::StalePreviewRejected,
        Self::ConflictingInputOverride,
        Self::CannotErasePublishedRevision,
        Self::NothingToUndo,
        Self::NothingToRedo,
    ];

    pub fn wire_name(self) -> &'static str {
        match self {
            Self::ProjectLockedReadOnly => "project_locked_read_only",
            Self::StaleRevisionConflict => "stale_revision_conflict",
            Self::IdempotentKeyPayloadMismatch => "idempotent_key_payload_mismatch",
            Self::UnknownNewerFormat => "unknown_newer_format",
            Self::StorageIoError => "storage_io_error",
            Self::InvalidInput => "invalid_input",
            Self::TimelineCycleDetected => "timeline_cycle_detected",
            Self::AnchorNeedsReanchor => "anchor_needs_reanchor",
            Self::StalePreviewRejected => "stale_preview_rejected",
            Self::ConflictingInputOverride => "conflicting_input_override",
            Self::CannotErasePublishedRevision => "cannot_erase_published_revision",
            Self::NothingToUndo => "nothing_to_undo",
            Self::NothingToRedo => "nothing_to_redo",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostic {
    pub code: DiagnosticCode,
    pub severity: DiagnosticSeverity,
    pub params: BTreeMap<String, String>,
}

impl Diagnostic {
    pub fn error(code: DiagnosticCode) -> Self {
        Self {
            code,
            severity: DiagnosticSeverity::Error,
            params: BTreeMap::new(),
        }
    }

    pub fn with_param(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.params.insert(key.into(), value.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostic_codes_stay_in_sync_with_frontend_i18n_dictionary() {
        let ts_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../apps/desktop/src/lib/i18n/index.ts");
        let ts = std::fs::read_to_string(&ts_path).expect("frontend i18n file exists");
        for code in DiagnosticCode::ALL {
            let wire = code.wire_name();
            assert!(
                ts.contains(&format!("'{wire}'")),
                "frontend DiagnosticCode union missing {wire}"
            );
            assert!(
                ts.contains(&format!("{wire}:")),
                "frontend i18n dictionary missing translation for {wire}"
            );
        }
    }
}
