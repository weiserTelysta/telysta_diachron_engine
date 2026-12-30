//! SQLite schema initialization, WAL configuration, and format version checks (`C19`).

use rusqlite::Connection;
use telysta_core::diagnostic::{Diagnostic, DiagnosticCode};

pub const SUPPORTED_SCHEMA_VERSION: u32 = 1;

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
        conn.pragma_update(None, "user_version", SUPPORTED_SCHEMA_VERSION)
            .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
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
