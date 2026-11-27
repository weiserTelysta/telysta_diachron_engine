//! Actual finite-project integration of ADR-018. The aggregate supplies the
//! only source builder; it never accepts cached SourceRecords as commands.
use super::{model::*, reference_workspace::*, samples::*, FiniteProject};
use crate::preview::lexical::{self, reference::*};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReferenceContract {
    schema_version: String,
    kernel: String,
    snapshot: String,
    report: String,
    segments: String,
    max_new_names: usize,
    max_minted_pronouns: usize,
    max_active_pronouns: usize,
    max_referents: usize,
    max_referent_revisions: usize,
    max_context_pairs: usize,
    max_scenes: usize,
    max_scene_revisions: usize,
    max_line_ids: usize,
    max_scene_lines: usize,
    max_scene_sources: usize,
    literal_phone_limit: usize,
    complete_word_phone_limit: usize,
    sentence_byte_limit: usize,
    sentence_word_limit: usize,
    total_analysis_checks: usize,
}
impl ReferenceContract {
    pub fn current() -> Self {
        Self {
            schema_version: "telysta-reference-contract.v1".into(),
            kernel: KERNEL.into(),
            snapshot: SNAPSHOT.into(),
            report: REPORT_SCHEMA.into(),
            segments: "telysta-segments.v2".into(),
            max_new_names: MAX_NAMES,
            max_minted_pronouns: MAX_PRONOUNS,
            max_active_pronouns: 2,
            max_referents: super::reference_workspace::MAX_REFERENTS,
            max_referent_revisions: MAX_REFERENT_REVISIONS,
            max_context_pairs: MAX_NAMING_PAIRS,
            max_scenes: MAX_SCENES,
            max_scene_revisions: MAX_SCENE_REVISIONS,
            max_line_ids: MAX_LINES,
            max_scene_lines: MAX_SCENE_LINES,
            max_scene_sources: MAX_SCENE_SOURCES,
            literal_phone_limit: 32,
            complete_word_phone_limit: 258,
            sentence_byte_limit: 2048,
            sentence_word_limit: 7,
            total_analysis_checks: lexical::ANALYSIS_BUDGET,
        }
    }
    pub fn validate(&self) -> Result<(), FiniteError> {
        if self == &Self::current() {
            Ok(())
        } else {
            Err(invalid("unsupported reference contract"))
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum ReferenceWorkspaceAction {
    DeclareReferent {
        id: ReferentId,
        label: String,
        definition: String,
    },
    UpdateReferent {
        id: ReferentId,
        expected_revision: ReferentRevisionId,
        label: String,
        definition: String,
    },
    SaveScene {
        request: SaveScene,
    },
}
impl ReferenceWorkspaceAction {
    pub(super) fn permits_upgrade(&self) -> bool {
        matches!(self, Self::DeclareReferent { .. } | Self::SaveScene { .. })
    }
}

pub(super) fn normalize_context(context: &mut ContextInput) -> Result<(), FiniteError> {
    context.names.sort();
    if context.names.len() > MAX_NAMING_PAIRS || context.names.windows(2).any(|p| p[0] == p[1]) {
        return Err(invalid("invalid Context naming pairs"));
    }
    Ok(())
}

impl FiniteProject {
    pub fn is_reference_format(&self) -> bool {
        self.reference_workspace.is_some()
    }
    pub fn reference_workspace(&self) -> Option<&ReferenceWorkspace> {
        self.reference_workspace.as_ref()
    }
    pub fn reference_language(&self) -> Option<&ReferenceLanguage> {
        self.states[self.head()].reference()
    }
    pub fn reference_at(&self, head: &HistoryHead) -> Option<&ReferenceLanguage> {
        self.states
            .get(head)
            .and_then(super::lexical::HeadState::reference)
    }
    pub fn reference_contract_at(&self, head: &HistoryHead) -> Option<&ReferenceContract> {
        self.states
            .get(head)
            .and_then(super::lexical::HeadState::reference_contract)
    }
    pub fn resolve_source_record(&self, id: &str) -> Result<Option<&SampleRecord>, FiniteError> {
        let working = self.samples().iter().find(|s| s.id == id);
        let retained = self.reference_workspace.as_ref().and_then(|w| w.source(id));
        if working.zip(retained).is_some_and(|(a, b)| a != b) {
            return Err(invalid("conflicting source copies"));
        }
        Ok(working.or(retained))
    }
    pub(super) fn snapshot_context(
        &self,
        input: ContextInput,
    ) -> Result<ContextSnapshot, FiniteError> {
        self.reference_workspace
            .as_ref()
            .ok_or_else(|| invalid("reference workspace is not enabled"))?
            .snapshot_context(input)
    }
    pub(super) fn evaluate_record_at(
        &self,
        head: &HistoryHead,
        record: &SampleRecord,
    ) -> Result<SampleEvaluation, FiniteError> {
        let context = record
            .source_reference_context
            .as_ref()
            .map(|s| s.context(self.project_id()))
            .transpose()?;
        self.states
            .get(head)
            .ok_or_else(|| invalid("unknown evaluation head"))?
            .evaluate(&record.input, false, context.as_ref())
    }
    pub fn evaluate_source_at(
        &self,
        id: &str,
        head: &HistoryHead,
    ) -> Result<SampleEvaluation, FiniteError> {
        let record = self
            .resolve_source_record(id)?
            .ok_or_else(|| invalid("source is not retained"))?;
        self.evaluate_record_at(head, record)
    }
}
