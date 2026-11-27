use super::*;

#[test]
fn another_branch_with_equal_rule_count_cannot_project_dictionary_birth() {
    let id = LanguageId::new("prefix-test").unwrap();
    let base = PreviewLanguage::generate(42);
    let prefix = base
        .evolve(
            &[BuiltinChange::IntervocalicVoicing.rule()],
            SpellingMode::Phonemic,
        )
        .unwrap();
    let at = FormationPoint {
        head: crate::finite::HistoryHead::parse("a".repeat(64)).unwrap(),
        branch: crate::finite::BranchId::parse("main").unwrap(),
    };
    let language = LexicalLanguage::enable(id.clone(), prefix, at.clone()).unwrap();
    let l = language
        .coin_noun(
            at,
            CoinNoun {
                lexeme_id: LexemeId::new(id.clone(), "root").unwrap(),
                sense_id: SenseId::new(id, "root").unwrap(),
                formation: Formation::Root {
                    phones: vec![Segment::A, Segment::P, Segment::A],
                    animate: true,
                },
                label: "root".into(),
                definition: "declared".into(),
            },
        )
        .unwrap();
    let entry = l.entries.values().next().unwrap();
    let mut sibling = l.clone();
    sibling.base = base
        .evolve(
            &[BuiltinChange::SibilantStopMerger.rule()],
            SpellingMode::Phonemic,
        )
        .unwrap();
    assert_eq!(sibling.base.rules().len(), entry.birth.rule_prefix.len());
    assert_eq!(
        sibling.project_entry(entry, Number::Singular),
        Err(LexicalError::PrefixMismatch)
    );
}

#[test]
fn derived_bootstrap_evidence_matches_fresh_evaluation_after_each_history_and_spelling_change() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        let id = LanguageId::new("cache-evidence").unwrap();
        let at = FormationPoint {
            head: crate::finite::HistoryHead::parse("b".repeat(64)).unwrap(),
            branch: crate::finite::BranchId::main(),
        };
        let l = LexicalLanguage::enable(
            id.clone(),
            PreviewLanguage::generate_for(profile, 42),
            at.clone(),
        )
        .unwrap();
        let mut l = l
            .coin_noun(
                at,
                CoinNoun {
                    lexeme_id: LexemeId::new(id.clone(), "new").unwrap(),
                    sense_id: SenseId::new(id, "new").unwrap(),
                    formation: Formation::Root {
                        phones: vec![Segment::A, Segment::P, Segment::I],
                        animate: true,
                    },
                    label: "declared".into(),
                    definition: "author definition".into(),
                },
            )
            .unwrap();
        for (changes, mode) in [
            (vec![], SpellingMode::Phonemic),
            (vec![], SpellingMode::Conservative),
            (
                vec![BuiltinChange::IntervocalicVoicing],
                SpellingMode::Conservative,
            ),
            (
                vec![BuiltinChange::FinalFrontVowelLoss],
                SpellingMode::Phonemic,
            ),
        ] {
            l = l.evolve(&changes, mode).unwrap();
            let fresh = l.base.materialization_proof().unwrap();
            assert_eq!(l.bootstrap_materialization(), &fresh);
            let report = l.materialization_report(&[]).unwrap();
            let value: serde_json::Value = serde_json::from_str(report.json()).unwrap();
            assert_eq!(
                value["bootstrapComponent"]["proof"],
                serde_json::from_str::<serde_json::Value>(fresh.json()).unwrap()
            );
        }
    }
}
