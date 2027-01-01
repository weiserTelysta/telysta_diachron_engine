use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use telysta_app::{AppSession, CandidateRuleOverride, CommitRequest, Mutation};
use telysta_core::choices::{CanonCheckStatus, FormAttribute};
use telysta_core::entity::{
    BlockKind, Document, DocumentBlock, Lexeme, Occurrence, PersistedCanonRule, Sense,
    WatchedPassage,
};
use telysta_core::id::{
    BlockId, ConstraintId, DocumentId, EditionId, EventId, LexemeId, OccurrenceId, OperationId,
    RuleId, SenseId, WatchId,
};
use telysta_core::sound_change::SoundChangeRule;

fn temp_db(tag: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!(
        "telysta_authoring_{tag}_{}_{}.telysta",
        std::process::id(),
        LexemeId::generate().as_str()
    ));
    p
}

#[test]
fn in_place_lexeme_and_sense_edit_preserves_ids_e1_and_supports_undo() {
    let db = temp_db("inplace");
    let mut session = AppSession::default();
    let snap0 = session
        .create_project(&db, "AuthorLoop", "zh-CN")
        .expect("create");

    let doc_id = DocumentId::new("doc_1").unwrap();
    let blk_id = BlockId::new("blk_1").unwrap();
    let lex_id = LexemeId::new("lex_aki").unwrap();
    let sns_id = SenseId::new("sns_aki").unwrap();
    let occ_id = OccurrenceId::new("occ_aki").unwrap();

    let mut glosses = BTreeMap::new();
    glosses.insert("zh-CN".to_string(), "岬角".to_string());
    glosses.insert("en".to_string(), "headland".to_string());
    glosses.insert("fr".to_string(), "cap".to_string());

    let r1 = session
        .commit(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: snap0.current_revision,
            summary: "seed word & occurrence".into(),
            mutations: vec![
                Mutation::UpsertDocument(Document {
                    id: doc_id.clone(),
                    titles: BTreeMap::new(),
                    default_lang: "zh-CN".into(),
                }),
                Mutation::UpsertBlock(DocumentBlock {
                    id: blk_id.clone(),
                    document_id: doc_id,
                    position: 0,
                    kind: BlockKind::Paragraph,
                    raw_text: "海边的 aki".into(),
                    lang_tag: "zh-CN".into(),
                }),
                Mutation::UpsertLexeme(Lexeme {
                    id: lex_id.clone(),
                    citation_spelling: "aki".into(),
                    underlying_ipa: Some("a k i".into()),
                    pos: Some("noun".into()),
                    retired: false,
                    private_note: None,
                }),
                Mutation::UpsertSense(Sense {
                    id: sns_id.clone(),
                    lexeme_id: lex_id.clone(),
                    glosses,
                    register: Some("archaic".into()),
                    semantic_note: None,
                    retired: false,
                }),
                Mutation::UpsertOccurrence(Occurrence {
                    id: occ_id.clone(),
                    block_id: blk_id,
                    surface: "aki".into(),
                    char_start: Some(4),
                    char_end: Some(7),
                    spelling_confirmed: true,
                    lexeme_id: Some(lex_id.clone()),
                    sense_id: Some(sns_id.clone()),
                    referent_id: None,
                    needs_review: false,
                }),
            ],
        })
        .expect("seed");

    let e1 = session
        .publish_edition(EditionId::new("ed_e1").unwrap(), "E1")
        .expect("publish e1");

    // In-place edit lexeme (changes spelling, IPA, POS, private note) while preserving LexemeId!
    let r2 = session
        .commit(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: r1.revision_id.clone(),
            summary: "edit lexeme in place".into(),
            mutations: vec![Mutation::UpsertLexeme(Lexeme {
                id: lex_id.clone(),
                citation_spelling: "akī".into(),
                underlying_ipa: Some("a k iː".into()),
                pos: Some("verb".into()),
                retired: false,
                private_note: Some("private plot detail".into()),
            })],
        })
        .expect("edit lexeme");

    let snap_edited = session.snapshot().expect("snap edited");
    assert_eq!(snap_edited.lexemes.len(), 1);
    assert_eq!(snap_edited.lexemes[0].id, lex_id);
    assert_eq!(snap_edited.lexemes[0].citation_spelling, "akī");
    assert_eq!(snap_edited.lexemes[0].pos.as_deref(), Some("verb"));
    // Text occurrence surface & binding remain intact and NOT silently rewritten!
    assert_eq!(snap_edited.occurrences[0].surface, "aki");
    assert_eq!(snap_edited.occurrences[0].lexeme_id.as_ref(), Some(&lex_id));
    // Frozen E1 stays byte-identical!
    assert_eq!(snap_edited.editions[0].snapshot_json, e1.snapshot_json);

    // Create WatchedPassage + Pronunciation Canon on the occurrence
    let wat_id = WatchId::new("wat_aki").unwrap();
    let cst_id = ConstraintId::new("cst_aki_pron").unwrap();
    let _r3 = session
        .commit(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: r2.revision_id.clone(),
            summary: "add watch & canon".into(),
            mutations: vec![
                Mutation::UpsertWatchedPassage(WatchedPassage {
                    id: wat_id.clone(),
                    occurrence_id: occ_id.clone(),
                    label: "海边 aki 读音".into(),
                    watch_spelling: false,
                    watch_pronunciation: true,
                    watch_referent: false,
                    baseline_spelling: "aki".into(),
                    baseline_pronunciation: Some("a k iː".into()),
                    baseline_referent_id: None,
                }),
                Mutation::UpsertCanonRule(PersistedCanonRule {
                    id: cst_id.clone(),
                    occurrence_id: occ_id.clone(),
                    attribute: FormAttribute::Pronunciation,
                    expected_text: "a k iː".into(),
                }),
            ],
        })
        .expect("add watch and canon");

    let eval_report = session
        .evaluate_project_evolution(Some(&CandidateRuleOverride {
            rule_source: "k -> g / V _ V".into(),
            vowels: vec!["a".into(), "iː".into()],
            paused: false,
        }))
        .expect("eval evolution");
    assert_eq!(eval_report.watched_alert_count, 1);
    assert_eq!(eval_report.canon_deviation_count, 1);
    assert_eq!(
        eval_report.canon_checks[0].status,
        CanonCheckStatus::Deviation
    );

    // Undo watch & canon, then undo lexeme edit -> restores `aki` / `noun` cleanly while E1 remains pinned!
    session.undo().expect("undo watch/canon");
    session.undo().expect("undo lexeme edit");
    let snap_undone = session.snapshot().expect("snap undone");
    assert_eq!(snap_undone.lexemes[0].citation_spelling, "aki");
    assert_eq!(snap_undone.lexemes[0].pos.as_deref(), Some("noun"));
    assert!(snap_undone.watched_passages.is_empty());
    assert!(snap_undone.canon_rules.is_empty());
    assert_eq!(snap_undone.editions[0].snapshot_json, e1.snapshot_json);

    let _ = session.close_project();
    let _ = std::fs::remove_file(&db);
}

#[test]
fn all_10_curated_diachronic_presets_parse_and_produce_expected_shifts() {
    let vowels: BTreeSet<String> = ["a", "e", "i", "o", "u"]
        .into_iter()
        .map(String::from)
        .collect();

    let cases: &[(&str, &[&str], &[&str])] = &[
        ("p -> b / V _ V", &["a", "p", "a"], &["a", "b", "a"]),
        ("k -> t͡ʃ / * _ i", &["a", "k", "i"], &["a", "t͡ʃ", "i"]),
        ("b -> v / V _ V", &["a", "b", "a"], &["a", "v", "a"]),
        ("d -> t / * _ #", &["p", "a", "d"], &["p", "a", "t"]),
        ("p -> 0 / * _ #", &["a", "p"], &["a"]),
        ("i -> 0 / * _ #", &["a", "t", "i"], &["a", "t"]),
        (
            "a i -> eː / * _ *",
            &["k", "a", "i", "n"],
            &["k", "eː", "n"],
        ),
        ("0 -> j / a _ i", &["a", "i"], &["a", "j", "i"]),
        (
            "n -> m / * _ p",
            &["a", "n", "p", "a"],
            &["a", "m", "p", "a"],
        ),
        ("a -> a a / * _ #", &["p", "a"], &["p", "a", "a"]),
    ];

    for (idx, (dsl, input, expected)) in cases.iter().enumerate() {
        let rule = SoundChangeRule::parse_minimal(
            RuleId::new(format!("rul_preset_{idx}")).unwrap(),
            EventId::new(format!("evt_preset_{idx}")).unwrap(),
            dsl,
            &vowels,
        )
        .unwrap_or_else(|e| panic!("preset `{dsl}` failed to parse: {e:?}"));
        let in_vec: Vec<String> = input.iter().map(|s| (*s).to_string()).collect();
        let exp_vec: Vec<String> = expected.iter().map(|s| (*s).to_string()).collect();
        let res = rule.apply_bounded(&in_vec, 256).expect("apply bounded");
        assert_eq!(res.output, exp_vec, "preset `{dsl}` mismatch");
    }
}
