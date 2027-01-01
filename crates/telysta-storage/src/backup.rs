//! Standalone exports from the open project. Never upgrade or replace a project here.
use crate::staging::{sidecar, Staging};
use crate::store::read_summary;
use rusqlite::{Connection, OpenFlags};
use std::fs;
use std::path::Path;
use telysta_core::diagnostic::{Diagnostic, DiagnosticCode};
use telysta_core::entity::ProjectSummary;

fn failed() -> Diagnostic {
    Diagnostic::error(DiagnosticCode::StorageIoError).with_param("detail", "backup_failed")
}

fn taken() -> Diagnostic {
    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", "backup_target_in_use")
}

fn require_unused(dest: &Path) -> Result<(), Diagnostic> {
    const SUFFIXES: [&str; 4] = ["-wal", "-shm", "-journal", ".lock"];
    let name = dest
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(taken)?
        .to_ascii_lowercase();
    if SUFFIXES.iter().any(|suffix| name.ends_with(suffix)) {
        return Err(taken());
    }
    for suffix in std::iter::once("").chain(SUFFIXES) {
        match fs::symlink_metadata(sidecar(dest, suffix)) {
            Ok(_) => return Err(taken()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(_) => return Err(failed()),
        }
    }
    Ok(())
}

/// Compare raw bytes without parsing or reserializing historical editions.
fn same_editions(a: &Connection, b: &Connection) -> rusqlite::Result<bool> {
    let sql = "SELECT id, CAST(snapshot_json AS BLOB) FROM published_editions ORDER BY id";
    let mut source = a.prepare(sql)?;
    let mut target = b.prepare(sql)?;
    let mut source = source.query([])?;
    let mut target = target.query([])?;
    loop {
        match (source.next()?, target.next()?) {
            (None, None) => return Ok(true),
            (Some(x), Some(y))
                if x.get_ref(0)? == y.get_ref(0)? && x.get_ref(1)? == y.get_ref(1)? => {}
            _ => return Ok(false),
        }
    }
}

fn verify(conn: &Connection, db: &Path, expected: &ProjectSummary) -> Result<(), Diagnostic> {
    let check =
        Connection::open_with_flags(db, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|_| failed())?;
    let ok: String = check
        .pragma_query_value(None, "integrity_check", |r| r.get(0))
        .map_err(|_| failed())?;
    let invalid_fk: bool = check
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_foreign_key_check)",
            [],
            |r| r.get(0),
        )
        .map_err(|_| failed())?;
    if ok != "ok"
        || invalid_fk
        || read_summary(&check)? != *expected
        || !same_editions(conn, &check).map_err(|_| failed())?
    {
        return Err(failed());
    }
    for field in ["user_version", "application_id"] {
        let value = |db: &Connection| {
            db.pragma_query_value(None, field, |r| r.get::<_, u32>(0))
                .map_err(|_| failed())
        };
        if value(&check)? != value(conn)? {
            return Err(failed());
        }
    }
    Ok(())
}

pub(crate) fn export_standalone_backup(
    conn: &Connection,
    dest: &Path,
) -> Result<ProjectSummary, Diagnostic> {
    let dest = std::path::absolute(dest).map_err(|_| failed())?;
    let parent = dest.parent().ok_or_else(taken)?;
    fs::create_dir_all(parent).map_err(|_| failed())?;
    require_unused(&dest)?;
    let pages = |field| {
        conn.pragma_query_value(None, field, |r| r.get::<_, u64>(0))
            .map_err(|_| failed())
    };
    let estimate = pages("page_count")?
        .saturating_sub(pages("freelist_count")?)
        .saturating_mul(pages("page_size")?);
    if fs2::available_space(parent).map_err(|_| failed())? < estimate {
        return Err(Diagnostic::error(DiagnosticCode::StorageIoError)
            .with_param("detail", "backup_no_space"));
    }

    let live = read_summary(conn)?;
    let stage = Staging::new(parent)?;
    let name = stage.db.to_str().ok_or_else(failed)?;
    conn.execute("VACUUM INTO ?1", [name])
        .map_err(|_| failed())?;
    verify(conn, &stage.db, &live)?;
    // Open writable for FlushFileBuffers on Windows. No handles remain during publication.
    fs::OpenOptions::new()
        .write(true)
        .open(&stage.db)
        .and_then(|f| f.sync_all())
        .map_err(|_| failed())?;
    require_unused(&dest)?;
    // Same volume, exclusive publication. Never fall back to remove + rename.
    fs::hard_link(&stage.db, &dest).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => taken(),
        _ => failed(),
    })?;
    Ok(live)
}
