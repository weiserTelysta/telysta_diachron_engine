//! Full saved lexical relation. All forms/evaluations come from core; this
//! module owns no language construction, mutation or persistent caches.
mod compare;
mod manual;
mod model;
pub(in crate::finite) mod projection;
use super::{FiniteApplicationError as Error, FiniteProjectResponse, ImpactAspect};
pub use model::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use telysta_core::{
    execution_identity::ProjectId,
    finite::*,
    preview::{
        history::{SoundRule, SpellingMode},
        lexical::*,
        phonology::{Features, Segment},
        Lexeme, Meaning, MorphKind, Noun, NounPhrase, Number, Polarity, Predicate, SpeechAct,
        Tense, Utterance, WordAnalysis,
    },
    CommandResponse,
};
use telysta_storage::finite::LoadedFiniteProject;
type Result<T> = std::result::Result<T, Error>;
fn invalid(e: impl ToString) -> Error {
    Error::new("invalid_lexical_query", e.to_string())
}

pub(super) fn project(
    loaded: &LoadedFiniteProject,
    query: Option<(SampleInput, Option<String>)>,
) -> Result<LexicalProjectReport> {
    let p = &loaded.project;
    super::reference_protocol(p)?;
    let catalog = projection::catalog(p, p.head())?;
    let samples = p
        .samples()
        .iter()
        .map(|source| {
            let source_view = projection::evaluate(p, &source.source_head, &source.input)?;
            if source_view.evaluation != source.original_evaluation {
                return Err(Error::new(
                    "invalid_project",
                    "source evaluation differs from validated artifact",
                ));
            }
            Ok(SavedSampleView {
                source: source.clone(),
                source_hash: canon_source_hash(source),
                source_view,
                current_view: projection::evaluate(p, p.head(), &source.input)?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let active = p
        .canon()
        .map(|c| c.active())
        .unwrap_or_default()
        .into_iter()
        .map(|c| {
            Ok(ConfirmationView {
                confirmation: c.clone(),
                source_view: projection::evaluate(p, &c.source.source_head, &c.source.input)?,
                current_source: projection::evaluate(p, p.head(), &c.source.input)?,
                intent: projection::intent(p, p.head(), c, &catalog)?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let (query, analysis) = if let Some((input, text)) = query {
        (
            Some(projection::evaluate(p, p.head(), &input)?),
            text.map(|text| projection::evaluate(p, p.head(), &SampleInput::SurfaceText { text }))
                .transpose()?,
        )
    } else {
        (None, None)
    };
    Ok(LexicalProjectReport {
        schema_version: "telysta-lexical-project.v1",
        snapshot: projection::snapshot(p, p.head())?,
        contract: p.lexical_contract_at(p.head()).cloned(),
        catalog,
        samples,
        canon: CanonView {
            active,
            decisions: p
                .canon()
                .map(|c| c.decisions().to_vec())
                .unwrap_or_default(),
        },
        query,
        analysis,
        formation: None,
        prepared_command: None,
        comparison: None,
        impact: None,
    })
}

pub(super) fn manual(
    loaded: &LoadedFiniteProject,
    report: &LexicalProjectReport,
) -> Result<String> {
    manual::build(loaded, report)
}
pub(super) fn legacy_comparison(
    loaded: &LoadedFiniteProject,
    branch: &BranchId,
    meaning: Meaning,
) -> Result<LexicalComparison> {
    compare::branches_legacy(loaded, branch, meaning)
}
pub(super) fn legacy_impact(
    loaded: &LoadedFiniteProject,
    request: FiniteRequest,
    meaning: Meaning,
) -> Result<LexicalImpact> {
    compare::impact_legacy(loaded, request, meaning)
}

pub const REQUEST_SCHEMA: &str = "telysta-finite-project-request.v5";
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
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum Action {
    Catalog {},
    Evaluate {
        head: HistoryHead,
        input: SampleInput,
    },
    PreviewFormation {
        expression: NominalExpr,
        number: Number,
    },
    CompareBranches {
        other_branch: BranchId,
        meaning: LexicalMeaning,
    },
    PreviewChange {
        request: Box<FiniteRequest>,
        #[serde(deserialize_with = "super::required_option")]
        meaning: Option<Box<LexicalMeaning>>,
    },
    InspectCanon {},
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
}
pub(super) fn read(raw: &str) -> Result<CommandResponse<FiniteProjectResponse>> {
    let request: Request = serde_json::from_str(raw).map_err(invalid)?;
    if request.schema_version != REQUEST_SCHEMA {
        return Err(Error::new(
            "unsupported_schema",
            "unsupported lexical read schema",
        ));
    }
    // Validate the entire closed proposal before filesystem access.
    if let Action::PreviewChange { request, .. } = &request.action {
        compare::validate_request(request)?;
    }
    let loaded = telysta_storage::finite::FiniteProjectStore::new(request.project_root)?.load()?;
    super::reference_protocol(&loaded.project)?;
    if loaded.project.project_id() != &request.project_id
        || loaded.project.language_id() != &request.language_id
    {
        return Err(Error::new(
            "source_mismatch",
            "project/language identity mismatch",
        ));
    }
    if loaded.authority != request.expected_authority {
        return Err(Error::new("stale_project", "档案已经更新，请重新打开。"));
    }
    let mut response = super::response_v7(&loaded, None, None, false, None, None)?;
    let report = response.lexical.as_mut().expect("v7 report");
    match request.action {
        Action::Catalog {} | Action::InspectCanon {} => {}
        Action::PrepareNoun {
            stable_key,
            formation,
            label,
            definition,
        } => {
            report.prepared_command = Some(FiniteCommand::Language {
                action: LanguageAction::CoinNoun {
                    request: CoinNoun {
                        lexeme_id: LexemeId::new(loaded.project.language_id().clone(), &stable_key)
                            .map_err(invalid)?,
                        sense_id: SenseId::new(loaded.project.language_id().clone(), &stable_key)
                            .map_err(invalid)?,
                        formation,
                        label,
                        definition,
                    },
                },
                sample_changes: vec![],
            });
        }
        Action::PrepareSense {
            stable_key,
            owner,
            label,
            definition,
            animate,
        } => {
            report.prepared_command = Some(FiniteCommand::Language {
                action: LanguageAction::AddNounSense {
                    request: AddNounSense {
                        id: SenseId::new(loaded.project.language_id().clone(), &stable_key)
                            .map_err(invalid)?,
                        owner,
                        label,
                        definition,
                        animate,
                    },
                },
                sample_changes: vec![],
            });
        }
        Action::Evaluate { head, input } => {
            report.query = Some(projection::evaluate(&loaded.project, &head, &input)?)
        }
        Action::PreviewFormation { expression, number } => {
            report.formation = Some(projection::formation(
                &loaded.project,
                &expression,
                number,
                &report.catalog,
            )?)
        }
        Action::CompareBranches {
            other_branch,
            meaning,
        } => report.comparison = Some(compare::branches(&loaded, &other_branch, meaning)?),
        Action::PreviewChange { request, meaning } => {
            report.impact = Some(compare::impact(&loaded, *request, meaning.as_deref())?)
        }
    }
    response.manual_markdown = Some(manual(&loaded, report)?);
    Ok(CommandResponse::new("finite_project", response))
}
