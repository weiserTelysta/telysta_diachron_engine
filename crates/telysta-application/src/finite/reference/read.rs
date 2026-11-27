use super::*;
use serde::Deserialize;
use telysta_core::{execution_identity::ProjectId, CommandResponse};
use telysta_storage::finite::FiniteProjectStore;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Request {
    schema_version: String,
    project_root: String,
    project_id: ProjectId,
    language_id: LanguageId,
    expected_authority: FiniteAuthorityHash,
    action: Action,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RoleDraft {
    stable_key: String,
    phones: Vec<Segment>,
    animate: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PairDraft {
    speaker: RoleDraft,
    addressee: RoleDraft,
}
impl PairDraft {
    fn words(self, project: &FiniteProject) -> Result<DeicticWords> {
        let word = |draft: RoleDraft| -> Result<DeicticWordInput> {
            Ok(DeicticWordInput {
                id: LexemeId::new(project.language_id().clone(), &draft.stable_key)
                    .map_err(invalid)?,
                phones: draft.phones,
                animate: draft.animate,
            })
        };
        Ok(DeicticWords {
            speaker: word(self.speaker)?,
            addressee: word(self.addressee)?,
        })
    }
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LineDraft {
    stable_key: String,
    source: SceneSource,
}
#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum Action {
    Catalog {},
    InspectCanon {},
    Evaluate {
        head: HistoryHead,
        input: SampleInput,
    },
    EvaluateSource {
        head: HistoryHead,
        source_id: String,
    },
    InspectScene {
        id: SceneId,
        #[serde(deserialize_with = "super::super::required_option")]
        revision: Option<SceneRevisionId>,
    },
    CompareBranches {
        other_branch: BranchId,
        input: SampleInput,
    },
    PreviewChange {
        request: Box<FiniteRequest>,
        #[serde(deserialize_with = "super::super::required_option")]
        witness: Option<SampleInput>,
    },
    PreviewFormation {
        expression: NominalExpr,
        number: Number,
    },
    PrepareNoun {
        stable_key: String,
        formation: Formation,
        label: String,
        definition: String,
    },
    PrepareSense {
        stable_key: String,
        owner: LexemeRef,
        label: String,
        definition: String,
        animate: bool,
    },
    PrepareName {
        stable_key: String,
        formation: NameFormation,
        animate: bool,
        label: String,
        definition: String,
    },
    PrepareReferent {
        stable_key: String,
        label: String,
        definition: String,
    },
    PrepareScene {
        stable_key: String,
        #[serde(deserialize_with = "super::super::required_option")]
        expected_revision: Option<SceneRevisionId>,
        label: String,
        annotation: String,
        lines: Vec<LineDraft>,
    },
    PrepareEnableReference {
        #[serde(deserialize_with = "super::super::required_option")]
        pronouns: Option<PairDraft>,
    },
    PrepareDeicticWords {
        #[serde(deserialize_with = "super::super::required_option")]
        pair: Option<PairDraft>,
    },
}
fn language(action: LanguageAction) -> FiniteCommand {
    FiniteCommand::Language {
        action,
        sample_changes: vec![],
    }
}
pub(in crate::finite) fn read(
    raw: &str,
) -> Result<CommandResponse<super::super::FiniteProjectResponse>> {
    let request: Request = serde_json::from_str(raw).map_err(invalid)?;
    if request.schema_version != REQUEST_SCHEMA {
        return Err(Error::new(
            "unsupported_schema",
            "unsupported Reference read schema",
        ));
    }
    if let Action::PreviewChange { request, .. } = &request.action {
        compare::validate_request(request)?;
    }
    let loaded = FiniteProjectStore::new(request.project_root)?.load()?;
    let project = &loaded.project;
    if project.project_id() != &request.project_id || project.language_id() != &request.language_id
    {
        return Err(Error::new(
            "source_mismatch",
            "project/language identity mismatch",
        ));
    }
    if loaded.authority != request.expected_authority {
        return Err(Error::new("stale_project", "档案已经更新，请重新打开。"));
    }
    let mut report = workspace::project(&loaded)?;
    match request.action {
        Action::Catalog {} | Action::InspectCanon {} => {}
        Action::Evaluate { head, input } => report.query = Some(evaluate(project, &head, &input)?),
        Action::EvaluateSource { head, source_id } => {
            report.query = Some(evaluate_source(project, &head, &source_id)?)
        }
        Action::InspectScene { id, revision } => {
            if id.project_id() != project.project_id() {
                return Err(invalid("foreign Scene"));
            }
            report.selected_scene = Some(
                match revision {
                    Some(revision) => report
                        .scene_history
                        .iter()
                        .find(|r| r.scene == id && r.id == revision),
                    None => report.scenes.iter().find(|r| r.scene == id),
                }
                .ok_or_else(|| invalid("Scene revision unavailable"))?
                .clone(),
            );
        }
        Action::CompareBranches {
            other_branch,
            input,
        } => report.comparison = Some(compare::branches(&loaded, &other_branch, &input)?),
        Action::PreviewChange { request, witness } => {
            report.impact = Some(compare::impact(&loaded, *request, witness.as_ref())?)
        }
        Action::PreviewFormation { expression, number } => {
            report.formation = Some(formation(project, &expression, number, &report.catalog)?)
        }
        Action::PrepareNoun {
            stable_key,
            formation,
            label,
            definition,
        } => {
            report.prepared_command = Some(language(LanguageAction::CoinNoun {
                request: CoinNoun {
                    lexeme_id: LexemeId::new(project.language_id().clone(), &stable_key)
                        .map_err(invalid)?,
                    sense_id: SenseId::new(project.language_id().clone(), &stable_key)
                        .map_err(invalid)?,
                    formation,
                    label,
                    definition,
                },
            }))
        }
        Action::PrepareSense {
            stable_key,
            owner,
            label,
            definition,
            animate,
        } => {
            report.prepared_command = Some(language(LanguageAction::AddNounSense {
                request: AddNounSense {
                    id: SenseId::new(project.language_id().clone(), &stable_key)
                        .map_err(invalid)?,
                    owner,
                    label,
                    definition,
                    animate,
                },
            }))
        }
        Action::PrepareName {
            stable_key,
            formation,
            animate,
            label,
            definition,
        } => {
            report.prepared_command = Some(language(LanguageAction::CoinName {
                request: CoinName {
                    id: LexemeId::new(project.language_id().clone(), &stable_key)
                        .map_err(invalid)?,
                    formation,
                    animate,
                    label,
                    definition,
                },
            }))
        }
        Action::PrepareReferent {
            stable_key,
            label,
            definition,
        } => {
            report.prepared_command = Some(FiniteCommand::ReferenceWorkspace {
                action: ReferenceWorkspaceAction::DeclareReferent {
                    id: ReferentId::new(project.project_id().clone(), stable_key)
                        .map_err(invalid)?,
                    label,
                    definition,
                },
            })
        }
        Action::PrepareScene {
            stable_key,
            expected_revision,
            label,
            annotation,
            lines,
        } => {
            report.prepared_command = Some(FiniteCommand::ReferenceWorkspace {
                action: ReferenceWorkspaceAction::SaveScene {
                    request: SaveScene {
                        id: SceneId::new(project.project_id().clone(), stable_key)
                            .map_err(invalid)?,
                        expected_revision,
                        label,
                        annotation,
                        lines: lines
                            .into_iter()
                            .map(|line| {
                                Ok(SceneLineRequest {
                                    id: LineId::new(project.project_id().clone(), line.stable_key)
                                        .map_err(invalid)?,
                                    source: line.source,
                                })
                            })
                            .collect::<Result<_>>()?,
                    },
                },
            })
        }
        Action::PrepareEnableReference { pronouns } => {
            report.prepared_command = Some(language(LanguageAction::EnableReference {
                spec: ReferenceContract::current(),
                pronouns: pronouns.map(|p| p.words(project)).transpose()?,
            }))
        }
        Action::PrepareDeicticWords { pair } => {
            report.prepared_command = Some(language(LanguageAction::SetDeicticWords {
                pair: pair.map(|p| p.words(project)).transpose()?,
            }))
        }
    }
    Ok(CommandResponse::new(
        "finite_project",
        finish_response(&loaded, report, None, false, None, None)?,
    ))
}
fn formation(
    project: &FiniteProject,
    expression: &NominalExpr,
    number: Number,
    catalog: &Catalog,
) -> Result<lexical::FormationResult> {
    let Some(language) = project.lexical_component() else {
        return Ok(lexical::FormationResult::Gap {
            code: SampleGap::LexicalLayerNotEnabled,
        });
    };
    match language.animate(expression).and_then(|animate| {
        language
            .nominal(&LexicalNounPhrase {
                nominal: expression.clone(),
                number,
            })
            .map(|words| (animate, words))
    }) {
        Ok((animate, words)) => {
            let mut form = lexical::FormView {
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
                plan: lexical::WordPlan::Lexical { words },
                homophones: vec![],
                homographs: vec![],
            };
            let own = match expression {
                NominalExpr::Sense { sense } => Some(lexical::FormPeer::Noun {
                    reference: sense.clone(),
                    number,
                }),
                _ => None,
            };
            for (peer, other) in catalog::forms(catalog) {
                if own.as_ref() == Some(&peer) {
                    continue;
                }
                if other.surface == form.surface {
                    form.homographs.push(peer.clone());
                }
                if other.phonemic == form.phonemic {
                    form.homophones.push(peer);
                }
            }
            Ok(lexical::FormationResult::Form {
                expression: expression.clone(),
                number,
                animate,
                form: Box::new(form),
            })
        }
        Err(error) => Ok(lexical::FormationResult::Gap {
            code: error.try_into().map_err(invalid)?,
        }),
    }
}
pub(in crate::finite) fn response(
    loaded: &LoadedFiniteProject,
    query: Option<(SampleInput, Option<String>)>,
    original_result: Option<LedgerResult>,
    replayed: bool,
    cleanup_warning: Option<String>,
    recovery: Option<super::super::FiniteRecoveryStatus>,
) -> Result<super::super::FiniteProjectResponse> {
    let project = &loaded.project;
    let mut report = workspace::project(loaded)?;
    if let Some((input, text)) = query {
        report.query = Some(evaluate(project, project.head(), &input)?);
        report.analysis = text
            .map(|text| evaluate(project, project.head(), &SampleInput::SurfaceText { text }))
            .transpose()?;
    }
    finish_response(
        loaded,
        report,
        original_result,
        replayed,
        cleanup_warning,
        recovery,
    )
}
fn finish_response(
    loaded: &LoadedFiniteProject,
    report: ProjectReport,
    original_result: Option<LedgerResult>,
    replayed: bool,
    cleanup_warning: Option<String>,
    recovery: Option<super::super::FiniteRecoveryStatus>,
) -> Result<super::super::FiniteProjectResponse> {
    let project = &loaded.project;
    let manual_markdown = Some(manual::build(loaded, &report)?);
    Ok(super::super::FiniteProjectResponse {
        schema_version: super::super::RESPONSE_SCHEMA_V8,
        project_id: Some(project.project_id().clone()),
        language_id: Some(project.language_id().clone()),
        history_head: Some(project.head().clone()),
        state_semantic_hash: Some(project.state_hash().clone()),
        authority_hash: Some(loaded.authority.clone()),
        root_spec: Some(project.root_spec().clone()),
        write_context: Some(super::super::WriteContext {
            command_schema: project.command_schema(),
            has_canon_history: project.has_canon_history(),
            lexical_enabled: Some(project.lexical_component().is_some()),
            reference_enabled: Some(project.reference_language().is_some()),
        }),
        sound_design: None,
        branch_context: Some(super::super::BranchContext {
            active_branch: project.active_branch(),
            branches: project.branches(),
            current_path: project
                .branch_path(&project.active_branch())
                .map_err(invalid)?,
        }),
        comparison: None,
        impact: None,
        author_canon: None,
        lexical: None,
        reference: Some(report),
        revisions: project.revisions().to_vec(),
        ledger: project.ledger().to_vec(),
        samples: project.samples().to_vec(),
        current_samples: project.current_samples().map_err(invalid)?,
        sample_displays: vec![],
        original_result,
        replayed,
        cleanup_warning,
        recovery,
        projection_error: None,
        preview: None,
        manual_markdown,
    })
}

pub(in crate::finite) fn legacy_comparison(
    loaded: &LoadedFiniteProject,
    other: &BranchId,
    meaning: Meaning,
) -> Result<super::super::FiniteProjectResponse> {
    let mut report = workspace::project(loaded)?;
    report.comparison = Some(compare::branches(
        loaded,
        other,
        &SampleInput::MeaningRequest { meaning },
    )?);
    finish_response(loaded, report, None, false, None, None)
}
pub(in crate::finite) fn legacy_impact(
    loaded: &LoadedFiniteProject,
    request: FiniteRequest,
    meaning: Meaning,
) -> Result<super::super::FiniteProjectResponse> {
    let mut report = workspace::project(loaded)?;
    report.impact = Some(compare::impact(
        loaded,
        request,
        Some(&SampleInput::MeaningRequest { meaning }),
    )?);
    finish_response(loaded, report, None, false, None, None)
}
