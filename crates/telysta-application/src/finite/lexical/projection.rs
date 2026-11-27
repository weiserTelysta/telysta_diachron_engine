use super::*;

pub(super) fn snapshot(p: &FiniteProject, head: &HistoryHead) -> Result<Snapshot> {
    let r = p
        .revisions()
        .iter()
        .find(|r| &r.head == head)
        .ok_or_else(|| invalid("unknown history head"))?;
    let base = p
        .bootstrap_language_at(head)
        .ok_or_else(|| invalid("missing head component"))?;
    Ok(Snapshot {
        history_head: head.clone(),
        state_semantic_hash: r.result_state.clone(),
        lexical_enabled: p.lexical_component_at(head).is_some(),
        rules: base.rules().to_vec(),
        spelling: base.spelling_mode(),
    })
}
fn symbols(segments: &[Segment]) -> String {
    segments.iter().map(|s| s.symbol()).collect()
}
pub(super) fn bootstrap_form(words: Vec<WordAnalysis>) -> FormView {
    let surface = words
        .iter()
        .map(WordAnalysis::surface)
        .collect::<Vec<_>>()
        .join(" ");
    let phonemic = words
        .iter()
        .map(|w| symbols(&w.segments()))
        .collect::<Vec<_>>()
        .join(" ");
    let segmentation = words
        .iter()
        .map(|w| {
            w.morphs()
                .iter()
                .map(|m| {
                    if m.segments().is_empty() {
                        "Ø".into()
                    } else {
                        symbols(m.segments())
                    }
                })
                .collect::<Vec<_>>()
                .join("-")
        })
        .collect::<Vec<_>>()
        .join(" ");
    FormView {
        collision_scope: "registeredFullForms",
        surface,
        phonemic,
        segmentation,
        plan: WordPlan::Bootstrap { words },
        homophones: vec![],
        homographs: vec![],
    }
}
fn lexical_form(words: Vec<LexicalWord>) -> FormView {
    FormView {
        collision_scope: "registeredFullForms",
        surface: words
            .iter()
            .map(|w| w.spelling.clone())
            .collect::<Vec<_>>()
            .join(" "),
        phonemic: words
            .iter()
            .map(LexicalWord::phonemic)
            .collect::<Vec<_>>()
            .join(" "),
        segmentation: words
            .iter()
            .map(LexicalWord::segmentation)
            .collect::<Vec<_>>()
            .join(" "),
        plan: WordPlan::Lexical { words },
        homophones: vec![],
        homographs: vec![],
    }
}
fn legacy_sentence(u: Utterance) -> SentenceView {
    SentenceView {
        surface: u.surface(),
        phonemic: u.phonemic(),
        segmentation: u.segmentation(),
        plan: SentencePlan::Bootstrap { utterance: u },
    }
}
fn lexical_sentence(u: LexicalUtterance) -> SentenceView {
    SentenceView {
        surface: u.surface(),
        phonemic: u.phonemic(),
        segmentation: u.segmentation(),
        plan: SentencePlan::Lexical {
            utterance: Box::new(u),
        },
    }
}
pub(super) fn reading(p: &FiniteProject, head: &HistoryHead, text: &str) -> Result<ReadingView> {
    if let Some(l) = p.lexical_component_at(head) {
        Ok(match l.analyze(text) {
            Ok(u) => ReadingView::Unique {
                meaning: MeaningIdentity::Lexical {
                    meaning: Box::new(u.meaning),
                },
            },
            Err(e) => ReadingView::Gap {
                code: e.try_into().map_err(invalid)?,
            },
        })
    } else {
        let l = p
            .bootstrap_language_at(head)
            .ok_or_else(|| invalid("unknown reading head"))?;
        Ok(match l.analyze(text) {
            Ok(u) => ReadingView::Unique {
                meaning: MeaningIdentity::Bootstrap {
                    meaning: u.meaning().clone(),
                },
            },
            Err(e) => ReadingView::Gap { code: e.into() },
        })
    }
}
pub(super) fn evaluate(
    p: &FiniteProject,
    head: &HistoryHead,
    input: &SampleInput,
) -> Result<EvaluationView> {
    let s = snapshot(p, head)?;
    let evaluation = p.evaluate_at(head, input).map_err(invalid)?;
    let sentence = if let SampleEvaluation::Accepted { evidence_json } = &evaluation {
        let (sentence, json) = if let Some(l) = p.lexical_component_at(head) {
            let u = match input {
                SampleInput::ReferenceSurfaceText { .. }
                | SampleInput::ReferenceMeaningRequest { .. } => {
                    return Err(super::super::unsupported_reference())
                }
                SampleInput::MeaningRequest { meaning } => l.realize(&l.adapt_meaning(meaning)),
                SampleInput::LexicalMeaningRequest { meaning } => l.realize(meaning),
                SampleInput::SurfaceText { text } => l.analyze(text),
            }
            .map_err(invalid)?;
            let json = serde_json::to_string(&u).expect("closed lexical utterance");
            (lexical_sentence(u), json)
        } else {
            let l = p.bootstrap_language_at(head).expect("validated head");
            let u = match input {
                SampleInput::ReferenceSurfaceText { .. }
                | SampleInput::ReferenceMeaningRequest { .. } => {
                    return Err(super::super::unsupported_reference())
                }
                SampleInput::MeaningRequest { meaning } => l.realize(meaning),
                SampleInput::SurfaceText { text } => l.analyze(text),
                SampleInput::LexicalMeaningRequest { .. } => {
                    return Err(invalid("accepted lexical request on inactive head"))
                }
            }
            .map_err(invalid)?;
            let json = serde_json::to_string(&u).expect("closed bootstrap utterance");
            (legacy_sentence(u), json)
        };
        if &json != evidence_json {
            return Err(Error::new(
                "invalid_project",
                "display disagrees with validated evaluator",
            ));
        }
        Some(sentence)
    } else {
        None
    };
    let reading = sentence
        .as_ref()
        .map(|u| reading(p, head, &u.surface))
        .transpose()?;
    Ok(EvaluationView {
        input: input.clone(),
        history_head: head.clone(),
        state_semantic_hash: s.state_semantic_hash,
        evaluation,
        sentence,
        reading,
    })
}
fn refs(p: &FiniteProject, head: &HistoryHead) -> Vec<SenseRef> {
    Noun::ALL
        .into_iter()
        .map(|n| SenseRef::Builtin {
            id: p.lexeme_id(Lexeme::Noun(n)),
        })
        .chain(
            p.lexical_component_at(head)
                .into_iter()
                .flat_map(|l| l.senses())
                .map(|s| SenseRef::Authored { id: s.id.clone() }),
        )
        .collect()
}
fn entry(p: &FiniteProject, head: &HistoryHead, reference: &SenseRef) -> Result<SenseView> {
    let l = p.lexical_component_at(head);
    let (owner, label, definition, animate, record, noun) = match reference {
        SenseRef::Builtin { id } => {
            if p.lexeme_id(id.lexeme()) != *id {
                return Err(invalid("foreign builtin reference"));
            }
            let Lexeme::Noun(n) = id.lexeme() else {
                return Err(invalid("noun sense required"));
            };
            (
                LexemeRef::Builtin { id: id.clone() },
                n.gloss().to_owned(),
                format!("builtin {}", n.gloss()),
                n.is_animate(),
                None,
                Some(n),
            )
        }
        SenseRef::Authored { id } => {
            if id.language_id() != p.language_id() {
                return Err(invalid("foreign sense reference"));
            }
            let r = l
                .and_then(|l| l.senses().find(|s| &s.id == id))
                .ok_or_else(|| invalid("unavailable dictionary sense"))?;
            (
                r.owner.clone(),
                r.label.clone(),
                r.definition.clone(),
                r.animate,
                Some(r.clone()),
                None,
            )
        }
    };
    let form = |number| {
        if let Some(l) = l {
            l.nominal(&LexicalNounPhrase {
                nominal: NominalExpr::Sense {
                    sense: reference.clone(),
                },
                number,
            })
            .map(lexical_form)
            .map_err(invalid)
        } else {
            Ok(bootstrap_form(
                p.bootstrap_language_at(head)
                    .expect("validated head")
                    .noun_phrase_analysis(NounPhrase {
                        noun: noun.expect("builtin legacy sense"),
                        number,
                    }),
            ))
        }
    };
    Ok(SenseView {
        reference: reference.clone(),
        owner,
        label,
        definition,
        animate,
        record,
        singular: form(Number::Singular)?,
        plural: form(Number::Plural)?,
    })
}
fn predicate_component(
    p: &FiniteProject,
    head: &HistoryHead,
    predicate: Predicate,
) -> Result<PredicateChoice> {
    let base = p
        .bootstrap_language_at(head)
        .ok_or_else(|| invalid("unknown predicate head"))?;
    // Extract the actual complete VP words from the existing grammar, keeping
    // bound affixes inside their word and independent tense markers separate.
    let form = |tense| -> Result<FormView> {
        let u = base
            .realize(&Meaning {
                subject: NounPhrase {
                    noun: Noun::Person,
                    number: Number::Singular,
                },
                predicate,
                object: predicate.is_transitive().then_some(NounPhrase {
                    noun: Noun::Stone,
                    number: Number::Singular,
                }),
                polarity: Polarity::Positive,
                tense,
                speech_act: SpeechAct::Statement,
            })
            .map_err(invalid)?;
        Ok(bootstrap_form(u.words().iter().filter(|w|w.morphs().iter().any(|m|matches!(m.kind(),MorphKind::Past)|matches!(m.kind(),MorphKind::Root(Lexeme::Predicate(v)) if v==predicate))).cloned().collect()))
    };
    Ok(PredicateChoice {
        reference: PredicateRef(p.lexeme_id(Lexeme::Predicate(predicate))),
        label: predicate.gloss(),
        transitive: predicate.is_transitive(),
        root: bootstrap_form(vec![base.lexeme_analysis(Lexeme::Predicate(predicate))]),
        present: form(Tense::Present)?,
        past: form(Tense::Past)?,
    })
}
fn add_peers(form: &mut FormView, own: Option<&FormPeer>, peers: &[(FormPeer, String, String)]) {
    for (peer, surface, phones) in peers {
        if own.is_some_and(|own| peer == own) {
            continue;
        }
        if surface == &form.surface {
            form.homographs.push(peer.clone());
        }
        if phones == &form.phonemic {
            form.homophones.push(peer.clone());
        }
    }
}
fn peer_rows(
    senses: &[SenseView],
    predicates: &[PredicateChoice],
) -> Vec<(FormPeer, String, String)> {
    let mut peers = vec![];
    for e in senses {
        for (number, f) in [(Number::Singular, &e.singular), (Number::Plural, &e.plural)] {
            peers.push((
                FormPeer::Noun {
                    reference: e.reference.clone(),
                    number,
                },
                f.surface.clone(),
                f.phonemic.clone(),
            ));
        }
    }
    for e in predicates {
        for (tense, f) in [(Tense::Present, &e.present), (Tense::Past, &e.past)] {
            peers.push((
                FormPeer::Predicate {
                    reference: e.reference.clone(),
                    tense,
                },
                f.surface.clone(),
                f.phonemic.clone(),
            ));
        }
    }
    peers
}
fn paradigms(
    p: &FiniteProject,
    head: &HistoryHead,
) -> Result<(Vec<SenseView>, Vec<PredicateChoice>)> {
    snapshot(p, head)?;
    let mut senses = refs(p, head)
        .iter()
        .map(|s| entry(p, head, s))
        .collect::<Result<Vec<_>>>()?;
    let mut predicates = Predicate::ALL
        .into_iter()
        .map(|v| predicate_component(p, head, v))
        .collect::<Result<Vec<_>>>()?;
    let peers = peer_rows(&senses, &predicates);
    for e in &mut senses {
        for (number, f) in [
            (Number::Singular, &mut e.singular),
            (Number::Plural, &mut e.plural),
        ] {
            add_peers(
                f,
                Some(&FormPeer::Noun {
                    reference: e.reference.clone(),
                    number,
                }),
                &peers,
            );
        }
    }
    for e in &mut predicates {
        add_peers(
            &mut e.root,
            Some(&FormPeer::Predicate {
                reference: e.reference.clone(),
                tense: Tense::Present,
            }),
            &peers,
        );
        for (tense, f) in [(Tense::Present, &mut e.present), (Tense::Past, &mut e.past)] {
            add_peers(
                f,
                Some(&FormPeer::Predicate {
                    reference: e.reference.clone(),
                    tense,
                }),
                &peers,
            );
        }
    }
    Ok((senses, predicates))
}
pub(in crate::finite) fn sense(
    p: &FiniteProject,
    head: &HistoryHead,
    reference: &SenseRef,
    entries: &[SenseView],
) -> Result<SenseProjection> {
    match reference {
        SenseRef::Builtin { id } if p.lexeme_id(id.lexeme()) != *id => {
            return Err(invalid("foreign sense"))
        }
        SenseRef::Authored { id } if id.language_id() != p.language_id() => {
            return Err(invalid("foreign sense"))
        }
        _ => {}
    }
    Ok(
        if let Some(e) = entries.iter().find(|e| &e.reference == reference) {
            SenseProjection::Available {
                entry: Box::new(e.clone()),
            }
        } else {
            SenseProjection::Gap {
                code: if p.lexical_component_at(head).is_none() {
                    SampleGap::LexicalLayerNotEnabled
                } else {
                    SampleGap::SenseUnavailableAtHead
                },
            }
        },
    )
}
pub(in crate::finite) fn catalog(p: &FiniteProject, head: &HistoryHead) -> Result<Catalog> {
    let (senses, predicates) = paradigms(p, head)?;
    Ok(Catalog {
        lexical_enabled: p.lexical_component_at(head).is_some(),
        enable_spec: LexicalContract::current(),
        senses,
        predicates,
        sounds: Segment::CONFIGURABLE_ALL
            .into_iter()
            .map(|segment| SoundChoice {
                segment,
                symbol: segment.symbol(),
                features: segment.features(),
            })
            .collect(),
        numbers: [Number::Singular, Number::Plural],
        tenses: [Tense::Present, Tense::Past],
        polarities: [Polarity::Positive, Polarity::Negative],
    })
}
pub(super) fn intent(
    p: &FiniteProject,
    head: &HistoryHead,
    c: &Confirmation,
    catalog: &Catalog,
) -> Result<IntentView> {
    Ok(match &c.binding {
        CanonBinding::NamedReferent { .. } | CanonBinding::ReferenceMeaning { .. } => {
            return Err(super::super::unsupported_reference())
        }
        CanonBinding::UndecidedSpelling {} => IntentView::UndecidedSpelling {},
        CanonBinding::Lexeme { id } => match id.lexeme() {
            Lexeme::Noun(_) => IntentView::Sense {
                value: sense(
                    p,
                    head,
                    &SenseRef::Builtin { id: id.clone() },
                    &catalog.senses,
                )?,
            },
            Lexeme::Predicate(predicate) => IntentView::Predicate {
                value: catalog
                    .predicates
                    .iter()
                    .find(|v| {
                        v.reference == PredicateRef(p.lexeme_id(Lexeme::Predicate(predicate)))
                    })
                    .ok_or_else(|| invalid("unknown predicate"))?
                    .clone()
                    .into(),
            },
        },
        CanonBinding::Sense { id } => IntentView::Sense {
            value: if p.lexical_component_at(head).is_none() {
                SenseProjection::Gap {
                    code: SampleGap::LexicalLayerNotEnabled,
                }
            } else {
                sense(p, head, id, &catalog.senses)?
            },
        },
        CanonBinding::Meaning { meaning } => IntentView::Meaning {
            value: evaluate(
                p,
                head,
                &SampleInput::MeaningRequest {
                    meaning: meaning.clone(),
                },
            )?
            .into(),
        },
        CanonBinding::LexicalMeaning { meaning } => IntentView::Meaning {
            value: evaluate(
                p,
                head,
                &SampleInput::LexicalMeaningRequest {
                    meaning: meaning.clone(),
                },
            )?
            .into(),
        },
    })
}
pub(super) fn formation(
    p: &FiniteProject,
    expression: &NominalExpr,
    number: Number,
    catalog: &Catalog,
) -> Result<FormationResult> {
    let Some(l) = p.lexical_component() else {
        return Ok(FormationResult::Gap {
            code: SampleGap::LexicalLayerNotEnabled,
        });
    };
    match l.animate(expression).and_then(|animate| {
        l.nominal(&LexicalNounPhrase {
            nominal: expression.clone(),
            number,
        })
        .map(|words| (animate, words))
    }) {
        Ok((animate, words)) => {
            let mut form = lexical_form(words);
            let own = match expression {
                NominalExpr::Sense { sense } => Some(FormPeer::Noun {
                    reference: sense.clone(),
                    number,
                }),
                _ => None,
            };
            add_peers(
                &mut form,
                own.as_ref(),
                &peer_rows(&catalog.senses, &catalog.predicates),
            );
            Ok(FormationResult::Form {
                expression: expression.clone(),
                number,
                animate,
                form: Box::new(form),
            })
        }
        Err(e) => Ok(FormationResult::Gap {
            code: e.try_into().map_err(invalid)?,
        }),
    }
}
