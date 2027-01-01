//! Shared synthetic test fixtures (`S0`–`S3`) and Unicode scalar slice assertions (`3BR00`).
//!
//! Strictly test-only (`tests/common/mod.rs`); never compiled into production binaries.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use telysta_app::{AppSession, CommitRequest, Mutation};
use telysta_core::choices::FormAttribute;
use telysta_core::entity::{
    BlockKind, Document, DocumentBlock, Lexeme, Occurrence, PersistedCanonRule,
    PersistedRuleConfig, Sense, WatchedPassage,
};
use telysta_core::id::{
    BlockId, ConstraintId, DocumentId, EditionId, LexemeId, OccurrenceId, OperationId, RuleId,
    SenseId, WatchId,
};
use telysta_storage::schema::SUPPORTED_SCHEMA_VERSION;

pub const BLOCK_40_TEXT: &str = "第 40 段：先提 aki，再望远处 aki。";
pub const BLOCK_40_FIRST_SPAN: (u32, u32) = (10, 13);
pub const BLOCK_40_SECOND_SPAN: (u32, u32) = (19, 22);

pub fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "telysta_3br_{tag}_{}",
        OperationId::generate().as_str()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Slice a string strictly by Unicode scalar offsets `[start, end)`.
pub fn slice_unicode_scalar(raw_text: &str, start: u32, end: u32) -> String {
    raw_text
        .chars()
        .skip(start as usize)
        .take((end - start) as usize)
        .collect()
}

pub struct S0Fixture {
    pub path: PathBuf,
    pub doc_id: DocumentId,
    pub blk_40: BlockId,
    pub lex_aki: LexemeId,
    pub lex_neve: LexemeId,
    pub sense_aki: SenseId,
    pub occ_40_first: OccurrenceId,
    pub occ_40_second: OccurrenceId,
    pub watch_id: WatchId,
    pub e1_id: EditionId,
}

/// Construct synthetic fixture `S0` (40 blocks, two `aki` occurrences in Block 40 with exact
/// Unicode scalar spans `[10, 13)` and `[19, 22)`, E1 frozen at Formal A `/a g i/`, plus
/// optional 40 seeded words via deterministic seed `2468` yielding 42 lexemes total).
pub fn build_s0_fixture(
    session: &mut AppSession,
    path: &Path,
    with_extra_40_seeded: bool,
) -> S0Fixture {
    assert_eq!(
        SUPPORTED_SCHEMA_VERSION, 3,
        "Phase 3B repair MUST keep production SQLite on v3"
    );
    let initial = session
        .create_project(path, "复验甲统一合成档", "zh-CN")
        .unwrap();

    let doc_id = DocumentId::generate();
    let lex_aki = LexemeId::generate();
    let lex_neve = LexemeId::generate();
    let sense_aki = SenseId::generate();
    let occ_40_first = OccurrenceId::generate();
    let occ_40_second = OccurrenceId::generate();
    let blk_40 = BlockId::generate();
    let watch_id = WatchId::generate();
    let e1_id = EditionId::new("ed_e1_gate_a").unwrap();

    assert_eq!(
        slice_unicode_scalar(BLOCK_40_TEXT, BLOCK_40_FIRST_SPAN.0, BLOCK_40_FIRST_SPAN.1),
        "aki"
    );
    assert_eq!(
        slice_unicode_scalar(
            BLOCK_40_TEXT,
            BLOCK_40_SECOND_SPAN.0,
            BLOCK_40_SECOND_SPAN.1
        ),
        "aki"
    );

    let mut mutations = vec![
        Mutation::UpsertDocument(Document {
            id: doc_id.clone(),
            titles: BTreeMap::from([
                ("zh-CN".into(), "四十段长文夹具".into()),
                ("en".into(), "40-Block Gate A Fixture".into()),
            ]),
            default_lang: "zh-CN".into(),
        }),
        Mutation::UpsertStageRule(PersistedRuleConfig {
            id: RuleId::new("rul_primary").unwrap(),
            label: "Formal A Voicing".into(),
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
        Mutation::UpsertSense(Sense {
            id: sense_aki.clone(),
            lexeme_id: lex_aki.clone(),
            glosses: BTreeMap::from([
                ("zh-CN".into(), "岬角".into()),
                ("en".into(), "headland".into()),
            ]),
            register: Some("archaic".into()),
            semantic_note: None,
            retired: false,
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

    for idx in 0..39u32 {
        mutations.push(Mutation::UpsertBlock(DocumentBlock {
            id: BlockId::generate(),
            document_id: doc_id.clone(),
            position: idx,
            kind: BlockKind::Paragraph,
            raw_text: format!("第 {} 段背景记述：海雾尚未散去。", idx + 1),
            lang_tag: "zh-CN".into(),
        }));
    }

    mutations.push(Mutation::UpsertBlock(DocumentBlock {
        id: blk_40.clone(),
        document_id: doc_id.clone(),
        position: 39,
        kind: BlockKind::Paragraph,
        raw_text: BLOCK_40_TEXT.into(),
        lang_tag: "zh-CN".into(),
    }));
    mutations.push(Mutation::UpsertOccurrence(Occurrence {
        id: occ_40_first.clone(),
        block_id: blk_40.clone(),
        surface: "aki".into(),
        char_start: Some(BLOCK_40_FIRST_SPAN.0),
        char_end: Some(BLOCK_40_FIRST_SPAN.1),
        spelling_confirmed: true,
        lexeme_id: Some(lex_aki.clone()),
        sense_id: Some(sense_aki.clone()),
        referent_id: None,
        needs_review: false,
    }));
    mutations.push(Mutation::UpsertOccurrence(Occurrence {
        id: occ_40_second.clone(),
        block_id: blk_40.clone(),
        surface: "aki".into(),
        char_start: Some(BLOCK_40_SECOND_SPAN.0),
        char_end: Some(BLOCK_40_SECOND_SPAN.1),
        spelling_confirmed: true,
        lexeme_id: Some(lex_aki.clone()),
        sense_id: Some(sense_aki.clone()),
        referent_id: None,
        needs_review: false,
    }));
    mutations.push(Mutation::UpsertWatchedPassage(WatchedPassage {
        id: watch_id.clone(),
        occurrence_id: occ_40_second.clone(),
        label: "第40段第2处 aki 读音".into(),
        watch_spelling: false,
        watch_pronunciation: true,
        watch_referent: false,
        baseline_spelling: "aki".into(),
        baseline_pronunciation: Some("a g i".into()),
        baseline_referent_id: None,
    }));

    session
        .commit(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: initial.current_revision,
            summary: "seed unified S0 40-block fixture".into(),
            mutations,
        })
        .unwrap();

    session
        .publish_edition(e1_id.clone(), "E1 · 初始正式卷")
        .unwrap();

    if with_extra_40_seeded {
        let seeded = session.auto_seed_core_lexicon(2468, 40, 1, 2).unwrap();
        assert_eq!(seeded.lexemes.len(), 42);
        let missing = seeded
            .lexemes
            .iter()
            .filter(|l| l.underlying_ipa.is_none())
            .count();
        assert_eq!(missing, 1);
    }

    S0Fixture {
        path: path.to_path_buf(),
        doc_id,
        blk_40,
        lex_aki,
        lex_neve,
        sense_aki,
        occ_40_first,
        occ_40_second,
        watch_id,
        e1_id,
    }
}

/// Extend `S0` into `S1` by appending a tail rule `rul_z: d -> t / V _ V`.
pub fn append_s1_tail_rule(session: &mut AppSession) {
    let snap = session.snapshot().unwrap();
    session
        .commit(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: snap.current_revision,
            summary: "append S1 tail rule rul_z".into(),
            mutations: vec![Mutation::UpsertStageRule(PersistedRuleConfig {
                id: RuleId::new("rul_z").unwrap(),
                label: "Tail Devoicing".into(),
                rule_source: "d -> t / V _ V".into(),
                vowels: vec!["a".into(), "u".into(), "i".into()],
                active: true,
            })],
        })
        .unwrap();
}

/// Add a pronunciation or spelling Canon constraint to an existing occurrence (`S3`).
pub fn add_canon_constraint(
    session: &mut AppSession,
    occurrence_id: OccurrenceId,
    attribute: FormAttribute,
    expected_text: &str,
) -> ConstraintId {
    let snap = session.snapshot().unwrap();
    let cid = ConstraintId::generate();
    session
        .commit(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: snap.current_revision,
            summary: "add canon constraint".into(),
            mutations: vec![Mutation::UpsertCanonRule(PersistedCanonRule {
                id: cid.clone(),
                occurrence_id,
                attribute,
                expected_text: expected_text.into(),
            })],
        })
        .unwrap();
    cid
}

/// Build an isolated `S3` budget-overflow project containing a 129-`a` lexeme plus a simple paragraph.
pub fn build_s3_budget_fixture(session: &mut AppSession, path: &Path) -> (BlockId, LexemeId) {
    let initial = session
        .create_project(path, "S3 预算与改稿夹具", "zh-CN")
        .unwrap();
    let doc_id = DocumentId::generate();
    let blk_id = BlockId::generate();
    let lex_id = LexemeId::generate();
    session
        .commit(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: initial.current_revision,
            summary: "seed S3 budget and edit fixture".into(),
            mutations: vec![
                Mutation::UpsertDocument(Document {
                    id: doc_id.clone(),
                    titles: BTreeMap::from([("zh-CN".into(), "预算测试".into())]),
                    default_lang: "zh-CN".into(),
                }),
                Mutation::UpsertBlock(DocumentBlock {
                    id: blk_id.clone(),
                    document_id: doc_id,
                    position: 0,
                    kind: BlockKind::Paragraph,
                    raw_text: "before".into(),
                    lang_tag: "zh-CN".into(),
                }),
                Mutation::UpsertLexeme(Lexeme {
                    id: lex_id.clone(),
                    citation_spelling: "a129".into(),
                    underlying_ipa: Some(vec!["a"; 129].join(" ")),
                    pos: Some("noun".into()),
                    retired: false,
                    private_note: None,
                }),
            ],
        })
        .unwrap();
    (blk_id, lex_id)
}
