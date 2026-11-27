use super::*;

pub(super) fn adapt(p: &FiniteProject, m: &Meaning) -> LexicalMeaning {
    let phrase = |v: NounPhrase| LexicalNounPhrase {
        nominal: NominalExpr::Sense {
            sense: SenseRef::Builtin {
                id: p.lexeme_id(Lexeme::Noun(v.noun)),
            },
        },
        number: v.number,
    };
    LexicalMeaning {
        subject: phrase(m.subject),
        predicate: PredicateRef(p.lexeme_id(Lexeme::Predicate(m.predicate))),
        object: m.object.map(phrase),
        polarity: m.polarity,
        tense: m.tense,
        speech_act: m.speech_act,
    }
}
fn union(lists: &[&[SenseView]]) -> BTreeSet<SenseRef> {
    lists
        .iter()
        .flat_map(|v| v.iter().map(|e| e.reference.clone()))
        .collect()
}
fn side(
    p: &FiniteProject,
    label: String,
    head: &HistoryHead,
    ancestor: &HistoryHead,
    path: &[HistoryHead],
    input: &SampleInput,
) -> Result<ComparisonSide> {
    let end = if head == ancestor {
        0
    } else {
        path.iter()
            .position(|h| h == ancestor)
            .ok_or_else(|| invalid("ancestor not on branch path"))?
    };
    let revisions_after_ancestor = path[..end]
        .iter()
        .rev()
        .map(|head| {
            p.revisions()
                .iter()
                .find(|r| &r.head == head)
                .cloned()
                .ok_or_else(|| invalid("missing revision"))
        })
        .collect::<Result<_>>()?;
    Ok(ComparisonSide {
        label,
        snapshot: projection::snapshot(p, head)?,
        sentence: projection::evaluate(p, head, input)?,
        revisions_after_ancestor,
    })
}
pub(super) fn branches(
    loaded: &LoadedFiniteProject,
    other: &BranchId,
    meaning: LexicalMeaning,
) -> Result<LexicalComparison> {
    branches_input(
        loaded,
        other,
        meaning.clone(),
        SampleInput::LexicalMeaningRequest {
            meaning: Box::new(meaning),
        },
    )
}
pub(super) fn branches_legacy(
    loaded: &LoadedFiniteProject,
    other: &BranchId,
    meaning: Meaning,
) -> Result<LexicalComparison> {
    branches_input(
        loaded,
        other,
        adapt(&loaded.project, &meaning),
        SampleInput::MeaningRequest { meaning },
    )
}
fn branches_input(
    loaded: &LoadedFiniteProject,
    other: &BranchId,
    meaning: LexicalMeaning,
    input: SampleInput,
) -> Result<LexicalComparison> {
    let p = &loaded.project;
    let current = p.active_branch();
    let records = p.branches();
    let a = records
        .iter()
        .find(|b| b.id() == &current)
        .ok_or_else(|| invalid("missing active branch"))?;
    let b = records
        .iter()
        .find(|b| b.id() == other)
        .ok_or_else(|| invalid("unknown other branch"))?;
    let ancestor = p.common_ancestor(&current, other).map_err(invalid)?;
    let da = projection::catalog(p, &ancestor)?;
    let dc = projection::catalog(p, a.head())?;
    let db = projection::catalog(p, b.head())?;
    let senses = union(&[&da.senses, &dc.senses, &db.senses])
        .into_iter()
        .map(|reference| {
            Ok(SenseComparison {
                ancestor: projection::sense(p, &ancestor, &reference, &da.senses)?,
                current: projection::sense(p, a.head(), &reference, &dc.senses)?,
                other: projection::sense(p, b.head(), &reference, &db.senses)?,
                reference,
            })
        })
        .collect::<Result<_>>()?;
    let predicates = Predicate::ALL
        .into_iter()
        .map(|predicate| {
            Ok(PredicateComparison {
                reference: PredicateRef(p.lexeme_id(Lexeme::Predicate(predicate))),
                ancestor: da
                    .predicates
                    .iter()
                    .find(|v| {
                        v.reference == PredicateRef(p.lexeme_id(Lexeme::Predicate(predicate)))
                    })
                    .expect("closed predicate catalog")
                    .clone(),
                current: dc
                    .predicates
                    .iter()
                    .find(|v| {
                        v.reference == PredicateRef(p.lexeme_id(Lexeme::Predicate(predicate)))
                    })
                    .expect("closed predicate catalog")
                    .clone(),
                other: db
                    .predicates
                    .iter()
                    .find(|v| {
                        v.reference == PredicateRef(p.lexeme_id(Lexeme::Predicate(predicate)))
                    })
                    .expect("closed predicate catalog")
                    .clone(),
            })
        })
        .collect::<Result<_>>()?;
    Ok(LexicalComparison {
        schema_version: "telysta-lexical-comparison.v1",
        ancestor: side(p, "最近共同祖先".into(), &ancestor, &ancestor, &[], &input)?,
        current: side(
            p,
            a.label().into(),
            a.head(),
            &ancestor,
            &p.branch_path(&current).map_err(invalid)?,
            &input,
        )?,
        other: side(
            p,
            b.label().into(),
            b.head(),
            &ancestor,
            &p.branch_path(other).map_err(invalid)?,
            &input,
        )?,
        meaning,
        input,
        current_branch: current,
        other_branch: other.clone(),
        senses,
        predicates,
    })
}
pub(super) fn validate_request(request: &FiniteRequest) -> Result<()> {
    request.validate().map_err(invalid)?;
    match &request.command {
        FiniteCommand::Language {
            action:
                LanguageAction::EnableLexicon { .. }
                | LanguageAction::CoinNoun { .. }
                | LanguageAction::AddNounSense { .. }
                | LanguageAction::AppendSoundChanges { .. }
                | LanguageAction::SetSpelling { .. },
            sample_changes,
        } if sample_changes.is_empty() => Ok(()),
        _ => Err(invalid(
            "lexical impact requires a language revision without workspace edits",
        )),
    }
}
fn add(out: &mut Vec<ImpactAspect>, aspect: ImpactAspect) {
    if !out.contains(&aspect) {
        out.push(aspect);
    }
}
fn form_changes(before: &FormView, after: &FormView) -> Vec<ImpactAspect> {
    let mut out = vec![];
    if before.surface != after.surface {
        add(&mut out, ImpactAspect::Spelling);
    }
    if before.phonemic != after.phonemic {
        add(&mut out, ImpactAspect::Pronunciation);
    }
    if before.segmentation != after.segmentation {
        add(&mut out, ImpactAspect::Segmentation);
    }
    if before.homophones != after.homophones || before.homographs != after.homographs {
        add(&mut out, ImpactAspect::Analysis);
    }
    out
}
fn predicate_changes(a: &PredicateChoice, b: &PredicateChoice) -> Vec<ImpactAspect> {
    let mut out = form_changes(&a.present, &b.present);
    for c in form_changes(&a.past, &b.past) {
        add(&mut out, c);
    }
    out
}
fn reading_key(p: &FiniteProject, value: Option<&ReadingView>) -> serde_json::Value {
    match value {
        Some(ReadingView::Unique { meaning }) => {
            serde_json::json!({"meaning":match meaning {MeaningIdentity::Bootstrap {meaning}=>adapt(p,meaning),MeaningIdentity::Lexical {meaning}=>meaning.as_ref().clone()}})
        }
        Some(ReadingView::Gap { code }) => serde_json::json!({"gap":code}),
        None => serde_json::Value::Null,
    }
}
fn verdict(value: &SampleEvaluation) -> serde_json::Value {
    match value {
        SampleEvaluation::Accepted { .. } => serde_json::json!({"accepted":true}),
        SampleEvaluation::Gap { code } => serde_json::json!({"gap":code}),
    }
}
fn evaluation_changes(
    p: &FiniteProject,
    before: &EvaluationView,
    after: &EvaluationView,
) -> Vec<ImpactAspect> {
    let mut out = vec![];
    // Loss of a unique reading is not a claim that immutable source spelling
    // or pronunciation was rewritten. Compare those only when both are known.
    if let (Some(a), Some(b)) = (&before.sentence, &after.sentence) {
        if a.surface != b.surface {
            add(&mut out, ImpactAspect::Spelling);
        }
        if a.phonemic != b.phonemic {
            add(&mut out, ImpactAspect::Pronunciation);
        }
        if a.segmentation != b.segmentation {
            add(&mut out, ImpactAspect::Segmentation);
        }
    }
    let a = reading_key(p, before.reading.as_ref());
    let b = reading_key(p, after.reading.as_ref());
    if verdict(&before.evaluation) != verdict(&after.evaluation) || a != b {
        add(&mut out, ImpactAspect::Analysis);
    }
    if matches!(before.reading, Some(ReadingView::Unique { .. }))
        && matches!(after.reading, Some(ReadingView::Unique { .. }))
        && a != b
    {
        add(&mut out, ImpactAspect::Meaning);
    }
    out
}
fn sense_changes(before: &SenseProjection, after: &SenseProjection) -> Vec<ImpactAspect> {
    match (before, after) {
        (SenseProjection::Available { entry: a }, SenseProjection::Available { entry: b }) => {
            let mut out = form_changes(&a.singular, &b.singular);
            for c in form_changes(&a.plural, &b.plural) {
                add(&mut out, c);
            }
            if a.owner != b.owner
                || a.animate != b.animate
                || a.label != b.label
                || a.definition != b.definition
                || a.record != b.record
            {
                add(&mut out, ImpactAspect::Meaning);
            }
            out
        }
        (SenseProjection::Gap { code: a }, SenseProjection::Gap { code: b }) if a == b => vec![],
        _ => vec![ImpactAspect::Meaning, ImpactAspect::Analysis],
    }
}
fn intent_changes(p: &FiniteProject, before: &IntentView, after: &IntentView) -> Vec<ImpactAspect> {
    match (before, after) {
        (IntentView::UndecidedSpelling {}, IntentView::UndecidedSpelling {}) => vec![],
        (IntentView::Sense { value: a }, IntentView::Sense { value: b }) => sense_changes(a, b),
        (IntentView::Meaning { value: a }, IntentView::Meaning { value: b }) => {
            evaluation_changes(p, a, b)
        }
        (IntentView::Predicate { value: a }, IntentView::Predicate { value: b }) => {
            predicate_changes(a, b)
        }
        _ => vec![ImpactAspect::Meaning, ImpactAspect::Analysis],
    }
}
pub(super) fn impact(
    loaded: &LoadedFiniteProject,
    request: FiniteRequest,
    meaning: Option<&LexicalMeaning>,
) -> Result<LexicalImpact> {
    impact_input(
        loaded,
        request,
        meaning.map(|meaning| SampleInput::LexicalMeaningRequest {
            meaning: Box::new(meaning.clone()),
        }),
    )
}
pub(super) fn impact_legacy(
    loaded: &LoadedFiniteProject,
    request: FiniteRequest,
    meaning: Meaning,
) -> Result<LexicalImpact> {
    impact_input(
        loaded,
        request,
        Some(SampleInput::MeaningRequest { meaning }),
    )
}
fn impact_input(
    loaded: &LoadedFiniteProject,
    request: FiniteRequest,
    witness_input: Option<SampleInput>,
) -> Result<LexicalImpact> {
    validate_request(&request)?;
    if request.expected_authority.as_ref() != Some(&loaded.authority) {
        return Err(Error::new("stale_project", "proposal authority is stale"));
    }
    let p = &loaded.project;
    let tx = FiniteTransaction::apply(p, request.clone()).map_err(invalid)?;
    if tx.is_replay() {
        return Err(invalid("proposal was already committed; reopen project"));
    }
    let next = tx.project();
    if p.samples() != next.samples() || p.canon() != next.canon() {
        return Err(invalid("impact proposal changed workspace"));
    }
    let before_dict = projection::catalog(p, p.head())?;
    let after_dict = projection::catalog(next, next.head())?;
    let samples = p
        .samples()
        .iter()
        .map(|source| {
            let before = projection::evaluate(p, p.head(), &source.input)?;
            let after = projection::evaluate(next, next.head(), &source.input)?;
            Ok(SampleImpact {
                source: source.clone(),
                changes: evaluation_changes(p, &before, &after),
                before,
                after,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let senses = union(&[&before_dict.senses, &after_dict.senses])
        .into_iter()
        .map(|reference| {
            let before = projection::sense(p, p.head(), &reference, &before_dict.senses)?;
            let after = projection::sense(next, next.head(), &reference, &after_dict.senses)?;
            Ok(SenseImpact {
                reference,
                changes: sense_changes(&before, &after),
                before,
                after,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let predicates = Predicate::ALL
        .into_iter()
        .map(|predicate| {
            let before = before_dict
                .predicates
                .iter()
                .find(|v| v.reference == PredicateRef(p.lexeme_id(Lexeme::Predicate(predicate))))
                .expect("closed predicate catalog")
                .clone();
            let after = after_dict
                .predicates
                .iter()
                .find(|v| v.reference == PredicateRef(p.lexeme_id(Lexeme::Predicate(predicate))))
                .expect("closed predicate catalog")
                .clone();
            Ok(PredicateImpact {
                reference: PredicateRef(p.lexeme_id(Lexeme::Predicate(predicate))),
                changes: predicate_changes(&before, &after),
                before,
                after,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let canon = p
        .canon()
        .map(|c| c.active())
        .unwrap_or_default()
        .into_iter()
        .map(|confirmation| {
            let source_before = projection::evaluate(p, p.head(), &confirmation.source.input)?;
            let source_after = projection::evaluate(next, next.head(), &confirmation.source.input)?;
            let intent_before = projection::intent(p, p.head(), confirmation, &before_dict)?;
            let intent_after = projection::intent(next, next.head(), confirmation, &after_dict)?;
            let mut changes = evaluation_changes(p, &source_before, &source_after);
            for c in intent_changes(p, &intent_before, &intent_after) {
                add(&mut changes, c);
            }
            Ok(CanonImpact {
                confirmation: confirmation.clone(),
                source_before,
                source_after,
                intent_before,
                intent_after,
                changes,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let sentence = |p: &FiniteProject| {
        witness_input
            .as_ref()
            .map(|input| projection::evaluate(p, p.head(), input))
            .transpose()
    };
    Ok(LexicalImpact {
        schema_version: "telysta-lexical-impact.v1",
        request_hash: request.request_hash().map_err(invalid)?,
        candidate_result: tx.result().clone(),
        before: projection::snapshot(p, p.head())?,
        after: projection::snapshot(next, next.head())?,
        sentence_before: sentence(p)?,
        sentence_after: sentence(next)?,
        witness_input,
        changed_samples: samples.iter().filter(|s| !s.changes.is_empty()).count(),
        changed_senses: senses.iter().filter(|s| !s.changes.is_empty()).count(),
        changed_predicates: predicates.iter().filter(|s| !s.changes.is_empty()).count(),
        changed_confirmations: canon.iter().filter(|s| !s.changes.is_empty()).count(),
        samples,
        senses,
        predicates,
        canon,
        proposed_request: request,
    })
}
