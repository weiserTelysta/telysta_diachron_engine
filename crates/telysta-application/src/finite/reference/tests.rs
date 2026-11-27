//! Full-relation projection tests over actual validated aggregates. Filesystem
//! and closed JSON use cases are independently covered by reference_application.
use telysta_core::{
    execution_identity::{OperationId, ProjectId, RunId},
    finite::*,
    preview::{
        history::SpellingMode,
        lexical::{reference::*, *},
        phonology::Segment,
        Polarity, Predicate, ProfileId, SpeechAct, Tense,
    },
};
const PROFILES: [ProfileId; 2] = [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1];
fn authority() -> FiniteAuthorityHash {
    FiniteAuthorityHash::parse("a".repeat(64)).unwrap()
}
fn root(profile: ProfileId) -> (FiniteProject, FiniteRequest) {
    let r = FiniteRequest::new(
        ProjectId::new("reference-save").unwrap(),
        LanguageId::new("reference-save").unwrap(),
        "root",
        OperationId::new("root").unwrap(),
        RunId::new("root").unwrap(),
        None,
        None,
        "root",
        FiniteCommand::Language {
            action: LanguageAction::CreateRoot {
                spec: RootSpec::for_profile(profile, 42, "reference test", SpellingMode::Phonemic)
                    .unwrap(),
            },
            sample_changes: vec![SampleChange::Add {
                id: "unknown".into(),
                input: SampleInput::SurfaceText {
                    text: "telysta".into(),
                },
                annotation: "original source".into(),
                source: SourceBinding::BindToResult,
            }],
        },
    )
    .unwrap();
    (
        FiniteTransaction::create(r.clone()).unwrap().into_project(),
        r,
    )
}
fn command(action: LanguageAction) -> FiniteCommand {
    FiniteCommand::Language {
        action,
        sample_changes: vec![],
    }
}
fn request(p: &FiniteProject, key: &str, c: FiniteCommand) -> FiniteRequest {
    FiniteRequest::reference_request(
        p,
        authority(),
        key,
        OperationId::new(key).unwrap(),
        RunId::new(key).unwrap(),
        "作者决定",
        c,
    )
    .unwrap()
}
fn apply(p: &FiniteProject, key: &str, c: FiniteCommand) -> FiniteProject {
    FiniteTransaction::apply(p, request(p, key, c))
        .unwrap()
        .into_project()
}
fn actor(p: &FiniteProject, key: &str) -> ReferentId {
    ReferentId::new(p.project_id().clone(), key).unwrap()
}
fn lexeme(p: &FiniteProject, key: &str) -> LexemeId {
    LexemeId::new(p.language_id().clone(), key).unwrap()
}
fn declare(p: &FiniteProject, key: &str) -> FiniteProject {
    apply(
        p,
        &format!("declare-{key}"),
        FiniteCommand::ReferenceWorkspace {
            action: ReferenceWorkspaceAction::DeclareReferent {
                id: actor(p, key),
                label: key.into(),
                definition: format!("资料{key}"),
            },
        },
    )
}
fn pair(p: &FiniteProject, key: &str) -> DeicticWords {
    DeicticWords {
        speaker: DeicticWordInput {
            id: lexeme(p, &format!("{key}-speaker")),
            phones: vec![Segment::A, Segment::L, Segment::A],
            animate: true,
        },
        addressee: DeicticWordInput {
            id: lexeme(p, &format!("{key}-addressee")),
            phones: vec![Segment::U, Segment::T, Segment::U],
            animate: true,
        },
    }
}
fn enable(p: &FiniteProject) -> FiniteProject {
    let r = FiniteRequest::lexical_request(
        p,
        authority(),
        "lexicon",
        OperationId::new("lexicon").unwrap(),
        RunId::new("lexicon").unwrap(),
        "enable lexicon",
        command(LanguageAction::EnableLexicon {
            spec: LexicalContract::current(),
        }),
    )
    .unwrap();
    let p = FiniteTransaction::apply(p, r).unwrap().into_project();
    apply(
        &p,
        "enable-reference",
        command(LanguageAction::EnableReference {
            spec: ReferenceContract::current(),
            pronouns: Some(pair(&p, "initial")),
        }),
    )
}
fn prepared(profile: ProfileId) -> FiniteProject {
    let (p, _) = root(profile);
    let p = enable(&p);
    let p = declare(&p, "a");
    declare(&p, "b")
}
fn context(p: &FiniteProject, speaker: &str) -> ContextInput {
    ContextInput {
        speaker: Some(actor(p, speaker)),
        addressee: Some(actor(p, if speaker == "a" { "b" } else { "a" })),
        names: vec![],
    }
}
fn meaning(p: &FiniteProject) -> ReferenceMeaning {
    ReferenceMeaning {
        subject: Mention::Deictic {
            role: DeicticRole::Speaker,
        },
        predicate: p.lexical_component().unwrap().predicate(Predicate::See),
        object: Some(Mention::Deictic {
            role: DeicticRole::Addressee,
        }),
        tense: Tense::Past,
        polarity: Polarity::Negative,
        speech_act: SpeechAct::Statement,
    }
}
fn input(p: &FiniteProject, speaker: &str) -> SampleInput {
    SampleInput::ReferenceMeaningRequest {
        meaning: Box::new(meaning(p)),
        context: context(p, speaker),
    }
}
fn scene(
    p: &FiniteProject,
    source: &str,
    speaker: &str,
    expected: Option<SceneRevisionId>,
) -> FiniteCommand {
    FiniteCommand::ReferenceWorkspace {
        action: ReferenceWorkspaceAction::SaveScene {
            request: SaveScene {
                id: SceneId::new(p.project_id().clone(), "scene").unwrap(),
                expected_revision: expected,
                label: "双角色".into(),
                annotation: "author notes".into(),
                lines: vec![SceneLineRequest {
                    id: LineId::new(p.project_id().clone(), "line").unwrap(),
                    source: SceneSource::NewSource {
                        source: NewSceneSource {
                            id: source.into(),
                            input: input(p, speaker),
                            annotation: "exact source".into(),
                            source: SourceBinding::BindToResult,
                        },
                    },
                }],
            },
        },
    }
}
fn replay(p: &FiniteProject) {
    let loaded = FiniteProject::load_objects(&p.objects()).unwrap();
    assert_eq!(loaded.objects(), p.objects());
    assert_eq!(
        loaded.current_samples().unwrap(),
        p.current_samples().unwrap()
    );
}

use crate::finite::reference as projection;
use telysta_core::preview::{Lexeme, Meaning, Noun, NounPhrase, Number};

#[test]
fn v8_projection_reads_original_scene_context_and_actual_inactive_heads() {
    for profile in PROFILES {
        let p = prepared(profile);
        let lexical_head = p
            .revisions()
            .iter()
            .find(|r| matches!(r.action, LanguageAction::EnableLexicon { .. }))
            .unwrap()
            .head
            .clone();
        let root_head = p.revisions()[0].head.clone();
        let p = apply(&p, "projection-scene", scene(&p, "original-a", "a", None));
        let source = p
            .resolve_source_record("original-a")
            .unwrap()
            .unwrap()
            .clone();
        let id = actor(&p, "a");
        let expected_revision = p
            .reference_workspace()
            .unwrap()
            .referent(&id)
            .unwrap()
            .id
            .clone();
        let p = apply(
            &p,
            "projection-rename",
            FiniteCommand::ReferenceWorkspace {
                action: ReferenceWorkspaceAction::UpdateReferent {
                    id,
                    expected_revision,
                    label: "changed label".into(),
                    definition: "new world data".into(),
                },
            },
        );
        let revision = p
            .reference_workspace()
            .unwrap()
            .scene_revisions()
            .last()
            .unwrap()
            .id
            .clone();
        let p = apply(
            &p,
            "projection-context-edit",
            scene(&p, "edited-b", "b", Some(revision)),
        );
        for (source_id, speaker) in [("original-a", "a"), ("edited-b", "b")] {
            let view = projection::evaluate_source(&p, p.head(), source_id).unwrap();
            assert_eq!(
                view.evaluation,
                p.evaluate_source_at(source_id, p.head()).unwrap()
            );
            let projection::SentencePlan::Reference { utterance } =
                &view.sentence.as_ref().unwrap().plan
            else {
                panic!("full Reference plan required")
            };
            assert_eq!(utterance.subject_referent, Some(actor(&p, speaker)));
            assert!(matches!(
                view.reading,
                Some(projection::ReadingView::Reference { .. })
            ));
        }
        assert_eq!(
            p.resolve_source_record("original-a").unwrap().unwrap(),
            &source
        );
        let current = projection::evaluate_source(&p, p.head(), "original-a").unwrap();
        assert_eq!(current.input, source.input);
        assert_eq!(current.evaluation, source.original_evaluation);
        let p = apply(
            &p,
            "projection-old-branch",
            FiniteCommand::ForkBranch {
                branch_id: BranchId::parse("projection-old").unwrap(),
                label: "old".into(),
                source_branch: BranchId::main(),
                source_head: lexical_head,
            },
        );
        let gap = projection::evaluate_source(&p, p.head(), "original-a").unwrap();
        assert_eq!(
            gap.evaluation,
            SampleEvaluation::Gap {
                code: SampleGap::ReferenceLayerNotEnabled
            }
        );
        assert!(gap.sentence.is_none() && gap.reading.is_none());
        let legacy = SampleInput::MeaningRequest {
            meaning: Meaning {
                subject: NounPhrase {
                    noun: Noun::Person,
                    number: Number::Singular,
                },
                predicate: Predicate::Sleep,
                object: None,
                tense: Tense::Present,
                polarity: Polarity::Positive,
                speech_act: SpeechAct::Statement,
            },
        };
        let lexical = projection::evaluate(&p, p.head(), &legacy).unwrap();
        assert!(matches!(
            lexical.sentence.unwrap().plan,
            projection::SentencePlan::Lexical { .. }
        ));
        let bootstrap = projection::evaluate(&p, &root_head, &legacy).unwrap();
        assert!(matches!(
            bootstrap.sentence.unwrap().plan,
            projection::SentencePlan::Bootstrap { .. }
        ));
        assert!(projection::evaluate_source(&p, p.head(), "never-saved").is_err());
        replay(&p);
    }
}

#[test]
fn v8_projection_never_uses_lexical_component_to_hide_reference_ambiguity() {
    for profile in PROFILES {
        let p = prepared(profile);
        let name = lexeme(&p, "person-name");
        let nominal = NominalExpr::Sense {
            sense: SenseRef::Builtin {
                id: p.lexeme_id(Lexeme::Noun(Noun::Person)),
            },
        };
        let p = apply(
            &p,
            "projection-name",
            command(LanguageAction::CoinName {
                request: CoinName {
                    id: name.clone(),
                    formation: NameFormation::FromNominal {
                        expression: nominal.clone(),
                    },
                    animate: true,
                    label: "person-shaped name".into(),
                    definition: "distinct name identity".into(),
                },
            }),
        );
        let mut ctx = context(&p, "a");
        ctx.names.push(NamingBinding {
            name,
            referent: actor(&p, "a"),
        });
        let m = ReferenceMeaning {
            subject: Mention::Common {
                phrase: LexicalNounPhrase {
                    nominal,
                    number: Number::Singular,
                },
            },
            predicate: p.lexical_component().unwrap().predicate(Predicate::Sleep),
            object: None,
            tense: Tense::Present,
            polarity: Polarity::Positive,
            speech_act: SpeechAct::Statement,
        };
        let view = projection::evaluate(
            &p,
            p.head(),
            &SampleInput::ReferenceMeaningRequest {
                meaning: Box::new(m),
                context: ctx.clone(),
            },
        )
        .unwrap();
        assert!(matches!(view.evaluation, SampleEvaluation::Accepted { .. }));
        assert_eq!(
            view.reading,
            Some(projection::ReadingView::Gap {
                code: SampleGap::AmbiguousSurface
            })
        );
        let text = view.sentence.unwrap().surface;
        assert!(p.lexical_component().unwrap().analyze(&text).is_ok());
        let raw = projection::evaluate(
            &p,
            p.head(),
            &SampleInput::ReferenceSurfaceText { text, context: ctx },
        )
        .unwrap();
        assert_eq!(
            raw.evaluation,
            SampleEvaluation::Gap {
                code: SampleGap::AmbiguousSurface
            }
        );
        assert!(raw.sentence.is_none() && raw.reading.is_none());
    }
}

fn project_report(p: FiniteProject) -> projection::ProjectReport {
    projection::project(&telysta_storage::finite::LoadedFiniteProject {
        project: p,
        authority: authority(),
    })
    .unwrap()
}
fn subject(view: &projection::EvaluationView) -> Option<ReferentId> {
    match &view.sentence.as_ref()?.plan {
        projection::SentencePlan::Reference { utterance } => utterance.subject_referent.clone(),
        _ => None,
    }
}
#[test]
fn v8_project_preserves_raw_source_a_intent_b_and_removed_line_history() {
    for profile in PROFILES {
        let p = prepared(profile);
        let lexical_head = p
            .revisions()
            .iter()
            .find(|r| matches!(r.action, LanguageAction::EnableLexicon { .. }))
            .unwrap()
            .head
            .clone();
        let ctx = ReferenceContext::new(
            p.project_id().clone(),
            &[actor(&p, "a"), actor(&p, "b")],
            context(&p, "a"),
        )
        .unwrap();
        let text = p
            .reference_language()
            .unwrap()
            .realize(&meaning(&p), &ctx)
            .unwrap()
            .surface();
        let mut save = scene(&p, "raw-a", "a", None);
        let FiniteCommand::ReferenceWorkspace {
            action: ReferenceWorkspaceAction::SaveScene { request },
        } = &mut save
        else {
            panic!()
        };
        let SceneSource::NewSource { source } = &mut request.lines[0].source else {
            panic!()
        };
        source.input = SampleInput::ReferenceSurfaceText {
            text,
            context: context(&p, "a"),
        };
        let p = apply(&p, "report-raw-source", save);
        let saved = p.resolve_source_record("raw-a").unwrap().unwrap().clone();
        let id = actor(&p, "a");
        let expected_revision = p
            .reference_workspace()
            .unwrap()
            .referent(&id)
            .unwrap()
            .id
            .clone();
        let p = apply(
            &p,
            "report-rename",
            FiniteCommand::ReferenceWorkspace {
                action: ReferenceWorkspaceAction::UpdateReferent {
                    id,
                    expected_revision,
                    label: "renamed-a".into(),
                    definition: "new data".into(),
                },
            },
        );
        let p = apply(
            &p,
            "report-intent",
            FiniteCommand::CanonConfirm {
                id: CanonId::parse("intent-b").unwrap(),
                sample_id: saved.id.clone(),
                expected_source_hash: canon_source_hash(&saved),
                binding: CanonBinding::ReferenceMeaning {
                    meaning: Box::new(meaning(&p)),
                    context: context(&p, "b"),
                },
            },
        );
        let revision = p
            .reference_workspace()
            .unwrap()
            .scene_revisions()
            .last()
            .unwrap()
            .id
            .clone();
        let p = apply(
            &p,
            "report-edit",
            scene(&p, "edited-b", "b", Some(revision)),
        );
        let report = project_report(p.clone());
        assert_eq!(report.scenes[0].lines[0].source_id, "edited-b");
        assert_eq!(report.scene_history.len(), 2);
        let old = report
            .sources
            .iter()
            .find(|s| s.source.id == "raw-a")
            .unwrap();
        assert!(!old.working && old.retained_by_scene);
        assert_eq!(old.source, saved);
        assert_eq!(subject(&old.current_view), Some(actor(&p, "a")));
        let canon = &report.canon.active[0];
        assert_eq!(subject(&canon.current_source), Some(actor(&p, "a")));
        let projection::IntentView::Meaning { value } = &canon.intent else {
            panic!()
        };
        assert_eq!(subject(value), Some(actor(&p, "b")));
        assert_eq!(
            canon
                .confirmation
                .source
                .source_reference_context
                .as_ref()
                .unwrap()
                .referents[0]
                .label,
            "a"
        );
        assert_eq!(
            canon
                .confirmation
                .intent_context_snapshot
                .as_ref()
                .unwrap()
                .referents[0]
                .label,
            "renamed-a"
        );
        let mut delete = scene(&p, "unused", "a", Some(report.scenes[0].id.clone()));
        let FiniteCommand::ReferenceWorkspace {
            action: ReferenceWorkspaceAction::SaveScene { request },
        } = &mut delete
        else {
            panic!()
        };
        request.lines.clear();
        let p = apply(&p, "report-remove-line", delete);
        let report = project_report(p.clone());
        assert!(report.scenes[0].lines.is_empty());
        assert_eq!(report.scene_history.len(), 3);
        assert!(report.sources.iter().any(|s| s.source.id == "raw-a"));
        let p = apply(
            &p,
            "report-old",
            FiniteCommand::ForkBranch {
                branch_id: BranchId::parse("report-old").unwrap(),
                label: "old".into(),
                source_branch: BranchId::main(),
                source_head: lexical_head,
            },
        );
        let report = project_report(p);
        assert!(!report.catalog.reference_enabled);
        assert!(report.catalog.names.is_empty() && report.catalog.deictic_words.is_empty());
        assert_eq!(report.referents.len(), 2);
        assert!(matches!(
            report.canon.active[0].current_source.evaluation,
            SampleEvaluation::Gap {
                code: SampleGap::ReferenceLayerNotEnabled
            }
        ));
        let projection::IntentView::Meaning { value } = &report.canon.active[0].intent else {
            panic!()
        };
        assert!(matches!(
            value.evaluation,
            SampleEvaluation::Gap {
                code: SampleGap::ReferenceLayerNotEnabled
            }
        ));
    }
}
#[test]
fn v8_project_catalog_peers_cross_ordinary_name_and_active_deictic_classes() {
    for profile in PROFILES {
        let p = prepared(profile);
        let name = lexeme(&p, "catalog-name");
        let person = SenseRef::Builtin {
            id: p.lexeme_id(Lexeme::Noun(Noun::Person)),
        };
        let p = apply(
            &p,
            "catalog-name",
            command(LanguageAction::CoinName {
                request: CoinName {
                    id: name.clone(),
                    formation: NameFormation::FromNominal {
                        expression: NominalExpr::Sense {
                            sense: person.clone(),
                        },
                    },
                    animate: true,
                    label: "person name".into(),
                    definition: "proper name".into(),
                },
            }),
        );
        let phones = p
            .reference_language()
            .unwrap()
            .name_word(&name)
            .unwrap()
            .parts
            .into_iter()
            .flatten()
            .collect();
        let mut words = pair(&p, "catalog-replacement");
        words.speaker.phones = phones;
        let speaker_id = words.speaker.id.clone();
        let p = apply(
            &p,
            "catalog-role",
            command(LanguageAction::SetDeicticWords { pair: Some(words) }),
        );
        let report = serde_json::to_value(project_report(p.clone())).unwrap();
        let entry = report["catalog"]["lexicalComponent"]["senses"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["reference"] == serde_json::to_value(&person).unwrap())
            .unwrap();
        let peers = entry["singular"]["homographs"].as_array().unwrap();
        assert!(
            peers
                .iter()
                .any(|p| p["kind"] == "name"
                    && p["reference"] == serde_json::to_value(&name).unwrap())
        );
        assert!(peers.iter().any(|p| p["kind"] == "deictic"
            && p["reference"] == serde_json::to_value(&speaker_id).unwrap()));
        let names = report["catalog"]["names"].as_array().unwrap();
        assert_eq!(names.len(), 1);
        assert!(names[0]["form"]["homographs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["kind"] == "noun"
                && p["reference"] == serde_json::to_value(&person).unwrap()
                && p["number"] == "Singular"));
        assert_eq!(
            report["catalog"]["deicticWords"].as_array().unwrap().len(),
            2
        );
        assert_eq!(
            report["catalog"]["referenceEvidence"]["allDeicticBirthPlans"]
                .as_array()
                .unwrap()
                .len(),
            4
        );
    }
}

#[test]
fn v8_impact_keeps_adapted_meaning_and_reading_equal_across_layer_activation() {
    fn accepted(attempt: &Option<projection::EvaluationAttempt>) -> &projection::EvaluationView {
        let Some(projection::EvaluationAttempt::View { value }) = attempt else {
            panic!("the requested witness must be evaluated")
        };
        assert!(matches!(
            value.evaluation,
            SampleEvaluation::Accepted { .. }
        ));
        assert!(value.reading.is_some());
        value
    }
    for profile in PROFILES {
        let (p, _) = root(profile);
        let input = SampleInput::MeaningRequest {
            meaning: Meaning {
                subject: NounPhrase {
                    noun: Noun::Person,
                    number: Number::Singular,
                },
                predicate: Predicate::Sleep,
                object: None,
                tense: Tense::Present,
                polarity: Polarity::Positive,
                speech_act: SpeechAct::Statement,
            },
        };
        let loaded = telysta_storage::finite::LoadedFiniteProject {
            project: p.clone(),
            authority: authority(),
        };
        let req = FiniteRequest::lexical_request(
            &p,
            authority(),
            "bridge-lexical",
            OperationId::new("bridge-lexical").unwrap(),
            RunId::new("bridge-lexical").unwrap(),
            "enable",
            command(LanguageAction::EnableLexicon {
                spec: LexicalContract::current(),
            }),
        )
        .unwrap();
        let impact = projection::preview_change(&loaded, req.clone(), Some(&input)).unwrap();
        assert!(matches!(
            accepted(&impact.witness_before)
                .sentence
                .as_ref()
                .unwrap()
                .plan,
            projection::SentencePlan::Bootstrap { .. }
        ));
        assert!(matches!(
            accepted(&impact.witness_after)
                .sentence
                .as_ref()
                .unwrap()
                .plan,
            projection::SentencePlan::Lexical { .. }
        ));
        assert!(
            impact.witness_changes.is_empty(),
            "representation-only activation: {:?}",
            impact.witness_changes
        );
        let p = FiniteTransaction::apply(&p, req).unwrap().into_project();
        let loaded = telysta_storage::finite::LoadedFiniteProject {
            project: p.clone(),
            authority: authority(),
        };
        let req = request(
            &p,
            "bridge-reference",
            command(LanguageAction::EnableReference {
                spec: ReferenceContract::current(),
                pronouns: None,
            }),
        );
        let impact = projection::preview_change(&loaded, req, Some(&input)).unwrap();
        assert!(matches!(
            accepted(&impact.witness_before)
                .sentence
                .as_ref()
                .unwrap()
                .plan,
            projection::SentencePlan::Lexical { .. }
        ));
        assert!(matches!(
            accepted(&impact.witness_after)
                .sentence
                .as_ref()
                .unwrap()
                .plan,
            projection::SentencePlan::Reference { .. }
        ));
        assert!(
            impact.witness_changes.is_empty(),
            "Common adapter preserves semantic reading: {:?}",
            impact.witness_changes
        );
    }
}
#[test]
fn v8_impact_reports_new_name_ambiguity_without_claiming_typed_meaning_changed() {
    for profile in PROFILES {
        let p = prepared(profile);
        let m = Meaning {
            subject: NounPhrase {
                noun: Noun::Person,
                number: Number::Singular,
            },
            predicate: Predicate::Sleep,
            object: None,
            tense: Tense::Present,
            polarity: Polarity::Positive,
            speech_act: SpeechAct::Statement,
        };
        let input = SampleInput::MeaningRequest { meaning: m.clone() };
        let p = apply(
            &p,
            "impact-source",
            FiniteCommand::Workspace {
                sample_changes: vec![SampleChange::Add {
                    id: "common-source".into(),
                    input: input.clone(),
                    annotation: "fixed meaning".into(),
                    source: SourceBinding::BindToResult,
                }],
            },
        );
        let source = p.resolve_source_record("common-source").unwrap().unwrap();
        let p = apply(
            &p,
            "impact-intent",
            FiniteCommand::CanonConfirm {
                id: CanonId::parse("common-intent").unwrap(),
                sample_id: source.id.clone(),
                expected_source_hash: canon_source_hash(source),
                binding: CanonBinding::Meaning { meaning: m },
            },
        );
        let name = lexeme(&p, "impact-person-name");
        let req = request(
            &p,
            "impact-name",
            command(LanguageAction::CoinName {
                request: CoinName {
                    id: name,
                    formation: NameFormation::FromNominal {
                        expression: NominalExpr::Sense {
                            sense: SenseRef::Builtin {
                                id: p.lexeme_id(Lexeme::Noun(Noun::Person)),
                            },
                        },
                    },
                    animate: true,
                    label: "person-shaped name".into(),
                    definition: "distinct name".into(),
                },
            }),
        );
        let before = p.objects();
        let loaded = telysta_storage::finite::LoadedFiniteProject {
            project: p.clone(),
            authority: authority(),
        };
        let impact = projection::preview_change(&loaded, req, Some(&input)).unwrap();
        assert_eq!(
            impact.witness_changes,
            vec![projection::ChangeAspect::Analysis]
        );
        let source = impact
            .sources
            .iter()
            .find(|s| s.source_id == "common-source")
            .unwrap();
        assert_eq!(source.changes, vec![projection::ChangeAspect::Analysis]);
        assert_eq!(
            impact.canon[0].changes,
            vec![projection::ChangeAspect::Analysis]
        );
        assert_eq!(p.objects(), before);
        assert!(impact
            .words
            .iter()
            .any(|w| w.changes.contains(&projection::ChangeAspect::Analysis)));
    }
}
#[test]
fn v8_impact_keeps_new_referent_witness_input_error_separate_from_candidate_success() {
    let p = prepared(PROFILES[1]);
    let referent = actor(&p, "future");
    let mut ctx = context(&p, "a");
    ctx.speaker = Some(referent.clone());
    let input = SampleInput::ReferenceMeaningRequest {
        meaning: Box::new(meaning(&p)),
        context: ctx,
    };
    let req = request(
        &p,
        "impact-declare",
        FiniteCommand::ReferenceWorkspace {
            action: ReferenceWorkspaceAction::DeclareReferent {
                id: referent,
                label: "new role".into(),
                definition: "explicit new participant".into(),
            },
        },
    );
    let loaded = telysta_storage::finite::LoadedFiniteProject {
        project: p,
        authority: authority(),
    };
    let impact = projection::preview_change(&loaded, req, Some(&input)).unwrap();
    assert!(matches!(
        impact.witness_before,
        Some(projection::EvaluationAttempt::InputError { .. })
    ));
    assert!(
        matches!(impact.witness_after,Some(projection::EvaluationAttempt::View { ref value }) if matches!(value.evaluation,SampleEvaluation::Accepted { .. }))
    );
    assert_eq!(
        impact.before.state_semantic_hash,
        impact.after.state_semantic_hash
    );
    assert_eq!(impact.changed_referents, 1);
    assert_eq!(impact.changed_words, 0);
}

#[test]
fn v8_comparison_keeps_late_name_absent_at_actual_ancestor_and_sibling() {
    for profile in PROFILES {
        let p = prepared(profile);
        let ancestor = p
            .revisions()
            .iter()
            .find(|r| matches!(r.action, LanguageAction::EnableReference { .. }))
            .unwrap()
            .head
            .clone();
        let name = lexeme(&p, "late-comparison-name");
        let p = apply(
            &p,
            "late-comparison-name",
            command(LanguageAction::CoinName {
                request: CoinName {
                    id: name.clone(),
                    formation: NameFormation::Root {
                        phones: vec![Segment::A, Segment::P, Segment::A],
                    },
                    animate: true,
                    label: "late name".into(),
                    definition: "main only".into(),
                },
            }),
        );
        let p = apply(
            &p,
            "comparison-voice",
            command(LanguageAction::AppendSoundChanges {
                changes: vec![telysta_core::preview::history::BuiltinChange::IntervocalicVoicing],
            }),
        );
        let mut ctx = context(&p, "a");
        ctx.names.push(NamingBinding {
            name: name.clone(),
            referent: actor(&p, "b"),
        });
        let mut m = meaning(&p);
        m.object = Some(Mention::Named {
            name: name.clone(),
            referent: actor(&p, "b"),
        });
        let input = SampleInput::ReferenceMeaningRequest {
            meaning: Box::new(m),
            context: ctx,
        };
        let p = apply(
            &p,
            "comparison-fork",
            FiniteCommand::ForkBranch {
                branch_id: BranchId::parse("comparison-sibling").unwrap(),
                label: "sibling".into(),
                source_branch: BranchId::main(),
                source_head: ancestor.clone(),
            },
        );
        let before = p.objects();
        let comparison = projection::compare_branches(
            &telysta_storage::finite::LoadedFiniteProject {
                project: p.clone(),
                authority: authority(),
            },
            &BranchId::main(),
            &input,
        )
        .unwrap();
        assert_eq!(comparison.ancestor.snapshot.history_head, ancestor);
        assert_eq!(comparison.current.snapshot.history_head, ancestor);
        assert!(comparison.current.revisions_after_ancestor.is_empty());
        assert_eq!(comparison.other.revisions_after_ancestor.len(), 2);
        assert!(matches!(
            comparison.current.sentence.evaluation,
            SampleEvaluation::Gap {
                code: SampleGap::NameUnavailableAtHead
            }
        ));
        assert!(matches!(
            comparison.ancestor.sentence.evaluation,
            SampleEvaluation::Gap {
                code: SampleGap::NameUnavailableAtHead
            }
        ));
        assert!(matches!(
            comparison.other.sentence.evaluation,
            SampleEvaluation::Accepted { .. }
        ));
        let row=comparison.words.iter().find(|w|matches!(&w.reference,super::lexical::FormPeer::Name { reference } if reference==&name));
        // Use typed identities rather than matching the display label.
        assert!(row.is_some());
        let row = row.unwrap();
        assert!(row.ancestor.is_none() && row.current.is_none());
        assert_eq!(row.other.as_ref().unwrap().phonemic, "aba");
        assert_eq!(p.objects(), before);
    }
}
