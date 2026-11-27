use super::*;

#[test]
fn equal_length_wrong_rule_prefix_cannot_project_a_born_reference_word() {
    let at = FormationPoint {
        head: crate::finite::HistoryHead::parse("0".repeat(64)).unwrap(),
        branch: crate::finite::BranchId::main(),
    };
    let base = crate::preview::PreviewLanguage::generate(42);
    let lexical = LexicalLanguage::enable(
        crate::finite::LanguageId::new("prefix-test").unwrap(),
        base,
        at.clone(),
    )
    .unwrap();
    let lexical = lexical
        .evolve(
            &[BuiltinChange::IntervocalicVoicing],
            SpellingMode::Phonemic,
        )
        .unwrap();
    let language = ReferenceLanguage::enable(
        ProjectId::new("prefix-test").unwrap(),
        lexical,
        at.clone(),
        None,
    )
    .unwrap();
    let id = LexemeId::new(language.language_id().clone(), "late").unwrap();
    let mut language = language
        .coin_name(
            at.clone(),
            CoinName {
                id: id.clone(),
                formation: NameFormation::Root {
                    phones: vec![Segment::A, Segment::P, Segment::A],
                },
                animate: true,
                label: "name".into(),
                definition: "name".into(),
            },
        )
        .unwrap();
    assert_eq!(language.name_word(&id).unwrap().spelling, "apa");
    // Private adversarial state only; no public setter/import allows this.
    language.names.get_mut(&id).unwrap().form.birth.rule_prefix =
        vec![BuiltinChange::SibilantStopMerger.rule()];
    assert_eq!(language.name_word(&id), Err(ReferenceError::PrefixMismatch));
}
