//! Cross-platform `.telysta` SQLite WAL storage engine (`F03–F06`).

mod backup;
pub mod lock;
pub mod schema;
mod staging;
pub mod store;

pub use schema::SUPPORTED_SCHEMA_VERSION;
pub use store::{
    AdoptCandidateRequest, CommitReceipt, CommitRequest, Mutation, OperationReceiptStatus,
    ProjectSnapshot, ProjectStore, UpdateBlockTextRequest,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use telysta_core::diagnostic::DiagnosticCode;
    use telysta_core::entity::{
        BlockKind, Document, DocumentBlock, Lexeme, Occurrence, Referent, ReferentKind, Sense,
    };
    use telysta_core::id::{
        BlockId, DocumentId, EditionId, LexemeId, OccurrenceId, OperationId, ReferentId, SenseId,
    };

    fn temp_dir(label: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "telysta_storage_{label}_{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn c15_c13_preserves_raw_unicode_and_standalone_backup_opens_without_original() {
        let dir = temp_dir("c13_c15");
        let project_path = dir.join("world.telysta");
        let backup_dir = temp_dir("c13_c15_isolated");
        let backup_path = backup_dir.join("world_backup.telysta");

        let mut store = ProjectStore::create(&project_path, "Apa World", "zh-CN").unwrap();
        let rev0 = store.current_revision().unwrap();

        let lex_id = LexemeId::generate();
        let sense_id = SenseId::generate();
        let ref_id = ReferentId::generate();
        let doc_id = DocumentId::generate();
        let blk_id = BlockId::generate();
        let occ_id = OccurrenceId::generate();

        // Raw NFC "á" AND raw NFD "a\u{0301}" AND tie-bar "t\u{0361}ʃ" + Chinese MUST stay byte-exact
        let nfc_and_nfd = "从 Apa 出发：á / a\u{0301} / t\u{0361}ʃ";
        let mut glosses = BTreeMap::new();
        glosses.insert("zh-CN".into(), "渡口".into());
        glosses.insert("en".into(), "ford".into());

        let mut ref_labels = BTreeMap::new();
        ref_labels.insert("zh-CN".into(), "阿帕城".into());

        let mut titles = BTreeMap::new();
        titles.insert("zh-CN".into(), "第一卷".into());

        store
            .commit_operation(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: rev0,
                summary: "seed mixed unicode + undecided city".into(),
                mutations: vec![
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_id.clone(),
                        citation_spelling: "apa".into(),
                        underlying_ipa: Some("a\u{0301}p t\u{0361}ʃa".into()),
                        pos: Some("noun".into()),
                        retired: false,
                        private_note: Some("secret_author_note".into()),
                    }),
                    Mutation::UpsertSense(Sense {
                        id: sense_id.clone(),
                        lexeme_id: lex_id.clone(),
                        glosses,
                        register: Some("archaic".into()),
                        semantic_note: Some("originally meant 'river bank'".into()),
                        retired: false,
                    }),
                    Mutation::UpsertReferent(Referent {
                        id: ref_id.clone(),
                        kind: ReferentKind::Place,
                        labels: ref_labels,
                        private_note: None,
                    }),
                    Mutation::UpsertDocument(Document {
                        id: doc_id.clone(),
                        titles,
                        default_lang: "zh-CN".into(),
                    }),
                    Mutation::UpsertBlock(DocumentBlock {
                        id: blk_id.clone(),
                        document_id: doc_id.clone(),
                        position: 0,
                        kind: BlockKind::Paragraph,
                        raw_text: nfc_and_nfd.into(),
                        lang_tag: "zh-CN".into(),
                    }),
                    Mutation::UpsertOccurrence(Occurrence {
                        id: occ_id.clone(),
                        block_id: blk_id.clone(),
                        surface: "Apa".into(),
                        char_start: Some(2),
                        char_end: Some(5),
                        spelling_confirmed: true,
                        lexeme_id: None, // undecided etymology & pronunciation
                        sense_id: None,
                        referent_id: Some(ref_id.clone()),
                        needs_review: false,
                    }),
                ],
            })
            .unwrap();

        let live_summary = store.export_standalone_backup(&backup_path).unwrap();
        store.close().unwrap();

        // Completely remove original project directory to prove backup independence (C13)
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(!project_path.exists());

        let reopened = ProjectStore::open(&backup_path).unwrap();
        assert_eq!(reopened.summary().unwrap(), live_summary);
        let snap = reopened.snapshot().unwrap();
        assert_eq!(snap.blocks[0].raw_text, nfc_and_nfd);
        assert_eq!(
            snap.lexemes[0].underlying_ipa.as_deref(),
            Some("a\u{0301}p t\u{0361}ʃa")
        );
        assert_eq!(snap.senses[0].glosses.get("zh-CN").unwrap(), "渡口");
        assert_eq!(snap.senses[0].glosses.get("en").unwrap(), "ford");
        assert!(snap.occurrences[0].spelling_confirmed);
        assert!(snap.occurrences[0].lexeme_id.is_none());

        reopened.close().unwrap();
        std::fs::remove_dir_all(&backup_dir).unwrap();
    }

    #[test]
    fn c16_single_writer_lock_and_idempotent_retry_protection() {
        let dir = temp_dir("c16");
        let path = dir.join("lock.telysta");
        let mut first = ProjectStore::create(&path, "LockTest", "en").unwrap();

        // Second writer must be rejected cleanly
        let err = ProjectStore::open(&path).err().expect("must fail locked");
        assert_eq!(err.code, DiagnosticCode::ProjectLockedReadOnly);

        let rev0 = first.current_revision().unwrap();
        let op_id = OperationId::generate();
        let lex_id = LexemeId::generate();
        let req = CommitRequest {
            operation_id: op_id.clone(),
            expected_revision: rev0.clone(),
            summary: "add kata".into(),
            mutations: vec![Mutation::UpsertLexeme(Lexeme {
                id: lex_id.clone(),
                citation_spelling: "kata".into(),
                underlying_ipa: None,
                pos: None,
                retired: false,
                private_note: None,
            })],
        };

        let r1 = first.commit_operation(req.clone()).unwrap();
        assert!(!r1.replayed);

        // Lost receipt retry with identical request returns same receipt, zero duplicate writes
        let r2 = first.commit_operation(req).unwrap();
        assert!(r2.replayed);
        assert_eq!(r1.revision_id, r2.revision_id);
        assert_eq!(first.summary().unwrap().lexeme_count, 1);

        // Same operation_id with altered payload MUST be rejected
        let altered = CommitRequest {
            operation_id: op_id,
            expected_revision: r1.revision_id.clone(),
            summary: "tampered".into(),
            mutations: vec![Mutation::UpsertLexeme(Lexeme {
                id: lex_id,
                citation_spelling: "tampered".into(),
                underlying_ipa: None,
                pos: None,
                retired: false,
                private_note: None,
            })],
        };
        let mismatch = first.commit_operation(altered).unwrap_err();
        assert_eq!(mismatch.code, DiagnosticCode::IdempotentKeyPayloadMismatch);

        // Stale expected_revision MUST be rejected
        let stale = CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: rev0,
            summary: "stale".into(),
            mutations: vec![],
        };
        let stale_err = first.commit_operation(stale).unwrap_err();
        assert_eq!(stale_err.code, DiagnosticCode::StaleRevisionConflict);

        first.close().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn c18_c34_dual_scope_undo_protects_published_editions_and_isolates_drafts() {
        let dir = temp_dir("c18_c34");
        let path = dir.join("undo.telysta");
        let mut store = ProjectStore::create(&path, "UndoTest", "zh-CN").unwrap();
        let rev0 = store.current_revision().unwrap();

        // Saving draft does NOT advance revision or touch formal undo stack
        let draft = store.save_draft("rule_editor", "broken -> ???").unwrap();
        assert_eq!(draft.updated_at_seq, 1);
        assert_eq!(store.current_revision().unwrap(), rev0);
        assert_eq!(
            store.undo_formal().unwrap_err().code,
            DiagnosticCode::NothingToUndo
        );

        let lex_id = LexemeId::generate();
        let r1 = store
            .commit_operation(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: rev0.clone(),
                summary: "add word".into(),
                mutations: vec![Mutation::UpsertLexeme(Lexeme {
                    id: lex_id,
                    citation_spelling: "apa".into(),
                    underlying_ipa: Some("apa".into()),
                    pos: None,
                    retired: false,
                    private_note: None,
                })],
            })
            .unwrap();
        assert_eq!(store.summary().unwrap().lexeme_count, 1);

        // Undo -> Redo round trip
        let undone = store.undo_formal().unwrap();
        assert_eq!(undone, rev0);
        assert_eq!(store.summary().unwrap().lexeme_count, 0);

        let redone = store.redo_formal().unwrap();
        assert_eq!(redone, r1.revision_id);
        assert_eq!(store.summary().unwrap().lexeme_count, 1);

        // Publish E1 pinning r1 -> undo MUST be refused to protect published edition!
        store
            .publish_edition(EditionId::new("ed_e1").unwrap(), "Volume 1")
            .unwrap();
        let protected = store.undo_formal().unwrap_err();
        assert_eq!(protected.code, DiagnosticCode::CannotErasePublishedRevision);

        // Draft remains untouched across formal undo/publish operations
        assert_eq!(store.snapshot().unwrap().drafts[0].content, "broken -> ???");

        store.close().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn file_sha256(path: &std::path::Path) -> String {
        use sha2::{Digest, Sha256};
        let bytes = std::fs::read(path).unwrap();
        let mut h = Sha256::new();
        h.update(bytes);
        format!("{:x}", h.finalize())
    }

    fn dir_entries_sorted(dir: &std::path::Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn c19_unknown_newer_format_refuses_open_zero_mutation_across_delete_wal_uncheckpointed_and_readonly(
    ) {
        // Case 1: Non-WAL (DELETE journal mode) v99 -> must stay byte-identical, DELETE mode, zero sidecars!
        {
            let dir = temp_dir("c19_delete");
            let path = dir.join("future_delete.telysta");
            {
                let conn = rusqlite::Connection::open(&path).unwrap();
                conn.pragma_update(None, "journal_mode", "DELETE").unwrap();
                conn.execute_batch("CREATE TABLE t (x INTEGER); INSERT INTO t VALUES (1);")
                    .unwrap();
                conn.pragma_update(None, "user_version", 99u32).unwrap();
            }
            let before_hash = file_sha256(&path);
            let before_header = std::fs::read(&path).unwrap();
            assert_eq!(before_header[18], 1); // DELETE/legacy journal format byte
            let before_entries = dir_entries_sorted(&dir);

            let err = ProjectStore::open(&path)
                .err()
                .expect("must reject non-WAL v99");
            assert_eq!(err.code, DiagnosticCode::UnknownNewerFormat);
            assert_eq!(err.params.get("found").map(String::as_str), Some("99"));
            assert_eq!(file_sha256(&path), before_hash);
            assert_eq!(std::fs::read(&path).unwrap()[18], 1);
            assert_eq!(dir_entries_sorted(&dir), before_entries);
            std::fs::remove_dir_all(&dir).unwrap();
        }

        // Case 2: Checkpointed WAL mode v99 (NO -shm or -wal present) -> must NOT create -shm/-wal/.lock!
        {
            let dir = temp_dir("c19_wal_clean");
            let path = dir.join("future_wal.telysta");
            let store = ProjectStore::create(&path, "FutureWAL", "en").unwrap();
            store.close().unwrap();
            {
                let conn = rusqlite::Connection::open(&path).unwrap();
                conn.pragma_update(None, "journal_mode", "WAL").unwrap();
                conn.pragma_update(None, "user_version", 99u32).unwrap();
                conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
                    .unwrap();
            }
            // Ensure no -shm/-wal/.lock sidecars exist before testing open
            let _ = std::fs::remove_file(dir.join("future_wal.telysta-shm"));
            let _ = std::fs::remove_file(dir.join("future_wal.telysta-wal"));
            let _ = std::fs::remove_file(dir.join("future_wal.telysta.lock"));

            let before_hash = file_sha256(&path);
            let before_entries = dir_entries_sorted(&dir);
            assert_eq!(before_entries, vec!["future_wal.telysta"]);

            let err = ProjectStore::open(&path)
                .err()
                .expect("must reject WAL v99");
            assert_eq!(err.code, DiagnosticCode::UnknownNewerFormat);
            assert_eq!(err.params.get("found").map(String::as_str), Some("99"));
            assert_eq!(file_sha256(&path), before_hash);
            assert_eq!(dir_entries_sorted(&dir), before_entries);
            std::fs::remove_dir_all(&dir).unwrap();
        }

        // Case 3: Uncheckpointed WAL v99 (main DB header still says v3, ONLY -wal frame has v99!)
        {
            let dir = temp_dir("c19_wal_uncheckpointed");
            let path = dir.join("future_unckpt.telysta");
            let store = ProjectStore::create(&path, "FutureUnckpt", "en").unwrap();
            store.close().unwrap();
            {
                // Disable auto-checkpoint so `PRAGMA user_version = 99` stays strictly in `-wal`!
                let conn = rusqlite::Connection::open(&path).unwrap();
                conn.pragma_update(None, "journal_mode", "WAL").unwrap();
                conn.pragma_update(None, "wal_autocheckpoint", 0i64)
                    .unwrap();
                // Keep a second reader open while updating so closing conn won't checkpoint WAL into main DB
                let reader = rusqlite::Connection::open(&path).unwrap();
                let tx_r = reader.unchecked_transaction().unwrap();
                let _: i64 = tx_r
                    .query_row("SELECT COUNT(*) FROM project_meta", [], |r| r.get(0))
                    .unwrap();

                conn.pragma_update(None, "user_version", 99u32).unwrap();
                drop(conn);
                // Copy main DB + -wal to an isolated folder while uncheckpointed!
                let wal_src = dir.join("future_unckpt.telysta-wal");
                assert!(wal_src.exists());
                let isolated = temp_dir("c19_wal_uncheckpointed_iso");
                let iso_db = isolated.join("iso.telysta");
                let iso_wal = isolated.join("iso.telysta-wal");
                std::fs::copy(&path, &iso_db).unwrap();
                std::fs::copy(&wal_src, &iso_wal).unwrap();

                drop(tx_r);
                drop(reader);

                // Verify main DB header still reads v3, while companion -wal holds v99!
                let main_hdr = std::fs::read(&iso_db).unwrap();
                assert_eq!(
                    u32::from_be_bytes([main_hdr[60], main_hdr[61], main_hdr[62], main_hdr[63]]),
                    SUPPORTED_SCHEMA_VERSION
                );

                let before_db_hash = file_sha256(&iso_db);
                let before_wal_hash = file_sha256(&iso_wal);
                let before_entries = dir_entries_sorted(&isolated);

                let err = ProjectStore::open(&iso_db)
                    .err()
                    .expect("must detect uncheckpointed WAL v99");
                assert_eq!(err.code, DiagnosticCode::UnknownNewerFormat);
                assert_eq!(err.params.get("found").map(String::as_str), Some("99"));
                assert_eq!(file_sha256(&iso_db), before_db_hash);
                assert_eq!(file_sha256(&iso_wal), before_wal_hash);
                assert_eq!(dir_entries_sorted(&isolated), before_entries);

                std::fs::remove_dir_all(&isolated).unwrap();
            }
            std::fs::remove_dir_all(&dir).unwrap();
        }

        // Case 4: Read-only WAL v99 file inside a read-only directory (POSIX 0o444 / 0o555)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let dir = temp_dir("c19_wal_readonly");
            let path = dir.join("future_ro.telysta");
            let store = ProjectStore::create(&path, "FutureRO", "en").unwrap();
            store.close().unwrap();
            {
                let conn = rusqlite::Connection::open(&path).unwrap();
                conn.pragma_update(None, "journal_mode", "WAL").unwrap();
                conn.pragma_update(None, "user_version", 99u32).unwrap();
                conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
                    .unwrap();
            }
            let _ = std::fs::remove_file(dir.join("future_ro.telysta-shm"));
            let _ = std::fs::remove_file(dir.join("future_ro.telysta-wal"));
            let _ = std::fs::remove_file(dir.join("future_ro.telysta.lock"));

            let before_hash = file_sha256(&path);
            let before_entries = dir_entries_sorted(&dir);

            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o444)).unwrap();
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();

            let err = ProjectStore::open(&path)
                .err()
                .expect("read-only WAL v99 must return UnknownNewerFormat, NOT StorageIoError");

            // Restore writable perms before assertions/cleanup so teardown always succeeds
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();

            assert_eq!(err.code, DiagnosticCode::UnknownNewerFormat);
            assert_eq!(err.params.get("found").map(String::as_str), Some("99"));
            assert_eq!(file_sha256(&path), before_hash);
            assert_eq!(dir_entries_sorted(&dir), before_entries);
            std::fs::remove_dir_all(&dir).unwrap();
        }
    }

    #[test]
    fn c17_storage_failure_preserves_state_and_reports_clean_diagnostic() {
        let dir = temp_dir("c17");
        let path = dir.join("recover.telysta");
        let mut store = ProjectStore::create(&path, "Recover", "zh-CN").unwrap();
        let rev0 = store.current_revision().unwrap();

        let lex_id = LexemeId::generate();
        let receipt = store
            .commit_operation(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: rev0,
                summary: "initial valid commit".into(),
                mutations: vec![Mutation::UpsertLexeme(Lexeme {
                    id: lex_id,
                    citation_spelling: "apa".into(),
                    underlying_ipa: Some("apa".into()),
                    pos: Some("noun".into()),
                    retired: false,
                    private_note: None,
                })],
            })
            .unwrap();

        // Attempt to export backup underneath a regular file -> fails cleanly without mutating live DB
        let blocking_file = dir.join("not_a_directory");
        std::fs::write(&blocking_file, b"blocker").unwrap();
        let bad_backup = blocking_file.join("cannot_write.telysta");
        let export_err = store
            .export_standalone_backup(&bad_backup)
            .expect_err("export underneath a regular file must fail cleanly");
        assert_eq!(export_err.code, DiagnosticCode::StorageIoError);
        assert!(!bad_backup.exists());

        // Live project state remains intact and reopenable after failed export / abrupt drop
        assert_eq!(store.current_revision().unwrap(), receipt.revision_id);
        assert_eq!(store.summary().unwrap().lexeme_count, 1);
        drop(store); // simulate unexpected exit without explicit close()

        // Opening a corrupted non-SQLite file fails cleanly with StorageIoError
        let corrupt_err = ProjectStore::open(&blocking_file)
            .err()
            .expect("corrupt file must fail cleanly");
        assert_eq!(corrupt_err.code, DiagnosticCode::StorageIoError);

        let reopened = ProjectStore::open(&path).unwrap();
        assert_eq!(reopened.current_revision().unwrap(), receipt.revision_id);
        assert_eq!(reopened.summary().unwrap().lexeme_count, 1);
        reopened.close().unwrap();

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn mutation_json_wire_roundtrip_has_no_tag_collision_for_referent_and_block() {
        let mut labels = BTreeMap::new();
        labels.insert("zh-CN".into(), "阿帕城".into());
        let req = CommitRequest {
            operation_id: OperationId::new("op_wire").unwrap(),
            expected_revision: telysta_core::id::RevisionId::new("rev_wire").unwrap(),
            summary: "wire check".into(),
            mutations: vec![
                Mutation::UpsertReferent(Referent {
                    id: ReferentId::new("ref_apa").unwrap(),
                    kind: ReferentKind::Place,
                    labels,
                    private_note: None,
                }),
                Mutation::UpsertBlock(DocumentBlock {
                    id: BlockId::new("blk_1").unwrap(),
                    document_id: DocumentId::new("doc_1").unwrap(),
                    position: 0,
                    kind: BlockKind::GazetteerRow,
                    raw_text: "Apa · 渡口".into(),
                    lang_tag: "zh-CN".into(),
                }),
            ],
        };
        let json = serde_json::to_string(&req).expect("serialize");
        let parsed: CommitRequest = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed, req);
    }

    #[test]
    fn c19_v1_schema_migrates_cleanly_to_v2_without_losing_data() {
        let dir = temp_dir("v1_to_v2");
        let path = dir.join("legacy_v1.telysta");
        {
            let conn = rusqlite::Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE project_meta (singleton INTEGER PRIMARY KEY CHECK (singleton = 1), project_id TEXT NOT NULL, name TEXT NOT NULL, default_lang TEXT NOT NULL, current_revision TEXT NOT NULL, draft_seq INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE revisions (seq INTEGER PRIMARY KEY AUTOINCREMENT, revision_id TEXT NOT NULL UNIQUE, parent_revision_id TEXT, operation_id TEXT NOT NULL, summary TEXT NOT NULL);
                 CREATE TABLE operation_receipts (operation_id TEXT PRIMARY KEY, input_digest TEXT NOT NULL, resulting_revision TEXT NOT NULL);
                 CREATE TABLE working_drafts (draft_key TEXT PRIMARY KEY, content TEXT NOT NULL, updated_at_seq INTEGER NOT NULL);
                 CREATE TABLE lexemes (id TEXT PRIMARY KEY, citation_spelling TEXT NOT NULL, underlying_ipa TEXT, pos TEXT, retired INTEGER NOT NULL DEFAULT 0, private_note TEXT);
                 CREATE TABLE senses (id TEXT PRIMARY KEY, lexeme_id TEXT NOT NULL REFERENCES lexemes(id) ON DELETE CASCADE, register TEXT, retired INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE localized_texts (entity_kind TEXT NOT NULL, entity_id TEXT NOT NULL, field_name TEXT NOT NULL, lang_tag TEXT NOT NULL, content TEXT NOT NULL, PRIMARY KEY (entity_kind, entity_id, field_name, lang_tag));
                 CREATE TABLE referents (id TEXT PRIMARY KEY, kind TEXT NOT NULL, private_note TEXT);
                 CREATE TABLE documents (id TEXT PRIMARY KEY, default_lang TEXT NOT NULL);
                 CREATE TABLE document_blocks (id TEXT PRIMARY KEY, document_id TEXT NOT NULL REFERENCES documents(id) ON DELETE CASCADE, position INTEGER NOT NULL, kind TEXT NOT NULL, raw_text TEXT NOT NULL, lang_tag TEXT NOT NULL);
                 CREATE TABLE occurrences (id TEXT PRIMARY KEY, block_id TEXT NOT NULL REFERENCES document_blocks(id) ON DELETE CASCADE, surface TEXT NOT NULL, spelling_confirmed INTEGER NOT NULL DEFAULT 0, lexeme_id TEXT REFERENCES lexemes(id), sense_id TEXT REFERENCES senses(id), referent_id TEXT REFERENCES referents(id), needs_review INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE published_editions (id TEXT PRIMARY KEY, label TEXT NOT NULL, pinned_revision TEXT NOT NULL REFERENCES revisions(revision_id), snapshot_json TEXT NOT NULL);
                 INSERT INTO project_meta VALUES (1, 'prj_old', 'Old V1', 'zh-CN', 'rev_old', 0);
                 INSERT INTO revisions (revision_id, parent_revision_id, operation_id, summary) VALUES ('rev_old', NULL, 'op_old', 'init');
                 INSERT INTO lexemes VALUES ('lex_old', 'apa', 'a p a', 'noun', 0, NULL);
                 PRAGMA user_version = 1;",
            )
            .unwrap();
        }

        let store = ProjectStore::open(&path).unwrap();
        let snap = store.snapshot().unwrap();
        assert_eq!(snap.name, "Old V1");
        assert_eq!(snap.lexemes.len(), 1);
        assert_eq!(snap.lexemes[0].citation_spelling, "apa");
        store.close().unwrap();

        let conn = rusqlite::Connection::open(&path).unwrap();
        let ver: u32 = conn
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .unwrap();
        assert_eq!(ver, SUPPORTED_SCHEMA_VERSION);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a04_c08_duplicate_apa_split_duplicate_move_ambiguous_edit_and_undo() {
        let dir = temp_dir("a04_c08");
        let path = dir.join("c08.telysta");
        let mut store = ProjectStore::create(&path, "C08", "zh-CN").unwrap();
        let rev0 = store.current_revision().unwrap();

        let doc_id = DocumentId::generate();
        let blk_id = BlockId::generate();
        let occ_second_id = OccurrenceId::generate();
        // Text: "从 Apa 出发，Apa 遇见了守门人。"
        // char indices: 0:'从', 1:' ', 2..5:"Apa", 5:' ', 6:'出', 7:'发', 8:'，', 9..12:"Apa"
        let text = "从 Apa 出发，Apa 遇见了守门人。";
        assert_eq!(text.chars().skip(9).take(3).collect::<String>(), "Apa");

        let mut titles = BTreeMap::new();
        titles.insert("zh-CN".into(), "卷一".into());
        store
            .commit_operation(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: rev0,
                summary: "seed two Apas, bind ONLY 2nd".into(),
                mutations: vec![
                    Mutation::UpsertDocument(Document {
                        id: doc_id.clone(),
                        titles,
                        default_lang: "zh-CN".into(),
                    }),
                    Mutation::UpsertBlock(DocumentBlock {
                        id: blk_id.clone(),
                        document_id: doc_id,
                        position: 0,
                        kind: BlockKind::Paragraph,
                        raw_text: text.into(),
                        lang_tag: "zh-CN".into(),
                    }),
                    Mutation::UpsertOccurrence(Occurrence {
                        id: occ_second_id.clone(),
                        block_id: blk_id.clone(),
                        surface: "Apa".into(),
                        char_start: Some(9),
                        char_end: Some(12),
                        spelling_confirmed: true,
                        lexeme_id: None,
                        sense_id: None,
                        referent_id: None,
                        needs_review: false,
                    }),
                ],
            })
            .unwrap();

        // 1. Split right after '，' (char offset 9): 2nd Apa moves to new block preserving exact ID!
        store.split_block(&blk_id, 9).unwrap();
        let after_split = store.snapshot().unwrap();
        assert_eq!(after_split.blocks.len(), 2);
        let new_blk_id = after_split.blocks[1].id.clone();
        let moved_occ = after_split
            .occurrences
            .iter()
            .find(|o| o.id == occ_second_id)
            .expect("occurrence id must be preserved across split");
        assert_eq!(moved_occ.block_id, new_blk_id);
        assert_eq!(moved_occ.char_start, Some(0));
        assert_eq!(moved_occ.char_end, Some(3));
        assert!(!moved_occ.needs_review);

        // 2. Duplicate the 2nd block -> MUST allocate a brand-new OccurrenceId!
        store.duplicate_block(&new_blk_id).unwrap();
        let after_dup = store.snapshot().unwrap();
        assert_eq!(after_dup.blocks.len(), 3);
        assert_eq!(after_dup.occurrences.len(), 2);
        assert_ne!(after_dup.occurrences[0].id, after_dup.occurrences[1].id);

        // 3. Move block up -> preserves OccurrenceId
        store.move_block(&new_blk_id, true).unwrap();
        let after_move = store.snapshot().unwrap();
        assert_eq!(after_move.blocks[0].id, new_blk_id);
        assert!(after_move.occurrences.iter().any(|o| o.id == occ_second_id));

        // 4. Ambiguous edit (text now contains TWO shifted Apas where original span no longer matches)
        // MUST mark needs_review = true instead of guessing nearest match!
        store
            .update_block_text(&new_blk_id, "前言 Apa 与另一处 Apa 结尾".into())
            .unwrap();
        let after_ambig = store.snapshot().unwrap();
        let flagged = after_ambig
            .occurrences
            .iter()
            .find(|o| o.id == occ_second_id)
            .unwrap();
        assert!(flagged.needs_review);
        assert!(flagged.char_start.is_none());

        // 5. Undo restores clean pre-ambiguous span
        store.undo_formal().unwrap();
        let after_undo = store.snapshot().unwrap();
        let restored = after_undo
            .occurrences
            .iter()
            .find(|o| o.id == occ_second_id)
            .unwrap();
        assert!(!restored.needs_review);
        assert_eq!(restored.char_start, Some(0));

        store.close().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a06_c04_c12_persisted_temp_candidate_discard_stale_reject_and_adopt() {
        let dir = temp_dir("a06_c04_c12");
        let path = dir.join("c04_c12.telysta");
        let mut store = ProjectStore::create(&path, "C04", "en").unwrap();
        let rev0 = store.current_revision().unwrap();

        // Start Temp B & discard -> Formal revision stays rev0!
        store
            .start_temp_candidate("Pause R", "p -> b / V _ V", vec!["a".into()], true)
            .unwrap();
        assert!(store.snapshot().unwrap().temp_candidate.is_some());
        assert!(store.discard_temp_candidate().unwrap());
        assert!(store.snapshot().unwrap().temp_candidate.is_none());
        assert_eq!(store.current_revision().unwrap(), rev0);

        // Start Temp B pinned to rev0, then advance Formal A -> adopting stale B MUST fail!
        let stale_b = store
            .start_temp_candidate("Pause R", "p -> b / V _ V", vec!["a".into()], true)
            .unwrap();
        store
            .commit_operation(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: rev0,
                summary: "advance formal".into(),
                mutations: vec![],
            })
            .unwrap();
        let stale_err = store
            .adopt_temp_candidate(AdoptCandidateRequest {
                operation_id: OperationId::generate(),
                expected_revision: stale_b.base_revision.clone(),
                candidate_id: stale_b.id.clone(),
                candidate_digest: stale_b.digest.clone(),
                reviewed_report_id: None,
                acknowledged_canon_ids: Vec::new(),
            })
            .expect_err("stale temp candidate must be rejected");
        assert_eq!(stale_err.code, DiagnosticCode::StalePreviewRejected);

        // Illegal rule in direct UpsertStageRule MUST be rejected before creating any formal revision
        let rev_before_illegal = store.current_revision().unwrap();
        let bad_upsert = store
            .commit_operation(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: rev_before_illegal.clone(),
                summary: "illegal rule".into(),
                mutations: vec![Mutation::UpsertStageRule(
                    telysta_core::entity::PersistedRuleConfig {
                        id: telysta_core::id::RuleId::new("rul_bad").unwrap(),
                        label: "Broken".into(),
                        rule_source: "p,t,k -> b,d / V _ V".into(),
                        vowels: vec!["a".into()],
                        active: true,
                    },
                )],
            })
            .expect_err("illegal formal rule must be rejected");
        assert_eq!(bad_upsert.code, DiagnosticCode::InvalidInput);
        assert_eq!(store.current_revision().unwrap(), rev_before_illegal);

        // Illegal rule staged in Temp B MUST be rejected on adoption without advancing formal revision
        let bad_b = store
            .start_temp_candidate(
                "Broken B",
                "p,t,k -> b,d / V _ V",
                vec!["a".into(), "u".into()],
                false,
            )
            .unwrap();
        let bad_adopt = store
            .adopt_temp_candidate(AdoptCandidateRequest {
                operation_id: OperationId::generate(),
                expected_revision: bad_b.base_revision.clone(),
                candidate_id: bad_b.id.clone(),
                candidate_digest: bad_b.digest.clone(),
                reviewed_report_id: None,
                acknowledged_canon_ids: Vec::new(),
            })
            .expect_err("broken candidate must never enter formal revision");
        assert_eq!(bad_adopt.code, DiagnosticCode::InvalidInput);
        assert_eq!(store.current_revision().unwrap(), rev_before_illegal);
        assert!(store.snapshot().unwrap().stage_rules.is_empty());

        // Same-base candidate swap: stage B1, replace with B2, replay adopt for B1 -> MUST be rejected!
        let b1 = store
            .start_temp_candidate("B1", "p -> b / V _ V", vec!["a".into()], false)
            .unwrap();
        let b2 = store
            .start_temp_candidate(
                "Adopt Voicing B2",
                "p -> b / V _ V",
                vec!["a".into(), "u".into()],
                false,
            )
            .unwrap();
        assert_ne!(b1.id, b2.id);
        let swap_err = store
            .adopt_temp_candidate(AdoptCandidateRequest {
                operation_id: OperationId::generate(),
                expected_revision: b1.base_revision.clone(),
                candidate_id: b1.id.clone(),
                candidate_digest: b1.digest.clone(),
                reviewed_report_id: None,
                acknowledged_canon_ids: Vec::new(),
            })
            .expect_err("adopting replaced B1 must be rejected");
        assert_eq!(swap_err.code, DiagnosticCode::StalePreviewRejected);

        // Adopt B2 cleanly with explicit op_id -> then retry SAME op_id & request -> returns ORIGINAL receipt!
        let adopt_op = OperationId::generate();
        let adopt_req = AdoptCandidateRequest {
            operation_id: adopt_op.clone(),
            expected_revision: b2.base_revision.clone(),
            candidate_id: b2.id.clone(),
            candidate_digest: b2.digest.clone(),
            reviewed_report_id: None,
            acknowledged_canon_ids: Vec::new(),
        };
        let receipt = store.adopt_temp_candidate(adopt_req.clone()).unwrap();
        assert!(!receipt.replayed);
        let snap = store.snapshot().unwrap();
        assert!(snap.temp_candidate.is_none());
        assert_eq!(snap.stage_rules.len(), 1);
        assert_eq!(snap.stage_rules[0].rule_source, "p -> b / V _ V");
        assert!(snap.stage_rules[0].active);

        // Idempotent lost-receipt retry MUST return original receipt (NOT no_temp_candidate!)
        let replayed = store.adopt_temp_candidate(adopt_req).unwrap();
        assert!(replayed.replayed);
        assert_eq!(replayed.revision_id, receipt.revision_id);
        assert_eq!(replayed.operation_id, adopt_op);

        // Reusing same operation_id with different candidate digest MUST fail IdempotentKeyPayloadMismatch
        let mismatch = store
            .adopt_temp_candidate(AdoptCandidateRequest {
                operation_id: adopt_op,
                expected_revision: b1.base_revision,
                candidate_id: b1.id,
                candidate_digest: b1.digest,
                reviewed_report_id: None,
                acknowledged_canon_ids: Vec::new(),
            })
            .expect_err("mismatched payload for reused op_id must be rejected");
        assert_eq!(mismatch.code, DiagnosticCode::IdempotentKeyPayloadMismatch);

        // Formal undo reverts the adopted stage rule cleanly
        store.undo_formal().unwrap();
        assert!(store.snapshot().unwrap().stage_rules.is_empty());

        store.close().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn step8_c03_c24_c26_retire_sense_preserves_evidence_marks_review_and_keeps_e1_frozen() {
        let dir = temp_dir("step8_retire_sense");
        let path = dir.join("retire.telysta");
        let mut store = ProjectStore::create(&path, "RetireSense", "zh-CN").unwrap();
        let rev0 = store.current_revision().unwrap();

        let lex_id = LexemeId::generate();
        let sense_old = SenseId::generate();
        let sense_keep = SenseId::generate();
        let ref_a = ReferentId::generate();
        let ref_b = ReferentId::generate();
        let doc_id = DocumentId::generate();
        let blk_id = BlockId::generate();
        let occ_1 = OccurrenceId::generate();
        let occ_2 = OccurrenceId::generate();

        let mut g1 = BTreeMap::new();
        g1.insert("zh-CN".into(), "火塘".into());
        g1.insert("en".into(), "hearth".into());
        let mut g2 = BTreeMap::new();
        g2.insert("zh-CN".into(), "部族盟约".into());
        g2.insert("en".into(), "tribal covenant".into());
        let mut titles = BTreeMap::new();
        titles.insert("zh-CN".into(), "卷一".into());
        let mut ra = BTreeMap::new();
        ra.insert("zh-CN".into(), "人物甲".into());
        let mut rb = BTreeMap::new();
        rb.insert("zh-CN".into(), "人物乙".into());

        store
            .commit_operation(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: rev0,
                summary: "seed two senses and two homonymous occurrences".into(),
                mutations: vec![
                    Mutation::UpsertDocument(Document {
                        id: doc_id.clone(),
                        titles,
                        default_lang: "zh-CN".into(),
                    }),
                    Mutation::UpsertBlock(DocumentBlock {
                        id: blk_id.clone(),
                        document_id: doc_id,
                        position: 0,
                        kind: BlockKind::Paragraph,
                        raw_text: "Apa 与 Apa 立约于火塘。".into(),
                        lang_tag: "zh-CN".into(),
                    }),
                    Mutation::UpsertReferent(Referent {
                        id: ref_a.clone(),
                        kind: ReferentKind::Person,
                        labels: ra,
                        private_note: None,
                    }),
                    Mutation::UpsertReferent(Referent {
                        id: ref_b.clone(),
                        kind: ReferentKind::Person,
                        labels: rb,
                        private_note: None,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_id.clone(),
                        citation_spelling: "Apa".into(),
                        underlying_ipa: Some("a p a".into()),
                        pos: Some("noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertSense(Sense {
                        id: sense_old.clone(),
                        lexeme_id: lex_id.clone(),
                        glosses: g1,
                        register: Some("archaic".into()),
                        semantic_note: None,
                        retired: false,
                    }),
                    Mutation::UpsertSense(Sense {
                        id: sense_keep.clone(),
                        lexeme_id: lex_id.clone(),
                        glosses: g2,
                        register: Some("literary".into()),
                        semantic_note: None,
                        retired: false,
                    }),
                    Mutation::UpsertOccurrence(Occurrence {
                        id: occ_1.clone(),
                        block_id: blk_id.clone(),
                        surface: "Apa".into(),
                        char_start: Some(0),
                        char_end: Some(3),
                        spelling_confirmed: true,
                        lexeme_id: Some(lex_id.clone()),
                        sense_id: Some(sense_old.clone()),
                        referent_id: Some(ref_a),
                        needs_review: false,
                    }),
                    Mutation::UpsertOccurrence(Occurrence {
                        id: occ_2.clone(),
                        block_id: blk_id,
                        surface: "Apa".into(),
                        char_start: Some(6),
                        char_end: Some(9),
                        spelling_confirmed: true,
                        lexeme_id: Some(lex_id),
                        sense_id: Some(sense_keep.clone()),
                        referent_id: Some(ref_b),
                        needs_review: false,
                    }),
                ],
            })
            .unwrap();

        // Pin immutable Edition E1 BEFORE retiring sense_old
        let e1 = store
            .publish_edition(EditionId::new("ed_e1_retire").unwrap(), "E1")
            .unwrap();

        // Retire sense_old -> working occ_1 keeps original sense_old evidence + needs_review = true;
        // occ_2 stays clean; published E1 stays byte-for-byte immutable!
        store.retire_sense(&sense_old).unwrap();
        let after = store.snapshot().unwrap();
        let retired_s = after.senses.iter().find(|s| s.id == sense_old).unwrap();
        assert!(retired_s.retired);
        let kept_s = after.senses.iter().find(|s| s.id == sense_keep).unwrap();
        assert!(!kept_s.retired);

        let o1 = after.occurrences.iter().find(|o| o.id == occ_1).unwrap();
        assert_eq!(o1.sense_id, Some(sense_old.clone()));
        assert!(o1.needs_review);
        let o2 = after.occurrences.iter().find(|o| o.id == occ_2).unwrap();
        assert_eq!(o2.sense_id, Some(sense_keep));
        assert!(!o2.needs_review);

        // E1 snapshot immutability assertion (`C24`, `3B12`)
        assert_eq!(after.editions[0].snapshot_json, e1.snapshot_json);
        let e1_snap: telysta_core::entity::EditionFolioV1 =
            serde_json::from_str(&after.editions[0].snapshot_json).unwrap();
        assert_eq!(
            e1_snap.folio_version,
            telysta_core::entity::EDITION_FOLIO_V1_VERSION
        );
        assert!(
            !e1_snap
                .senses
                .iter()
                .find(|s| s.id == sense_old)
                .unwrap()
                .retired
        );
        assert!(
            !e1_snap
                .occurrences
                .iter()
                .find(|o| o.id == occ_1)
                .unwrap()
                .needs_review
        );

        // Retiring an already-retired sense fails cleanly
        assert_eq!(
            store.retire_sense(&sense_old).unwrap_err().code,
            DiagnosticCode::InvalidInput
        );

        // Formal Undo restores sense_old and clears needs_review on occ_1
        store.undo_formal().unwrap();
        let undone = store.snapshot().unwrap();
        assert!(
            !undone
                .senses
                .iter()
                .find(|s| s.id == sense_old)
                .unwrap()
                .retired
        );
        assert!(
            !undone
                .occurrences
                .iter()
                .find(|o| o.id == occ_1)
                .unwrap()
                .needs_review
        );

        store.close().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn step9_c03_c24_c26_split_and_merge_senses_never_reuse_ids_reject_cross_lexeme_undo_cleanly_and_keep_e1_frozen(
    ) {
        let dir = temp_dir("step9_split_merge_sense");
        let path = dir.join("split_merge.telysta");
        let mut store = ProjectStore::create(&path, "SplitMerge", "zh-CN").unwrap();
        let rev0 = store.current_revision().unwrap();

        let lex_a = LexemeId::generate();
        let lex_b = LexemeId::generate();
        let sense_orig = SenseId::generate();
        let sense_other_lex = SenseId::generate();
        let doc_id = DocumentId::generate();
        let blk_id = BlockId::generate();
        let occ_id = OccurrenceId::generate();

        let mut titles = BTreeMap::new();
        titles.insert("zh-CN".into(), "卷一".into());
        let mut g_orig = BTreeMap::new();
        g_orig.insert("zh-CN".into(), "守望/火塘".into());
        g_orig.insert("en".into(), "watch / hearth".into());
        let mut g_other = BTreeMap::new();
        g_other.insert("zh-CN".into(), "同名异词".into());

        store
            .commit_operation(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: rev0,
                summary: "seed two homonymous lexemes for split & merge test".into(),
                mutations: vec![
                    Mutation::UpsertDocument(Document {
                        id: doc_id.clone(),
                        titles,
                        default_lang: "zh-CN".into(),
                    }),
                    Mutation::UpsertBlock(DocumentBlock {
                        id: blk_id.clone(),
                        document_id: doc_id,
                        position: 0,
                        kind: BlockKind::Paragraph,
                        raw_text: "守望火塘 apa。".into(),
                        lang_tag: "zh-CN".into(),
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_a.clone(),
                        citation_spelling: "apa".into(),
                        underlying_ipa: Some("a p a".into()),
                        pos: Some("noun".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertLexeme(Lexeme {
                        id: lex_b.clone(),
                        citation_spelling: "apa".into(),
                        underlying_ipa: Some("a p a".into()),
                        pos: Some("verb".into()),
                        retired: false,
                        private_note: None,
                    }),
                    Mutation::UpsertSense(Sense {
                        id: sense_orig.clone(),
                        lexeme_id: lex_a.clone(),
                        glosses: g_orig,
                        register: Some("archaic".into()),
                        semantic_note: None,
                        retired: false,
                    }),
                    Mutation::UpsertSense(Sense {
                        id: sense_other_lex.clone(),
                        lexeme_id: lex_b,
                        glosses: g_other,
                        register: None,
                        semantic_note: None,
                        retired: false,
                    }),
                    Mutation::UpsertOccurrence(Occurrence {
                        id: occ_id.clone(),
                        block_id: blk_id,
                        surface: "apa".into(),
                        char_start: Some(5),
                        char_end: Some(8),
                        spelling_confirmed: true,
                        lexeme_id: Some(lex_a.clone()),
                        sense_id: Some(sense_orig.clone()),
                        referent_id: None,
                        needs_review: false,
                    }),
                ],
            })
            .unwrap();

        // Pin immutable E1 before any split or merge
        let e1 = store
            .publish_edition(EditionId::new("ed_e1_split_merge").unwrap(), "E1")
            .unwrap();

        // 1. Cross-lexeme merge MUST be rejected even when spellings match
        let cross_err = store
            .merge_senses(&sense_orig, &sense_other_lex)
            .expect_err("cross-lexeme merge must fail");
        assert_eq!(cross_err.code, DiagnosticCode::InvalidInput);
        assert_eq!(
            cross_err.params.get("detail").map(String::as_str),
            Some("cross_lexeme_merge_forbidden")
        );

        // 2. Atomic split: retires sense_orig (never deletes/reuses ID), creates 2 new senses,
        //    marks working occ_id as needs_review while preserving original sense_id evidence.
        let mut g_part1 = BTreeMap::new();
        g_part1.insert("zh-CN".into(), "部族盟约".into());
        g_part1.insert("en".into(), "tribal covenant".into());
        let mut g_part2 = BTreeMap::new();
        g_part2.insert("zh-CN".into(), "灯塔关税".into());
        g_part2.insert("en".into(), "lighthouse toll".into());

        store
            .split_sense(&sense_orig, g_part1, g_part2)
            .expect("split sense should commit atomically");
        let after_split = store.snapshot().unwrap();
        let orig_after = after_split
            .senses
            .iter()
            .find(|s| s.id == sense_orig)
            .expect("original sense must remain preserved");
        assert!(orig_after.retired);

        let children: Vec<&Sense> = after_split
            .senses
            .iter()
            .filter(|s| s.lexeme_id == lex_a && !s.retired)
            .collect();
        assert_eq!(children.len(), 2);
        assert_ne!(children[0].id, sense_orig);
        assert_ne!(children[1].id, sense_orig);
        assert_ne!(children[0].id, children[1].id);
        let expected_prov = format!("split_from:{}", sense_orig.as_str());
        assert_eq!(
            children[0].semantic_note.as_deref(),
            Some(expected_prov.as_str())
        );
        assert_eq!(
            children[1].semantic_note.as_deref(),
            Some(expected_prov.as_str())
        );

        let occ_after_split = after_split
            .occurrences
            .iter()
            .find(|o| o.id == occ_id)
            .unwrap();
        assert_eq!(occ_after_split.sense_id, Some(sense_orig.clone()));
        assert!(occ_after_split.needs_review);

        // E1 remains byte-for-byte identical after split (`C24`)
        assert_eq!(after_split.editions[0].snapshot_json, e1.snapshot_json);

        // 3. Atomic same-lexeme merge: merges child 1 into child 0, records provenance, preserves IDs
        let merge_src = children[1].id.clone();
        let merge_dst = children[0].id.clone();
        store
            .merge_senses(&merge_src, &merge_dst)
            .expect("same-lexeme merge should succeed");
        let after_merge = store.snapshot().unwrap();
        assert!(
            after_merge
                .senses
                .iter()
                .find(|s| s.id == merge_src)
                .unwrap()
                .retired
        );
        let dst_after = after_merge
            .senses
            .iter()
            .find(|s| s.id == merge_dst)
            .unwrap();
        assert!(!dst_after.retired);
        assert!(dst_after
            .semantic_note
            .as_deref()
            .unwrap_or("")
            .contains(&format!("merged_from:{}", merge_src.as_str())));

        // E1 remains byte-for-byte identical after merge too (`C24`)
        assert_eq!(after_merge.editions[0].snapshot_json, e1.snapshot_json);

        // 4. Formal Undo twice cleanly reverts merge, then reverts split
        store.undo_formal().unwrap();
        let after_undo_merge = store.snapshot().unwrap();
        assert!(
            !after_undo_merge
                .senses
                .iter()
                .find(|s| s.id == merge_src)
                .unwrap()
                .retired
        );

        store.undo_formal().unwrap();
        let after_undo_split = store.snapshot().unwrap();
        assert!(
            !after_undo_split
                .senses
                .iter()
                .find(|s| s.id == sense_orig)
                .unwrap()
                .retired
        );
        assert!(
            !after_undo_split
                .occurrences
                .iter()
                .find(|o| o.id == occ_id)
                .unwrap()
                .needs_review
        );
        assert_eq!(
            after_undo_split
                .senses
                .iter()
                .filter(|s| s.lexeme_id == lex_a)
                .count(),
            1
        );

        store.close().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn step3b12_3b13_edition_folio_v1_non_recursive_frozen_formal_pron_and_legacy_compat() {
        use telysta_core::entity::{
            EditionFolioV1, FrozenPronStatus, PersistedRuleConfig, EDITION_FOLIO_V1_VERSION,
        };
        use telysta_core::id::RuleId;

        let dir = temp_dir("3b12_13_folio_v1");
        let path = dir.join("folio_v1.telysta");
        let mut store = ProjectStore::create(&path, "FolioBench", "zh-CN").unwrap();
        let rev0 = store.current_revision().unwrap();

        // Build a 101-lexeme, 40-block synthetic project matching the Phase 3B review scale.
        let doc_id = DocumentId::generate();
        let lex_aki = LexemeId::generate();
        let lex_neve = LexemeId::generate();
        let mut mutations = vec![
            Mutation::UpsertDocument(Document {
                id: doc_id.clone(),
                titles: BTreeMap::from([("zh-CN".into(), "长卷测试".into())]),
                default_lang: "zh-CN".into(),
            }),
            Mutation::UpsertStageRule(PersistedRuleConfig {
                id: RuleId::new("rul_primary").unwrap(),
                label: "Voicing".into(),
                rule_source: "k -> g / V _ V".into(),
                vowels: vec!["a".into(), "u".into(), "i".into()],
                active: true,
            }),
            Mutation::UpsertLexeme(Lexeme {
                id: lex_aki.clone(),
                citation_spelling: "aki".into(),
                underlying_ipa: Some("a k i".into()),
                pos: Some("noun".into()),
                retired: false,
                private_note: None,
            }),
            Mutation::UpsertLexeme(Lexeme {
                id: lex_neve.clone(),
                citation_spelling: "Neve".into(),
                underlying_ipa: None,
                pos: Some("proper_noun".into()),
                retired: false,
                private_note: None,
            }),
        ];
        for i in 0..99 {
            let lid = LexemeId::generate();
            mutations.push(Mutation::UpsertLexeme(Lexeme {
                id: lid.clone(),
                citation_spelling: format!("word{i:03}"),
                underlying_ipa: Some("a k a".into()),
                pos: Some("noun".into()),
                retired: false,
                private_note: None,
            }));
            mutations.push(Mutation::UpsertSense(Sense {
                id: SenseId::generate(),
                lexeme_id: lid,
                glosses: BTreeMap::from([("zh-CN".into(), format!("义项{i}"))]),
                register: None,
                semantic_note: None,
                retired: false,
            }));
        }
        for b in 0..40u32 {
            mutations.push(Mutation::UpsertBlock(DocumentBlock {
                id: BlockId::generate(),
                document_id: doc_id.clone(),
                position: b,
                kind: BlockKind::Paragraph,
                raw_text: format!("第 {} 段正文，包含 aki 与日常词例。", b + 1),
                lang_tag: "zh-CN".into(),
            }));
        }

        let rev1 = store
            .commit_operation(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: rev0,
                summary: "seed 101 lexemes and 40 blocks".into(),
                mutations,
            })
            .unwrap()
            .revision_id;

        // Add noisy working draft & exploratory candidate B that MUST NEVER leak into any edition folio!
        store
            .save_draft("rule_editor", "SECRET_DRAFT_MUST_NOT_APPEAR_IN_FOLIO")
            .unwrap();
        store
            .start_temp_candidate(
                "SECRET_CAND_B_LABEL",
                "k -> d / V _ V",
                vec!["a".into(), "u".into(), "i".into()],
                false,
            )
            .unwrap();

        // Publish 6 consecutive editions (`E1..E6`): sizes MUST stay constant (NOT 59x growth!).
        let mut sizes = Vec::new();
        let mut e1_json = String::new();
        for idx in 1..=6 {
            let ed = store
                .publish_edition(
                    EditionId::new(format!("ed_e{idx}")).unwrap(),
                    format!("E{idx}"),
                )
                .unwrap();
            let raw = &ed.snapshot_json;
            sizes.push(raw.len());
            assert!(
                !raw.contains("\"editions\""),
                "EditionFolioV1 must never embed nested editions"
            );
            assert!(
                !raw.contains("SECRET_DRAFT_MUST_NOT_APPEAR_IN_FOLIO"),
                "Working drafts must never leak into EditionFolioV1"
            );
            assert!(
                !raw.contains("SECRET_CAND_B_LABEL"),
                "Temp candidates must never leak into EditionFolioV1"
            );
            if idx == 1 {
                e1_json = raw.clone();
            }
        }
        assert_eq!(
            sizes[5], sizes[0],
            "E6 size ({}) must match E1 size ({}) with zero recursive growth",
            sizes[5], sizes[0]
        );

        // Verify E1 directly stores BOTH underlying IPA (`/a k i/`) and frozen formal IPA (`/a g i/`),
        // while `Neve` honestly records `MissingIpa` without fabricating pronunciation.
        let folio_e1: EditionFolioV1 = serde_json::from_str(&e1_json).unwrap();
        assert_eq!(folio_e1.folio_version, EDITION_FOLIO_V1_VERSION);
        assert_eq!(folio_e1.lexemes.len(), 101);
        assert_eq!(folio_e1.blocks.len(), 40);
        let aki_frozen = folio_e1
            .lexemes
            .iter()
            .find(|l| l.lexeme.id == lex_aki)
            .unwrap();
        assert_eq!(aki_frozen.lexeme.underlying_ipa.as_deref(), Some("a k i"));
        assert_eq!(aki_frozen.frozen_formal_ipa.as_deref(), Some("a g i"));
        assert_eq!(aki_frozen.formal_pron_status, FrozenPronStatus::Derived);
        let neve_frozen = folio_e1
            .lexemes
            .iter()
            .find(|l| l.lexeme.id == lex_neve)
            .unwrap();
        assert_eq!(neve_frozen.lexeme.underlying_ipa, None);
        assert_eq!(neve_frozen.frozen_formal_ipa, None);
        assert_eq!(neve_frozen.formal_pron_status, FrozenPronStatus::MissingIpa);

        // Change Formal A to `k -> d / V _ V` -> E1 MUST remain completely unaffected!
        let rev2 = store
            .commit_operation(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: rev1.clone(),
                summary: "change Formal A to k -> d".into(),
                mutations: vec![Mutation::UpsertStageRule(PersistedRuleConfig {
                    id: RuleId::new("rul_primary").unwrap(),
                    label: "Dentalize".into(),
                    rule_source: "k -> d / V _ V".into(),
                    vowels: vec!["a".into(), "u".into(), "i".into()],
                    active: true,
                })],
            })
            .unwrap()
            .revision_id;

        // Simulate a legacy pre-3B `ProjectSnapshot` edition row sitting in the same v3 database
        // and verify it remains byte-identical across open/snapshot/commit/publish/backup (`3B13`).
        let legacy_snap = store.snapshot().unwrap();
        let legacy_json = serde_json::to_string(&legacy_snap).unwrap();
        store.close().unwrap();

        {
            let raw_conn = rusqlite::Connection::open(&path).unwrap();
            raw_conn
                .execute(
                    "INSERT INTO published_editions (id, label, pinned_revision, snapshot_json)
                     VALUES (?1, ?2, ?3, ?4)",
                    rusqlite::params!["ed_legacy_v3", "Legacy Pre-3B", rev1.as_str(), legacy_json],
                )
                .unwrap();
        }

        let mut reopened = ProjectStore::open(&path).unwrap();
        // Verify schema user_version remained strictly v3!
        assert_eq!(
            crate::schema::probe_sqlite_user_version_readonly(&path).unwrap(),
            SUPPORTED_SCHEMA_VERSION
        );
        let e7 = reopened
            .publish_edition(EditionId::new("ed_e7").unwrap(), "E7 · Post-Change")
            .unwrap();
        let folio_e7: EditionFolioV1 = serde_json::from_str(&e7.snapshot_json).unwrap();
        let aki_e7 = folio_e7
            .lexemes
            .iter()
            .find(|l| l.lexeme.id == lex_aki)
            .unwrap();
        assert_eq!(aki_e7.frozen_formal_ipa.as_deref(), Some("a d i"));

        // Backup & reopen independently: both E1 (a g i), E7 (a d i), and Legacy Pre-3B stay intact!
        let backup_path = dir.join("backup_mixed.telysta");
        reopened.export_standalone_backup(&backup_path).unwrap();
        let _ = rev2;
        reopened.close().unwrap();

        let backup_store = ProjectStore::open(&backup_path).unwrap();
        let backup_snap = backup_store.snapshot().unwrap();
        let e1_in_backup = backup_snap
            .editions
            .iter()
            .find(|e| e.id.as_str() == "ed_e1")
            .unwrap();
        assert_eq!(e1_in_backup.snapshot_json, e1_json);
        let legacy_in_backup = backup_snap
            .editions
            .iter()
            .find(|e| e.id.as_str() == "ed_legacy_v3")
            .unwrap();
        assert_eq!(legacy_in_backup.snapshot_json, legacy_json);
        let parsed_legacy: ProjectSnapshot =
            serde_json::from_str(&legacy_in_backup.snapshot_json).unwrap();
        assert_eq!(parsed_legacy.lexemes.len(), 101);

        backup_store.close().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
