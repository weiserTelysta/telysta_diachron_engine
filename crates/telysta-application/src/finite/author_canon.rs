//! One-snapshot read projections for source-bound author intent. Catalog entries
//! are existing typed lexemes; no association modifies the grammar or lexicon.
use super::{comparison::LexemeForm, sentence_display, FiniteApplicationError};
use crate::preview::SentenceReport;
use serde::Serialize;
use telysta_core::{
    execution_identity::ProjectId,
    finite::{
        canon_source_hash, BranchId, CanonDecision, Confirmation, FiniteAuthorityHash,
        FiniteLexemeId, HistoryHead, LanguageId, ObjectHash, SampleEvaluation, SampleRecord,
    },
    preview::{Lexeme, Noun, Predicate},
};
use telysta_storage::finite::LoadedFiniteProject;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorCanonReport {
    pub schema_version: &'static str,
    pub project_id: ProjectId,
    pub language_id: LanguageId,
    pub authority_hash: FiniteAuthorityHash,
    pub history_head: HistoryHead,
    pub active_branch: BranchId,
    pub profile: &'static str,
    pub has_canon_history: bool,
    pub sources: Vec<CanonSource>,
    pub lexemes: Vec<CanonLexemeChoice>,
    pub active: Vec<Confirmation>,
    pub decisions: Vec<CanonDecision>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonSource {
    pub sample: SampleRecord,
    pub source_hash: ObjectHash,
    pub current_evaluation: SampleEvaluation,
    pub current_sentence: Option<SentenceReport>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonLexemeChoice {
    pub id: FiniteLexemeId,
    pub gloss: &'static str,
    pub form: LexemeForm,
}

pub(super) fn build(
    loaded: &LoadedFiniteProject,
) -> Result<AuthorCanonReport, FiniteApplicationError> {
    let project = &loaded.project;
    let current = project
        .current_samples()
        .map_err(|e| FiniteApplicationError::new("invalid_project", e.to_string()))?;
    let sources = project
        .samples()
        .iter()
        .zip(current)
        .map(|(sample, evaluation)| {
            Ok(CanonSource {
                sample: sample.clone(),
                source_hash: canon_source_hash(sample),
                current_sentence: sentence_display(
                    &sample.input,
                    project.bootstrap_language(),
                    &evaluation.evaluation,
                )?,
                current_evaluation: evaluation.evaluation,
            })
        })
        .collect::<Result<_, FiniteApplicationError>>()?;
    let lexemes = Noun::ALL
        .into_iter()
        .map(Lexeme::Noun)
        .chain(Predicate::ALL.into_iter().map(Lexeme::Predicate))
        .map(|id| CanonLexemeChoice {
            id: project.lexeme_id(id),
            gloss: id.gloss(),
            form: project.bootstrap_language().lexeme_analysis(id).into(),
        })
        .collect();
    Ok(AuthorCanonReport {
        schema_version: "telysta-author-canon.v1",
        project_id: project.project_id().clone(),
        language_id: project.language_id().clone(),
        authority_hash: loaded.authority.clone(),
        history_head: project.head().clone(),
        active_branch: project.active_branch(),
        profile: project.bootstrap_language().profile().as_str(),
        has_canon_history: project.has_canon_history(),
        sources,
        lexemes,
        active: project
            .canon()
            .map(|j| j.active().into_iter().cloned().collect())
            .unwrap_or_default(),
        decisions: project
            .canon()
            .map(|j| j.decisions().to_vec())
            .unwrap_or_default(),
    })
}
