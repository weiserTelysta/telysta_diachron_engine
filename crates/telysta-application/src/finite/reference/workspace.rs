use super::*;

pub(super) fn intent(
    project: &FiniteProject,
    head: &HistoryHead,
    confirmation: &Confirmation,
    catalog: &Catalog,
) -> Result<IntentView> {
    Ok(match &confirmation.binding {
        CanonBinding::UndecidedSpelling {} => IntentView::UndecidedSpelling {},
        CanonBinding::Lexeme { id } => match id.lexeme() {
            Lexeme::Noun(_) => IntentView::Sense {
                value: lexical::projection::sense(
                    project,
                    head,
                    &SenseRef::Builtin { id: id.clone() },
                    &catalog.lexical_component.senses,
                )?,
            },
            Lexeme::Predicate(_) => IntentView::Predicate {
                value: Box::new(
                    catalog
                        .lexical_component
                        .predicates
                        .iter()
                        .find(|p| p.reference.0 == *id)
                        .ok_or_else(|| invalid("confirmed predicate unavailable"))?
                        .clone(),
                ),
            },
        },
        CanonBinding::Sense { id } => IntentView::Sense {
            value: if project.lexical_component_at(head).is_none() {
                lexical::SenseProjection::Gap {
                    code: SampleGap::LexicalLayerNotEnabled,
                }
            } else {
                lexical::projection::sense(project, head, id, &catalog.lexical_component.senses)?
            },
        },
        CanonBinding::Meaning { meaning } => IntentView::Meaning {
            value: Box::new(evaluate(
                project,
                head,
                &SampleInput::MeaningRequest {
                    meaning: meaning.clone(),
                },
            )?),
        },
        CanonBinding::LexicalMeaning { meaning } => IntentView::Meaning {
            value: Box::new(evaluate(
                project,
                head,
                &SampleInput::LexicalMeaningRequest {
                    meaning: meaning.clone(),
                },
            )?),
        },
        CanonBinding::ReferenceMeaning { meaning, context } => {
            // This is exclusively the author's intent, never the source view.
            let input = SampleInput::ReferenceMeaningRequest {
                meaning: meaning.clone(),
                context: context.clone(),
            };
            let context = confirmation
                .intent_context_snapshot
                .as_ref()
                .ok_or_else(|| invalid("missing validated intent Context"))?
                .context(project.project_id())
                .map_err(invalid)?;
            let evaluation = project.evaluate_at(head, &input).map_err(invalid)?;
            IntentView::Meaning {
                value: Box::new(projection::assemble(
                    project,
                    head,
                    &input,
                    evaluation,
                    Some(context),
                )?),
            }
        }
        CanonBinding::NamedReferent { name, referent, .. } => {
            let Some(language) = project.reference_at(head) else {
                return Ok(IntentView::Gap {
                    code: SampleGap::ReferenceLayerNotEnabled,
                });
            };
            let saved = confirmation
                .intent_context_snapshot
                .as_ref()
                .ok_or_else(|| invalid("missing validated naming Context"))?;
            let context = saved.context(project.project_id()).map_err(invalid)?;
            match language
                .resolve_mention(
                    &Mention::Named {
                        name: name.clone(),
                        referent: referent.clone(),
                    },
                    &context,
                )
                .and_then(|_| language.name_word(name))
            {
                Ok(word) => {
                    let form = catalog
                        .names
                        .iter()
                        .find(|n| n.record.request.id == *name)
                        .map(|n| n.form.clone())
                        .unwrap_or_else(|| catalog::reference_form(ReferenceToken::Name { word }));
                    IntentView::NamedReferent {
                        name: name.clone(),
                        referent: referent.clone(),
                        context: Box::new(saved.clone()),
                        form: Box::new(form),
                    }
                }
                Err(error) => IntentView::Gap {
                    code: error.try_into().map_err(invalid)?,
                },
            }
        }
    })
}
pub(super) fn source(project: &FiniteProject, id: &str) -> Result<SourceView> {
    let record = project
        .resolve_source_record(id)
        .map_err(invalid)?
        .ok_or_else(|| invalid("source unavailable"))?;
    let source_view = evaluate_source(project, &record.source_head, id)?;
    if source_view.evaluation != record.original_evaluation {
        return Err(Error::new(
            "invalid_project",
            "source display differs from immutable original evaluation",
        ));
    }
    Ok(SourceView {
        source: record.clone(),
        source_hash: canon_source_hash(record),
        working: project.samples().iter().any(|r| r.id == id),
        retained_by_scene: project
            .reference_workspace()
            .is_some_and(|w| w.source(id).is_some()),
        source_view,
        current_view: evaluate_source(project, project.head(), id)?,
    })
}
pub(super) fn sources(project: &FiniteProject) -> Result<Vec<SourceView>> {
    project
        .samples()
        .iter()
        .chain(
            project
                .reference_workspace()
                .into_iter()
                .flat_map(|w| w.retained_sources()),
        )
        .map(|s| s.id.clone())
        .collect::<BTreeSet<_>>()
        .iter()
        .map(|id| source(project, id))
        .collect()
}
pub(super) fn confirmations(
    project: &FiniteProject,
    head: &HistoryHead,
    catalog: &Catalog,
) -> Result<CanonView> {
    let active = project
        .canon()
        .map(|c| c.active())
        .unwrap_or_default()
        .into_iter()
        .map(|confirmation| {
            let original = evaluate_source(
                project,
                &confirmation.source.source_head,
                &confirmation.source.id,
            )?;
            Ok(ConfirmationView {
                confirmation: confirmation.clone(),
                source_view: original,
                current_source: evaluate_source(project, head, &confirmation.source.id)?,
                intent: intent(project, head, confirmation, catalog)?,
            })
        })
        .collect::<Result<_>>()?;
    Ok(CanonView {
        active,
        decisions: project
            .canon()
            .map(|c| c.decisions().to_vec())
            .unwrap_or_default(),
    })
}
pub(super) fn project(loaded: &LoadedFiniteProject) -> Result<ProjectReport> {
    let project = &loaded.project;
    let catalog = catalog::build(project, project.head())?;
    let workspace = project.reference_workspace();
    let referent_history = workspace
        .map(|w| w.referent_revisions().to_vec())
        .unwrap_or_default();
    let scene_history = workspace
        .map(|w| w.scene_revisions().to_vec())
        .unwrap_or_default();
    let mut referents = BTreeMap::new();
    for revision in &referent_history {
        referents.insert(revision.referent.clone(), revision.clone());
    }
    let mut scenes = BTreeMap::new();
    for revision in &scene_history {
        scenes.insert(revision.scene.clone(), revision.clone());
    }
    let canon = confirmations(project, project.head(), &catalog)?;
    let lessons = lessons(project, &catalog);
    Ok(ProjectReport {
        schema_version: "telysta-reference-project.v1",
        is_reference_format: project.is_reference_format(),
        has_canon_history: project.has_canon_history(),
        snapshot: snapshot(project, project.head())?,
        contract: project.reference_contract_at(project.head()).cloned(),
        workspace_root: project
            .objects()
            .reference_workspace
            .map(|object| object.hash().clone()),
        catalog,
        referents: referents.into_values().collect(),
        referent_history,
        scenes: scenes.into_values().collect(),
        scene_history,
        sources: sources(project)?,
        canon,
        query: None,
        analysis: None,
        formation: None,
        lessons,
        selected_scene: None,
        prepared_command: None,
        comparison: None,
        impact: None,
    })
}

fn lessons(project: &FiniteProject, catalog: &Catalog) -> Vec<EvaluationAttempt> {
    use telysta_core::preview::{Noun, NounPhrase, Polarity, Predicate, SpeechAct};
    let inputs = if let Some(language) = project.lexical_component() {
        let preferred = |animate| {
            catalog
                .lexical_component
                .senses
                .iter()
                .find(|s| {
                    s.record.is_some() && s.animate == animate && s.singular.surface.len() <= 128
                })
                .map(|s| s.reference.clone())
        };
        let actor = preferred(true).unwrap_or_else(|| language.noun(Noun::Person));
        let object = preferred(false).unwrap_or_else(|| language.noun(Noun::House));
        let phrase = |sense, number| LexicalNounPhrase {
            nominal: NominalExpr::Sense { sense },
            number,
        };
        let simple = LexicalMeaning {
            subject: phrase(actor, Number::Singular),
            predicate: language.predicate(Predicate::Sleep),
            object: None,
            tense: Tense::Present,
            polarity: Polarity::Positive,
            speech_act: SpeechAct::Statement,
        };
        let mut past = simple.clone();
        past.subject.number = Number::Plural;
        past.predicate = language.predicate(Predicate::Walk);
        past.tense = Tense::Past;
        past.polarity = Polarity::Negative;
        let mut compound = simple.clone();
        compound.predicate = language.predicate(Predicate::Carry);
        compound.tense = Tense::Past;
        compound.object = Some(LexicalNounPhrase {
            nominal: NominalExpr::MadeOf {
                head: object.clone(),
                material: language.noun(Noun::Stone),
            },
            number: Number::Plural,
        });
        let mut derived = simple.clone();
        derived.subject.nominal = NominalExpr::SubjectParticipantOf {
            predicate: language.predicate(Predicate::Carry),
        };
        derived.predicate = language.predicate(Predicate::See);
        derived.object = Some(phrase(object, Number::Singular));
        derived.polarity = Polarity::Negative;
        vec![simple, past, compound, derived]
            .into_iter()
            .map(|meaning| SampleInput::LexicalMeaningRequest {
                meaning: Box::new(meaning),
            })
            .collect::<Vec<_>>()
    } else {
        Predicate::ALL
            .into_iter()
            .map(|predicate| SampleInput::MeaningRequest {
                meaning: Meaning {
                    subject: NounPhrase {
                        noun: Noun::Person,
                        number: if predicate == Predicate::Walk {
                            Number::Plural
                        } else {
                            Number::Singular
                        },
                    },
                    predicate,
                    object: predicate.is_transitive().then_some(NounPhrase {
                        noun: Noun::House,
                        number: Number::Plural,
                    }),
                    tense: if predicate == Predicate::Sleep {
                        Tense::Present
                    } else {
                        Tense::Past
                    },
                    polarity: if predicate == Predicate::Walk {
                        Polarity::Negative
                    } else {
                        Polarity::Positive
                    },
                    speech_act: SpeechAct::Statement,
                },
            })
            .collect()
    };
    inputs
        .iter()
        .map(|input| match evaluate(project, project.head(), input) {
            Ok(value) => EvaluationAttempt::View {
                value: Box::new(value),
            },
            Err(error) => EvaluationAttempt::InputError { error },
        })
        .collect()
}
