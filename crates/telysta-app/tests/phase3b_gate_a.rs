//! Phase 3B Gate A (`3B14` · 复验甲) unified synthetic fixture verification (`QA01–QA07`).
//!
//! Fixture specification from `01-完整施工计划.md`:
//! - Explicit vowel class `V = {a, u, i}` (and counterexample `V = {a, u}` without `i`)
//! - Underlying `aki` (`/a k i/`), Formal A `k -> g / V _ V` => `/a g i/`
//! - Frozen `EditionFolioV1` `E1` capturing underlying `/a k i/` AND frozen formal `/a g i/`
//! - 40-block manuscript where block 40 contains TWO occurrences of `aki`, with the SECOND `aki`
//!   watched strictly for pronunciation (`baseline = /a g i/`)
//! - Second independent empty-formal-chain project verifying zero-prose / pure-conlang baseline.

use std::collections::BTreeMap;
use telysta_app::{
    AdoptCandidateRequest, AnchorResolutionNote, AppSession, CandidateChainOverride,
    CandidateChainStep, CandidateRuleOverride, CommitRequest, Mutation,
    ProjectEvolutionEntryStatus, ScratchpadInputMode,
};
use telysta_core::diagnostic::DiagnosticCode;
use telysta_core::entity::{
    BlockKind, Document, DocumentBlock, EditionFolioV1, FrozenPronStatus, Lexeme, Occurrence,
    PersistedRuleConfig, Sense, WatchedPassage, EDITION_FOLIO_V1_VERSION,
};
use telysta_core::history::FormationAnchor;
use telysta_core::id::{
    BlockId, DocumentId, EditionId, EventId, LexemeId, OccurrenceId, OperationId, RuleId, SenseId,
    WatchId,
};
use telysta_core::phonology::RootGenerationStatus;
use telysta_storage::schema::{probe_sqlite_user_version_readonly, SUPPORTED_SCHEMA_VERSION};

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "telysta_gate_a_{tag}_{}",
        OperationId::generate().as_str()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn gate_a_qa01_to_qa07_unified_40_block_fixture_and_empty_chain_project() {
    let dir = temp_dir("unified");
    let path_a = dir.join("gate_a_main.telysta");
    let path_b = dir.join("gate_a_other.telysta");
    let path_empty = dir.join("gate_a_empty_formal.telysta");

    let mut session = AppSession::default();
    let initial = session
        .create_project(&path_a, "复验甲统一合成档", "zh-CN")
        .unwrap();
    assert_eq!(
        SUPPORTED_SCHEMA_VERSION, 3,
        "Phase 3B MUST remain on SQLite v3"
    );

    let doc_id = DocumentId::generate();
    let lex_aki = LexemeId::generate();
    let lex_neve = LexemeId::generate();
    let sense_aki = SenseId::generate();
    let occ_40_first = OccurrenceId::generate();
    let occ_40_second = OccurrenceId::generate();
    let blk_40 = BlockId::generate();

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
    // Block 40 has TWO occurrences of `aki`: only the SECOND is watched for pronunciation `/a g i/`.
    let blk40_text = "第 40 段：先提 aki，再望远处 aki。";
    mutations.push(Mutation::UpsertBlock(DocumentBlock {
        id: blk_40.clone(),
        document_id: doc_id,
        position: 39,
        kind: BlockKind::Paragraph,
        raw_text: blk40_text.into(),
        lang_tag: "zh-CN".into(),
    }));
    mutations.push(Mutation::UpsertOccurrence(Occurrence {
        id: occ_40_first,
        block_id: blk_40.clone(),
        surface: "aki".into(),
        char_start: Some(9),
        char_end: Some(12),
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
        char_start: Some(18),
        char_end: Some(21),
        spelling_confirmed: true,
        lexeme_id: Some(lex_aki.clone()),
        sense_id: Some(sense_aki),
        referent_id: None,
        needs_review: false,
    }));
    mutations.push(Mutation::UpsertWatchedPassage(WatchedPassage {
        id: WatchId::generate(),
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
            summary: "seed unified Gate A 40-block fixture".into(),
            mutations,
        })
        .unwrap();

    // Pin immutable Edition E1 when Formal A = `k -> g / V _ V` => `/a g i/`
    let e1 = session
        .publish_edition(EditionId::new("ed_e1_gate_a").unwrap(), "E1 · 初始正式卷")
        .unwrap();

    // --- QA01: Monotonic session draft seq & cross-project isolation ---
    let snap_a = session.snapshot().unwrap();
    let d1 = session
        .save_draft_checked(
            &snap_a.project_id,
            snap_a.session_token,
            1,
            "rule_editor",
            "k -> g / V _ V",
        )
        .unwrap();
    assert_eq!(d1.updated_at_seq, 1);
    let d2 = session
        .save_draft_checked(
            &snap_a.project_id,
            snap_a.session_token,
            2,
            "rule_editor",
            "k -> d / V _ V",
        )
        .unwrap();
    assert_eq!(d2.updated_at_seq, 2);
    // Replaying clientSeq 1 in the same session MUST be rejected!
    assert_eq!(
        session
            .save_draft_checked(
                &snap_a.project_id,
                snap_a.session_token,
                1,
                "rule_editor",
                "stale",
            )
            .unwrap_err()
            .code,
        DiagnosticCode::StalePreviewRejected
    );

    // Switch to project B and prove old project A's `(project_id, session_token)` cannot pollute B!
    let snap_b = session
        .create_project(&path_b, "ProjectB", "zh-CN")
        .unwrap();
    assert_ne!(snap_b.project_id, snap_a.project_id);
    assert_eq!(
        session
            .save_draft_checked(
                &snap_a.project_id,
                snap_a.session_token,
                3,
                "rule_editor",
                "pollute",
            )
            .unwrap_err()
            .code,
        DiagnosticCode::StalePreviewRejected
    );
    assert!(session.snapshot().unwrap().drafts.is_empty());

    // Reopen Project A for QA02–QA07
    session.open_project(&path_a).unwrap();

    // --- QA02 & QA03: Unified single-context preview vs staged B + V={a,u} counterexample + adopt guard ---
    // Counterexample: V = {a, u} (missing `i`) leaves `/a k i/` as `/a k i/` (NOT `/a d i/`).
    let no_i_rep = session
        .evaluate_project_evolution(Some(&CandidateRuleOverride {
            rule_source: "k -> d / V _ V".into(),
            vowels: vec!["a".into(), "u".into()],
            paused: false,
        }))
        .unwrap();
    let aki_no_i = no_i_rep
        .rows
        .iter()
        .find(|r| r.lexeme_id == lex_aki)
        .unwrap();
    assert_eq!(
        aki_no_i.candidate_b_segments,
        Some(vec!["a".into(), "k".into(), "i".into()])
    );
    assert_eq!(no_i_rep.evaluated_vowels, vec!["a", "u"]);

    // With explicit V = {a, u, i}: live preview `k -> d / V _ V` BEFORE staging B
    // MUST yield `/a d i/` AND watched_alert_count == 1!
    let kd_ov = CandidateRuleOverride {
        rule_source: "k -> d / V _ V".into(),
        vowels: vec!["a".into(), "u".into(), "i".into()],
        paused: false,
    };
    let live_kd = session.evaluate_project_evolution(Some(&kd_ov)).unwrap();
    assert_eq!(live_kd.watched_alert_count, 1);
    assert!(live_kd.evaluated_candidate_id.is_none());
    let aki_live = live_kd
        .rows
        .iter()
        .find(|r| r.lexeme_id == lex_aki)
        .unwrap();
    assert_eq!(
        aki_live.formal_a_segments,
        Some(vec!["a".into(), "g".into(), "i".into()])
    );
    assert_eq!(
        aki_live.candidate_b_segments,
        Some(vec!["a".into(), "d".into(), "i".into()])
    );
    assert_eq!(live_kd.homophony_evaluated_count, 1);
    assert_eq!(live_kd.missing_ipa_count, 1);
    assert!(!live_kd.homophony_baseline_incomplete);

    // Stage OLD candidate B1 (`k -> g`), then edit live preview to `k -> d`:
    // evaluated_candidate_id MUST be None (diverged!)
    let snap_b1 = session
        .start_temp_candidate(
            "Old B1".into(),
            "k -> g / V _ V".into(),
            vec!["a".into(), "u".into(), "i".into()],
            false,
        )
        .unwrap();
    let cand_b1 = snap_b1.temp_candidate.unwrap();
    let diverged_rep = session.evaluate_project_evolution(Some(&kd_ov)).unwrap();
    assert!(diverged_rep.evaluated_candidate_id.is_none());
    assert_eq!(diverged_rep.watched_alert_count, 1);

    // Update candidate to B2 (`k -> d / V _ V`, V={a,u,i}) -> SAME watched_alert_count (1),
    // and now evaluated_candidate_id & digest match B2!
    let snap_b2 = session
        .start_temp_candidate(
            "Updated B2".into(),
            "k -> d / V _ V".into(),
            vec!["a".into(), "u".into(), "i".into()],
            false,
        )
        .unwrap();
    let cand_b2 = snap_b2.temp_candidate.unwrap();
    let aligned_rep = session.evaluate_project_evolution(Some(&kd_ov)).unwrap();
    assert_eq!(aligned_rep.watched_alert_count, 1);
    assert_eq!(aligned_rep.evaluated_candidate_id, Some(cand_b2.id.clone()));
    assert_eq!(
        aligned_rep.evaluated_candidate_digest,
        Some(cand_b2.digest.clone())
    );

    // Adopting stale B1 fails cleanly; adopting B2 twice with same operationId replays once!
    assert_eq!(
        session
            .adopt_temp_candidate(AdoptCandidateRequest {
                operation_id: OperationId::generate(),
                expected_revision: cand_b1.base_revision,
                candidate_id: cand_b1.id,
                candidate_digest: cand_b1.digest,
            })
            .unwrap_err()
            .code,
        DiagnosticCode::StalePreviewRejected
    );
    let adopt_op = OperationId::generate();
    let rec1 = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: adopt_op.clone(),
            expected_revision: cand_b2.base_revision.clone(),
            candidate_id: cand_b2.id.clone(),
            candidate_digest: cand_b2.digest.clone(),
        })
        .unwrap();
    assert!(!rec1.replayed);
    let rec2 = session
        .adopt_temp_candidate(AdoptCandidateRequest {
            operation_id: adopt_op,
            expected_revision: cand_b2.base_revision,
            candidate_id: cand_b2.id,
            candidate_digest: cand_b2.digest,
        })
        .unwrap();
    assert!(rec2.replayed);
    assert_eq!(rec1.revision_id, rec2.revision_id);

    // --- QA04: Ambiguous edit on block 40 containing duplicate `aki` marks NeedsReview (never guesses!) ---
    let after_ambig = session
        .update_block_text(
            &blk_40,
            "第 40 段：aki 与 aki 都被挪动了位置，再加一个 aki。".to_string(),
        )
        .unwrap();
    let occ2_after = after_ambig
        .occurrences
        .iter()
        .find(|o| o.id == occ_40_second)
        .unwrap();
    assert!(occ2_after.needs_review);
    // Undo ambiguous edit so block 40 returns cleanly
    session.undo().unwrap();

    // --- QA05: Idempotent commit retry with frozen entity IDs + Scratchpad multi-step & unregistered ---
    let frozen_op = OperationId::generate();
    let frozen_lex = LexemeId::generate();
    let cur_rev = session.snapshot().unwrap().current_revision;
    let frozen_req = CommitRequest {
        operation_id: frozen_op,
        expected_revision: cur_rev,
        summary: "add lam".into(),
        mutations: vec![Mutation::UpsertLexeme(Lexeme {
            id: frozen_lex,
            citation_spelling: "lam".into(),
            underlying_ipa: Some("l a m".into()),
            pos: Some("noun".into()),
            retired: false,
            private_note: None,
        })],
    };
    let c1 = session.commit(frozen_req.clone()).unwrap();
    let c2 = session.commit(frozen_req).unwrap();
    assert!(!c1.replayed);
    assert!(c2.replayed);
    assert_eq!(c1.revision_id, c2.revision_id);

    let scratch = session
        .preview_scratchpad_word("t͡ʃi", ScratchpadInputMode::Ipa)
        .unwrap();
    assert_eq!(scratch.input_segments, vec!["t͡ʃ", "i"]);
    assert_eq!(scratch.unregistered_segments, vec!["t͡ʃ"]);

    // --- QA06: Close process & reopen: underlying /aki/, E1 frozen /agi/, live Formal A /adi/, 6 editions O(1) ---
    let mut ed_sizes = Vec::new();
    for i in 2..=7 {
        let ed = session
            .publish_edition(
                EditionId::new(format!("ed_e{i}_gate_a")).unwrap(),
                format!("E{i}"),
            )
            .unwrap();
        assert!(!ed.snapshot_json.contains("\"editions\""));
        assert!(!ed.snapshot_json.contains("\"drafts\""));
        ed_sizes.push(ed.snapshot_json.len());
    }
    assert_eq!(ed_sizes[0], ed_sizes[5]);
    session.close_project().unwrap();

    // Verify SQLite user_version remained v3 on disk!
    assert_eq!(
        probe_sqlite_user_version_readonly(&path_a).unwrap(),
        SUPPORTED_SCHEMA_VERSION
    );

    session.open_project(&path_a).unwrap();
    let reopened = session.snapshot().unwrap();
    let e1_reopened = reopened.editions.iter().find(|e| e.id == e1.id).unwrap();
    let e1_folio: EditionFolioV1 = serde_json::from_str(&e1_reopened.snapshot_json).unwrap();
    assert_eq!(e1_folio.folio_version, EDITION_FOLIO_V1_VERSION);
    let e1_aki = e1_folio
        .lexemes
        .iter()
        .find(|l| l.lexeme.id == lex_aki)
        .unwrap();
    assert_eq!(e1_aki.lexeme.underlying_ipa.as_deref(), Some("a k i"));
    assert_eq!(e1_aki.frozen_formal_ipa.as_deref(), Some("a g i"));
    assert_eq!(e1_aki.formal_pron_status, FrozenPronStatus::Derived);

    // Current Formal A is now `/a d i/`, while underlying stays `/a k i/` and E1 stays `/a g i/`!
    let live_now = session.evaluate_project_evolution(None).unwrap();
    let aki_now = live_now
        .rows
        .iter()
        .find(|r| r.lexeme_id == lex_aki)
        .unwrap();
    assert_eq!(aki_now.underlying_segments, vec!["a", "k", "i"]);
    assert_eq!(
        aki_now.formal_a_segments,
        Some(vec!["a".into(), "d".into(), "i".into()])
    );

    // --- QA07: Bilateral anchor missing-in-A / missing-in-B / missing-IPA+broken-anchor ---
    let mut qa07_anchors = BTreeMap::new();
    qa07_anchors.insert(
        lex_aki.clone(),
        FormationAnchor::After(EventId::new("evt_only_b_gate_a").unwrap()),
    );
    qa07_anchors.insert(
        lex_neve.clone(),
        FormationAnchor::After(EventId::new("evt_deleted_gate_a").unwrap()),
    );
    let qa07 = session
        .evaluate_project_chain_evolution(Some(&CandidateChainOverride {
            steps: vec![CandidateChainStep {
                label: "Only B".into(),
                rule_source: "k -> t / V _ V".into(),
                vowels: vec!["a".into(), "u".into(), "i".into()],
                paused: false,
                event_id: Some(EventId::new("evt_only_b_gate_a").unwrap()),
            }],
            lexeme_anchors: qa07_anchors,
        }))
        .unwrap();
    assert_eq!(qa07.needs_anchor_review_count, 2);
    assert!(qa07.homophony_baseline_incomplete);
    let aki_q7 = qa07.rows.iter().find(|r| r.lexeme_id == lex_aki).unwrap();
    assert_eq!(
        aki_q7.status,
        ProjectEvolutionEntryStatus::NeedsAnchorReview
    );
    assert_eq!(
        aki_q7.anchor_resolution,
        AnchorResolutionNote::AnchorEventOnlyInCandidateB
    );
    assert!(aki_q7.formal_a_segments.is_none());
    let neve_q7 = qa07.rows.iter().find(|r| r.lexeme_id == lex_neve).unwrap();
    assert_eq!(
        neve_q7.status,
        ProjectEvolutionEntryStatus::NeedsAnchorReview
    );
    assert_eq!(neve_q7.secondary_reasons, vec!["missing_ipa".to_string()]);

    session.close_project().unwrap();

    // --- Empty-Formal-Chain Pure Conlang Project (Route A: zero prose, zero watches) ---
    let empty_snap = session
        .create_project(&path_empty, "纯造语零正文工程", "zh-CN")
        .unwrap();
    assert!(empty_snap.blocks.is_empty());
    assert!(empty_snap.stage_rules.is_empty());
    let seeded = session.auto_seed_core_lexicon_detailed(0, 5, 1, 2).unwrap();
    assert_eq!(seeded.added, 5);
    assert_eq!(seeded.status, RootGenerationStatus::Completed);
    let empty_e1 = session
        .publish_edition(EditionId::new("ed_e1_route_a").unwrap(), "E1 · 纯造语卷")
        .unwrap();
    let empty_folio: EditionFolioV1 = serde_json::from_str(&empty_e1.snapshot_json).unwrap();
    assert_eq!(empty_folio.lexemes.len(), 5);
    assert!(empty_folio
        .lexemes
        .iter()
        .all(|l| l.formal_pron_status == FrozenPronStatus::UnderlyingOnly));

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}
