//! Cross-platform exclusive single-writer file lock (`C16`).

use fs2::FileExt;
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use telysta_core::diagnostic::{Diagnostic, DiagnosticCode};

#[derive(Debug)]
pub struct SingleWriterLock {
    _file: File,
    lock_path: PathBuf,
}

impl SingleWriterLock {
    pub fn acquire(project_path: &Path) -> Result<Self, Diagnostic> {
        Self::try_open(project_path, true)?
            .ok_or_else(|| Diagnostic::error(DiagnosticCode::StorageIoError))
    }

    pub(crate) fn existing(project_path: &Path) -> Result<Option<Self>, Diagnostic> {
        Self::try_open(project_path, false)
    }

    fn try_open(project_path: &Path, create: bool) -> Result<Option<Self>, Diagnostic> {
        let lock_path = crate::staging::sidecar(project_path, ".lock");
        if let Ok(meta) = std::fs::symlink_metadata(&lock_path) {
            if !meta.is_file() {
                return Err(Diagnostic::error(DiagnosticCode::StorageIoError));
            }
        }
        let file = match OpenOptions::new()
            .create(create)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&lock_path)
        {
            Ok(file) => file,
            Err(e) if !create && e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(Diagnostic::error(DiagnosticCode::StorageIoError)),
        };

        FileExt::try_lock_exclusive(&file)
            .map_err(|_| Diagnostic::error(DiagnosticCode::ProjectLockedReadOnly))?;

        Ok(Some(Self {
            _file: file,
            lock_path,
        }))
    }

    pub fn path(&self) -> &Path {
        &self.lock_path
    }
}

impl Drop for SingleWriterLock {
    fn drop(&mut self) {
        let _ = FileExt::unlock(&self._file);
    }
}
