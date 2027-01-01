//! Private SQLite scratch files, never a caller-specified temporary filename.
use std::fs;
use std::path::{Path, PathBuf};
use telysta_core::diagnostic::{Diagnostic, DiagnosticCode};

pub(crate) struct Staging {
    dir: PathBuf,
    pub(crate) db: PathBuf,
}

pub(crate) fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

impl Staging {
    pub(crate) fn new(parent: &Path) -> Result<Self, Diagnostic> {
        let dir = parent.join(format!(".telysta-stage-{}", uuid::Uuid::new_v4()));
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder
            .create(&dir)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        Ok(Self {
            db: dir.join("snapshot.db"),
            dir,
        })
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        for ext in ["-shm", "-wal", "-journal", ""] {
            let _ = fs::remove_file(sidecar(&self.db, ext));
        }
        let _ = fs::remove_dir(&self.dir);
    }
}
