//! `3BR03` (`R03`, `C08`, `C12`, `C16`, `C17`) regression tests:
//! - Receipt-based reconciliation for New Block (`receipt_reconcile_new_block`)
//! - Receipt-based reconciliation for New Lexeme + Sense (`receipt_reconcile_lexeme`)

mod common;

use common::{build_s0_fixture, temp_dir};
use rusqlite::Connection;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use telysta_app::{AppSession, CommitRequest, Mutation, OperationReceiptStatus};
use telysta_core::diagnostic::DiagnosticCode;
use telysta_core::entity::{BlockKind, DocumentBlock, Lexeme, Occurrence, Sense};
use telysta_core::id::{BlockId, LexemeId, OccurrenceId, OperationId, RevisionId, SenseId};

fn count_revisions_and_receipts(path: &std::path::Path) -> (i64, i64) {
    let conn = Connection::open(path).unwrap();
    let revs: i64 = conn
        .query_row("SELECT COUNT(1) FROM revisions", [], |r| r.get(0))
        .unwrap();
    let receipts: i64 = conn
        .query_row("SELECT COUNT(1) FROM operation_receipts", [], |r| r.get(0))
        .unwrap();
    (revs, receipts)
}

#[test]
fn receipt_reconcile_new_block() {
    let dir = temp_dir("3br03_new_block");
    let path = dir.join("s0_block.telysta");
    let mut session = AppSession::default();
    let s0 = build_s0_fixture(&mut session, &path, false);

    let snap0 = session.snapshot().unwrap();
    assert_eq!(snap0.blocks.len(), 40);
    let rev0 = snap0.current_revision.clone();
    let doc_id = s0.doc_id.clone();

    // Build frozen CommitRequest for block #41 with 1 occurrence.
    let op1 = OperationId::generate();
    let blk1 = BlockId::generate();
    let occ1 = OccurrenceId::generate();
    let req1 = CommitRequest {
        operation_id: op1.clone(),
        expected_revision: rev0.clone(),
        summary: "add block 41".into(),
        mutations: vec![
            Mutation::UpsertBlock(DocumentBlock {
                id: blk1.clone(),
                document_id: doc_id.clone(),
                position: 40,
                kind: BlockKind::Paragraph,
                raw_text: "第 41 段：海岸雾起，aki 隐没。".into(),
                lang_tag: "zh-CN".into(),
            }),
            Mutation::UpsertOccurrence(Occurrence {
                id: occ1.clone(),
                block_id: blk1.clone(),
                surface: "aki".into(),
                char_start: Some(11),
                char_end: Some(14),
                spelling_confirmed: true,
                lexeme_id: Some(s0.lex_aki.clone()),
                sense_id: Some(s0.sense_aki.clone()),
                referent_id: None,
                needs_review: false,
            }),
        ],
    };

    // Before commit (W1 / pre-write failure): receipt lookup MUST report NotFound (zero writes).
    assert_eq!(
        session.check_commit_receipt(&req1).unwrap(),
        OperationReceiptStatus::NotFound
    );
    assert_eq!(session.snapshot().unwrap().blocks.len(), 40);

    // W2: Commit succeeds on disk (40 -> 41), client simulates dropped receipt.
    let first = session.commit(req1.clone()).unwrap();
    assert!(!first.replayed);
    assert_eq!(session.snapshot().unwrap().blocks.len(), 41);
    let (revs_after_41, receipts_after_41) = count_revisions_and_receipts(&path);

    // Reconciling via `check_commit_receipt` returns CommittedMatched with exact revisionId (still 41!).
    assert_eq!(
        session.check_commit_receipt(&req1).unwrap(),
        OperationReceiptStatus::CommittedMatched {
            revision_id: first.revision_id.clone(),
        }
    );
    assert_eq!(session.snapshot().unwrap().blocks.len(), 41);

    // Retrying exact frozen request replays cleanly (40 -> 41 -> 41, zero extra revision or occurrence!).
    let replayed = session.commit(req1.clone()).unwrap();
    assert!(replayed.replayed);
    assert_eq!(replayed.revision_id, first.revision_id);
    let snap41 = session.snapshot().unwrap();
    assert_eq!(snap41.blocks.len(), 41);
    assert_eq!(
        snap41
            .occurrences
            .iter()
            .filter(|o| o.block_id == blk1)
            .count(),
        1
    );
    assert_eq!(
        count_revisions_and_receipts(&path),
        (revs_after_41, receipts_after_41)
    );

    // Same operation_id with tampered payload MUST report CommittedPayloadMismatch!
    let mut tampered = req1.clone();
    tampered.expected_revision = first.revision_id.clone();
    assert_eq!(
        session.check_commit_receipt(&tampered).unwrap(),
        OperationReceiptStatus::CommittedPayloadMismatch {
            revision_id: first.revision_id.clone(),
        }
    );
    assert_eq!(
        session.commit(tampered).unwrap_err().code,
        DiagnosticCode::IdempotentKeyPayloadMismatch
    );

    // Intentional brand-new identical text after resolution uses a fresh opId & blockId -> 42!
    let req2 = CommitRequest {
        operation_id: OperationId::generate(),
        expected_revision: first.revision_id,
        summary: "add intentional duplicate text block 42".into(),
        mutations: vec![Mutation::UpsertBlock(DocumentBlock {
            id: BlockId::generate(),
            document_id: doc_id,
            position: 41,
            kind: BlockKind::Paragraph,
            raw_text: "第 41 段：海岸雾起，aki 隐没。".into(),
            lang_tag: "zh-CN".into(),
        })],
    };
    let second = session.commit(req2).unwrap();
    assert!(!second.replayed);
    assert_eq!(session.snapshot().unwrap().blocks.len(), 42);

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn receipt_reconcile_lexeme() {
    let dir = temp_dir("3br03_new_lexeme");
    let path = dir.join("s0_lexeme.telysta");
    let mut session = AppSession::default();
    build_s0_fixture(&mut session, &path, true);

    let snap0 = session.snapshot().unwrap();
    assert_eq!(snap0.lexemes.len(), 42);
    let senses0 = snap0.senses.len();
    let rev0 = snap0.current_revision.clone();

    let op1 = OperationId::generate();
    let lex1 = LexemeId::generate();
    let sns1 = SenseId::generate();
    let mut glosses = BTreeMap::new();
    glosses.insert("zh-CN".into(), "星辉".into());
    glosses.insert("en".into(), "starlight".into());

    let req1 = CommitRequest {
        operation_id: op1.clone(),
        expected_revision: rev0.clone(),
        summary: "add lexeme lam".into(),
        mutations: vec![
            Mutation::UpsertLexeme(Lexeme {
                id: lex1.clone(),
                citation_spelling: "lam".into(),
                underlying_ipa: Some("l a m".into()),
                pos: Some("noun".into()),
                retired: false,
                private_note: None,
            }),
            Mutation::UpsertSense(Sense {
                id: sns1.clone(),
                lexeme_id: lex1.clone(),
                glosses: glosses.clone(),
                register: None,
                semantic_note: None,
                retired: false,
            }),
        ],
    };

    // Pre-write check returns NotFound.
    assert_eq!(
        session.check_commit_receipt(&req1).unwrap(),
        OperationReceiptStatus::NotFound
    );

    // W2: Commit succeeds (42 -> 43), receipt dropped.
    let first = session.commit(req1.clone()).unwrap();
    assert!(!first.replayed);
    let (revs_43, receipts_43) = count_revisions_and_receipts(&path);

    // Reconcile matches exact revisionId; retry replays without adding lexeme or sense (43 -> 43).
    assert_eq!(
        session.check_commit_receipt(&req1).unwrap(),
        OperationReceiptStatus::CommittedMatched {
            revision_id: first.revision_id.clone(),
        }
    );
    let replayed = session.commit(req1.clone()).unwrap();
    assert!(replayed.replayed);
    assert_eq!(replayed.revision_id, first.revision_id);

    let snap43 = session.snapshot().unwrap();
    assert_eq!(snap43.lexemes.len(), 43);
    assert_eq!(snap43.senses.len(), senses0 + 1);
    assert_eq!(count_revisions_and_receipts(&path), (revs_43, receipts_43));

    // Legacy v1 mutations-only commit receipt compatibility check!
    let legacy_op = OperationId::generate();
    let legacy_rev = RevisionId::generate();
    let legacy_req = CommitRequest {
        operation_id: legacy_op.clone(),
        expected_revision: rev0,
        summary: "legacy v1 commit".into(),
        mutations: vec![Mutation::UpsertLexeme(Lexeme {
            id: LexemeId::generate(),
            citation_spelling: "old".into(),
            underlying_ipa: None,
            pos: None,
            retired: false,
            private_note: None,
        })],
    };
    let legacy_v1_digest = format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&legacy_req.mutations).unwrap())
    );
    session.close_project().unwrap();
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute(
            "INSERT INTO operation_receipts (operation_id, input_digest, resulting_revision) VALUES (?1, ?2, ?3)",
            rusqlite::params![legacy_op.as_str(), legacy_v1_digest, legacy_rev.as_str()],
        )
        .unwrap();
    }
    session.open_project(&path).unwrap();
    assert_eq!(
        session.check_commit_receipt(&legacy_req).unwrap(),
        OperationReceiptStatus::CommittedMatched {
            revision_id: legacy_rev,
        }
    );

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}
