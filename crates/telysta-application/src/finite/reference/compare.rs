use super::*;
use lexical::{FormPeer, FormView};

fn unique<T: Clone + PartialEq>(values: impl IntoIterator<Item = T>) -> Vec<T> {
    let mut result = vec![];
    for value in values {
        if !result.contains(&value) {
            result.push(value);
        }
    }
    result
}
fn revisions_after(
    project: &FiniteProject,
    branch: &BranchId,
    ancestor: &HistoryHead,
) -> Result<Vec<Revision>> {
    let path = project.branch_path(branch).map_err(invalid)?;
    let end = path
        .iter()
        .position(|head| head == ancestor)
        .ok_or_else(|| invalid("ancestor missing from actual path"))?;
    path[..end]
        .iter()
        .rev()
        .map(|head| {
            project
                .revisions()
                .iter()
                .find(|r| &r.head == head)
                .cloned()
                .ok_or_else(|| invalid("missing revision"))
        })
        .collect()
}
fn side(
    project: &FiniteProject,
    label: String,
    head: &HistoryHead,
    input: &SampleInput,
    revisions: Vec<Revision>,
) -> Result<ComparisonSide> {
    Ok(ComparisonSide {
        label,
        snapshot: snapshot(project, head)?,
        sentence: evaluate(project, head, input)?,
        catalog: catalog::build(project, head)?,
        revisions_after_ancestor: revisions,
    })
}
fn find_form(catalog: &Catalog, reference: &FormPeer) -> Option<FormView> {
    catalog::forms(catalog)
        .into_iter()
        .find(|(id, _)| id == reference)
        .map(|(_, form)| form.clone())
}
pub(super) fn branches(
    loaded: &LoadedFiniteProject,
    other: &BranchId,
    input: &SampleInput,
) -> Result<Comparison> {
    let project = &loaded.project;
    let current = project.active_branch();
    let branches = project.branches();
    let a = branches
        .iter()
        .find(|branch| branch.id() == &current)
        .ok_or_else(|| invalid("unknown current branch"))?;
    let b = branches
        .iter()
        .find(|branch| branch.id() == other)
        .ok_or_else(|| invalid("unknown comparison branch"))?;
    let ancestor = project.common_ancestor(&current, other).map_err(invalid)?;
    let ancestor_view = side(project, "最近共同祖先".into(), &ancestor, input, vec![])?;
    let current_view = side(
        project,
        a.label().into(),
        a.head(),
        input,
        revisions_after(project, &current, &ancestor)?,
    )?;
    let other_view = side(
        project,
        b.label().into(),
        b.head(),
        input,
        revisions_after(project, other, &ancestor)?,
    )?;
    let refs = unique(
        [
            &ancestor_view.catalog,
            &current_view.catalog,
            &other_view.catalog,
        ]
        .into_iter()
        .flat_map(|catalog| catalog::forms(catalog).into_iter().map(|(id, _)| id)),
    );
    let words = refs
        .into_iter()
        .map(|reference| WordComparison {
            ancestor: find_form(&ancestor_view.catalog, &reference),
            current: find_form(&current_view.catalog, &reference),
            other: find_form(&other_view.catalog, &reference),
            reference,
        })
        .collect();
    Ok(Comparison {
        schema_version: "telysta-reference-comparison.v1",
        input: input.clone(),
        current_branch: current,
        other_branch: other.clone(),
        ancestor: ancestor_view,
        current: current_view,
        other: other_view,
        words,
    })
}
pub(in crate::finite) fn validate_request(request: &FiniteRequest) -> Result<()> {
    request.validate().map_err(invalid)?;
    if matches!(
        request.command,
        FiniteCommand::Language {
            action: LanguageAction::CreateRoot { .. },
            ..
        }
    ) {
        return Err(invalid("a change preview cannot create a second root"));
    }
    Ok(())
}
fn form_changes(before: &FormView, after: &FormView) -> Vec<ChangeAspect> {
    let mut changes = vec![];
    if before.surface != after.surface {
        changes.push(ChangeAspect::Spelling);
    }
    if before.phonemic != after.phonemic {
        changes.push(ChangeAspect::Pronunciation);
    }
    if before.segmentation != after.segmentation {
        changes.push(ChangeAspect::Segmentation);
    }
    if before.homophones != after.homophones || before.homographs != after.homographs {
        changes.push(ChangeAspect::Analysis);
    }
    changes
}
// Normalize only completed output meanings/readings through core's explicit
// adapters. A representation-version change is not a semantic change; none of
// these adapted values is supplied to the independent surface analyzer.
#[derive(Clone, Copy)]
struct Bridge<'a> {
    reference: Option<&'a ReferenceLanguage>,
    lexical: Option<&'a LexicalLanguage>,
}
impl Bridge<'_> {
    fn reference_value(
        &self,
        meaning: &ReferenceMeaning,
        subject: &Option<ReferentId>,
        object: &Option<ReferentId>,
    ) -> serde_json::Value {
        serde_json::json!({"meaning":meaning,"subjectReferent":subject,"objectReferent":object})
    }
    fn lexical_value(&self, meaning: &LexicalMeaning) -> serde_json::Value {
        if let Some(language) = self.reference {
            self.reference_value(&language.adapt_meaning(meaning), &None, &None)
        } else {
            serde_json::to_value(meaning).expect("closed LexicalMeaning")
        }
    }
    fn bootstrap_value(&self, meaning: &Meaning) -> serde_json::Value {
        if let Some(language) = self.reference {
            self.lexical_value(&language.lexical_component().adapt_meaning(meaning))
        } else if let Some(language) = self.lexical {
            self.lexical_value(&language.adapt_meaning(meaning))
        } else {
            serde_json::to_value(meaning).expect("closed Meaning")
        }
    }
    fn sentence(&self, view: &SentenceView) -> serde_json::Value {
        match &view.plan {
            SentencePlan::Bootstrap { utterance } => self.bootstrap_value(utterance.meaning()),
            SentencePlan::Lexical { utterance } => self.lexical_value(&utterance.meaning),
            SentencePlan::Reference { utterance } => self.reference_value(
                &utterance.meaning,
                &utterance.subject_referent,
                &utterance.object_referent,
            ),
        }
    }
    fn reading(&self, view: &Option<ReadingView>) -> serde_json::Value {
        match view {
            None => serde_json::Value::Null,
            Some(ReadingView::Gap { code }) => serde_json::json!({"gap":code}),
            Some(ReadingView::Bootstrap { meaning }) => {
                serde_json::json!({"unique":self.bootstrap_value(meaning)})
            }
            Some(ReadingView::Lexical { meaning }) => {
                serde_json::json!({"unique":self.lexical_value(meaning)})
            }
            Some(ReadingView::Reference {
                meaning,
                subject_referent,
                object_referent,
            }) => {
                serde_json::json!({"unique":self.reference_value(meaning,subject_referent,object_referent)})
            }
        }
    }
}
fn evaluation_changes(
    before: &EvaluationView,
    after: &EvaluationView,
    bridge: Bridge<'_>,
) -> Vec<ChangeAspect> {
    let mut changes = vec![];
    match (&before.sentence, &after.sentence) {
        (Some(a), Some(b)) => {
            if a.surface != b.surface {
                changes.push(ChangeAspect::Spelling);
            }
            if a.phonemic != b.phonemic {
                changes.push(ChangeAspect::Pronunciation);
            }
            if a.segmentation != b.segmentation {
                changes.push(ChangeAspect::Segmentation);
            }
            if bridge.sentence(a) != bridge.sentence(b) {
                changes.push(ChangeAspect::Meaning);
            }
        }
        (None, None) => {}
        _ => changes.push(ChangeAspect::Availability),
    }
    if bridge.reading(&before.reading) != bridge.reading(&after.reading)
        || match (&before.evaluation, &after.evaluation) {
            (SampleEvaluation::Gap { code: a }, SampleEvaluation::Gap { code: b }) => a != b,
            (SampleEvaluation::Accepted { .. }, SampleEvaluation::Accepted { .. }) => false,
            _ => true,
        }
    {
        changes.push(ChangeAspect::Analysis);
    }
    changes
}
fn intent_changes(
    before: &IntentView,
    after: &IntentView,
    bridge: Bridge<'_>,
) -> Vec<ChangeAspect> {
    match (before, after) {
        (IntentView::UndecidedSpelling {}, IntentView::UndecidedSpelling {}) => vec![],
        (IntentView::Meaning { value: a }, IntentView::Meaning { value: b }) => {
            evaluation_changes(a, b, bridge)
        }
        (
            IntentView::NamedReferent {
                form: a,
                context: ac,
                ..
            },
            IntentView::NamedReferent {
                form: b,
                context: bc,
                ..
            },
        ) => {
            let mut changes = form_changes(a, b);
            if ac != bc {
                changes.push(ChangeAspect::Context);
            }
            changes
        }
        (
            IntentView::Sense {
                value: lexical::SenseProjection::Available { entry: a },
            },
            IntentView::Sense {
                value: lexical::SenseProjection::Available { entry: b },
            },
        ) => unique(
            form_changes(&a.singular, &b.singular)
                .into_iter()
                .chain(form_changes(&a.plural, &b.plural)),
        ),
        (IntentView::Predicate { value: a }, IntentView::Predicate { value: b }) => unique(
            form_changes(&a.present, &b.present)
                .into_iter()
                .chain(form_changes(&a.past, &b.past)),
        ),
        _ if before == after => vec![],
        _ => vec![ChangeAspect::Availability, ChangeAspect::Analysis],
    }
}
fn attempt(project: &FiniteProject, input: &SampleInput) -> EvaluationAttempt {
    match evaluate(project, project.head(), input) {
        Ok(value) => EvaluationAttempt::View {
            value: Box::new(value),
        },
        Err(error) => EvaluationAttempt::InputError { error },
    }
}
pub(super) fn impact(
    loaded: &LoadedFiniteProject,
    request: FiniteRequest,
    witness: Option<&SampleInput>,
) -> Result<Impact> {
    validate_request(&request)?;
    if request.expected_authority.as_ref() != Some(&loaded.authority) {
        return Err(Error::new(
            "stale_project",
            "档案已经更新，请重新打开后预览。",
        ));
    }
    let transaction =
        FiniteTransaction::apply(&loaded.project, request.clone()).map_err(invalid)?;
    if transaction.is_replay() {
        return Err(invalid("the exact request has already committed"));
    }
    let candidate = transaction.project();
    let bridge = Bridge {
        reference: candidate
            .reference_language()
            .or(loaded.project.reference_language()),
        lexical: candidate
            .lexical_component()
            .or(loaded.project.lexical_component()),
    };
    candidate
        .verify_extension_of(&loaded.project)
        .map_err(invalid)?;
    let before = workspace::project(loaded)?;
    let after = workspace::project(&LoadedFiniteProject {
        project: candidate.clone(),
        authority: loaded.authority.clone(),
    })?;
    let references = unique(
        catalog::forms(&before.catalog)
            .into_iter()
            .chain(catalog::forms(&after.catalog))
            .map(|(id, _)| id),
    );
    let words = references
        .into_iter()
        .map(|reference| {
            let a = find_form(&before.catalog, &reference);
            let b = find_form(&after.catalog, &reference);
            let changes = match (&a, &b) {
                (Some(a), Some(b)) => form_changes(a, b),
                _ => vec![ChangeAspect::Availability],
            };
            WordImpact {
                reference,
                before: a,
                after: b,
                changes,
            }
        })
        .collect::<Vec<_>>();
    let ids = unique(
        before
            .sources
            .iter()
            .chain(&after.sources)
            .map(|s| s.source.id.clone()),
    );
    let mut old_sources = before
        .sources
        .into_iter()
        .map(|s| (s.source.id.clone(), s))
        .collect::<BTreeMap<_, _>>();
    let mut new_sources = after
        .sources
        .into_iter()
        .map(|s| (s.source.id.clone(), s))
        .collect::<BTreeMap<_, _>>();
    let sources = ids
        .into_iter()
        .map(|source_id| {
            let a = old_sources.remove(&source_id);
            let b = new_sources.remove(&source_id);
            let changes = match (&a, &b) {
                (Some(a), Some(b)) => {
                    let mut changes = evaluation_changes(&a.current_view, &b.current_view, bridge);
                    if a.working != b.working || a.retained_by_scene != b.retained_by_scene {
                        changes.push(ChangeAspect::Availability);
                    }
                    changes
                }
                _ => vec![ChangeAspect::Availability],
            };
            SourceImpact {
                source_id,
                before: a,
                after: b,
                changes,
            }
        })
        .collect::<Vec<_>>();
    let ids = unique(
        before
            .canon
            .active
            .iter()
            .chain(&after.canon.active)
            .map(|c| c.confirmation.id.clone()),
    );
    let mut old_canon = before
        .canon
        .active
        .into_iter()
        .map(|c| (c.confirmation.id.as_str().to_owned(), c))
        .collect::<BTreeMap<_, _>>();
    let mut new_canon = after
        .canon
        .active
        .into_iter()
        .map(|c| (c.confirmation.id.as_str().to_owned(), c))
        .collect::<BTreeMap<_, _>>();
    let canon = ids
        .into_iter()
        .map(|id| {
            let a = old_canon.remove(id.as_str());
            let b = new_canon.remove(id.as_str());
            let changes = match (&a, &b) {
                (Some(a), Some(b)) => unique(
                    evaluation_changes(&a.current_source, &b.current_source, bridge)
                        .into_iter()
                        .chain(intent_changes(&a.intent, &b.intent, bridge)),
                ),
                _ => vec![ChangeAspect::ConfirmationStatus],
            };
            ConfirmationImpact {
                id,
                before: a,
                after: b,
                changes,
            }
        })
        .collect::<Vec<_>>();
    let ids = unique(
        before
            .referents
            .iter()
            .chain(&after.referents)
            .map(|r| r.referent.clone()),
    );
    let mut old_refs = before
        .referents
        .into_iter()
        .map(|r| (r.referent.clone(), r))
        .collect::<BTreeMap<_, _>>();
    let mut new_refs = after
        .referents
        .into_iter()
        .map(|r| (r.referent.clone(), r))
        .collect::<BTreeMap<_, _>>();
    let referents = ids
        .into_iter()
        .map(|id| {
            let a = old_refs.remove(&id);
            let b = new_refs.remove(&id);
            let changes = match (&a, &b) {
                (Some(a), Some(b)) if a.label != b.label || a.definition != b.definition => {
                    vec![ChangeAspect::Metadata]
                }
                (Some(_), Some(_)) => vec![],
                _ => vec![ChangeAspect::Availability],
            };
            ReferentImpact {
                id,
                before: a,
                after: b,
                changes,
            }
        })
        .collect::<Vec<_>>();
    let ids = unique(
        before
            .scenes
            .iter()
            .chain(&after.scenes)
            .map(|r| r.scene.clone()),
    );
    let mut old_scenes = before
        .scenes
        .into_iter()
        .map(|r| (r.scene.clone(), r))
        .collect::<BTreeMap<_, _>>();
    let mut new_scenes = after
        .scenes
        .into_iter()
        .map(|r| (r.scene.clone(), r))
        .collect::<BTreeMap<_, _>>();
    let scenes = ids
        .into_iter()
        .map(|id| {
            let a = old_scenes.remove(&id);
            let b = new_scenes.remove(&id);
            let changes = match (&a, &b) {
                (Some(a), Some(b)) => {
                    let mut changes = vec![];
                    if a.lines != b.lines {
                        changes.push(ChangeAspect::SceneLines);
                    }
                    if a.label != b.label || a.annotation != b.annotation {
                        changes.push(ChangeAspect::Metadata);
                    }
                    changes
                }
                _ => vec![ChangeAspect::Availability],
            };
            SceneImpact {
                id,
                before: a,
                after: b,
                changes,
            }
        })
        .collect::<Vec<_>>();
    let witness_before = witness.map(|input| attempt(&loaded.project, input));
    let witness_after = witness.map(|input| attempt(candidate, input));
    let witness_changes = match (&witness_before, &witness_after) {
        (
            Some(EvaluationAttempt::View { value: a }),
            Some(EvaluationAttempt::View { value: b }),
        ) => evaluation_changes(a, b, bridge),
        (
            Some(EvaluationAttempt::InputError { error: a }),
            Some(EvaluationAttempt::InputError { error: b }),
        ) if a == b => vec![],
        (None, None) => vec![],
        _ => vec![ChangeAspect::Availability, ChangeAspect::Analysis],
    };
    Ok(Impact {
        schema_version: "telysta-reference-impact.v1",
        request_hash: request.request_hash().map_err(invalid)?,
        proposed_request: request,
        candidate_result: transaction.result().clone(),
        before: before.snapshot,
        after: after.snapshot,
        before_workspace_root: before.workspace_root,
        after_workspace_root: after.workspace_root,
        witness_input: witness.cloned(),
        witness_before,
        witness_after,
        witness_changes,
        changed_words: words.iter().filter(|w| !w.changes.is_empty()).count(),
        changed_sources: sources.iter().filter(|s| !s.changes.is_empty()).count(),
        changed_confirmations: canon.iter().filter(|c| !c.changes.is_empty()).count(),
        changed_referents: referents.iter().filter(|r| !r.changes.is_empty()).count(),
        changed_scenes: scenes.iter().filter(|s| !s.changes.is_empty()).count(),
        words,
        sources,
        canon,
        referents,
        scenes,
    })
}
