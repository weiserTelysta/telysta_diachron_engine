use super::model::*;
use crate::{
    execution_identity::ProjectId,
    preview::{ExpressionGap, Meaning, PreviewLanguage},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// An initial request can bind its samples after the language head is known.
/// The request hash contains this declaration, never its own resulting head.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum SourceBinding {
    BindToResult,
    Existing { head: HistoryHead },
}
// Internally tagged unit variants otherwise accept discarded extra fields in
// serde. An empty struct variant requires the complete closed object shape.
impl<'de> Deserialize<'de> for SourceBinding {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
        enum Input {
            BindToResult {},
            Existing { head: HistoryHead },
        }
        Ok(match Input::deserialize(d)? {
            Input::BindToResult {} => Self::BindToResult,
            Input::Existing { head } => Self::Existing { head },
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum SampleInput {
    MeaningRequest { meaning: Meaning },
    SurfaceText { text: String },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum SampleChange {
    Add {
        id: String,
        input: SampleInput,
        annotation: String,
        source: SourceBinding,
    },
    Remove {
        id: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SampleGap {
    UnsupportedSpeechAct,
    ValencyMismatch,
    AnimateSubjectRequired,
    UnknownWord,
    MalformedSentence,
    InputTooLong,
    AmbiguousSurface,
}
impl From<ExpressionGap> for SampleGap {
    fn from(gap: ExpressionGap) -> Self {
        match gap {
            ExpressionGap::UnsupportedSpeechAct(_) => Self::UnsupportedSpeechAct,
            ExpressionGap::ValencyMismatch(_) => Self::ValencyMismatch,
            ExpressionGap::AnimateSubjectRequired(_) => Self::AnimateSubjectRequired,
            ExpressionGap::UnknownWord(_) => Self::UnknownWord,
            ExpressionGap::MalformedSentence => Self::MalformedSentence,
            ExpressionGap::InputTooLong => Self::InputTooLong,
            ExpressionGap::AmbiguousSurface => Self::AmbiguousSurface,
        }
    }
}

/// An exact projection of the source revision's actual evaluator. This string
/// cannot supply a language value: loading recomputes and compares it verbatim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum SampleEvaluation {
    Accepted { evidence_json: String },
    Gap { code: SampleGap },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SampleRecord {
    pub id: String,
    pub input: SampleInput,
    pub annotation: String,
    pub source_language: LanguageId,
    pub source_head: HistoryHead,
    pub source_profile: String,
    pub source_dependencies: ObjectHash,
    pub original_evaluation: SampleEvaluation,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentSampleEvaluation {
    pub sample_id: String,
    pub source_head: HistoryHead,
    pub current_head: HistoryHead,
    pub evaluation: SampleEvaluation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct SamplesDocument {
    pub schema_version: String,
    pub project_id: ProjectId,
    pub language_id: LanguageId,
    pub samples: Vec<SampleRecord>,
}
impl SamplesDocument {
    pub(super) fn empty(project: &ProjectId, language: &LanguageId) -> Self {
        Self {
            schema_version: SAMPLES_SCHEMA.into(),
            project_id: project.clone(),
            language_id: language.clone(),
            samples: vec![],
        }
    }
    pub(super) fn object(&self) -> CanonicalObject {
        CanonicalObject::new(self)
    }
}

pub(super) fn evaluate(
    input: &SampleInput,
    language: &PreviewLanguage,
) -> Result<SampleEvaluation, FiniteError> {
    match input {
        // Unsupported Meaning is an invalid command, never a legitimate Gap.
        SampleInput::MeaningRequest { meaning } => language
            .realize(meaning)
            .map(|u| SampleEvaluation::Accepted {
                evidence_json: json(&u),
            })
            .map_err(|e| invalid(e.to_string())),
        SampleInput::SurfaceText { text: original } => {
            if original.len() > 1_048_576 {
                return Err(invalid("surface sample exceeds finite artifact limit"));
            }
            Ok(match language.analyze(original) {
                Ok(u) => SampleEvaluation::Accepted {
                    evidence_json: json(&u),
                },
                Err(gap) => SampleEvaluation::Gap { code: gap.into() },
            })
        }
    }
}

pub(super) fn change_samples(
    before: &SamplesDocument,
    changes: &[SampleChange],
    result_head: &HistoryHead,
    states: &BTreeMap<HistoryHead, PreviewLanguage>,
    dependencies: &ObjectHash,
) -> Result<SamplesDocument, FiniteError> {
    let mut after = before.clone();
    for change in changes {
        let id = match change {
            SampleChange::Add { id, .. } | SampleChange::Remove { id } => id,
        };
        text(id, "sample id", 128)?;
        match change {
            SampleChange::Remove { id } => {
                let index = after
                    .samples
                    .iter()
                    .position(|s| &s.id == id)
                    .ok_or_else(|| invalid("remove absent sample"))?;
                after.samples.remove(index);
            }
            SampleChange::Add {
                id,
                input,
                annotation,
                source,
            } => {
                if annotation.len() > 8192 {
                    return Err(invalid("sample annotation too long"));
                }
                if after.samples.iter().any(|s| &s.id == id) {
                    return Err(invalid("duplicate sample id"));
                }
                let source_head = match source {
                    SourceBinding::BindToResult => result_head,
                    SourceBinding::Existing { head } => head,
                };
                let language = states
                    .get(source_head)
                    .ok_or_else(|| invalid("sample source head not in language prefix"))?;
                let original_evaluation = evaluate(input, language)?;
                after.samples.push(SampleRecord {
                    id: id.clone(),
                    input: input.clone(),
                    annotation: annotation.clone(),
                    source_language: after.language_id.clone(),
                    source_head: source_head.clone(),
                    source_profile: language.profile().as_str().into(),
                    source_dependencies: dependencies.clone(),
                    original_evaluation,
                });
            }
        }
    }
    Ok(after)
}
