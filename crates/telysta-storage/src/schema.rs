//! SQLite schema initialization, WAL configuration, v1->v2 migration, and format version checks (`C19`).

use rusqlite::Connection;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use telysta_core::diagnostic::{Diagnostic, DiagnosticCode};

pub const SUPPORTED_SCHEMA_VERSION: u32 = 3;

const SQLITE_HEADER_MAGIC: &[u8; 16] = b"SQLite format 3\0";
const WAL_MAGIC_LE: u32 = 0x377f_0682;
const WAL_MAGIC_BE: u32 = 0x377f_0683;

fn wal_checksum(data: &[u8], init: (u32, u32), big_endian: bool) -> (u32, u32) {
    let (mut s0, mut s1) = init;
    for chunk in data.chunks_exact(8) {
        let (x0, x1) = if big_endian {
            (
                u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]),
                u32::from_be_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]),
            )
        } else {
            (
                u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]),
                u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]),
            )
        };
        s0 = s0.wrapping_add(x0).wrapping_add(s1);
        s1 = s1.wrapping_add(x1).wrapping_add(s0);
    }
    (s0, s1)
}

fn companion_wal_path(db_path: &Path) -> PathBuf {
    let mut os = db_path.as_os_str().to_os_string();
    os.push("-wal");
    PathBuf::from(os)
}

fn probe_wal_committed_user_version(wal_path: &Path, expected_page_size: usize) -> Option<u32> {
    let mut file = File::open(wal_path).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    if bytes.len() < 32 {
        return None;
    }

    let magic = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    let big_endian = match magic {
        WAL_MAGIC_LE => false,
        WAL_MAGIC_BE => true,
        _ => return None,
    };

    let wal_page_size = u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
    if wal_page_size != expected_page_size || wal_page_size < 512 {
        return None;
    }

    let salt1 = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let salt2 = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    let hdr_c0 = u32::from_be_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]);
    let hdr_c1 = u32::from_be_bytes([bytes[28], bytes[29], bytes[30], bytes[31]]);

    let mut running = wal_checksum(&bytes[0..24], (0, 0), big_endian);
    if running != (hdr_c0, hdr_c1) {
        return None;
    }

    let frame_size = 24 + wal_page_size;
    let mut offset = 32usize;
    let mut pending_page1_ver: Option<u32> = None;
    let mut committed_page1_ver: Option<u32> = None;

    while offset + frame_size <= bytes.len() {
        let fh = &bytes[offset..offset + 24];
        let page = &bytes[offset + 24..offset + frame_size];

        let f_salt1 = u32::from_be_bytes([fh[8], fh[9], fh[10], fh[11]]);
        let f_salt2 = u32::from_be_bytes([fh[12], fh[13], fh[14], fh[15]]);
        if f_salt1 != salt1 || f_salt2 != salt2 {
            break;
        }

        let f_c0 = u32::from_be_bytes([fh[16], fh[17], fh[18], fh[19]]);
        let f_c1 = u32::from_be_bytes([fh[20], fh[21], fh[22], fh[23]]);
        running = wal_checksum(&fh[0..8], running, big_endian);
        running = wal_checksum(page, running, big_endian);
        if running != (f_c0, f_c1) {
            break;
        }

        let page_num = u32::from_be_bytes([fh[0], fh[1], fh[2], fh[3]]);
        let db_size_after_commit = u32::from_be_bytes([fh[4], fh[5], fh[6], fh[7]]);
        if page_num == 1 && page.len() >= 100 && &page[0..16] == SQLITE_HEADER_MAGIC {
            pending_page1_ver = Some(u32::from_be_bytes([page[60], page[61], page[62], page[63]]));
        }
        if db_size_after_commit > 0 {
            if let Some(v) = pending_page1_ver.take() {
                committed_page1_ver = Some(v);
            }
        }

        offset += frame_size;
    }

    committed_page1_ver
}

/// Pure OS read-only probe of SQLite `PRAGMA user_version` (`C19`).
///
/// Reads ONLY the 100-byte SQLite header (and, if a companion `-wal` already exists,
/// scans committed WAL `page 1` frames read-only) without invoking SQLite or creating
/// any `-wal`, `-shm`, or `.lock` sidecar files. Works identically on non-WAL (`DELETE`)
/// files, checkpointed/uncheckpointed WAL files, and read-only files in read-only directories.
pub fn probe_sqlite_user_version_readonly(path: &Path) -> Result<u32, Diagnostic> {
    let mut file =
        File::open(path).map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    let meta = file
        .metadata()
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    if meta.len() == 0 {
        return Ok(0);
    }
    if meta.len() < 100 {
        return Err(Diagnostic::error(DiagnosticCode::StorageIoError));
    }

    let mut header = [0u8; 100];
    file.read_exact(&mut header)
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    if &header[0..16] != SQLITE_HEADER_MAGIC {
        return Err(Diagnostic::error(DiagnosticCode::StorageIoError));
    }

    let raw_page_size = u16::from_be_bytes([header[16], header[17]]);
    let page_size: usize = if raw_page_size == 1 {
        65_536
    } else {
        raw_page_size as usize
    };
    if !(512..=65_536).contains(&page_size) || !page_size.is_power_of_two() {
        return Err(Diagnostic::error(DiagnosticCode::StorageIoError));
    }

    let header_user_version = u32::from_be_bytes([header[60], header[61], header[62], header[63]]);
    let wal_path = companion_wal_path(path);
    if wal_path.exists() {
        if let Some(wal_ver) = probe_wal_committed_user_version(&wal_path, page_size) {
            return Ok(wal_ver);
        }
    }

    Ok(header_user_version)
}

pub fn configure_connection(conn: &Connection) -> Result<(), Diagnostic> {
    conn.pragma_update(None, "journal_mode", "WAL")
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    conn.pragma_update(None, "synchronous", "FULL")
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    conn.pragma_update(None, "foreign_keys", "ON")
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    conn.busy_timeout(std::time::Duration::from_millis(2_000))
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    Ok(())
}

pub fn check_or_init_schema(conn: &Connection, allow_init: bool) -> Result<(), Diagnostic> {
    let found: u32 = conn
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;

    if found > SUPPORTED_SCHEMA_VERSION {
        return Err(Diagnostic::error(DiagnosticCode::UnknownNewerFormat)
            .with_param("found", found.to_string())
            .with_param("supported", SUPPORTED_SCHEMA_VERSION.to_string()));
    }

    if found == 0 {
        if !allow_init {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "uninitialized project file"));
        }
        conn.execute_batch(SCHEMA_V1)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        conn.execute_batch(MIGRATION_V1_TO_V2)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        conn.execute_batch(MIGRATION_V2_TO_V3)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        conn.pragma_update(None, "user_version", SUPPORTED_SCHEMA_VERSION)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
    } else if found < SUPPORTED_SCHEMA_VERSION {
        conn.execute_batch("BEGIN IMMEDIATE;")
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        let mut res = Ok(());
        if found == 1 {
            res = res.and_then(|_| conn.execute_batch(MIGRATION_V1_TO_V2));
        }
        if found <= 2 {
            res = res.and_then(|_| conn.execute_batch(MIGRATION_V2_TO_V3));
        }
        res = res.and_then(|_| conn.pragma_update(None, "user_version", SUPPORTED_SCHEMA_VERSION));
        match res {
            Ok(()) => {
                conn.execute_batch("COMMIT;")
                    .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
            }
            Err(_) => {
                let _ = conn.execute_batch("ROLLBACK;");
                return Err(Diagnostic::error(DiagnosticCode::StorageIoError));
            }
        }
    }

    Ok(())
}

const SCHEMA_V1: &str = r#"
CREATE TABLE project_meta (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    project_id TEXT NOT NULL,
    name TEXT NOT NULL,
    default_lang TEXT NOT NULL,
    current_revision TEXT NOT NULL,
    draft_seq INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE revisions (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    revision_id TEXT NOT NULL UNIQUE,
    parent_revision_id TEXT,
    operation_id TEXT NOT NULL,
    summary TEXT NOT NULL
);

CREATE TABLE operation_receipts (
    operation_id TEXT PRIMARY KEY,
    input_digest TEXT NOT NULL,
    resulting_revision TEXT NOT NULL
);

CREATE TABLE working_drafts (
    draft_key TEXT PRIMARY KEY,
    content TEXT NOT NULL,
    updated_at_seq INTEGER NOT NULL
);

CREATE TABLE lexemes (
    id TEXT PRIMARY KEY,
    citation_spelling TEXT NOT NULL,
    underlying_ipa TEXT,
    pos TEXT,
    retired INTEGER NOT NULL DEFAULT 0,
    private_note TEXT
);

CREATE TABLE senses (
    id TEXT PRIMARY KEY,
    lexeme_id TEXT NOT NULL REFERENCES lexemes(id) ON DELETE CASCADE,
    register TEXT,
    retired INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE localized_texts (
    entity_kind TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    field_name TEXT NOT NULL,
    lang_tag TEXT NOT NULL,
    content TEXT NOT NULL,
    PRIMARY KEY (entity_kind, entity_id, field_name, lang_tag)
);

CREATE TABLE referents (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL,
    private_note TEXT
);

CREATE TABLE documents (
    id TEXT PRIMARY KEY,
    default_lang TEXT NOT NULL
);

CREATE TABLE document_blocks (
    id TEXT PRIMARY KEY,
    document_id TEXT NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    kind TEXT NOT NULL,
    raw_text TEXT NOT NULL,
    lang_tag TEXT NOT NULL
);

CREATE TABLE occurrences (
    id TEXT PRIMARY KEY,
    block_id TEXT NOT NULL REFERENCES document_blocks(id) ON DELETE CASCADE,
    surface TEXT NOT NULL,
    spelling_confirmed INTEGER NOT NULL DEFAULT 0,
    lexeme_id TEXT REFERENCES lexemes(id),
    sense_id TEXT REFERENCES senses(id),
    referent_id TEXT REFERENCES referents(id),
    needs_review INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE published_editions (
    id TEXT PRIMARY KEY,
    label TEXT NOT NULL,
    pinned_revision TEXT NOT NULL REFERENCES revisions(revision_id),
    snapshot_json TEXT NOT NULL
);
"#;

const MIGRATION_V1_TO_V2: &str = r#"
ALTER TABLE occurrences ADD COLUMN char_start INTEGER;
ALTER TABLE occurrences ADD COLUMN char_end INTEGER;

CREATE TABLE stage_rules (
    id TEXT PRIMARY KEY,
    label TEXT NOT NULL,
    rule_source TEXT NOT NULL,
    vowels_json TEXT NOT NULL,
    active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE temp_candidates (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    id TEXT NOT NULL,
    label TEXT NOT NULL,
    base_revision TEXT NOT NULL,
    rule_source TEXT NOT NULL,
    vowels_json TEXT NOT NULL,
    paused INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE canon_constraints (
    id TEXT PRIMARY KEY,
    occurrence_id TEXT NOT NULL REFERENCES occurrences(id) ON DELETE CASCADE,
    attribute TEXT NOT NULL,
    expected_text TEXT NOT NULL
);

CREATE TABLE watched_passages (
    id TEXT PRIMARY KEY,
    occurrence_id TEXT NOT NULL REFERENCES occurrences(id) ON DELETE CASCADE,
    label TEXT NOT NULL,
    watch_spelling INTEGER NOT NULL DEFAULT 0,
    watch_pronunciation INTEGER NOT NULL DEFAULT 0,
    watch_referent INTEGER NOT NULL DEFAULT 0,
    baseline_spelling TEXT NOT NULL,
    baseline_pronunciation TEXT,
    baseline_referent_id TEXT
);
"#;

const MIGRATION_V2_TO_V3: &str = r#"
ALTER TABLE senses ADD COLUMN semantic_note TEXT;

CREATE TABLE phonology_profile (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    profile_json TEXT NOT NULL
);
"#;
