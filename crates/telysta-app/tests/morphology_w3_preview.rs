use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use telysta_app::{
    AppSession, CommitRequest, Mutation, PreviewInflectionParadigmRequest,
    PreviewWordFormationRequest,
};
use telysta_core::choices::AuthorChoices;
use telysta_core::diagnostic::DiagnosticCode;
use telysta_core::entity::{Lexeme, Sense};
use telysta_core::history::{FormationAnchor, HistoricalStage};
use telysta_core::id::{
    EditionId, EventId, LectId, LexemeId, OperationId, RuleId, SenseId, StageId,
};
use telysta_core::morphology::{
    evaluate_inflection_paradigm, evaluate_word_formation, validate_derivation_dag, AffixPosition,
    AllomorphCondition, CellStatus, ForbiddenCellSpec, InflectionParadigmSpec,
    MorphologyEvolutionContext, ParadigmAxis, ParadigmAxisValue, RealizationRule, StemSpec,
    WholeWordException, WordFormationInput, WordFormationKind, WordFormationRule,
};
use telysta_core::sound_change::SoundChangeRule;
use telysta_core::variant::VariantRuleSet;

fn temp_db(tag: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!(
        "telysta_w3_{tag}_{}_{}.telysta",
        std::process::id(),
        LexemeId::generate().as_str()
    ));
    p
}

fn fmap(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect()
}

#[test]
fn w3_all_12_tsv_paradigm_cells_exact_match_and_zero_db_mutation() {
    let db = temp_db("tsv12");
    let mut session = AppSession::default();
    let snap_before = session
        .create_project(&db, "MorphLab", "en")
        .expect("create project");

    // Exact 12 fixed rows from `05-词形样例.tsv`
    let expected: &[(&str, &str, &str, &str, &str, &str)] = &[
        ("agglutinative", "sg", "nom", "talen", "∅+∅", "talen"),
        ("agglutinative", "sg", "loc", "talen", "∅+tu", "talentu"),
        ("agglutinative", "pl", "nom", "talen", "ri+∅", "talenri"),
        ("agglutinative", "pl", "loc", "talen", "ri+tu", "talenritu"),
        ("fusional", "sg", "nom", "talen", "a", "talena"),
        ("fusional", "sg", "loc", "talen", "o", "taleno"),
        ("fusional", "pl", "nom", "talen", "i", "taleni"),
        ("fusional", "pl", "loc", "talen", "is", "talenis"),
        ("hybrid", "sg", "nom", "talen", "∅", "talen"),
        ("hybrid", "sg", "loc", "talen", "tu", "talentu"),
        ("hybrid", "pl", "nom", "telen", "∅", "telen"),
        ("hybrid", "pl", "loc", "telen", "tu", "telentu"),
    ];

    let mut checked = 0usize;
    for scheme in ["agglutinative", "fusional", "hybrid"] {
        let preview = session
            .preview_inflection_paradigm(&PreviewInflectionParadigmRequest {
                preset_id: Some(scheme.to_string()),
                lexeme_id: None,
                custom_alt_stem_spelling: None,
                custom_alt_stem_ipa: None,
                exceptions: vec![],
                forbidden_cells: vec![],
                custom_spec: None,
                apply_project_sound_changes: false,
            })
            .expect("preview paradigm");

        assert_eq!(preview.preview_new_lexeme_count, 0);
        assert_eq!(preview.cells.len(), 4);

        for cell in &preview.cells {
            assert_eq!(cell.preview_new_lexeme_count, 0);
            let num = cell.features.get("number").expect("number");
            let cas = cell.features.get("case").expect("case");
            let row = expected
                .iter()
                .find(|r| r.0 == scheme && r.1 == num && r.2 == cas)
                .expect("expected tsv row");
            assert_eq!(
                cell.selected_stem_spelling.as_deref(),
                Some(row.3),
                "scheme={scheme} {num}.{cas} stem"
            );
            assert_eq!(
                cell.affix_notation, row.4,
                "scheme={scheme} {num}.{cas} affix_notation"
            );
            assert_eq!(
                cell.surface_spelling.as_deref(),
                Some(row.5),
                "scheme={scheme} {num}.{cas} surface"
            );
            // Morpheme separators MUST never appear inside IPA segment vectors.
            if let Some(segs) = &cell.underlying_segments {
                assert!(segs.iter().all(|s| !s.contains('-') && !s.contains('+')));
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 12);

    // Verify strict zero-write invariant on SQLite database & snapshot.
    let snap_after = session.snapshot().expect("snapshot after");
    assert_eq!(snap_before.current_revision, snap_after.current_revision);
    assert_eq!(snap_before.lexemes.len(), snap_after.lexemes.len());
    let _ = session.close_project();
    let _ = std::fs::remove_file(&db);
}

#[test]
fn w3_same_language_coexistence_agglutinative_nouns_and_fusional_or_slot_verbs() {
    let db = temp_db("coexist");
    let mut session = AppSession::default();
    session
        .create_project(&db, "CoexistLang", "en")
        .expect("create");

    // Same project evaluates agglutinative noun + sequential slot verb `mir-ta-mi-n` + fusional verb `mir-om`.
    let noun_preview = session
        .preview_inflection_paradigm(&PreviewInflectionParadigmRequest {
            preset_id: Some("agglutinative".to_string()),
            lexeme_id: None,
            custom_alt_stem_spelling: None,
            custom_alt_stem_ipa: None,
            exceptions: vec![],
            forbidden_cells: vec![],
            custom_spec: None,
            apply_project_sound_changes: false,
        })
        .expect("noun agg");
    assert!(noun_preview
        .cells
        .iter()
        .any(|c| c.surface_spelling.as_deref() == Some("talenritu")));

    let verb_agg = session
        .preview_inflection_paradigm(&PreviewInflectionParadigmRequest {
            preset_id: Some("verb_agglutinative".to_string()),
            lexeme_id: None,
            custom_alt_stem_spelling: None,
            custom_alt_stem_ipa: None,
            exceptions: vec![],
            forbidden_cells: vec![],
            custom_spec: None,
            apply_project_sound_changes: false,
        })
        .expect("verb agg");
    let past_1pl_agg = verb_agg
        .cells
        .iter()
        .find(|c| {
            c.features.get("tense").map(String::as_str) == Some("past")
                && c.features.get("person").map(String::as_str) == Some("1")
                && c.features.get("number").map(String::as_str) == Some("pl")
        })
        .expect("past.1pl agg cell");
    assert_eq!(
        past_1pl_agg.segmented_spelling.as_deref(),
        Some("mir-ta-mi-n")
    );
    assert_eq!(past_1pl_agg.surface_spelling.as_deref(), Some("mirtamin"));
    assert_eq!(past_1pl_agg.affix_notation, "ta+mi+n");
    assert_eq!(past_1pl_agg.preview_new_lexeme_count, 0);

    let verb_fus = session
        .preview_inflection_paradigm(&PreviewInflectionParadigmRequest {
            preset_id: Some("verb_fusional".to_string()),
            lexeme_id: None,
            custom_alt_stem_spelling: None,
            custom_alt_stem_ipa: None,
            exceptions: vec![],
            forbidden_cells: vec![],
            custom_spec: None,
            apply_project_sound_changes: false,
        })
        .expect("verb fus");
    let past_1pl_fus = verb_fus
        .cells
        .iter()
        .find(|c| {
            c.features.get("tense").map(String::as_str) == Some("past")
                && c.features.get("person").map(String::as_str) == Some("1")
                && c.features.get("number").map(String::as_str) == Some("pl")
        })
        .expect("past.1pl fus cell");
    assert_eq!(past_1pl_fus.segmented_spelling.as_deref(), Some("mir-om"));
    assert_eq!(past_1pl_fus.surface_spelling.as_deref(), Some("mirom"));
    assert_eq!(past_1pl_fus.affix_notation, "om");
    assert_eq!(past_1pl_fus.preview_new_lexeme_count, 0);

    let _ = session.close_project();
    let _ = std::fs::remove_file(&db);
}

#[test]
fn w3_derivation_compounding_zero_writes_e1_frozen_and_cycle_dag_rejection() {
    let db = temp_db("derive");
    let mut session = AppSession::default();
    let snap0 = session
        .create_project(&db, "WordFamily", "en")
        .expect("create");

    let tal_id = LexemeId::new("lex_tal").expect("id");
    let mir_id = LexemeId::new("lex_mir").expect("id");
    session
        .commit(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: snap0.current_revision.clone(),
            summary: "add tal and mir".into(),
            mutations: vec![
                Mutation::UpsertLexeme(Lexeme {
                    id: tal_id.clone(),
                    citation_spelling: "tal".into(),
                    underlying_ipa: Some("t a l".into()),
                    pos: Some("noun".into()),
                    retired: false,
                    private_note: None,
                }),
                Mutation::UpsertSense(Sense {
                    id: SenseId::generate(),
                    lexeme_id: tal_id.clone(),
                    glosses: fmap(&[("zh-CN", "星"), ("en", "star")]),
                    register: None,
                    semantic_note: None,
                    retired: false,
                }),
                Mutation::UpsertLexeme(Lexeme {
                    id: mir_id.clone(),
                    citation_spelling: "mir".into(),
                    underlying_ipa: Some("m i r".into()),
                    pos: Some("verb".into()),
                    retired: false,
                    private_note: None,
                }),
                Mutation::UpsertSense(Sense {
                    id: SenseId::generate(),
                    lexeme_id: mir_id.clone(),
                    glosses: fmap(&[("zh-CN", "见"), ("en", "see")]),
                    register: None,
                    semantic_note: None,
                    retired: false,
                }),
            ],
        })
        .expect("commit lexemes");

    let e1_before = session
        .publish_edition(EditionId::new("ed_e1").expect("ed"), "E1")
        .expect("publish e1");
    let snap_before = session.snapshot().expect("snap before");

    // 1. Suffix derivation: `tal` + `-en` -> `talen`
    let deriv = session
        .preview_word_formation(&PreviewWordFormationRequest {
            base_lexeme_id: tal_id.clone(),
            second_lexeme_id: None,
            override_base_spelling: None,
            override_base_ipa: None,
            override_second_spelling: None,
            override_second_ipa: None,
            rule: WordFormationRule {
                id: "wf_en".into(),
                kind: WordFormationKind::SuffixDerivation,
                result_pos: "noun".into(),
                affix_segments: Some(vec!["e".into(), "n".into()]),
                affix_spelling: "en".into(),
                gloss_template_zh: "{base}之城".into(),
                gloss_template_en: "city of {base}".into(),
                formation_anchor: None,
            },
            apply_project_sound_changes: false,
        })
        .expect("preview suffix derivation");
    assert_eq!(deriv.derived_spelling, "talen");
    assert_eq!(deriv.segmented_spelling, "tal-en");
    assert_eq!(deriv.gloss_zh, "星之城");
    assert_eq!(deriv.gloss_en, "city of star");
    assert_eq!(
        deriv.underlying_segments,
        Some(vec![
            "t".into(),
            "a".into(),
            "l".into(),
            "e".into(),
            "n".into()
        ])
    );
    assert_eq!(deriv.morpheme_spans.len(), 2);
    assert_eq!(deriv.morpheme_spans[0].start, 0);
    assert_eq!(deriv.morpheme_spans[0].end, 3);
    assert_eq!(deriv.morpheme_spans[1].start, 3);
    assert_eq!(deriv.morpheme_spans[1].end, 5);
    assert_eq!(deriv.preview_new_lexeme_count, 0);

    // 2. Compound: `tal` + `mir` -> `talmir`
    let comp = session
        .preview_word_formation(&PreviewWordFormationRequest {
            base_lexeme_id: tal_id.clone(),
            second_lexeme_id: Some(mir_id.clone()),
            override_base_spelling: None,
            override_base_ipa: None,
            override_second_spelling: None,
            override_second_ipa: None,
            rule: WordFormationRule {
                id: "wf_comp".into(),
                kind: WordFormationKind::Compound,
                result_pos: "noun".into(),
                affix_segments: None,
                affix_spelling: String::new(),
                gloss_template_zh: "观{base}".into(),
                gloss_template_en: "{base}-gazer".into(),
                formation_anchor: None,
            },
            apply_project_sound_changes: false,
        })
        .expect("preview compound");
    assert_eq!(comp.derived_spelling, "talmir");
    assert_eq!(comp.segmented_spelling, "tal+mir");
    assert_eq!(comp.source_lexeme_ids, vec![tal_id.clone(), mir_id.clone()]);
    assert_eq!(comp.preview_new_lexeme_count, 0);

    // 3. Derivation DAG cycle rejection vs valid diamond DAG
    let a = LexemeId::new("lex_a").unwrap();
    let b = LexemeId::new("lex_b").unwrap();
    let c = LexemeId::new("lex_c").unwrap();
    let d = LexemeId::new("lex_d").unwrap();
    let cycle_err =
        validate_derivation_dag(&[(a.clone(), vec![b.clone()]), (b.clone(), vec![a.clone()])])
            .expect_err("must reject A -> B -> A cycle");
    assert_eq!(cycle_err.code, DiagnosticCode::TimelineCycleDetected);
    let self_err = validate_derivation_dag(&[(a.clone(), vec![a.clone()])])
        .expect_err("must reject A -> A self-loop");
    assert_eq!(self_err.code, DiagnosticCode::TimelineCycleDetected);
    validate_derivation_dag(&[
        (b.clone(), vec![a.clone()]),
        (c.clone(), vec![a.clone()]),
        (d.clone(), vec![b.clone(), c.clone()]),
    ])
    .expect("diamond DAG must be allowed");

    // 4. Zero DB write & E1 immutability check
    let snap_after = session.snapshot().expect("snap after");
    assert_eq!(snap_before.current_revision, snap_after.current_revision);
    assert_eq!(snap_before.lexemes.len(), snap_after.lexemes.len());
    assert_eq!(
        snap_after.editions[0].snapshot_json,
        e1_before.snapshot_json
    );

    let _ = session.close_project();
    let _ = std::fs::remove_file(&db);
}

#[test]
fn w3_c31_historical_formation_era_ati_atim_and_late_post_apocope_derivation() {
    let evt_apocope = EventId::new("evt_apocope").expect("evt");
    let stage = HistoricalStage {
        id: StageId::new("stg_classical").expect("stg"),
        lect_id: LectId::new("lect_main").expect("lect"),
        label: "Classical".into(),
        event_order: vec![evt_apocope.clone()],
    };
    let vowels: BTreeSet<String> = ["a", "e", "i", "o", "u"]
        .into_iter()
        .map(String::from)
        .collect();
    let rule = SoundChangeRule::parse_minimal(
        RuleId::new("rul_apocope").expect("rul"),
        evt_apocope.clone(),
        "i -> 0 / * _ #",
        &vowels,
    )
    .expect("parse apocope");
    let variant = VariantRuleSet {
        rules: vec![rule],
        paused_events: Default::default(),
    };
    let choices = AuthorChoices::default();
    let evo = MorphologyEvolutionContext {
        stage: &stage,
        variant: &variant,
        choices: &choices,
    };

    // Ancient inflected paradigm (`StageStart`): SG `ati` -> `/a t/`, PL `atim` -> `/a t i m/`!
    let ancient_spec = InflectionParadigmSpec {
        scheme_id: "c31_ancient".into(),
        scheme_label_zh: "古期变格".into(),
        scheme_label_en: "Ancient Inflection".into(),
        lexeme_id: LexemeId::new("lex_ati").unwrap(),
        citation_spelling: "ati".into(),
        pos: "noun".into(),
        paradigm_class: None,
        stems: vec![StemSpec {
            id: "stem_ati".into(),
            spelling: "ati".into(),
            segments: Some(vec!["a".into(), "t".into(), "i".into()]),
            realized_features: BTreeMap::new(),
            priority: 0,
        }],
        axes: vec![ParadigmAxis {
            feature_key: "number".into(),
            label_zh: "数".into(),
            label_en: "Number".into(),
            values: vec![
                ParadigmAxisValue {
                    key: "sg".into(),
                    label_zh: "单数".into(),
                    label_en: "SG".into(),
                },
                ParadigmAxisValue {
                    key: "pl".into(),
                    label_zh: "复数".into(),
                    label_en: "PL".into(),
                },
            ],
        }],
        rules: vec![
            RealizationRule {
                id: "sg_zero".into(),
                pos_scope: vec![],
                paradigm_class: None,
                feature_set: fmap(&[("number", "sg")]),
                position: AffixPosition::Suffix,
                slot_order: 1,
                stem_id: None,
                segments: Some(vec![]),
                spelling_piece: String::new(),
                right_segments: None,
                right_spelling_piece: None,
                condition: None,
                priority: 10,
                variant_tag: None,
            },
            RealizationRule {
                id: "pl_m".into(),
                pos_scope: vec![],
                paradigm_class: None,
                feature_set: fmap(&[("number", "pl")]),
                position: AffixPosition::Suffix,
                slot_order: 1,
                stem_id: None,
                segments: Some(vec!["m".into()]),
                spelling_piece: "m".into(),
                right_segments: None,
                right_spelling_piece: None,
                condition: None,
                priority: 10,
                variant_tag: None,
            },
        ],
        forbidden_cells: vec![],
        exceptions: vec![],
        formation_anchor: Some(FormationAnchor::StageStart),
    };

    let ancient_preview =
        evaluate_inflection_paradigm(&ancient_spec, Some(&evo)).expect("eval ancient");
    let sg_cell = ancient_preview
        .cells
        .iter()
        .find(|c| c.features.get("number").map(String::as_str) == Some("sg"))
        .unwrap();
    let pl_cell = ancient_preview
        .cells
        .iter()
        .find(|c| c.features.get("number").map(String::as_str) == Some("pl"))
        .unwrap();

    assert_eq!(sg_cell.evolved_segments, Some(vec!["a".into(), "t".into()]));
    assert_eq!(
        pl_cell.evolved_segments,
        Some(vec!["a".into(), "t".into(), "i".into(), "m".into()])
    );

    // Post-apocope late derivation (`After(evt_apocope)`): `at + -i` -> `ati` stays `/a t i/`!
    let late_deriv = evaluate_word_formation(
        &WordFormationInput {
            base_lexeme_id: LexemeId::new("lex_at").unwrap(),
            base_spelling: "at".into(),
            base_segments: Some(vec!["a".into(), "t".into()]),
            base_pos: "noun".into(),
            base_gloss_zh: Some("旧词".into()),
            base_gloss_en: Some("root".into()),
            second_lexeme_id: None,
            second_spelling: None,
            second_segments: None,
            second_gloss_zh: None,
            second_gloss_en: None,
            rule: WordFormationRule {
                id: "wf_late_i".into(),
                kind: WordFormationKind::SuffixDerivation,
                result_pos: "noun".into(),
                affix_segments: Some(vec!["i".into()]),
                affix_spelling: "i".into(),
                gloss_template_zh: String::new(),
                gloss_template_en: String::new(),
                formation_anchor: Some(FormationAnchor::After(evt_apocope)),
            },
        },
        Some(&evo),
    )
    .expect("eval late derivation");
    assert_eq!(
        late_deriv.evolved_segments,
        Some(vec!["a".into(), "t".into(), "i".into()])
    );
}

#[test]
fn w3_allomorph_vowel_harmony_exception_forbidden_conflict_variants_and_missing_ipa() {
    let vowels: Vec<String> = ["a", "e", "i", "o", "u"]
        .iter()
        .map(|s| s.to_string())
        .collect();

    // 1. Vowel harmony + WholeWordException + ForbiddenCell + MissingRule + Coexisting Variants
    let spec = InflectionParadigmSpec {
        scheme_id: "harmony_full".into(),
        scheme_label_zh: "元音和谐与例外".into(),
        scheme_label_en: "Vowel Harmony & Exceptions".into(),
        lexeme_id: LexemeId::new("lex_talon").unwrap(),
        citation_spelling: "talon".into(),
        pos: "noun".into(),
        paradigm_class: None,
        stems: vec![StemSpec {
            id: "stem_base".into(),
            spelling: "talon".into(),
            segments: Some(vec![
                "t".into(),
                "a".into(),
                "l".into(),
                "o".into(),
                "n".into(),
            ]),
            realized_features: BTreeMap::new(),
            priority: 0,
        }],
        axes: vec![ParadigmAxis {
            feature_key: "case".into(),
            label_zh: "格".into(),
            label_en: "Case".into(),
            values: vec![
                ParadigmAxisValue {
                    key: "pl".into(),
                    label_zh: "复".into(),
                    label_en: "PL".into(),
                },
                ParadigmAxisValue {
                    key: "voc".into(),
                    label_zh: "呼".into(),
                    label_en: "VOC".into(),
                },
                ParadigmAxisValue {
                    key: "gen".into(),
                    label_zh: "属".into(),
                    label_en: "GEN".into(),
                },
                ParadigmAxisValue {
                    key: "dat".into(),
                    label_zh: "与".into(),
                    label_en: "DAT".into(),
                },
                ParadigmAxisValue {
                    key: "ins".into(),
                    label_zh: "具".into(),
                    label_en: "INS".into(),
                },
            ],
        }],
        rules: vec![
            RealizationRule {
                id: "pl_back".into(),
                pos_scope: vec![],
                paradigm_class: None,
                feature_set: fmap(&[("case", "pl")]),
                position: AffixPosition::Suffix,
                slot_order: 1,
                stem_id: None,
                segments: Some(vec!["l".into(), "a".into(), "r".into()]),
                spelling_piece: "lar".into(),
                right_segments: None,
                right_spelling_piece: None,
                condition: Some(AllomorphCondition::StemLastVowelIn {
                    vowel_inventory: vowels.clone(),
                    matching_vowels: vec!["a".into(), "o".into(), "u".into()],
                }),
                priority: 10,
                variant_tag: None,
            },
            RealizationRule {
                id: "pl_front".into(),
                pos_scope: vec![],
                paradigm_class: None,
                feature_set: fmap(&[("case", "pl")]),
                position: AffixPosition::Suffix,
                slot_order: 1,
                stem_id: None,
                segments: Some(vec!["l".into(), "e".into(), "r".into()]),
                spelling_piece: "ler".into(),
                right_segments: None,
                right_spelling_piece: None,
                condition: Some(AllomorphCondition::StemLastVowelIn {
                    vowel_inventory: vowels.clone(),
                    matching_vowels: vec!["e".into(), "i".into()],
                }),
                priority: 10,
                variant_tag: None,
            },
            // Productive rule for GEN, overridden by WholeWordException below!
            RealizationRule {
                id: "gen_reg".into(),
                pos_scope: vec![],
                paradigm_class: None,
                feature_set: fmap(&[("case", "gen")]),
                position: AffixPosition::Suffix,
                slot_order: 1,
                stem_id: None,
                segments: Some(vec!["i".into(), "n".into()]),
                spelling_piece: "in".into(),
                right_segments: None,
                right_spelling_piece: None,
                condition: None,
                priority: 10,
                variant_tag: None,
            },
            // Explicit coexisting doublets for DAT (`literary` vs `colloquial`)
            RealizationRule {
                id: "dat_lit".into(),
                pos_scope: vec![],
                paradigm_class: None,
                feature_set: fmap(&[("case", "dat")]),
                position: AffixPosition::Suffix,
                slot_order: 1,
                stem_id: None,
                segments: Some(vec!["a".into(), "n".into()]),
                spelling_piece: "an".into(),
                right_segments: None,
                right_spelling_piece: None,
                condition: None,
                priority: 10,
                variant_tag: Some("literary".into()),
            },
            RealizationRule {
                id: "dat_col".into(),
                pos_scope: vec![],
                paradigm_class: None,
                feature_set: fmap(&[("case", "dat")]),
                position: AffixPosition::Suffix,
                slot_order: 1,
                stem_id: None,
                segments: Some(vec!["a".into()]),
                spelling_piece: "a".into(),
                right_segments: None,
                right_spelling_piece: None,
                condition: None,
                priority: 10,
                variant_tag: Some("colloquial".into()),
            },
        ],
        forbidden_cells: vec![ForbiddenCellSpec {
            feature_bundle: fmap(&[("case", "voc")]),
            reason: "inanimate_no_vocative".into(),
        }],
        exceptions: vec![WholeWordException {
            feature_bundle: fmap(&[("case", "gen")]),
            stage_id: None,
            segments: Some(vec![
                "t".into(),
                "a".into(),
                "l".into(),
                "n".into(),
                "o".into(),
            ]),
            spelling: "talno".into(),
            note: Some("irregular syncopated genitive".into()),
            variant_tag: None,
        }],
        formation_anchor: None,
    };

    let preview = evaluate_inflection_paradigm(&spec, None).expect("eval harmony");
    let by_case = |k: &str| {
        preview
            .cells
            .iter()
            .find(|c| c.features.get("case").map(String::as_str) == Some(k))
            .unwrap()
    };

    // Back vowel `o` selects `-lar` -> `talonlar`
    assert_eq!(by_case("pl").surface_spelling.as_deref(), Some("talonlar"));
    // Forbidden VOC
    assert!(matches!(
        by_case("voc").status,
        CellStatus::ForbiddenCell { .. }
    ));
    // WholeWordException wins AND keeps productive rule prediction `talonin`!
    let gen = by_case("gen");
    assert!(gen.is_exception);
    assert_eq!(gen.surface_spelling.as_deref(), Some("talno"));
    assert_eq!(gen.rule_predicted_spelling.as_deref(), Some("talonin"));
    // Coexisting literary + colloquial variants on DAT
    let dat = by_case("dat");
    assert!(matches!(dat.status, CellStatus::Realized { .. }));
    assert_eq!(dat.alternate_variants.len(), 1);
    // Missing rule on INS
    assert!(matches!(
        by_case("ins").status,
        CellStatus::MissingRule { .. }
    ));

    // 2. Missing stem IPA MUST report PendingUnknownInput (NEVER fabricate IPA!)
    let mut no_ipa_spec = spec.clone();
    no_ipa_spec.stems[0].segments = None;
    let no_ipa_preview = evaluate_inflection_paradigm(&no_ipa_spec, None).expect("eval no ipa");
    let no_ipa_pl = no_ipa_preview
        .cells
        .iter()
        .find(|c| c.features.get("case").map(String::as_str) == Some("pl"))
        .unwrap();
    assert!(matches!(
        no_ipa_pl.status,
        CellStatus::PendingUnknownInput { .. }
    ));
    assert_eq!(no_ipa_pl.underlying_segments, None);

    // 3. Same-priority un-tagged competing rules MUST report PriorityConflict (never silently pick one!)
    let mut conflict_spec = spec.clone();
    conflict_spec.rules.push(RealizationRule {
        id: "ins_a".into(),
        pos_scope: vec![],
        paradigm_class: None,
        feature_set: fmap(&[("case", "ins")]),
        position: AffixPosition::Suffix,
        slot_order: 1,
        stem_id: None,
        segments: Some(vec!["k".into(), "a".into()]),
        spelling_piece: "ka".into(),
        right_segments: None,
        right_spelling_piece: None,
        condition: None,
        priority: 10,
        variant_tag: None,
    });
    conflict_spec.rules.push(RealizationRule {
        id: "ins_b".into(),
        pos_scope: vec![],
        paradigm_class: None,
        feature_set: fmap(&[("case", "ins")]),
        position: AffixPosition::Suffix,
        slot_order: 1,
        stem_id: None,
        segments: Some(vec!["t".into(), "a".into()]),
        spelling_piece: "ta".into(),
        right_segments: None,
        right_spelling_piece: None,
        condition: None,
        priority: 10,
        variant_tag: None,
    });
    let conflict_preview =
        evaluate_inflection_paradigm(&conflict_spec, None).expect("eval conflict");
    let conflict_ins = conflict_preview
        .cells
        .iter()
        .find(|c| c.features.get("case").map(String::as_str) == Some("ins"))
        .unwrap();
    assert!(matches!(
        conflict_ins.status,
        CellStatus::PriorityConflict { ref rule_ids } if rule_ids.len() == 2
    ));
}
