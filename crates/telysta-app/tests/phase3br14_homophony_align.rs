//! `3BR14` regressions (`P01` 62.6x homophony equivalence & `U07` multi-step underlying origin alignment).

mod common;

use common::temp_dir;
use std::collections::BTreeSet;
use telysta_app::{AppSession, CandidateRuleOverride, CommitRequest, Mutation};
use telysta_core::choices::{
    compute_underlying_changed_indices, evaluate_entry_in_stage, trace_underlying_origins,
    AuthorChoices,
};
use telysta_core::entity::{Lexeme, PersistedRuleConfig};
use telysta_core::history::{FormationAnchor, HistoricalStage};
use telysta_core::id::{EventId, LectId, LexemeId, OperationId, RuleId, StageId};
use telysta_core::sound_change::SoundChangeRule;
use telysta_core::variant::VariantRuleSet;

fn vowels() -> BTreeSet<String> {
    ["a", "e", "i", "o", "u"]
        .into_iter()
        .map(str::to_string)
        .collect()
}

/// Naive O(m^2) reference oracle for strict new-pair homophony counting (`P01`).
fn naive_new_homophony_pairs(formal_a_list: &[Option<&str>]) -> (u64, bool) {
    let mut pairs = 0u64;
    let mut incomplete = false;
    for i in 0..formal_a_list.len() {
        for j in (i + 1)..formal_a_list.len() {
            match (formal_a_list[i], formal_a_list[j]) {
                (Some(l), Some(r)) => {
                    if l != r {
                        pairs += 1;
                    }
                }
                _ => {
                    incomplete = true;
                }
            }
        }
    }
    (pairs, incomplete)
}

#[test]
fn p01_fast_homophony_matches_quadratic_oracle_across_concentrated_mergers_and_preexisting_homophony(
) {
    let dir = temp_dir("3br14_p01");
    let path = dir.join("p01_homophony.telysta");
    let mut session = AppSession::default();
    let init = session
        .create_project(&path, "P01 Homophony Oracle", "en")
        .unwrap();

    // Seed 200 lexemes:
    // - 80 with /a k i/ (under Formal A `k -> g / V _ V` => /a g i/)
    // - 70 with /a t i/ (under Formal A => /a t i/)
    // - 40 with /a d i/ (under Formal A => /a d i/)
    // - 10 with missing IPA (must be excluded from homophony buckets, never crash or pollute counts)
    // Candidate B: `k,t,d -> d / V _ V` merges ALL 190 into /a d i/!
    // Exact new unordered pairs = 80*70 + 80*40 + 70*40 = 5600 + 3200 + 2800 = 11,600!
    let mut mutations = vec![Mutation::UpsertStageRule(PersistedRuleConfig {
        id: RuleId::new("rul_primary").unwrap(),
        label: "A Voicing".into(),
        rule_source: "k -> g / V _ V".into(),
        vowels: vec!["a".into(), "i".into()],
        active: true,
    })];
    let mut expected_a: Vec<Option<&str>> = Vec::new();
    for i in 0..80 {
        mutations.push(Mutation::UpsertLexeme(Lexeme {
            id: LexemeId::generate(),
            citation_spelling: format!("aki_{i}"),
            underlying_ipa: Some("a k i".into()),
            pos: Some("noun".into()),
            retired: false,
            private_note: None,
        }));
        expected_a.push(Some("a g i"));
    }
    for i in 0..70 {
        mutations.push(Mutation::UpsertLexeme(Lexeme {
            id: LexemeId::generate(),
            citation_spelling: format!("ati_{i}"),
            underlying_ipa: Some("a t i".into()),
            pos: Some("noun".into()),
            retired: false,
            private_note: None,
        }));
        expected_a.push(Some("a t i"));
    }
    for i in 0..40 {
        mutations.push(Mutation::UpsertLexeme(Lexeme {
            id: LexemeId::generate(),
            citation_spelling: format!("adi_{i}"),
            underlying_ipa: Some("a d i".into()),
            pos: Some("noun".into()),
            retired: false,
            private_note: None,
        }));
        expected_a.push(Some("a d i"));
    }
    for i in 0..10 {
        mutations.push(Mutation::UpsertLexeme(Lexeme {
            id: LexemeId::generate(),
            citation_spelling: format!("missing_{i}"),
            underlying_ipa: None,
            pos: Some("noun".into()),
            retired: false,
            private_note: None,
        }));
    }

    session
        .commit(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: init.current_revision,
            summary: "seed 200 homophony words".into(),
            mutations,
        })
        .unwrap();

    let (oracle_pairs, oracle_inc) = naive_new_homophony_pairs(&expected_a);
    assert_eq!(oracle_pairs, 11_600);
    assert!(!oracle_inc);

    let rep = session
        .evaluate_project_evolution(Some(&CandidateRuleOverride {
            rule_source: "k,t,d -> d / V _ V".into(),
            vowels: vec!["a".into(), "i".into()],
            paused: false,
        }))
        .unwrap();
    assert_eq!(rep.new_homophony_group_count, 1);
    assert_eq!(rep.new_homophony_pair_count, oracle_pairs);
    assert_eq!(rep.homophony_groups[0].new_pair_count, oracle_pairs);
    assert!(!rep.homophony_baseline_incomplete);
    assert_eq!(rep.missing_ipa_count, 10);

    // Pre-existing homophony control: identical rule `k -> g / V _ V` yields 0 NEW pairs!
    let rep_same = session
        .evaluate_project_evolution(Some(&CandidateRuleOverride {
            rule_source: "k -> g / V _ V".into(),
            vowels: vec!["a".into(), "i".into()],
            paused: false,
        }))
        .unwrap();
    assert_eq!(rep_same.new_homophony_group_count, 0);
    assert_eq!(rep_same.new_homophony_pair_count, 0);

    // Verify `steps_a` and `steps_b` are both populated for `U07` shared-root alignment!
    let aki_row = rep
        .rows
        .iter()
        .find(|r| r.citation_spelling == "aki_0")
        .unwrap();
    assert_eq!(aki_row.steps_a.len(), 1);
    assert_eq!(aki_row.steps_b.len(), 1);

    session.close_project().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn u07_multi_step_epenthesis_then_voicing_tracks_original_underlying_index() {
    // `aki -> ajki -> ajgi`:
    // Step 1 inserts `j` between `a` and `k` (output indices: 0=a, 1=j[epenthetic], 2=k[orig 1], 3=i[orig 2]).
    // Step 2 voices `k -> g / j _ i` at step-local index 2.
    // `changed_indices_summary` MUST report ORIGINAL underlying index `[1]` (`k`), NOT step-local `[2]`!
    let evt_ins = EventId::new("evt_ins").unwrap();
    let evt_voi = EventId::new("evt_voi").unwrap();
    let r_ins = SoundChangeRule::parse_minimal(
        RuleId::new("rul_ins").unwrap(),
        evt_ins.clone(),
        "0 -> j / a _ k",
        &vowels(),
    )
    .unwrap();
    let r_voi = SoundChangeRule::parse_minimal(
        RuleId::new("rul_voi").unwrap(),
        evt_voi.clone(),
        "k -> g / j _ i",
        &vowels(),
    )
    .unwrap();

    let mut stage = HistoricalStage::new(
        StageId::new("stg_u07").unwrap(),
        LectId::new("lec_u07").unwrap(),
        "U07",
    );
    stage.push_event(evt_ins);
    stage.push_event(evt_voi);

    let eval = evaluate_entry_in_stage(
        &LexemeId::new("lex_aki").unwrap(),
        "aki",
        Some(&["a".into(), "k".into(), "i".into()]),
        &FormationAnchor::StageStart,
        &stage,
        &VariantRuleSet {
            rules: vec![r_ins, r_voi],
            paused_events: BTreeSet::new(),
        },
        &AuthorChoices::default(),
    )
    .unwrap();

    assert_eq!(
        eval.predicted_pronunciation,
        Some(vec!["a".into(), "j".into(), "g".into(), "i".into()])
    );
    assert_eq!(eval.changed_indices_summary, vec![1]);
    assert_eq!(compute_underlying_changed_indices(&eval.steps, 3), vec![1]);
    assert_eq!(
        trace_underlying_origins(&eval.steps, 3),
        vec![vec![0], vec![], vec![1], vec![2]]
    );
}
