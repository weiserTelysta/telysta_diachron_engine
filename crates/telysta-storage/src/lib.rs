//! Cross-platform `.telysta` SQLite WAL storage engine (`F03–F06`).

pub mod lock;
pub mod schema;
pub mod store;

pub use schema::SUPPORTED_SCHEMA_VERSION;
pub use store::{CommitReceipt, CommitRequest, Mutation, ProjectSnapshot, ProjectStore};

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

    #[test]
    fn c19_unknown_newer_format_refuses_open() {
        let dir = temp_dir("c19");
        let path = dir.join("future.telysta");
        let store = ProjectStore::create(&path, "Future", "en").unwrap();
        store.close().unwrap();

        {
            let conn = rusqlite::Connection::open(&path).unwrap();
            conn.pragma_update(None, "user_version", 99u32).unwrap();
        }

        let err = ProjectStore::open(&path).err().expect("must reject v99");
        assert_eq!(err.code, DiagnosticCode::UnknownNewerFormat);
        assert_eq!(err.params.get("found").map(String::as_str), Some("99"));

        std::fs::remove_dir_all(&dir).unwrap();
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
}
