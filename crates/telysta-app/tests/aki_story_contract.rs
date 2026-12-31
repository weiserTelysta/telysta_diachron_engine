//! Non-`Apa` end-to-end story fixture codified from the Studio Review Appendix (`Step 1` / `A08`):
//!
//! Story prose: "薄雾漫过 aki，最后一艘 aji 正在靠岸。"
//! - `aki`  (ancient word, `/a k i/`, "岬角 / headland") -> undergoes intervocalic voicing `k -> g / V _ V` => `/a g i/`
//! - `aji`  (existing word, `/a d͡ʒ i/`, "渡船 / ferry") -> unaffected by voicing => `/a d͡ʒ i/`
//! - `Aki`  (late-borrowed person name, `/a k i/`, anchored AFTER voicing) -> retains `/a k i/`
//! - `Neve` (port name, spelling-only confirmed, NO pronunciation) -> NEVER fabricates pronunciation
//! - Published Edition `E1` remains immutable regardless of later Formal A edits or Candidate B experiments.

use std::collections::{BTreeMap, BTreeSet};
use telysta_app::{AppSession, CommitRequest, Mutation};
use telysta_core::choices::{
    check_canon_constraints, evaluate_entry_in_stage, AuthorChoices, CanonCheckStatus,
    CanonConstraint, FormValue,
};
use telysta_core::entity::{
    BlockKind, Document, DocumentBlock, Lexeme, Occurrence, PersistedRuleConfig, Referent,
    ReferentKind, Sense, WatchedPassage,
};
use telysta_core::history::{FormationAnchor, HistoricalStage};
use telysta_core::id::{
    BlockId, ConstraintId, DocumentId, EditionId, EventId, LectId, LexemeId, OccurrenceId,
    OperationId, ReferentId, RuleId, SenseId, StageId, WatchId,
};
use telysta_core::sound_change::SoundChangeRule;
use telysta_core::variant::VariantRuleSet;

fn unique_test_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "telysta_aki_{tag}_{}",
        OperationId::generate().as_str()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn step1_aki_story_core_historical_and_canon_expectations() {
    let lect = LectId::new("lct_harbor").unwrap();
    let stage_id = StageId::new("stg_harbor_modern").unwrap();
    let evt_voice = EventId::new("evt_k_voicing").unwrap();
    let rule_voice = RuleId::new("rul_k_voicing").unwrap();

    let vowels: BTreeSet<String> = ["a", "e", "i", "o", "u"]
        .into_iter()
        .map(str::to_string)
        .collect();
    let voicing =
        SoundChangeRule::parse_minimal(rule_voice, evt_voice.clone(), "k -> g / V _ V", &vowels)
            .expect("valid voicing rule");

    let mut stage = HistoricalStage::new(stage_id, lect, "Harbor Modern");
    stage.push_event(evt_voice.clone());

    let formal_a = VariantRuleSet {
        rules: vec![voicing],
        paused_events: BTreeSet::new(),
    };
    let choices = AuthorChoices::default();

    let seg = |items: &[&str]| -> Vec<String> { items.iter().map(|s| (*s).to_string()).collect() };

    // 1. Ancient `aki` formed BEFORE voicing -> predicts `/a g i/`
    let lex_aki = LexemeId::new("lex_aki_headland").unwrap();
    let eval_aki = evaluate_entry_in_stage(
        &lex_aki,
        "aki",
        Some(&seg(&["a", "k", "i"])),
        &FormationAnchor::Before(evt_voice.clone()),
        &stage,
        &formal_a,
        &choices,
    )
    .unwrap();
    assert_eq!(
        eval_aki.predicted_pronunciation,
        Some(seg(&["a", "g", "i"]))
    );

    // 2. Existing `aji` (`/a d͡ʒ i/`) -> stays `/a d͡ʒ i/`
    let lex_aji = LexemeId::new("lex_aji_ferry").unwrap();
    let eval_aji = evaluate_entry_in_stage(
        &lex_aji,
        "aji",
        Some(&seg(&["a", "d\u{0361}ʒ", "i"])),
        &FormationAnchor::Before(evt_voice.clone()),
        &stage,
        &formal_a,
        &choices,
    )
    .unwrap();
    assert_eq!(
        eval_aji.predicted_pronunciation,
        Some(seg(&["a", "d\u{0361}ʒ", "i"]))
    );

    // 3. Late-borrowed person name `Aki` anchored AFTER voicing -> stays `/a k i/`
    let lex_aki_person = LexemeId::new("lex_aki_person").unwrap();
    let eval_aki_person = evaluate_entry_in_stage(
        &lex_aki_person,
        "Aki",
        Some(&seg(&["a", "k", "i"])),
        &FormationAnchor::After(evt_voice.clone()),
        &stage,
        &formal_a,
        &choices,
    )
    .unwrap();
    assert_eq!(
        eval_aki_person.predicted_pronunciation,
        Some(seg(&["a", "k", "i"]))
    );

    // 4. Undecided port name `Neve` (spelling-only, missing pronunciation) -> stays None, never fabricated
    let lex_neve = LexemeId::new("lex_neve_port").unwrap();
    let eval_neve = evaluate_entry_in_stage(
        &lex_neve,
        "Neve",
        None,
        &FormationAnchor::Before(evt_voice),
        &stage,
        &formal_a,
        &choices,
    )
    .unwrap();
    assert_eq!(eval_neve.predicted_pronunciation, None);
    let neve_constraints = vec![CanonConstraint {
        id: ConstraintId::new("cst_neve_spelling").unwrap(),
        target_label: "Neve".into(),
        expected: FormValue::Spelling("Neve".into()),
    }];
    let neve_check = check_canon_constraints(&neve_constraints, Some("Neve"), None);
    assert_eq!(neve_check[0].status, CanonCheckStatus::Pass);
}

#[test]
fn step1_aki_story_session_persists_e1_and_watches_aki_independently() {
    let dir = unique_test_dir("session");
    let path = dir.join("harbor.telysta");
    let mut session = AppSession::default();
    let initial = session
        .create_project(&path, "雾津港记（aki 验收档）", "zh-CN")
        .unwrap();

    let doc_id = DocumentId::generate();
    let blk_story = BlockId::generate();
    let blk_gaz = BlockId::generate();
    let lex_aki = LexemeId::generate();
    let lex_aji = LexemeId::generate();
    let lex_aki_person = LexemeId::generate();
    let ref_aki_person = ReferentId::generate();
    let ref_neve = ReferentId::generate();
    let occ_aki = OccurrenceId::generate();
    let occ_aji = OccurrenceId::generate();
    let occ_neve = OccurrenceId::generate();

    let story = "薄雾漫过 aki，最后一艘 aji 正在靠岸。";
    let gaz = "Neve — 雾津外港（拼写已定，读音待考）";

    let mut gloss_aki = BTreeMap::new();
    gloss_aki.insert("zh-CN".into(), "岬角".into());
    gloss_aki.insert("en".into(), "headland".into());

    let mut gloss_aji = BTreeMap::new();
    gloss_aji.insert("zh-CN".into(), "渡船".into());
    gloss_aji.insert("en".into(), "ferry".into());

    let mut gloss_aki_person = BTreeMap::new();
    gloss_aki_person.insert("zh-CN".into(), "阿基（晚借人名）".into());
    gloss_aki_person.insert("en".into(), "Aki (late-borrowed name)".into());

    let mut ref_person_labels = BTreeMap::new();
    ref_person_labels.insert("zh-CN".into(), "阿基（船长）".into());

    let mut ref_neve_labels = BTreeMap::new();
    ref_neve_labels.insert("zh-CN".into(), "内维港".into());

    let mut doc_titles = BTreeMap::new();
    doc_titles.insert("zh-CN".into(), "第一卷 · 雾津港".into());

    session
        .commit(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: initial.current_revision,
            summary: "seed aki/aji/Aki/Neve story fixture".into(),
            mutations: vec![
                Mutation::UpsertDocument(Document {
                    id: doc_id.clone(),
                    titles: doc_titles,
                    default_lang: "zh-CN".into(),
                }),
                Mutation::UpsertBlock(DocumentBlock {
                    id: blk_story.clone(),
                    document_id: doc_id.clone(),
                    position: 0,
                    kind: BlockKind::Paragraph,
                    raw_text: story.into(),
                    lang_tag: "zh-CN".into(),
                }),
                Mutation::UpsertBlock(DocumentBlock {
                    id: blk_gaz.clone(),
                    document_id: doc_id,
                    position: 1,
                    kind: BlockKind::GazetteerRow,
                    raw_text: gaz.into(),
                    lang_tag: "zh-CN".into(),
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
                    id: SenseId::generate(),
                    lexeme_id: lex_aki.clone(),
                    glosses: gloss_aki,
                    register: Some("archaic".into()),
                    semantic_note: None,
                    retired: false,
                }),
                Mutation::UpsertLexeme(Lexeme {
                    id: lex_aji.clone(),
                    citation_spelling: "aji".into(),
                    underlying_ipa: Some("a d\u{0361}ʒ i".into()),
                    pos: Some("noun".into()),
                    retired: false,
                    private_note: None,
                }),
                Mutation::UpsertSense(Sense {
                    id: SenseId::generate(),
                    lexeme_id: lex_aji.clone(),
                    glosses: gloss_aji,
                    register: None,
                    semantic_note: None,
                    retired: false,
                }),
                Mutation::UpsertLexeme(Lexeme {
                    id: lex_aki_person.clone(),
                    citation_spelling: "Aki".into(),
                    underlying_ipa: Some("a k i".into()),
                    pos: Some("proper_noun".into()),
                    retired: false,
                    private_note: None,
                }),
                Mutation::UpsertSense(Sense {
                    id: SenseId::generate(),
                    lexeme_id: lex_aki_person,
                    glosses: gloss_aki_person,
                    register: Some("loan".into()),
                    semantic_note: None,
                    retired: false,
                }),
                Mutation::UpsertReferent(Referent {
                    id: ref_aki_person,
                    kind: ReferentKind::Person,
                    labels: ref_person_labels,
                    private_note: None,
                }),
                Mutation::UpsertReferent(Referent {
                    id: ref_neve.clone(),
                    kind: ReferentKind::Place,
                    labels: ref_neve_labels,
                    private_note: None,
                }),
                Mutation::UpsertOccurrence(Occurrence {
                    id: occ_aki.clone(),
                    block_id: blk_story.clone(),
                    surface: "aki".into(),
                    char_start: Some(5),
                    char_end: Some(8),
                    spelling_confirmed: true,
                    lexeme_id: Some(lex_aki),
                    sense_id: None,
                    referent_id: None,
                    needs_review: false,
                }),
                Mutation::UpsertOccurrence(Occurrence {
                    id: occ_aji,
                    block_id: blk_story,
                    surface: "aji".into(),
                    char_start: Some(14),
                    char_end: Some(17),
                    spelling_confirmed: true,
                    lexeme_id: Some(lex_aji),
                    sense_id: None,
                    referent_id: None,
                    needs_review: false,
                }),
                Mutation::UpsertOccurrence(Occurrence {
                    id: occ_neve.clone(),
                    block_id: blk_gaz,
                    surface: "Neve".into(),
                    char_start: Some(0),
                    char_end: Some(4),
                    spelling_confirmed: true,
                    lexeme_id: None,
                    sense_id: None,
                    referent_id: Some(ref_neve),
                    needs_review: false,
                }),
                Mutation::UpsertStageRule(PersistedRuleConfig {
                    id: RuleId::new("rul_harbor_voice").unwrap(),
                    label: "Intervocalic velar voicing".into(),
                    rule_source: "k -> g / V _ V".into(),
                    vowels: vec!["a".into(), "e".into(), "i".into(), "o".into(), "u".into()],
                    active: true,
                }),
                Mutation::UpsertWatchedPassage(WatchedPassage {
                    id: WatchId::generate(),
                    occurrence_id: occ_aki,
                    label: "岬角 aki 读音".into(),
                    watch_spelling: false,
                    watch_pronunciation: true,
                    watch_referent: false,
                    baseline_spelling: "aki".into(),
                    baseline_pronunciation: Some("a g i".into()),
                    baseline_referent_id: None,
                }),
                Mutation::UpsertWatchedPassage(WatchedPassage {
                    id: WatchId::generate(),
                    occurrence_id: occ_neve,
                    label: "港名 Neve 拼写".into(),
                    watch_spelling: true,
                    watch_pronunciation: false,
                    watch_referent: false,
                    baseline_spelling: "Neve".into(),
                    baseline_pronunciation: None,
                    baseline_referent_id: None,
                }),
            ],
        })
        .unwrap();

    // Baseline watches match cleanly
    let watches = session.evaluate_watched_passages().unwrap();
    assert_eq!(watches.len(), 2);
    assert!(watches.iter().all(|w| !w.any_watched_alert));

    // Pin immutable Edition E1 (`EditionFolioV1` freezing underlying + formal IPA)
    let e1 = session
        .publish_edition(EditionId::new("ed_e1_harbor").unwrap(), "E1 · 雾津港初卷")
        .unwrap();
    let e1_frozen: telysta_core::entity::EditionFolioV1 =
        serde_json::from_str(&e1.snapshot_json).unwrap();
    assert_eq!(e1_frozen.blocks[0].raw_text, story);
    assert_eq!(e1_frozen.lexemes.len(), 3);
    assert_eq!(e1_frozen.stage_rules[0].rule_source, "k -> g / V _ V");
    let e1_aki = e1_frozen
        .lexemes
        .iter()
        .find(|l| l.lexeme.citation_spelling == "aki")
        .unwrap();
    assert_eq!(e1_aki.lexeme.underlying_ipa.as_deref(), Some("a k i"));
    assert_eq!(e1_aki.frozen_formal_ipa.as_deref(), Some("a g i"));

    // Stage Temp Candidate B pausing voicing -> ONLY aki alerts, Neve stays clean, E1 untouched
    session
        .start_temp_candidate(
            "Pause voicing".into(),
            "k -> g / V _ V".into(),
            vec!["a".into(), "e".into(), "i".into(), "o".into(), "u".into()],
            true,
        )
        .unwrap();
    let watches_b = session.evaluate_watched_passages().unwrap();
    let aki_w = watches_b.iter().find(|w| w.watch_pronunciation).unwrap();
    let neve_w = watches_b.iter().find(|w| w.watch_spelling).unwrap();
    assert!(aki_w.pronunciation_differs_a_vs_b);
    assert_eq!(aki_w.formal_a_pronunciation.as_deref(), Some("a g i"));
    assert_eq!(aki_w.temp_b_pronunciation.as_deref(), Some("a k i"));
    assert!(!neve_w.any_watched_alert);

    // Discard B -> returns cleanly to baseline without touching E1
    let after_discard = session.discard_temp_candidate().unwrap();
    assert!(after_discard.temp_candidate.is_none());
    assert_eq!(after_discard.editions[0].snapshot_json, e1.snapshot_json);

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn step11_aki_story_four_step_chain_order_sensitivity_homophony_and_e1_freeze() {
    use telysta_app::{CandidateChainOverride, CandidateChainStep, ProjectEvolutionEntryStatus};

    let dir = unique_test_dir("step11_four_step_chain");
    let path = dir.join("harbor_step11.telysta");
    let mut session = AppSession::default();
    let initial = session
        .create_project(&path, "雾津港记（四步链验收）", "zh-CN")
        .unwrap();

    let lex_aki = LexemeId::generate();
    let lex_aji = LexemeId::generate();
    let lex_aki_person = LexemeId::generate();
    let lex_neve = LexemeId::generate();

    let mut g_aki = BTreeMap::new();
    g_aki.insert("zh-CN".into(), "岬角".into());
    g_aki.insert("en".into(), "headland".into());
    let mut g_aji = BTreeMap::new();
    g_aji.insert("zh-CN".into(), "渡船".into());
    g_aji.insert("en".into(), "ferry".into());
    let mut g_aki_p = BTreeMap::new();
    g_aki_p.insert("zh-CN".into(), "阿基（晚借人名）".into());
    g_aki_p.insert("en".into(), "Aki (late-borrowed name)".into());
    let mut g_neve = BTreeMap::new();
    g_neve.insert("zh-CN".into(), "内维港（读音待考）".into());
    g_neve.insert("en".into(), "Neve (undecided pronunciation)".into());

    let vowels: Vec<String> = ["a", "e", "i", "o", "u"]
        .into_iter()
        .map(str::to_string)
        .collect();

    session
        .commit(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: initial.current_revision,
            summary: "seed aki/aji/Aki/Neve with parallel Formal A voicing".into(),
            mutations: vec![
                Mutation::UpsertLexeme(Lexeme {
                    id: lex_aki.clone(),
                    citation_spelling: "aki".into(),
                    underlying_ipa: Some("a k i".into()),
                    pos: Some("noun".into()),
                    retired: false,
                    private_note: None,
                }),
                Mutation::UpsertSense(Sense {
                    id: SenseId::generate(),
                    lexeme_id: lex_aki.clone(),
                    glosses: g_aki,
                    register: Some("archaic".into()),
                    semantic_note: None,
                    retired: false,
                }),
                Mutation::UpsertLexeme(Lexeme {
                    id: lex_aji.clone(),
                    citation_spelling: "aji".into(),
                    underlying_ipa: Some("a d\u{0361}ʒ i".into()),
                    pos: Some("noun".into()),
                    retired: false,
                    private_note: None,
                }),
                Mutation::UpsertSense(Sense {
                    id: SenseId::generate(),
                    lexeme_id: lex_aji.clone(),
                    glosses: g_aji,
                    register: None,
                    semantic_note: None,
                    retired: false,
                }),
                Mutation::UpsertLexeme(Lexeme {
                    id: lex_aki_person.clone(),
                    citation_spelling: "Aki".into(),
                    underlying_ipa: Some("a k i".into()),
                    pos: Some("proper_noun".into()),
                    retired: false,
                    private_note: None,
                }),
                Mutation::UpsertSense(Sense {
                    id: SenseId::generate(),
                    lexeme_id: lex_aki_person.clone(),
                    glosses: g_aki_p,
                    register: Some("loan".into()),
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
                Mutation::UpsertSense(Sense {
                    id: SenseId::generate(),
                    lexeme_id: lex_neve.clone(),
                    glosses: g_neve,
                    register: None,
                    semantic_note: None,
                    retired: false,
                }),
                Mutation::UpsertStageRule(PersistedRuleConfig {
                    id: RuleId::new("rul_voicing").unwrap(),
                    label: "Intervocalic stop voicing".into(),
                    rule_source: "p,t,k -> b,d,g / V _ V".into(),
                    vowels: vowels.clone(),
                    active: true,
                }),
            ],
        })
        .unwrap();

    // Pin immutable Edition E1 before multi-step Candidate B experiments.
    let e1 = session
        .publish_edition(EditionId::new("ed_e1_step11").unwrap(), "E1")
        .unwrap();

    let mut anchors = BTreeMap::new();
    // Late-borrowed `Aki` enters after the ancient sound changes (`StageEnd`).
    anchors.insert(lex_aki_person.clone(), FormationAnchor::StageEnd);

    let step_voice = CandidateChainStep {
        label: "Intervocalic stop voicing".into(),
        rule_source: "p,t,k -> b,d,g / V _ V".into(),
        vowels: vowels.clone(),
        paused: false,
        event_id: Some(EventId::new("evt_voice").unwrap()),
    };
    let step_pal = CandidateChainStep {
        label: "Velar palatalization before front vowels".into(),
        rule_source: "k,g -> t\u{0361}ʃ,d\u{0361}ʒ / * _ i,e".into(),
        vowels,
        paused: false,
        event_id: Some(EventId::new("evt_pal").unwrap()),
    };

    // Order 1: Voicing -> Palatalization
    // - `aki`: /a k i/ -> /a g i/ -> /a d͡ʒ i/ (collides with `aji` /a d͡ʒ i/!)
    // - `Aki` (StageEnd): stays /a k i/
    // - `Neve`: MissingIpa (never fabricated)
    let order1 = session
        .evaluate_project_chain_evolution(Some(&CandidateChainOverride {
            steps: vec![step_voice.clone(), step_pal.clone()],
            lexeme_anchors: anchors.clone(),
        }))
        .unwrap();
    assert_eq!(order1.active_total, 4);
    assert_eq!(order1.missing_ipa_count, 1);
    assert_eq!(order1.eval_error_count, 0);
    assert!(!order1.homophony_baseline_incomplete);
    assert_eq!(order1.new_homophony_group_count, 1);
    assert_eq!(order1.new_homophony_pair_count, 1);
    assert_eq!(order1.homophony_groups[0].pronunciation, "a d\u{0361}ʒ i");
    assert_eq!(order1.homophony_groups[0].members.len(), 2);

    let aki_r1 = order1.rows.iter().find(|r| r.lexeme_id == lex_aki).unwrap();
    assert_eq!(
        aki_r1.formal_a_segments,
        Some(vec!["a".into(), "g".into(), "i".into()])
    );
    assert_eq!(
        aki_r1.candidate_b_segments,
        Some(vec!["a".into(), "d\u{0361}ʒ".into(), "i".into()])
    );
    assert_eq!(aki_r1.steps_b.len(), 2);
    assert!(aki_r1.in_new_homophony_group);

    let aji_r1 = order1.rows.iter().find(|r| r.lexeme_id == lex_aji).unwrap();
    assert!(aji_r1.in_new_homophony_group);

    let aki_p_r1 = order1
        .rows
        .iter()
        .find(|r| r.lexeme_id == lex_aki_person)
        .unwrap();
    assert_eq!(
        aki_p_r1.formal_a_segments,
        Some(vec!["a".into(), "k".into(), "i".into()])
    );
    assert_eq!(
        aki_p_r1.candidate_b_segments,
        Some(vec!["a".into(), "k".into(), "i".into()])
    );
    assert!(!aki_p_r1.differs_a_vs_b);

    let neve_r1 = order1
        .rows
        .iter()
        .find(|r| r.lexeme_id == lex_neve)
        .unwrap();
    assert_eq!(neve_r1.status, ProjectEvolutionEntryStatus::MissingIpa);

    // Order 2 (Swapped): Palatalization -> Voicing
    // - `aki`: /a k i/ -> /a t͡ʃ i/ -> /a t͡ʃ i/ (NO collision with `aji` /a d͡ʒ i/!)
    // - `new_homophony_group_count` drops from 1 -> 0!
    // - `Aki` stays /a k i/, `Neve` stays MissingIpa.
    let order2 = session
        .evaluate_project_chain_evolution(Some(&CandidateChainOverride {
            steps: vec![step_pal, step_voice],
            lexeme_anchors: anchors,
        }))
        .unwrap();
    assert_eq!(order2.new_homophony_group_count, 0);
    assert_eq!(order2.new_homophony_pair_count, 0);
    assert!(!order2.homophony_baseline_incomplete);

    let aki_r2 = order2.rows.iter().find(|r| r.lexeme_id == lex_aki).unwrap();
    assert_eq!(
        aki_r2.candidate_b_segments,
        Some(vec!["a".into(), "t\u{0361}ʃ".into(), "i".into()])
    );
    assert!(!aki_r2.in_new_homophony_group);

    let aki_p_r2 = order2
        .rows
        .iter()
        .find(|r| r.lexeme_id == lex_aki_person)
        .unwrap();
    assert_eq!(
        aki_p_r2.candidate_b_segments,
        Some(vec!["a".into(), "k".into(), "i".into()])
    );

    // Published Edition E1 stays byte-for-byte identical throughout (`C24`).
    let snap = session.snapshot().unwrap();
    assert_eq!(snap.editions[0].snapshot_json, e1.snapshot_json);

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}
