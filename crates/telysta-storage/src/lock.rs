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
        let mut lock_os = project_path.as_os_str().to_os_string();
        lock_os.push(".lock");
        let lock_path = PathBuf::from(lock_os);

        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;

        FileExt::try_lock_exclusive(&file)
            .map_err(|_| Diagnostic::error(DiagnosticCode::ProjectLockedReadOnly))?;

        Ok(Self {
            _file: file,
            lock_path,
        })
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
