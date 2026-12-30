//! Application service layer orchestrating project sessions, drafts, commits,
//! dual-scope undo, publishing, and standalone backups.

use serde::{Deserialize, Serialize};
use std::path::Path;
use telysta_core::diagnostic::{Diagnostic, DiagnosticCode};
use telysta_core::entity::{ProjectSummary, PublishedEdition, WorkingDraft};
use telysta_core::id::{EditionId, RevisionId};
pub use telysta_storage::{CommitReceipt, CommitRequest, Mutation, ProjectSnapshot, ProjectStore};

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
        storage_format: telysta_storage::SUPPORTED_SCHEMA_VERSION,
        bundled_manifest_count: telysta_data::bundled_manifests().len(),
    }
}

#[derive(Default)]
pub struct AppSession {
    active: Option<ProjectStore>,
}

impl AppSession {
    pub fn create_project(
        &mut self,
        path: impl AsRef<Path>,
        name: impl Into<String>,
        default_lang: impl Into<String>,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        self.close_project()?;
        let store = ProjectStore::create(path, name, default_lang)?;
        let snap = store.snapshot()?;
        self.active = Some(store);
        Ok(snap)
    }

    pub fn open_project(&mut self, path: impl AsRef<Path>) -> Result<ProjectSnapshot, Diagnostic> {
        self.close_project()?;
        let store = ProjectStore::open(path)?;
        let snap = store.snapshot()?;
        self.active = Some(store);
        Ok(snap)
    }

    pub fn snapshot(&self) -> Result<ProjectSnapshot, Diagnostic> {
        self.store()?.snapshot()
    }

    pub fn save_draft(&mut self, key: &str, content: &str) -> Result<WorkingDraft, Diagnostic> {
        self.store_mut()?.save_draft(key, content)
    }

    pub fn commit(&mut self, req: CommitRequest) -> Result<CommitReceipt, Diagnostic> {
        self.store_mut()?.commit_operation(req)
    }

    pub fn undo(&mut self) -> Result<RevisionId, Diagnostic> {
        self.store_mut()?.undo_formal()
    }

    pub fn redo(&mut self) -> Result<RevisionId, Diagnostic> {
        self.store_mut()?.redo_formal()
    }

    pub fn publish_edition(
        &mut self,
        edition_id: EditionId,
        label: impl Into<String>,
    ) -> Result<PublishedEdition, Diagnostic> {
        self.store_mut()?.publish_edition(edition_id, label)
    }

    pub fn export_backup(&self, dest: impl AsRef<Path>) -> Result<ProjectSummary, Diagnostic> {
        self.store()?.export_standalone_backup(dest)
    }

    pub fn close_project(&mut self) -> Result<(), Diagnostic> {
        if let Some(store) = self.active.take() {
            store.close()?;
        }
        Ok(())
    }

    fn store(&self) -> Result<&ProjectStore, Diagnostic> {
        self.active.as_ref().ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", "no open project")
        })
    }

    fn store_mut(&mut self) -> Result<&mut ProjectStore, Diagnostic> {
        self.active.as_mut().ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", "no open project")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_info_reports_workspace_metadata() {
        let info = engine_info();
        assert!(!info.version.is_empty());
        assert_eq!(info.storage_format, 1);
        assert_eq!(info.bundled_manifest_count, 3);
    }
}
