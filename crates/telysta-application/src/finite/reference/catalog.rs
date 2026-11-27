use super::*;
use lexical::{FormPeer, FormView, WordPlan};

pub(super) fn reference_form(token: ReferenceToken) -> FormView {
    FormView {
        collision_scope: "registeredFullForms",
        surface: token.spelling().into(),
        phonemic: token.phones().into_iter().map(Segment::symbol).collect(),
        segmentation: token.segmentation(),
        plan: WordPlan::Reference { words: vec![token] },
        homophones: vec![],
        homographs: vec![],
    }
}
pub(super) fn build(project: &FiniteProject, head: &HistoryHead) -> Result<Catalog> {
    let component = lexical::projection::catalog(project, head)?;
    let language = project.reference_at(head);
    let mut names = vec![];
    let mut deictic_words = vec![];
    let mut reference_evidence = None;
    if let Some(language) = language {
        for record in language.names() {
            names.push(NameChoice {
                record: record.clone(),
                form: reference_form(ReferenceToken::Name {
                    word: language.name_word(&record.request.id).map_err(invalid)?,
                }),
            });
        }
        for role in [DeicticRole::Speaker, DeicticRole::Addressee] {
            match language.deictic_word(role) {
                Ok(word) => deictic_words.push(DeicticChoice {
                    role,
                    reference: word.owner.clone(),
                    form: reference_form(ReferenceToken::Deictic { role, word }),
                }),
                Err(ReferenceError::DeicticWordsDisabled) => {}
                Err(error) => return Err(invalid(error)),
            }
        }
        let evidence = language.materialization_report(&[]).map_err(invalid)?;
        reference_evidence = Some(serde_json::from_str(evidence.json()).map_err(invalid)?);
    }
    let mut result = Catalog {
        reference_enabled: language.is_some(),
        enable_spec: ReferenceContract::current(),
        lexical_component: component,
        names,
        deictic_words,
        reference_evidence,
    };
    // Reindex across ordinary SG/PL, complete predicate PRS/PST phrases, names
    // and active role words. Peers describe registered forms; sentence reading
    // is independently checked by the complete relation in projection.rs.
    let peers = forms(&result)
        .into_iter()
        .map(|(id, form)| (id, form.surface.clone(), form.phonemic.clone()))
        .collect::<Vec<_>>();
    let update = |form: &mut FormView, own: &FormPeer| {
        form.homophones.clear();
        form.homographs.clear();
        for (peer, spelling, phones) in &peers {
            if peer == own {
                continue;
            }
            if spelling == &form.surface {
                form.homographs.push(peer.clone());
            }
            if phones == &form.phonemic {
                form.homophones.push(peer.clone());
            }
        }
    };
    for entry in &mut result.lexical_component.senses {
        update(
            &mut entry.singular,
            &FormPeer::Noun {
                reference: entry.reference.clone(),
                number: Number::Singular,
            },
        );
        update(
            &mut entry.plural,
            &FormPeer::Noun {
                reference: entry.reference.clone(),
                number: Number::Plural,
            },
        );
    }
    for entry in &mut result.lexical_component.predicates {
        update(
            &mut entry.present,
            &FormPeer::Predicate {
                reference: entry.reference.clone(),
                tense: Tense::Present,
            },
        );
        update(
            &mut entry.past,
            &FormPeer::Predicate {
                reference: entry.reference.clone(),
                tense: Tense::Past,
            },
        );
        // The bare root is a teaching form rather than an additional finite
        // predicate identity. Its partners use the same registered universe.
        entry.root.homophones = peers
            .iter()
            .filter(|(_, _, phones)| phones == &entry.root.phonemic)
            .map(|(id, _, _)| id.clone())
            .collect();
        entry.root.homographs = peers
            .iter()
            .filter(|(_, spelling, _)| spelling == &entry.root.surface)
            .map(|(id, _, _)| id.clone())
            .collect();
    }
    for entry in &mut result.names {
        update(
            &mut entry.form,
            &FormPeer::Name {
                reference: entry.record.request.id.clone(),
            },
        );
    }
    for entry in &mut result.deictic_words {
        update(
            &mut entry.form,
            &FormPeer::Deictic {
                reference: entry.reference.clone(),
                role: entry.role,
            },
        );
    }
    Ok(result)
}
pub(super) fn forms(catalog: &Catalog) -> Vec<(FormPeer, &FormView)> {
    let mut rows = vec![];
    for entry in &catalog.lexical_component.senses {
        rows.push((
            FormPeer::Noun {
                reference: entry.reference.clone(),
                number: Number::Singular,
            },
            &entry.singular,
        ));
        rows.push((
            FormPeer::Noun {
                reference: entry.reference.clone(),
                number: Number::Plural,
            },
            &entry.plural,
        ));
    }
    for entry in &catalog.lexical_component.predicates {
        rows.push((
            FormPeer::Predicate {
                reference: entry.reference.clone(),
                tense: Tense::Present,
            },
            &entry.present,
        ));
        rows.push((
            FormPeer::Predicate {
                reference: entry.reference.clone(),
                tense: Tense::Past,
            },
            &entry.past,
        ));
    }
    rows.extend(catalog.names.iter().map(|entry| {
        (
            FormPeer::Name {
                reference: entry.record.request.id.clone(),
            },
            &entry.form,
        )
    }));
    rows.extend(catalog.deictic_words.iter().map(|entry| {
        (
            FormPeer::Deictic {
                reference: entry.reference.clone(),
                role: entry.role,
            },
            &entry.form,
        )
    }));
    rows
}
