//! SQLite schema initialization, WAL configuration, v1->v2 migration, and format version checks (`C19`).

use crate::staging::{sidecar, Staging};
use rusqlite::Connection;
use std::fs::File;
use std::io::Read;
use std::path::Path;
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

fn probe_error() -> Diagnostic {
    Diagnostic::error(DiagnosticCode::StorageIoError).with_param("detail", "project_probe_failed")
}

fn wrong_project() -> Diagnostic {
    Diagnostic::error(DiagnosticCode::InvalidInput)
        .with_param("detail", "invalid_project_structure")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Format {
    version: u32,
    application_id: u32,
}

fn word(data: &[u8], pos: usize) -> u32 {
    u32::from_be_bytes(
        data[pos..pos + 4]
            .try_into()
            .expect("fixed-size SQLite header field"),
    )
}

fn page_format(data: &[u8]) -> Result<(Format, usize), Diagnostic> {
    if &data[..16] != SQLITE_HEADER_MAGIC {
        return Err(probe_error());
    }
    let size = match u16::from_be_bytes([data[16], data[17]]) {
        1 => 65_536,
        n if n >= 512 && n.is_power_of_two() => n as usize,
        _ => return Err(probe_error()),
    };
    Ok((
        Format {
            version: word(data, 60),
            application_id: word(data, 68),
        },
        size,
    ))
}

fn optional_file(path: &Path) -> Result<Option<std::fs::Metadata>, Diagnostic> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => Ok(Some(meta)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        _ => Err(probe_error()),
    }
}

/// Compare source metadata around the probe, private copy and writer lock.
/// Observed changes abort the open. These stamps are not a lock on external writers.
#[derive(Debug, PartialEq, Eq)]
struct Stamp {
    size: u64,
    changed: std::time::SystemTime,
    #[cfg(unix)]
    identity: (u64, u64),
}

fn stamp(path: &Path) -> Result<Option<Stamp>, Diagnostic> {
    let Some(meta) = optional_file(path)? else {
        return Ok(None);
    };
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;
    #[cfg(unix)]
    if meta.nlink() != 1 {
        return Err(probe_error());
    }
    Ok(Some(Stamp {
        size: meta.len(),
        changed: meta.modified().map_err(|_| probe_error())?,
        #[cfg(unix)]
        identity: (meta.dev(), meta.ino()),
    }))
}

#[derive(Debug, PartialEq, Eq)]
struct Source {
    main: Stamp,
    wal: Option<Stamp>,
}

fn source(path: &Path) -> Result<Source, Diagnostic> {
    // SQLite may reuse an existing SHM. Reject symlinks and non-files.
    stamp(&sidecar(path, "-shm"))?;
    if stamp(&sidecar(path, "-journal"))?.is_some_and(|m| m.size != 0) {
        return Err(probe_error());
    }
    let main = stamp(path)?.ok_or_else(probe_error)?;
    let wal = stamp(&sidecar(path, "-wal"))?;
    Ok(Source { main, wal })
}

fn wal_overlay(path: &Path, len: u64, size: usize) -> Result<Option<Format>, Diagnostic> {
    if len == 0 {
        return Ok(None);
    }
    if len < 32 {
        return Err(probe_error());
    }
    let mut f = File::open(path).map_err(|_| probe_error())?;
    let mut header = [0; 32];
    f.read_exact(&mut header).map_err(|_| probe_error())?;
    let big = match word(&header, 0) {
        WAL_MAGIC_LE => false,
        WAL_MAGIC_BE => true,
        _ => return Err(probe_error()),
    };
    let mut running = wal_checksum(&header[..24], (0, 0), big);
    if word(&header, 4) != 3_007_000
        || word(&header, 8) as usize != size
        || running != (word(&header, 24), word(&header, 28))
    {
        return Err(probe_error());
    }
    // The commit marker can be on a different page. A reset changes salts
    // and may leave a stale suffix on disk. Never accept an ambiguous torn frame.
    let mut left = len - 32;
    let mut fh = [0; 24];
    let mut page = vec![0; size];
    let mut pending = None;
    let mut committed = None;
    while left > 0 {
        if left < 24 {
            return Err(probe_error());
        }
        f.read_exact(&mut fh).map_err(|_| probe_error())?;
        if fh[8..16] != header[16..24] {
            break;
        }
        if word(&fh, 0) == 0 || left < (24 + size) as u64 {
            return Err(probe_error());
        }
        f.read_exact(&mut page).map_err(|_| probe_error())?;
        running = wal_checksum(&fh[..8], running, big);
        running = wal_checksum(&page, running, big);
        if running != (word(&fh, 16), word(&fh, 20)) {
            return Err(probe_error());
        }
        if word(&fh, 0) == 1 {
            let (format, page_size) = page_format(&page)?;
            if size != page_size {
                return Err(probe_error());
            }
            pending = Some(format);
        }
        if word(&fh, 4) != 0 {
            if let Some(format) = pending.take() {
                committed = Some(format);
            }
        }
        left -= (24 + size) as u64;
    }
    Ok(committed)
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Probe {
    format: Format,
    files: Source,
}

fn probe(path: &Path) -> Result<Probe, Diagnostic> {
    let files = source(path)?;
    let format = if files.main.size == 0 && files.wal.is_none() {
        Format {
            version: 0,
            application_id: 0,
        }
    } else {
        if files.main.size < 100 {
            return Err(Diagnostic::error(DiagnosticCode::StorageIoError));
        }
        let mut header = [0; 100];
        File::open(path)
            .and_then(|mut f| f.read_exact(&mut header))
            .map_err(|_| probe_error())?;
        let (mut format, size) = page_format(&header)?;
        if let Some(wal) = &files.wal {
            if let Some(updated) = wal_overlay(&sidecar(path, "-wal"), wal.size, size)? {
                format = updated;
            }
        }
        format
    };
    if source(path)? != files {
        return Err(probe_error());
    }
    Ok(Probe { format, files })
}

/// Pure OS probe. Never opens a SQLite connection, changes the file or creates a sidecar.
pub fn probe_sqlite_user_version_readonly(path: &Path) -> Result<u32, Diagnostic> {
    Ok(probe(path)?.format.version)
}

pub(crate) fn supported_probe(path: &Path) -> Result<Probe, Diagnostic> {
    let result = probe(path)?;
    let v = result.format.version;
    if v > SUPPORTED_SCHEMA_VERSION {
        return Err(Diagnostic::error(DiagnosticCode::UnknownNewerFormat)
            .with_param("found", v.to_string())
            .with_param("supported", SUPPORTED_SCHEMA_VERSION.to_string()));
    }
    if v == 0 || result.format.application_id != 0 {
        return Err(wrong_project());
    }
    Ok(result)
}

fn require_schema(c: &Connection, v: u32) -> rusqlite::Result<()> {
    // Compile projections, without reading project content or modifying the user's DB.
    for sql in [
        "SELECT singleton, project_id, name, default_lang, current_revision, draft_seq FROM project_meta",
        "SELECT seq,revision_id,parent_revision_id,operation_id,summary FROM revisions",
        "SELECT operation_id,input_digest,resulting_revision FROM operation_receipts",
        "SELECT draft_key,content,updated_at_seq FROM working_drafts",
        "SELECT id,citation_spelling,underlying_ipa,pos,retired,private_note FROM lexemes",
        "SELECT id,lexeme_id,register,retired FROM senses",
        "SELECT entity_kind,entity_id,field_name,lang_tag,content FROM localized_texts",
        "SELECT id,kind,private_note FROM referents",
        "SELECT id,default_lang FROM documents",
        "SELECT id,document_id,position,kind,raw_text,lang_tag FROM document_blocks",
        "SELECT id,block_id,surface,spelling_confirmed,lexeme_id,sense_id,referent_id,needs_review FROM occurrences",
        "SELECT id,label,pinned_revision,snapshot_json FROM published_editions",
    ] {c.prepare(sql)?;}
    if v >= 2 {
        for sql in [
            "SELECT char_start,char_end FROM occurrences",
            "SELECT id,label,rule_source,vowels_json,active FROM stage_rules",
            "SELECT singleton,id,label,base_revision,rule_source,vowels_json,paused FROM temp_candidates",
            "SELECT id,occurrence_id,attribute,expected_text FROM canon_constraints",
            "SELECT id,occurrence_id,label,watch_spelling,watch_pronunciation,watch_referent,baseline_spelling,baseline_pronunciation,baseline_referent_id FROM watched_passages",
        ] {c.prepare(sql)?;}
    }
    if v >= 3 {
        c.prepare("SELECT semantic_note FROM senses")?;
        c.prepare("SELECT singleton, profile_json FROM phonology_profile")?;
    }
    c.query_row(
        "SELECT 1 FROM project_meta JOIN revisions ON current_revision=revision_id WHERE singleton=1",
        [],
        |_| Ok(()),
    )
}

pub(crate) fn validate_source_copy(path: &Path, original: &Probe) -> Result<(), Diagnostic> {
    let scratch = Staging::new(&std::env::temp_dir())?;
    let copy = |from: &Path, to: &Path, size: u64| -> Result<(), Diagnostic> {
        let mut input = File::open(from).map_err(|_| probe_error())?.take(size);
        let mut output = File::create_new(to).map_err(|_| probe_error())?;
        if std::io::copy(&mut input, &mut output).map_err(|_| probe_error())? != size {
            return Err(probe_error());
        }
        Ok(())
    };
    copy(path, &scratch.db, original.files.main.size)?;
    if let Some(wal) = &original.files.wal {
        copy(
            &sidecar(path, "-wal"),
            &sidecar(&scratch.db, "-wal"),
            wal.size,
        )?;
    }
    if source(path)? != original.files {
        return Err(probe_error());
    }
    let c = Connection::open_with_flags(&scratch.db, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|_| probe_error())?;
    let field = |k| {
        c.pragma_query_value(None, k, |r| r.get::<_, u32>(0))
            .map_err(|_| probe_error())
    };
    if field("user_version")? != original.format.version
        || field("application_id")? != original.format.application_id
    {
        return Err(probe_error());
    }
    require_schema(&c, original.format.version).map_err(|_| wrong_project())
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
