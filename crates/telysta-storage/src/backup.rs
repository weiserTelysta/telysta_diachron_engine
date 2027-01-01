//! Standalone user exports from an open project. Not a migration backup API.
use crate::store::read_summary;
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use telysta_core::diagnostic::{Diagnostic, DiagnosticCode};
use telysta_core::entity::ProjectSummary;

pub(crate) fn export_standalone_backup(
    conn: &Connection,
    dest: &Path,
) -> Result<ProjectSummary, Diagnostic> {
    if let Some(parent) = dest.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        }
    }
    let mut temp_os = dest.as_os_str().to_os_string();
    temp_os.push(".tmp");
    let temp_path = PathBuf::from(temp_os);
    if temp_path.exists() {
        let _ = std::fs::remove_file(&temp_path);
    }

    let live_summary = read_summary(conn)?;
    let temp_str = temp_path.to_str().ok_or_else(|| {
        Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", "non-utf8 path")
    })?;
    let escaped = temp_str.replace('\'', "''");
    conn.execute_batch(&format!("VACUUM INTO '{escaped}';"))
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;

    // Independently open and verify integrity + business summary, then close handle before rename.
    {
        let check_conn = Connection::open(&temp_path)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        let integrity: String = check_conn
            .pragma_query_value(None, "integrity_check", |row| row.get(0))
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        if integrity != "ok" {
            let _ = std::fs::remove_file(&temp_path);
            return Err(Diagnostic::error(DiagnosticCode::StorageIoError));
        }
        let backup_summary = read_summary(&check_conn)?;
        if backup_summary != live_summary {
            let _ = std::fs::remove_file(&temp_path);
            return Err(Diagnostic::error(DiagnosticCode::StorageIoError));
        }
    }

    if dest.exists() {
        std::fs::remove_file(dest)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    }
    std::fs::rename(&temp_path, dest)
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    Ok(live_summary)
}
