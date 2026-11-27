use super::canon::CanonJournal;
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
    MeaningRequest {
        meaning: Meaning,
    },
    SurfaceText {
        text: String,
    },
    LexicalMeaningRequest {
        meaning: Box<crate::preview::lexical::LexicalMeaning>,
    },
    ReferenceSurfaceText {
        text: String,
        context: crate::preview::lexical::reference::ContextInput,
    },
    ReferenceMeaningRequest {
        meaning: Box<crate::preview::lexical::reference::ReferenceMeaning>,
        context: crate::preview::lexical::reference::ContextInput,
    },
}
impl SampleInput {
    pub fn is_surface(&self) -> bool {
        matches!(
            self,
            Self::SurfaceText { .. } | Self::ReferenceSurfaceText { .. }
        )
    }
    pub fn context_input(&self) -> Option<&crate::preview::lexical::reference::ContextInput> {
        match self {
            Self::ReferenceSurfaceText { context, .. }
            | Self::ReferenceMeaningRequest { context, .. } => Some(context),
            _ => None,
        }
    }
    pub(super) fn normalized(&self) -> Result<Self, FiniteError> {
        let mut copy = self.clone();
        if let Self::ReferenceSurfaceText { context, .. }
        | Self::ReferenceMeaningRequest { context, .. } = &mut copy
        {
            super::reference::normalize_context(context)?;
        }
        Ok(copy)
    }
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
    ReferenceLayerNotEnabled,
    NameUnavailableAtHead,
    MissingReferenceContext,
    MissingNamingBinding,
    MissingRole,
    DeicticWordsDisabled,
    LexicalLayerNotEnabled,
    SenseUnavailableAtHead,
    LexemeUnavailableAtHead,
    AnalysisBudgetExhausted,
    UnsupportedSpeechAct,
    ValencyMismatch,
    AnimateSubjectRequired,
    UnknownWord,
    MalformedSentence,
    InputTooLong,
    AmbiguousSurface,
}
impl TryFrom<crate::preview::lexical::reference::ReferenceError> for SampleGap {
    type Error = FiniteError;
    fn try_from(
        error: crate::preview::lexical::reference::ReferenceError,
    ) -> Result<Self, FiniteError> {
        use crate::preview::lexical::reference::ReferenceError as E;
        Ok(match error {
            E::Lexical(e) => e.try_into()?,
            E::NameUnavailable(_) => Self::NameUnavailableAtHead,
            E::MissingNamingBinding => Self::MissingNamingBinding,
            E::MissingRole(_) => Self::MissingRole,
            E::DeicticWordsDisabled => Self::DeicticWordsDisabled,
            E::MissingContext => Self::MissingReferenceContext,
            E::UnknownWord(_) => Self::UnknownWord,
            E::AnalysisBudgetExhausted => Self::AnalysisBudgetExhausted,
            E::UnsupportedSpeechAct => Self::UnsupportedSpeechAct,
            E::ValencyMismatch => Self::ValencyMismatch,
            E::AnimateSubjectRequired => Self::AnimateSubjectRequired,
            E::MalformedSentence => Self::MalformedSentence,
            E::AmbiguousSurface => Self::AmbiguousSurface,
            E::InputTooLong => Self::InputTooLong,
            e => return Err(e.into()),
        })
    }
}
impl TryFrom<crate::preview::lexical::LexicalError> for SampleGap {
    type Error = FiniteError;
    fn try_from(gap: crate::preview::lexical::LexicalError) -> Result<Self, Self::Error> {
        use crate::preview::lexical::LexicalError as E;
        Ok(match gap {
            E::LexicalLayerNotEnabled => Self::LexicalLayerNotEnabled,
            E::SenseUnavailableAtHead(_) => Self::SenseUnavailableAtHead,
            E::LexemeUnavailableAtHead(_) => Self::LexemeUnavailableAtHead,
            E::AnalysisBudgetExhausted => Self::AnalysisBudgetExhausted,
            E::UnsupportedSpeechAct => Self::UnsupportedSpeechAct,
            E::ValencyMismatch => Self::ValencyMismatch,
            E::AnimateSubjectRequired => Self::AnimateSubjectRequired,
            E::MalformedSentence => Self::MalformedSentence,
            E::InputTooLong => Self::InputTooLong,
            E::AmbiguousSurface => Self::AmbiguousSurface,
            e => return Err(e.into()),
        })
    }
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
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "lexical_contract_option"
    )]
    pub source_lexical_contract: Option<super::lexical::LexicalContract>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_option"
    )]
    pub source_reference_contract: Option<super::reference::ReferenceContract>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_option"
    )]
    pub source_reference_context: Option<super::reference_workspace::ContextSnapshot>,
    pub original_evaluation: SampleEvaluation,
}
fn lexical_contract_option<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<super::lexical::LexicalContract>, D::Error> {
    super::lexical::LexicalContract::deserialize(d).map(Some)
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
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "canon_option"
    )]
    pub canon: Option<CanonJournal>,
}
fn canon_option<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<CanonJournal>, D::Error> {
    CanonJournal::deserialize(d).map(Some)
}
impl SamplesDocument {
    pub(super) fn empty(project: &ProjectId, language: &LanguageId) -> Self {
        Self {
            schema_version: SAMPLES_SCHEMA.into(),
            project_id: project.clone(),
            language_id: language.clone(),
            samples: vec![],
            canon: None,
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
        SampleInput::ReferenceSurfaceText { .. } | SampleInput::ReferenceMeaningRequest { .. } => {
            Err(invalid("Reference evaluation requires aggregate context"))
        }
        SampleInput::LexicalMeaningRequest { .. } => {
            Err(crate::preview::lexical::LexicalError::LexicalLayerNotEnabled.into())
        }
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
    states: &BTreeMap<HistoryHead, super::lexical::HeadState>,
    dependencies: &ObjectHash,
    workspace: Option<&super::reference_workspace::ReferenceWorkspace>,
) -> Result<SamplesDocument, FiniteError> {
    let mut after = before.clone();
    for change in changes {
        let id = match change {
            SampleChange::Add { id, .. } | SampleChange::Remove { id } => id,
        };
        text(id, "sample id", 128)?;
        match change {
            SampleChange::Remove { id } => {
                if let Some(canon) = &after.canon {
                    canon.check_remove(id)?;
                }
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
                after.samples.push(build_source(
                    id,
                    input,
                    annotation,
                    source,
                    &after.language_id,
                    result_head,
                    states,
                    dependencies,
                    workspace,
                )?);
            }
        }
    }
    Ok(after)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_source(
    id: &str,
    input: &SampleInput,
    annotation: &str,
    source: &SourceBinding,
    language_id: &LanguageId,
    result_head: &HistoryHead,
    states: &BTreeMap<HistoryHead, super::lexical::HeadState>,
    dependencies: &ObjectHash,
    workspace: Option<&super::reference_workspace::ReferenceWorkspace>,
) -> Result<SampleRecord, FiniteError> {
    text(id, "sample id", 128)?;
    let source_head = match source {
        SourceBinding::BindToResult => result_head,
        SourceBinding::Existing { head } => head,
    };
    let language = states
        .get(source_head)
        .ok_or_else(|| invalid("sample source head not in actual language prefix"))?;
    let input = input.normalized()?;
    let snapshot = input
        .context_input()
        .map(|context| {
            workspace
                .ok_or_else(|| invalid("contextual source requires v6 workspace"))?
                .snapshot_context(context.clone())
        })
        .transpose()?;
    let context = snapshot
        .as_ref()
        .map(|snapshot| snapshot.context(workspace.expect("derived snapshot").project_id()))
        .transpose()?;
    if let Some(context) = &context {
        if let Some(reference) = language.reference() {
            reference.validate_source_context(context)?;
        } else if !context.input().names.is_empty() {
            return Err(invalid(
                "source naming pairs require names at actual source head",
            ));
        }
    }
    Ok(SampleRecord {
        id: id.into(),
        input: input.clone(),
        annotation: annotation.into(),
        source_language: language_id.clone(),
        source_head: source_head.clone(),
        source_profile: language.bootstrap().profile().as_str().into(),
        source_dependencies: dependencies.clone(),
        source_lexical_contract: language.contract().cloned(),
        source_reference_contract: language.reference_contract().cloned(),
        source_reference_context: snapshot,
        original_evaluation: language.evaluate(&input, true, context.as_ref())?,
    })
}
