use super::*;
pub fn snapshot(project: &FiniteProject, head: &HistoryHead) -> Result<Snapshot> {
    let revision = project
        .revisions()
        .iter()
        .find(|r| &r.head == head)
        .ok_or_else(|| invalid("unknown history head"))?;
    let base = project
        .bootstrap_language_at(head)
        .ok_or_else(|| invalid("unknown history head"))?;
    Ok(Snapshot {
        history_head: head.clone(),
        state_semantic_hash: revision.result_state.clone(),
        lexical_enabled: project.lexical_component_at(head).is_some(),
        reference_enabled: project.reference_at(head).is_some(),
        rules: base.rules().to_vec(),
        spelling: base.spelling_mode(),
    })
}
fn context(project: &FiniteProject, input: &SampleInput) -> Result<ReferenceContext> {
    let known = project
        .reference_workspace()
        .into_iter()
        .flat_map(|w| w.referent_revisions())
        .map(|r| r.referent.clone())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    ReferenceContext::new(
        project.project_id().clone(),
        &known,
        input.context_input().cloned().unwrap_or(ContextInput {
            speaker: None,
            addressee: None,
            names: vec![],
        }),
    )
    .map_err(invalid)
}
/// Unsaved query Context is supplied explicitly and checked against this actual
/// workspace. Saved-source reads instead use evaluate_source and its snapshot.
pub fn evaluate(
    project: &FiniteProject,
    head: &HistoryHead,
    input: &SampleInput,
) -> Result<EvaluationView> {
    let evaluation = project.evaluate_at(head, input).map_err(invalid)?;
    assemble(project, head, input, evaluation, None)
}
pub fn evaluate_source(
    project: &FiniteProject,
    head: &HistoryHead,
    source_id: &str,
) -> Result<EvaluationView> {
    let source = project
        .resolve_source_record(source_id)
        .map_err(invalid)?
        .ok_or_else(|| invalid("saved source is not available"))?;
    let evaluation = project
        .evaluate_source_at(source_id, head)
        .map_err(invalid)?;
    let original_context = source
        .source_reference_context
        .as_ref()
        .map(|c| c.context(project.project_id()).map_err(invalid))
        .transpose()?;
    assemble(project, head, &source.input, evaluation, original_context)
}
pub(super) fn assemble(
    project: &FiniteProject,
    head: &HistoryHead,
    input: &SampleInput,
    evaluation: SampleEvaluation,
    original_context: Option<ReferenceContext>,
) -> Result<EvaluationView> {
    let snapshot = snapshot(project, head)?;
    let context = if snapshot.reference_enabled {
        Some(match original_context {
            Some(c) => c,
            None => context(project, input)?,
        })
    } else {
        None
    };
    let sentence = if let SampleEvaluation::Accepted { evidence_json } = &evaluation {
        let (view, expected) = if let Some(language) = project.reference_at(head) {
            let context = context.as_ref().expect("actual Reference head");
            let utterance = match input {
                SampleInput::MeaningRequest { meaning } => language.realize(
                    &language.adapt_meaning(&language.lexical_component().adapt_meaning(meaning)),
                    context,
                ),
                SampleInput::LexicalMeaningRequest { meaning } => {
                    language.realize(&language.adapt_meaning(meaning), context)
                }
                SampleInput::ReferenceMeaningRequest { meaning, .. } => {
                    language.realize(meaning, context)
                }
                SampleInput::SurfaceText { text }
                | SampleInput::ReferenceSurfaceText { text, .. } => language.analyze(text, context),
            }
            .map_err(invalid)?;
            let expected = serde_json::to_string(&utterance).expect("closed Reference utterance");
            (
                SentenceView {
                    surface: utterance.surface(),
                    phonemic: utterance.phonemic(),
                    segmentation: utterance.segmentation(),
                    plan: SentencePlan::Reference {
                        utterance: Box::new(utterance),
                    },
                },
                expected,
            )
        } else if let Some(language) = project.lexical_component_at(head) {
            let utterance = match input {
                SampleInput::MeaningRequest { meaning } => {
                    language.realize(&language.adapt_meaning(meaning))
                }
                SampleInput::LexicalMeaningRequest { meaning } => language.realize(meaning),
                SampleInput::SurfaceText { text } => language.analyze(text),
                _ => return Err(invalid("accepted Reference source on inactive head")),
            }
            .map_err(invalid)?;
            let expected = serde_json::to_string(&utterance).expect("closed lexical utterance");
            (
                SentenceView {
                    surface: utterance.surface(),
                    phonemic: utterance.phonemic(),
                    segmentation: utterance.segmentation(),
                    plan: SentencePlan::Lexical {
                        utterance: Box::new(utterance),
                    },
                },
                expected,
            )
        } else {
            let language = project
                .bootstrap_language_at(head)
                .expect("actual saved head");
            let utterance = match input {
                SampleInput::MeaningRequest { meaning } => language.realize(meaning),
                SampleInput::SurfaceText { text } => language.analyze(text),
                _ => return Err(invalid("accepted extended source on bootstrap head")),
            }
            .map_err(invalid)?;
            let expected = serde_json::to_string(&utterance).expect("closed bootstrap utterance");
            (
                SentenceView {
                    surface: utterance.surface(),
                    phonemic: utterance.phonemic(),
                    segmentation: utterance.segmentation(),
                    plan: SentencePlan::Bootstrap { utterance },
                },
                expected,
            )
        };
        if evidence_json != &expected {
            return Err(Error::new(
                "invalid_project",
                "display differs from validated complete relation",
            ));
        }
        Some(view)
    } else {
        None
    };
    // The inverse analysis receives only the resulting text and independent
    // Context, never the requested Meaning or the author's confirmed intent.
    let reading = sentence
        .as_ref()
        .map(|view| reading(project, head, &view.surface, context.as_ref()))
        .transpose()?;
    Ok(EvaluationView {
        input: input.clone(),
        snapshot,
        evaluation,
        sentence,
        reading,
    })
}
fn reading(
    project: &FiniteProject,
    head: &HistoryHead,
    text: &str,
    context: Option<&ReferenceContext>,
) -> Result<ReadingView> {
    Ok(if let Some(language) = project.reference_at(head) {
        match language.analyze(text, context.expect("actual Reference head")) {
            Ok(u) => ReadingView::Reference {
                meaning: Box::new(u.meaning),
                subject_referent: u.subject_referent,
                object_referent: u.object_referent,
            },
            Err(e) => ReadingView::Gap {
                code: e.try_into().map_err(invalid)?,
            },
        }
    } else if let Some(language) = project.lexical_component_at(head) {
        match language.analyze(text) {
            Ok(u) => ReadingView::Lexical {
                meaning: Box::new(u.meaning),
            },
            Err(e) => ReadingView::Gap {
                code: e.try_into().map_err(invalid)?,
            },
        }
    } else {
        match project
            .bootstrap_language_at(head)
            .expect("actual saved head")
            .analyze(text)
        {
            Ok(u) => ReadingView::Bootstrap {
                meaning: u.meaning().clone(),
            },
            Err(e) => ReadingView::Gap { code: e.into() },
        }
    })
}
