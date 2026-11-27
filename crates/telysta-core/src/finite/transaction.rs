use super::{
    branches::*, canon::*, lexical::HeadState, model::*, reference::ReferenceWorkspaceAction,
    reference_workspace::ReferenceWorkspace, samples::*,
};
use crate::{
    execution_identity::{OperationId, ProjectId, RunId},
    preview::PreviewLanguage,
};
use serde::{Deserialize, Serialize, Serializer};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum FiniteCommand {
    Language {
        action: LanguageAction,
        sample_changes: Vec<SampleChange>,
    },
    Workspace {
        sample_changes: Vec<SampleChange>,
    },
    ForkBranch {
        branch_id: BranchId,
        label: String,
        source_branch: BranchId,
        source_head: HistoryHead,
    },
    SelectBranch {
        branch_id: BranchId,
    },
    CanonConfirm {
        id: CanonId,
        sample_id: String,
        expected_source_hash: ObjectHash,
        binding: CanonBinding,
    },
    CanonRevoke {
        id: CanonId,
    },
    ReferenceWorkspace {
        action: ReferenceWorkspaceAction,
    },
}
impl FiniteCommand {
    fn samples(&self) -> &[SampleChange] {
        match self {
            Self::Language { sample_changes, .. } | Self::Workspace { sample_changes } => {
                sample_changes
            }
            Self::ForkBranch { .. }
            | Self::SelectBranch { .. }
            | Self::CanonConfirm { .. }
            | Self::CanonRevoke { .. }
            | Self::ReferenceWorkspace { .. } => &[],
        }
    }
    pub(super) fn new_source_ids(&self) -> Vec<&String> {
        let mut ids: Vec<_> = self
            .samples()
            .iter()
            .filter_map(|s| match s {
                SampleChange::Add { id, .. } => Some(id),
                _ => None,
            })
            .collect();
        if let Self::ReferenceWorkspace {
            action: ReferenceWorkspaceAction::SaveScene { request },
        } = self
        {
            ids.extend(request.lines.iter().filter_map(|row| match &row.source {
                super::reference_workspace::SceneSource::NewSource { source } => Some(&source.id),
                _ => None,
            }));
        }
        ids
    }
    fn normalized(&self) -> Result<Self, FiniteError> {
        let mut command = self.clone();
        match &mut command {
            Self::Language { sample_changes, .. } | Self::Workspace { sample_changes } => {
                for change in sample_changes {
                    if let SampleChange::Add { input, .. } = change {
                        *input = input.normalized()?;
                    }
                }
            }
            Self::ReferenceWorkspace {
                action: ReferenceWorkspaceAction::SaveScene { request },
            } => {
                for row in &mut request.lines {
                    if let super::reference_workspace::SceneSource::NewSource { source } =
                        &mut row.source
                    {
                        source.input = source.input.normalized()?;
                    }
                }
            }
            Self::CanonConfirm { binding, .. } => *binding = binding.normalized()?,
            _ => {}
        }
        Ok(command)
    }
}

/// Complete semantic request. Directory/UI choices and future output roots are
/// deliberately absent; expected_authority is the *existing* storage authority.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FiniteRequest {
    pub project_id: ProjectId,
    pub language_id: LanguageId,
    pub command_schema: String,
    pub idempotency_key: String,
    pub operation_id: OperationId,
    pub run_id: RunId,
    #[serde(deserialize_with = "required_option")]
    pub expected_authority: Option<FiniteAuthorityHash>,
    #[serde(deserialize_with = "required_option")]
    pub expected_history: Option<HistoryHead>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "branch_option"
    )]
    pub expected_branch: Option<BranchId>,
    pub author_reason: String,
    pub command: FiniteCommand,
}
fn branch_option<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<BranchId>, D::Error> {
    BranchId::deserialize(d).map(Some)
}
impl FiniteRequest {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        project_id: ProjectId,
        language_id: LanguageId,
        idempotency_key: impl Into<String>,
        operation_id: OperationId,
        run_id: RunId,
        expected_authority: Option<FiniteAuthorityHash>,
        expected_history: Option<HistoryHead>,
        author_reason: impl Into<String>,
        command: FiniteCommand,
    ) -> Result<Self, FiniteError> {
        let value = Self {
            project_id,
            language_id,
            command_schema: if matches!(&command,FiniteCommand::Language{action:LanguageAction::CreateRoot{spec},..} if spec.is_configured()) {
                COMMAND_SCHEMA_V4
            } else {COMMAND_SCHEMA}.into(),
            idempotency_key: idempotency_key.into(),
            operation_id,
            run_id,
            expected_authority,
            expected_history,
            expected_branch: None,
            author_reason: author_reason.into(),
            command,
        };
        value.validate()?;
        Ok(value)
    }
    pub fn branch_request(
        current: &FiniteProject,
        expected_authority: FiniteAuthorityHash,
        key: impl Into<String>,
        operation_id: OperationId,
        run_id: RunId,
        reason: impl Into<String>,
        command: FiniteCommand,
    ) -> Result<Self, FiniteError> {
        let value = Self {
            project_id: current.project_id().clone(),
            language_id: current.language_id().clone(),
            command_schema: if current.is_reference_format() {
                COMMAND_SCHEMA_V6
            } else if current.has_lexical_history() {
                COMMAND_SCHEMA_V5
            } else if current.is_configured() {
                COMMAND_SCHEMA_V4
            } else if current.has_canon_history() {
                COMMAND_SCHEMA_V3
            } else {
                COMMAND_SCHEMA_V2
            }
            .into(),
            idempotency_key: key.into(),
            operation_id,
            run_id,
            expected_authority: Some(expected_authority),
            expected_history: Some(current.head().clone()),
            expected_branch: Some(current.active_branch()),
            author_reason: reason.into(),
            command,
        };
        value.validate()?;
        Ok(value)
    }
    /// Explicit first confirmation upgrades an existing project; subsequent v3
    /// requests retain the active branch even for an unbranched main lineage.
    pub fn canon_request(
        current: &FiniteProject,
        expected_authority: FiniteAuthorityHash,
        key: impl Into<String>,
        operation_id: OperationId,
        run_id: RunId,
        reason: impl Into<String>,
        command: FiniteCommand,
    ) -> Result<Self, FiniteError> {
        let value = Self {
            project_id: current.project_id().clone(),
            language_id: current.language_id().clone(),
            command_schema: if current.is_reference_format() {
                COMMAND_SCHEMA_V6
            } else if current.has_lexical_history() {
                COMMAND_SCHEMA_V5
            } else if current.is_configured() {
                COMMAND_SCHEMA_V4
            } else {
                COMMAND_SCHEMA_V3
            }
            .into(),
            idempotency_key: key.into(),
            operation_id,
            run_id,
            expected_authority: Some(expected_authority),
            expected_history: Some(current.head().clone()),
            expected_branch: Some(current.active_branch()),
            author_reason: reason.into(),
            command,
        };
        value.validate()?;
        Ok(value)
    }
    pub fn lexical_request(
        current: &FiniteProject,
        expected_authority: FiniteAuthorityHash,
        key: impl Into<String>,
        operation_id: OperationId,
        run_id: RunId,
        reason: impl Into<String>,
        command: FiniteCommand,
    ) -> Result<Self, FiniteError> {
        let value = Self {
            project_id: current.project_id().clone(),
            language_id: current.language_id().clone(),
            command_schema: if current.is_reference_format() {
                COMMAND_SCHEMA_V6
            } else {
                COMMAND_SCHEMA_V5
            }
            .into(),
            idempotency_key: key.into(),
            operation_id,
            run_id,
            expected_authority: Some(expected_authority),
            expected_history: Some(current.head().clone()),
            expected_branch: Some(current.active_branch()),
            author_reason: reason.into(),
            command,
        };
        value.validate()?;
        Ok(value)
    }
    pub fn reference_request(
        current: &FiniteProject,
        expected_authority: FiniteAuthorityHash,
        key: impl Into<String>,
        operation_id: OperationId,
        run_id: RunId,
        reason: impl Into<String>,
        command: FiniteCommand,
    ) -> Result<Self, FiniteError> {
        let value = Self {
            project_id: current.project_id().clone(),
            language_id: current.language_id().clone(),
            command_schema: COMMAND_SCHEMA_V6.into(),
            idempotency_key: key.into(),
            operation_id,
            run_id,
            expected_authority: Some(expected_authority),
            expected_history: Some(current.head().clone()),
            expected_branch: Some(current.active_branch()),
            author_reason: reason.into(),
            command,
        };
        value.validate()?;
        Ok(value)
    }
    pub fn request_hash(&self) -> Result<RequestHash, FiniteError> {
        self.validate()?;
        // Execution IDs and the key index the ledger; they are not semantic
        // input. A retry may allocate new execution IDs without changing input.
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Input<'a> {
            project_id: &'a ProjectId,
            language_id: &'a LanguageId,
            command_schema: &'a str,
            expected_authority: &'a Option<FiniteAuthorityHash>,
            expected_history: &'a Option<HistoryHead>,
            #[serde(skip_serializing_if = "Option::is_none")]
            expected_branch: &'a Option<BranchId>,
            author_reason: &'a str,
            command: &'a FiniteCommand,
        }
        let normalized = self.command.normalized()?;
        RequestHash::parse(domain(
            "telysta-finite-request.v1",
            &Input {
                project_id: &self.project_id,
                language_id: &self.language_id,
                command_schema: &self.command_schema,
                expected_authority: &self.expected_authority,
                expected_history: &self.expected_history,
                expected_branch: &self.expected_branch,
                author_reason: &self.author_reason,
                command: if self.command_schema == COMMAND_SCHEMA_V6 {
                    &normalized
                } else {
                    &self.command
                },
            },
        ))
    }
    pub fn validate(&self) -> Result<(), FiniteError> {
        if ![
            COMMAND_SCHEMA,
            COMMAND_SCHEMA_V2,
            COMMAND_SCHEMA_V3,
            COMMAND_SCHEMA_V4,
            COMMAND_SCHEMA_V5,
            COMMAND_SCHEMA_V6,
        ]
        .contains(&self.command_schema.as_str())
        {
            return Err(invalid("unsupported finite command schema"));
        }
        let root = matches!(
            self.command,
            FiniteCommand::Language {
                action: LanguageAction::CreateRoot { .. },
                ..
            }
        );
        let requires_branch = self.command_schema != COMMAND_SCHEMA
            && !(self.command_schema == COMMAND_SCHEMA_V4 && root);
        if requires_branch != self.expected_branch.is_some() {
            return Err(invalid("command version/expected branch mismatch"));
        }
        if matches!(
            self.command,
            FiniteCommand::ForkBranch { .. } | FiniteCommand::SelectBranch { .. }
        ) && self.command_schema == COMMAND_SCHEMA
        {
            return Err(invalid("branch commands require v2"));
        }
        if matches!(
            self.command,
            FiniteCommand::CanonConfirm { .. } | FiniteCommand::CanonRevoke { .. }
        ) && ![
            COMMAND_SCHEMA_V3,
            COMMAND_SCHEMA_V4,
            COMMAND_SCHEMA_V5,
            COMMAND_SCHEMA_V6,
        ]
        .contains(&self.command_schema.as_str())
        {
            return Err(invalid("canon commands require v3"));
        }
        let lexical_action = matches!(
            &self.command,
            FiniteCommand::Language {
                action: LanguageAction::EnableLexicon { .. }
                    | LanguageAction::CoinNoun { .. }
                    | LanguageAction::AddNounSense { .. },
                ..
            }
        );
        let lexical_sample = self.command.samples().iter().any(|change| {
            matches!(
                change,
                SampleChange::Add {
                    input: SampleInput::LexicalMeaningRequest { .. },
                    ..
                }
            )
        });
        let lexical_binding = matches!(
            &self.command,
            FiniteCommand::CanonConfirm {
                binding: CanonBinding::Sense { .. } | CanonBinding::LexicalMeaning { .. },
                ..
            }
        );
        if (lexical_action || lexical_sample || lexical_binding)
            && ![COMMAND_SCHEMA_V5, COMMAND_SCHEMA_V6].contains(&self.command_schema.as_str())
        {
            return Err(invalid("lexical commands require v5"));
        }
        let reference = matches!(
            &self.command,
            FiniteCommand::ReferenceWorkspace { .. }
                | FiniteCommand::Language {
                    action: LanguageAction::EnableReference { .. }
                        | LanguageAction::CoinName { .. }
                        | LanguageAction::SetDeicticWords { .. },
                    ..
                }
                | FiniteCommand::CanonConfirm {
                    binding: CanonBinding::NamedReferent { .. }
                        | CanonBinding::ReferenceMeaning { .. },
                    ..
                }
        ) || self.command.samples().iter().any(|change| {
            matches!(
                change,
                SampleChange::Add {
                    input: SampleInput::ReferenceSurfaceText { .. }
                        | SampleInput::ReferenceMeaningRequest { .. },
                    ..
                }
            )
        });
        if reference && self.command_schema != COMMAND_SCHEMA_V6 {
            return Err(invalid("Reference commands require v6"));
        }
        if self.command_schema == COMMAND_SCHEMA_V6 {
            self.command.normalized()?;
        }
        text(&self.idempotency_key, "idempotency key", 128)?;
        text(&self.author_reason, "author reason", 2048)?;
        match &self.command {
            FiniteCommand::Language {
                action: LanguageAction::CreateRoot { spec },
                ..
            } => {
                spec.validate()?;
                if self.expected_history.is_some()
                    || self.expected_authority.is_some()
                    || self.command_schema
                        != if spec.is_configured() {
                            COMMAND_SCHEMA_V4
                        } else {
                            COMMAND_SCHEMA
                        }
                {
                    return Err(invalid("root request must declare empty authority/history"));
                }
            }
            FiniteCommand::Language {
                action: LanguageAction::AppendSoundChanges { changes },
                ..
            } if changes.is_empty() => return Err(invalid("empty sound-change append")),
            _ => {
                if self.expected_history.is_none() || self.expected_authority.is_none() {
                    return Err(invalid(
                        "successor request requires expected authority and history",
                    ));
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum LedgerResult {
    ReferenceCommit {
        transition: Box<LedgerResult>,
        active_branch: BranchId,
        #[serde(deserialize_with = "required_option")]
        parent_reference_workspace: Option<ObjectHash>,
        result_reference_workspace: ObjectHash,
    },
    ReferenceWorkspaceCommit {
        language_head: HistoryHead,
        parent_samples: ObjectHash,
        result_samples: ObjectHash,
    },
    LanguageCommit {
        parent_head: Option<HistoryHead>,
        result_head: HistoryHead,
        result_state: FiniteStateSemanticHash,
        parent_samples: ObjectHash,
        result_samples: ObjectHash,
    },
    WorkspaceCommit {
        language_head: HistoryHead,
        parent_samples: ObjectHash,
        result_samples: ObjectHash,
    },
    BranchCommit {
        parent_head: HistoryHead,
        result_head: HistoryHead,
        active_branch: BranchId,
        branch_state: BranchStateHash,
        samples_root: ObjectHash,
    },
    CanonCommit {
        language_head: HistoryHead,
        active_branch: BranchId,
        parent_samples: ObjectHash,
        result_samples: ObjectHash,
        confirmation_id: CanonId,
    },
}
impl LedgerResult {
    pub fn language_head(&self) -> &HistoryHead {
        match self {
            Self::ReferenceCommit { transition, .. } => transition.language_head(),
            Self::ReferenceWorkspaceCommit { language_head, .. } => language_head,
            Self::LanguageCommit { result_head, .. } => result_head,
            Self::WorkspaceCommit { language_head, .. }
            | Self::CanonCommit { language_head, .. } => language_head,
            Self::BranchCommit { result_head, .. } => result_head,
        }
    }
    pub fn samples_root(&self) -> &ObjectHash {
        match self {
            Self::ReferenceCommit { transition, .. } => transition.samples_root(),
            Self::ReferenceWorkspaceCommit { result_samples, .. } => result_samples,
            Self::LanguageCommit { result_samples, .. }
            | Self::WorkspaceCommit { result_samples, .. }
            | Self::CanonCommit { result_samples, .. } => result_samples,
            Self::BranchCommit { samples_root, .. } => samples_root,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LedgerEntry {
    pub request: FiniteRequest,
    pub request_hash: RequestHash,
    pub run_evidence: RunEvidence,
    pub result: LedgerResult,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LedgerDocument {
    schema_version: String,
    project_id: ProjectId,
    language_id: LanguageId,
    entries: Vec<LedgerEntry>,
}

/// An accepted in-memory project, constructible only by transaction or replay.
/// Loading accepts only canonical, strictly parsed objects followed by complete
/// replay. There is no public Deserialize construction capability.
#[derive(Debug, Clone)]
pub struct FiniteProject {
    history: HistoryDocument,
    dependencies: DependencyLock,
    proof: ProofDocument,
    ledger: LedgerDocument,
    samples: SamplesDocument,
    pub(super) states: BTreeMap<HistoryHead, HeadState>,
    root_spec: RootSpec,
    pub(super) reference_workspace: Option<ReferenceWorkspace>,
}
impl FiniteProject {
    pub fn is_configured(&self) -> bool {
        self.root_spec.is_configured()
    }
    pub fn command_schema(&self) -> &'static str {
        if self.is_reference_format() {
            COMMAND_SCHEMA_V6
        } else if self.has_lexical_history() {
            COMMAND_SCHEMA_V5
        } else if self.is_configured() {
            COMMAND_SCHEMA_V4
        } else if self.has_canon_history() {
            COMMAND_SCHEMA_V3
        } else if self.is_branched() {
            COMMAND_SCHEMA_V2
        } else {
            COMMAND_SCHEMA
        }
    }
    /// Format history and active-head activation are separate facts.
    pub fn has_lexical_history(&self) -> bool {
        self.history
            .revisions
            .iter()
            .any(|r| matches!(r.action, LanguageAction::EnableLexicon { .. }))
    }
    pub fn lexical_component(&self) -> Option<&crate::preview::lexical::LexicalLanguage> {
        self.states[self.head()].lexical()
    }
    pub fn lexical_component_at(
        &self,
        head: &HistoryHead,
    ) -> Option<&crate::preview::lexical::LexicalLanguage> {
        self.states.get(head).and_then(HeadState::lexical)
    }
    pub fn lexical_contract_at(
        &self,
        head: &HistoryHead,
    ) -> Option<&super::lexical::LexicalContract> {
        self.states.get(head).and_then(HeadState::contract)
    }
    /// Current full relation, including lexical senses and their ambiguity.
    pub fn evaluate(&self, input: &SampleInput) -> Result<SampleEvaluation, FiniteError> {
        self.evaluate_at(self.head(), input)
    }
    pub fn evaluate_at(
        &self,
        head: &HistoryHead,
        input: &SampleInput,
    ) -> Result<SampleEvaluation, FiniteError> {
        let snapshot = input
            .context_input()
            .map(|input| self.snapshot_context(input.clone()))
            .transpose()?;
        let context = snapshot
            .as_ref()
            .map(|snapshot| snapshot.context(self.project_id()))
            .transpose()?;
        self.states
            .get(head)
            .ok_or_else(|| invalid("unknown evaluation head"))?
            .evaluate(input, false, context.as_ref())
    }
    pub fn has_canon_history(&self) -> bool {
        self.samples.canon.is_some()
    }
    pub fn canon(&self) -> Option<&CanonJournal> {
        self.samples.canon.as_ref()
    }
    pub fn is_branched(&self) -> bool {
        self.history.branch_state.is_some()
    }
    fn branch_state(&self) -> BranchState {
        self.history
            .branch_state
            .clone()
            .unwrap_or_else(|| BranchState::linear(&self.history.revisions[0].head, self.head()))
    }
    pub fn active_branch(&self) -> BranchId {
        self.branch_state()
            .active()
            .expect("validated active branch")
            .id()
            .clone()
    }
    pub fn branches(&self) -> Vec<BranchRecord> {
        self.branch_state().records().to_vec()
    }
    fn parents(&self) -> Parents {
        self.revisions()
            .iter()
            .map(|r| (r.head.clone(), r.parent_head.clone()))
            .collect()
    }
    pub fn branch_path(&self, id: &BranchId) -> Result<Vec<HistoryHead>, FiniteError> {
        ancestry(self.branch_state().get(id)?.head(), &self.parents())
    }
    pub fn common_ancestor(&self, a: &BranchId, b: &BranchId) -> Result<HistoryHead, FiniteError> {
        let branches = self.branch_state();
        common_ancestor(
            branches.get(a)?.head(),
            branches.get(b)?.head(),
            &self.parents(),
        )?
        .ok_or_else(|| invalid("branches have no common root"))
    }
    pub fn project_id(&self) -> &ProjectId {
        &self.history.project_id
    }
    pub fn language_id(&self) -> &LanguageId {
        &self.history.language_id
    }
    pub fn head(&self) -> &HistoryHead {
        &self.proof.history_head
    }
    pub fn state_hash(&self) -> &FiniteStateSemanticHash {
        &self.proof.state_semantic_hash
    }
    pub fn root_spec(&self) -> &RootSpec {
        &self.root_spec
    }
    pub fn lexeme_id(&self, lexeme: crate::preview::Lexeme) -> FiniteLexemeId {
        FiniteLexemeId::new(
            self.language_id().clone(),
            self.bootstrap_language().profile(),
            lexeme,
        )
    }
    /// Bootstrap component for identity/legacy tooling, not the active relation.
    pub fn bootstrap_language(&self) -> &PreviewLanguage {
        self.states[self.head()].bootstrap()
    }
    pub fn bootstrap_language_at(&self, head: &HistoryHead) -> Option<&PreviewLanguage> {
        self.states.get(head).map(HeadState::bootstrap)
    }
    pub fn revisions(&self) -> &[Revision] {
        &self.history.revisions
    }
    pub fn ledger(&self) -> &[LedgerEntry] {
        &self.ledger.entries
    }
    pub fn samples(&self) -> &[SampleRecord] {
        &self.samples.samples
    }
    pub fn dependency_lock(&self) -> &DependencyLock {
        &self.dependencies
    }
    pub fn current_samples(&self) -> Result<Vec<CurrentSampleEvaluation>, FiniteError> {
        self.samples
            .samples
            .iter()
            .map(|s| {
                Ok(CurrentSampleEvaluation {
                    sample_id: s.id.clone(),
                    source_head: s.source_head.clone(),
                    current_head: self.head().clone(),
                    evaluation: self.evaluate_record_at(self.head(), s)?,
                })
            })
            .collect()
    }
    pub fn objects(&self) -> FiniteObjects {
        FiniteObjects {
            history: CanonicalObject::new(&self.history),
            proof: CanonicalObject::new(&self.proof),
            dependencies: self.dependencies.object(),
            ledger: CanonicalObject::new(&self.ledger),
            samples: self.samples.object(),
            reference_workspace: self
                .reference_workspace
                .as_ref()
                .map(ReferenceWorkspace::object),
        }
    }
    /// Verify all raw hashes against manifest roots with CanonicalObject::checked
    /// before calling this. Closed parsing, canonical bytes and replay follow.
    pub fn load_objects(objects: &FiniteObjects) -> Result<Self, FiniteError> {
        let bundle = Bundle {
            history: parse(objects.history.bytes())?,
            dependencies: parse(objects.dependencies.bytes())?,
            proof: parse(objects.proof.bytes())?,
            ledger: parse(objects.ledger.bytes())?,
            samples: parse(objects.samples.bytes())?,
            reference_workspace: objects
                .reference_workspace
                .as_ref()
                .map(|o| parse(o.bytes()))
                .transpose()?,
        };
        let project = Self::validate(bundle)?;
        if project.objects() != *objects {
            return Err(FiniteError::ReplayMismatch("noncanonical object bytes"));
        }
        Ok(project)
    }
    pub fn load_objects_at(
        objects: &FiniteObjects,
        expected_head: &HistoryHead,
        expected_state: &FiniteStateSemanticHash,
    ) -> Result<Self, FiniteError> {
        let value = Self::load_objects(objects)?;
        if value.head() != expected_head || value.state_hash() != expected_state {
            return Err(FiniteError::ReplayMismatch("manifest head/state"));
        }
        Ok(value)
    }
    /// Required before publication against a previously accepted package. An
    /// isolated valid older package cannot prove its own absence of truncation.
    pub fn verify_extension_of(&self, prior: &Self) -> Result<(), FiniteError> {
        if self.project_id() != prior.project_id()
            || self.language_id() != prior.language_id()
            || self.dependencies != prior.dependencies
            || (prior.is_branched() && !self.is_branched())
            || (prior.has_canon_history() && !self.has_canon_history())
            || (prior.has_lexical_history() && !self.has_lexical_history())
            || !self.history.revisions.starts_with(&prior.history.revisions)
            || !self.ledger.entries.starts_with(&prior.ledger.entries)
        {
            return Err(FiniteError::PrefixMismatch);
        }
        if let Some(before) = prior.canon() {
            if !self
                .canon()
                .is_some_and(|after| after.decisions().starts_with(before.decisions()))
            {
                return Err(FiniteError::PrefixMismatch);
            }
        }
        if let Some(before) = &prior.reference_workspace {
            self.reference_workspace
                .as_ref()
                .ok_or(FiniteError::PrefixMismatch)?
                .verify_extension_of(before)?;
        }
        Ok(())
    }
    pub fn lookup(&self, request: &FiniteRequest) -> Result<Option<&LedgerEntry>, FiniteError> {
        request.validate()?;
        if request.project_id != *self.project_id() || request.language_id != *self.language_id() {
            return Err(invalid("request project/language scope"));
        }
        let hash = request.request_hash()?;
        if let Some(entry) = self
            .ledger
            .entries
            .iter()
            .find(|e| e.request.idempotency_key == request.idempotency_key)
        {
            if entry.request.command_schema != request.command_schema || entry.request_hash != hash
            {
                return Err(FiniteError::IdempotencyConflict);
            }
            return Ok(Some(entry));
        }
        if self.ledger.entries.iter().any(|e| {
            e.request.operation_id == request.operation_id || e.request.run_id == request.run_id
        }) {
            return Err(FiniteError::OperationConflict);
        }
        Ok(None)
    }

    fn validate(bundle: Bundle) -> Result<Self, FiniteError> {
        bundle.dependencies.validate()?;
        let branched = bundle.history.branch_state.is_some();
        let canon = bundle.samples.canon.is_some();
        let configured = bundle.dependencies.is_configured();
        let lexical = bundle
            .history
            .revisions
            .iter()
            .any(|r| matches!(r.action, LanguageAction::EnableLexicon { .. }));
        let reference = bundle.reference_workspace.is_some();
        if bundle
            .reference_workspace
            .as_ref()
            .is_some_and(|w| w.project_id() != &bundle.history.project_id)
        {
            return Err(invalid("reference workspace project scope"));
        }
        if bundle.history.schema_version
            != if reference {
                HISTORY_SCHEMA_V5
            } else if lexical {
                HISTORY_SCHEMA_V4
            } else if configured {
                HISTORY_SCHEMA_V3
            } else if branched {
                HISTORY_SCHEMA_V2
            } else {
                HISTORY_SCHEMA
            }
            || bundle.ledger.schema_version
                != if reference {
                    LEDGER_SCHEMA_V6
                } else if lexical {
                    LEDGER_SCHEMA_V5
                } else if configured {
                    LEDGER_SCHEMA_V4
                } else if canon {
                    LEDGER_SCHEMA_V3
                } else if branched {
                    LEDGER_SCHEMA_V2
                } else {
                    LEDGER_SCHEMA
                }
            || bundle.samples.schema_version
                != if reference {
                    SAMPLES_SCHEMA_V4
                } else if lexical {
                    SAMPLES_SCHEMA_V3
                } else if canon {
                    SAMPLES_SCHEMA_V2
                } else {
                    SAMPLES_SCHEMA
                }
            || bundle
                .samples
                .canon
                .as_ref()
                .is_some_and(|journal| journal.decisions().is_empty())
            || bundle.ledger.entries.is_empty()
        {
            return Err(invalid("history/ledger branch version or empty ledger"));
        }
        // Reconstruct every result from chronological semantic requests, using
        // the same private candidate builder as live transactions. No stored
        // branch table, revision, receipt, materialization or source analysis
        // supplies a language value. Exact final equality checks the whole DAG.
        let mut current: Option<Self> = None;
        for entry in &bundle.ledger.entries {
            let tx =
                FiniteTransaction::construct_candidate(current.as_ref(), entry.request.clone())?;
            if tx.replayed
                || tx.result != entry.result
                || tx.project.ledger.entries.last() != Some(entry)
            {
                return Err(FiniteError::ReplayMismatch(
                    "ledger result/evidence/identity",
                ));
            }
            current = Some(tx.project);
        }
        let project = current.ok_or_else(|| invalid("missing finite root"))?;
        if project.history != bundle.history
            || project.dependencies != bundle.dependencies
            || project.proof != bundle.proof
            || project.ledger != bundle.ledger
            || project.samples != bundle.samples
            || project.reference_workspace != bundle.reference_workspace
        {
            return Err(FiniteError::ReplayMismatch(
                "complete replayed project graph",
            ));
        }
        Ok(project)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Bundle {
    history: HistoryDocument,
    dependencies: DependencyLock,
    proof: ProofDocument,
    ledger: LedgerDocument,
    samples: SamplesDocument,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_option"
    )]
    reference_workspace: Option<ReferenceWorkspace>,
}
impl Serialize for FiniteProject {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Bundle {
            history: self.history.clone(),
            dependencies: self.dependencies.clone(),
            proof: self.proof.clone(),
            ledger: self.ledger.clone(),
            samples: self.samples.clone(),
            reference_workspace: self.reference_workspace.clone(),
        }
        .serialize(serializer)
    }
}

pub(super) fn execute_action(
    current: Option<&PreviewLanguage>,
    action: &LanguageAction,
) -> Result<(PreviewLanguage, RunEvidence), FiniteError> {
    match (current, action) {
        (None, LanguageAction::CreateRoot { spec }) => {
            spec.validate()?;
            let (root, draws) = if let Some(generation) = spec.generation() {
                PreviewLanguage::generate_configured_for(
                    spec.profile_id()?,
                    spec.seed(),
                    generation.clone(),
                    ROOT_RAW_DRAW_BUDGET,
                )
                .map_err(|e| match e {
                    crate::preview::sound_design::Error::Random(_) => {
                        FiniteError::RngStreamExhausted
                    }
                    _ => invalid(e.to_string()),
                })?
            } else {
                PreviewLanguage::generate_budgeted_for(
                    spec.profile_id()?,
                    spec.seed(),
                    ROOT_RAW_DRAW_BUDGET,
                )
                .map_err(|_| FiniteError::RngStreamExhausted)?
            };
            let root = root
                .evolve(&[], spec.spelling())
                .map_err(|e| invalid(e.to_string()))?;
            Ok((
                root,
                RunEvidence {
                    rng_stream: Some(
                        if spec.is_configured() {
                            crate::preview::sound_design::rng_path(spec.profile_id()?)
                        } else {
                            spec.profile_id()?.lexicon_rng_path()
                        }
                        .into(),
                    ),
                    raw_draw_budget: Some(ROOT_RAW_DRAW_BUDGET),
                    consumed_raw_draws: draws,
                },
            ))
        }
        (Some(language), LanguageAction::AppendSoundChanges { changes }) => {
            if changes.is_empty() {
                return Err(invalid("empty sound-change append"));
            }
            let rules = changes
                .iter()
                .map(|change| change.rule())
                .collect::<Vec<_>>();
            Ok((
                language
                    .evolve(&rules, language.spelling_mode())
                    .map_err(|e| invalid(e.to_string()))?,
                RunEvidence::deterministic(),
            ))
        }
        (Some(language), LanguageAction::SetSpelling { spelling }) => Ok((
            language
                .evolve(&[], *spelling)
                .map_err(|e| invalid(e.to_string()))?,
            RunEvidence::deterministic(),
        )),
        _ => Err(invalid("root must occur exactly once at history start")),
    }
}

/// Complete reversible candidate plus original idempotent result. Publication
/// is a separate storage operation; constructing this value cannot write files.
#[derive(Debug, Clone)]
pub struct FiniteTransaction {
    project: FiniteProject,
    result: LedgerResult,
    replayed: bool,
}
impl FiniteTransaction {
    pub fn create(request: FiniteRequest) -> Result<Self, FiniteError> {
        Self::construct(None, request)
    }
    pub fn apply(current: &FiniteProject, request: FiniteRequest) -> Result<Self, FiniteError> {
        Self::construct(Some(current), request)
    }
    pub fn project(&self) -> &FiniteProject {
        &self.project
    }
    pub fn into_project(self) -> FiniteProject {
        self.project
    }
    pub fn result(&self) -> &LedgerResult {
        &self.result
    }
    pub fn is_replay(&self) -> bool {
        self.replayed
    }
    fn construct(
        current: Option<&FiniteProject>,
        request: FiniteRequest,
    ) -> Result<Self, FiniteError> {
        let mut tx = Self::construct_candidate(current, request)?;
        if !tx.replayed {
            let value = &tx.project;
            tx.project = FiniteProject::validate(Bundle {
                history: value.history.clone(),
                dependencies: value.dependencies.clone(),
                proof: value.proof.clone(),
                ledger: value.ledger.clone(),
                samples: value.samples.clone(),
                reference_workspace: value.reference_workspace.clone(),
            })?;
        }
        Ok(tx)
    }
    fn construct_candidate(
        current: Option<&FiniteProject>,
        request: FiniteRequest,
    ) -> Result<Self, FiniteError> {
        request.validate()?;
        if let Some(prior) = current {
            if let Some(entry) = prior.lookup(&request)? {
                return Ok(Self {
                    project: prior.clone(),
                    result: entry.result.clone(),
                    replayed: true,
                });
            }
        }
        if let Some(prior) = current {
            if prior.is_reference_format() || request.command_schema == COMMAND_SCHEMA_V6 {
                if request.command_schema != COMMAND_SCHEMA_V6
                    || request.expected_branch.as_ref() != Some(&prior.active_branch())
                {
                    return Err(invalid("reference-format request version/branch mismatch"));
                }
                let first = matches!(
                    &request.command,
                    FiniteCommand::Language {
                        action: LanguageAction::EnableReference { .. },
                        ..
                    }
                ) || matches!(&request.command,FiniteCommand::ReferenceWorkspace{action} if action.permits_upgrade());
                if !prior.is_reference_format() && !first {
                    return Err(invalid(
                        "first v6 commit must declare Referent,save Scene or enable Reference",
                    ));
                }
            } else if prior.has_lexical_history() || request.command_schema == COMMAND_SCHEMA_V5 {
                if request.command_schema != COMMAND_SCHEMA_V5 {
                    return Err(invalid("lexical-format project requires v5 request"));
                }
                if request.expected_branch.as_ref() != Some(&prior.active_branch()) {
                    return Err(invalid("expected branch mismatch"));
                }
                if !prior.has_lexical_history()
                    && !matches!(
                        &request.command,
                        FiniteCommand::Language {
                            action: LanguageAction::EnableLexicon { .. },
                            ..
                        }
                    )
                {
                    return Err(invalid("first v5 commit must explicitly enable lexicon"));
                }
            } else if prior.is_configured() {
                if request.command_schema != COMMAND_SCHEMA_V4 {
                    return Err(invalid("configured project requires v4 request"));
                }
                if request.expected_branch.as_ref() != Some(&prior.active_branch()) {
                    return Err(invalid("expected branch mismatch"));
                }
            } else if request.command_schema == COMMAND_SCHEMA_V4 {
                return Err(invalid(
                    "v4 cannot implicitly upgrade an unconfigured project",
                ));
            } else if request.command_schema == COMMAND_SCHEMA_V3 {
                if request.expected_branch.as_ref() != Some(&prior.active_branch()) {
                    return Err(invalid("expected branch mismatch"));
                }
                if !prior.has_canon_history()
                    && !matches!(request.command, FiniteCommand::CanonConfirm { .. })
                {
                    return Err(invalid(
                        "first v3 commit must explicitly confirm author canon",
                    ));
                }
            } else if prior.has_canon_history() {
                return Err(invalid("canon-enabled project requires a v3 request"));
            } else if request.command_schema == COMMAND_SCHEMA_V2 {
                if request.expected_branch.as_ref() != Some(&prior.active_branch()) {
                    return Err(invalid("expected branch mismatch"));
                }
                if !prior.is_branched()
                    && !matches!(request.command, FiniteCommand::ForkBranch { .. })
                {
                    return Err(invalid("first v2 commit must explicitly fork a branch"));
                }
            } else if prior.is_branched() {
                return Err(invalid("branched project requires a v2 request"));
            }
        }
        let parent = current.map(|p| p.head().clone());
        if request.expected_history != parent {
            return Err(FiniteError::ExpectedHeadMismatch);
        }
        // Sample IDs remain reserved after removal and across every branch.
        let mut reserved: BTreeSet<_> = current
            .into_iter()
            .flat_map(|p| p.ledger())
            .flat_map(|e| e.request.command.new_source_ids())
            .cloned()
            .collect();
        let previously_reserved = reserved.clone();
        for id in request.command.new_source_ids() {
            if !reserved.insert(id.clone()) {
                return Err(invalid("sample identity cannot be reused"));
            }
        }
        let dependencies = if let Some(prior) = current {
            prior.dependencies.clone()
        } else if let FiniteCommand::Language {
            action: LanguageAction::CreateRoot { spec },
            ..
        } = &request.command
        {
            DependencyLock::for_spec(spec)?
        } else {
            return Err(invalid("first command must create a root"));
        };
        let dep = dependencies.object().hash().clone();
        let mut history = current
            .map(|p| p.history.clone())
            .unwrap_or_else(|| HistoryDocument {
                schema_version: if dependencies.is_configured() {
                    HISTORY_SCHEMA_V3
                } else {
                    HISTORY_SCHEMA
                }
                .into(),
                project_id: request.project_id.clone(),
                language_id: request.language_id.clone(),
                dependencies: dep.clone(),
                revisions: vec![],
                branch_state: None,
            });
        let mut ledger = current
            .map(|p| p.ledger.clone())
            .unwrap_or_else(|| LedgerDocument {
                schema_version: if dependencies.is_configured() {
                    LEDGER_SCHEMA_V4
                } else {
                    LEDGER_SCHEMA
                }
                .into(),
                project_id: request.project_id.clone(),
                language_id: request.language_id.clone(),
                entries: vec![],
            });
        let mut samples = current
            .map(|p| p.samples.clone())
            .unwrap_or_else(|| SamplesDocument::empty(&request.project_id, &request.language_id));
        let mut states = current.map(|p| p.states.clone()).unwrap_or_default();
        let mut workspace = current.and_then(|p| p.reference_workspace.clone());
        let parent_reference_workspace = workspace.as_ref().map(|w| w.object().hash().clone());
        if request.command_schema == COMMAND_SCHEMA_V6 && workspace.is_none() {
            workspace = Some(ReferenceWorkspace::empty(request.project_id.clone()));
        }
        let before = samples.object().hash().clone();
        let request_hash = request.request_hash()?;
        if request.command_schema == COMMAND_SCHEMA_V5 {
            history.schema_version = HISTORY_SCHEMA_V4.into();
            ledger.schema_version = LEDGER_SCHEMA_V5.into();
            samples.schema_version = SAMPLES_SCHEMA_V3.into();
        }
        if request.command_schema == COMMAND_SCHEMA_V6 {
            history.schema_version = HISTORY_SCHEMA_V5.into();
            ledger.schema_version = LEDGER_SCHEMA_V6.into();
            samples.schema_version = SAMPLES_SCHEMA_V4.into();
        }
        let (proof, after, mut result, evidence) = match &request.command {
            FiniteCommand::Language { action, .. } => {
                let (language, evidence) = HeadState::execute(current, action)?;
                let root_spec = match action {
                    LanguageAction::CreateRoot { spec } => spec,
                    _ => current
                        .map(|p| &p.root_spec)
                        .ok_or_else(|| invalid("missing root"))?,
                };
                let (state, materialization) =
                    language.semantic(&request.project_id, &request.language_id, root_spec)?;
                let proof_schema = language.proof_schema(&dependencies)?;
                let mut revision = Revision {
                    sequence: history.revisions.len() as u64,
                    parent_head: parent.clone(),
                    operation_id: request.operation_id.clone(),
                    run_id: request.run_id.clone(),
                    author_reason: request.author_reason.clone(),
                    action: action.clone(),
                    dependencies: dep.clone(),
                    request_hash: request_hash.clone(),
                    result_state: state.clone(),
                    run_evidence: evidence.clone(),
                    head: HistoryHead::parse("0".repeat(64))?,
                };
                revision.head = revision.calculated_head();
                let head = revision.head.clone();
                history.revisions.push(revision);
                if let Some(branches) = &history.branch_state {
                    let prior = current.ok_or_else(|| invalid("branch before root"))?;
                    history.branch_state =
                        Some(branches.advanced(&head, prior.head(), &prior.parents())?);
                }
                states.insert(head.clone(), language);
                let after = change_samples(
                    &samples,
                    request.command.samples(),
                    &head,
                    &states,
                    &dep,
                    workspace.as_ref(),
                )?;
                let result = LedgerResult::LanguageCommit {
                    parent_head: parent,
                    result_head: head.clone(),
                    result_state: state.clone(),
                    parent_samples: before,
                    result_samples: after.object().hash().clone(),
                };
                let proof = ProofDocument {
                    schema_version: proof_schema.into(),
                    project_id: request.project_id.clone(),
                    language_id: request.language_id.clone(),
                    history_head: head,
                    state_semantic_hash: state,
                    dependencies: dep.clone(),
                    materialization,
                };
                (proof, after, result, evidence)
            }
            FiniteCommand::Workspace { .. } => {
                let prior = current.ok_or_else(|| invalid("workspace requires language root"))?;
                let after = change_samples(
                    &samples,
                    request.command.samples(),
                    prior.head(),
                    &states,
                    &dep,
                    workspace.as_ref(),
                )?;
                if after == samples {
                    return Err(invalid("workspace commit must change samples artifact"));
                }
                let result = LedgerResult::WorkspaceCommit {
                    language_head: prior.head().clone(),
                    parent_samples: before,
                    result_samples: after.object().hash().clone(),
                };
                (
                    prior.proof.clone(),
                    after,
                    result,
                    RunEvidence::deterministic(),
                )
            }
            FiniteCommand::ForkBranch { .. } | FiniteCommand::SelectBranch { .. } => {
                let prior = current.ok_or_else(|| invalid("branch operation requires a root"))?;
                let branches = prior.branch_state();
                let next = match &request.command {
                    FiniteCommand::ForkBranch {
                        branch_id,
                        label,
                        source_branch,
                        source_head,
                    } => branches.fork(
                        branch_id.clone(),
                        label.clone(),
                        source_branch,
                        source_head,
                        &prior.parents(),
                    )?,
                    FiniteCommand::SelectBranch { branch_id } => branches.select(branch_id)?,
                    _ => unreachable!(),
                };
                let head = next.active()?.head().clone();
                let language = prior
                    .states
                    .get(&head)
                    .ok_or_else(|| invalid("unknown selected head"))?;
                let (state, materialization) = language.semantic(
                    prior.project_id(),
                    prior.language_id(),
                    prior.root_spec(),
                )?;
                let proof_schema = language.proof_schema(&dependencies)?;
                let result = LedgerResult::BranchCommit {
                    parent_head: prior.head().clone(),
                    result_head: head.clone(),
                    active_branch: next.active()?.id().clone(),
                    branch_state: next.fingerprint(),
                    samples_root: before,
                };
                let proof = ProofDocument {
                    schema_version: proof_schema.into(),
                    project_id: prior.project_id().clone(),
                    language_id: prior.language_id().clone(),
                    history_head: head,
                    state_semantic_hash: state,
                    dependencies: dep.clone(),
                    materialization,
                };
                history.schema_version = if request.command_schema == COMMAND_SCHEMA_V6 {
                    HISTORY_SCHEMA_V5
                } else if prior.has_lexical_history() {
                    HISTORY_SCHEMA_V4
                } else if prior.is_configured() {
                    HISTORY_SCHEMA_V3
                } else {
                    HISTORY_SCHEMA_V2
                }
                .into();
                history.branch_state = Some(next);
                if !prior.has_lexical_history()
                    && !prior.has_canon_history()
                    && !prior.is_configured()
                    && !prior.is_reference_format()
                {
                    ledger.schema_version = LEDGER_SCHEMA_V2.into();
                }
                (proof, samples, result, RunEvidence::deterministic())
            }
            FiniteCommand::CanonConfirm { .. } | FiniteCommand::CanonRevoke { .. } => {
                let prior = current.ok_or_else(|| invalid("canon operation requires a root"))?;
                let (id, action) = match &request.command {
                    FiniteCommand::CanonConfirm {
                        id,
                        sample_id,
                        expected_source_hash,
                        binding,
                    } => (
                        id,
                        CanonAction::Confirm {
                            id: id.clone(),
                            sample_id: sample_id.clone(),
                            expected_source_hash: expected_source_hash.clone(),
                            binding: Box::new(binding.normalized()?),
                        },
                    ),
                    FiniteCommand::CanonRevoke { id } => {
                        (id, CanonAction::Revoke { id: id.clone() })
                    }
                    _ => unreachable!(),
                };
                let journal = samples.canon.clone().unwrap_or_default().apply(
                    prior,
                    action,
                    request.operation_id.clone(),
                    request.run_id.clone(),
                    request.author_reason.clone(),
                )?;
                let mut after = samples;
                after.schema_version = if request.command_schema == COMMAND_SCHEMA_V6 {
                    SAMPLES_SCHEMA_V4
                } else if prior.has_lexical_history() {
                    SAMPLES_SCHEMA_V3
                } else {
                    SAMPLES_SCHEMA_V2
                }
                .into();
                after.canon = Some(journal);
                let result = LedgerResult::CanonCommit {
                    language_head: prior.head().clone(),
                    active_branch: prior.active_branch(),
                    parent_samples: before,
                    result_samples: after.object().hash().clone(),
                    confirmation_id: id.clone(),
                };
                ledger.schema_version = if request.command_schema == COMMAND_SCHEMA_V6 {
                    LEDGER_SCHEMA_V6
                } else if prior.has_lexical_history() {
                    LEDGER_SCHEMA_V5
                } else if prior.is_configured() {
                    LEDGER_SCHEMA_V4
                } else {
                    LEDGER_SCHEMA_V3
                }
                .into();
                (
                    prior.proof.clone(),
                    after,
                    result,
                    RunEvidence::deterministic(),
                )
            }
            FiniteCommand::ReferenceWorkspace { action } => {
                let prior = current.ok_or_else(|| invalid("reference workspace requires root"))?;
                let at = DecisionContext {
                    head: prior.head().clone(),
                    branch: prior.active_branch(),
                    operation_id: request.operation_id.clone(),
                    run_id: request.run_id.clone(),
                    reason: request.author_reason.clone(),
                };
                let before_workspace = workspace.as_ref().expect("v6 workspace");
                let next = match action {
                    ReferenceWorkspaceAction::DeclareReferent {
                        id,
                        label,
                        definition,
                    } => before_workspace.declare(
                        id.clone(),
                        label.clone(),
                        definition.clone(),
                        at,
                    )?,
                    ReferenceWorkspaceAction::UpdateReferent {
                        id,
                        expected_revision,
                        label,
                        definition,
                    } => before_workspace.update_referent(
                        id.clone(),
                        expected_revision,
                        label.clone(),
                        definition.clone(),
                        at,
                    )?,
                    ReferenceWorkspaceAction::SaveScene { request: scene } => before_workspace
                        .save_scene(
                            scene,
                            at,
                            &previously_reserved,
                            |source| {
                                build_source(
                                    &source.id,
                                    &source.input,
                                    &source.annotation,
                                    &source.source,
                                    prior.language_id(),
                                    prior.head(),
                                    &states,
                                    &dep,
                                    Some(before_workspace),
                                )
                            },
                            |id| {
                                prior
                                    .resolve_source_record(id)
                                    .map(|record| record.cloned())
                            },
                        )?,
                };
                if &next == before_workspace {
                    return Err(invalid("reference workspace must change"));
                }
                workspace = Some(next);
                let result = LedgerResult::ReferenceWorkspaceCommit {
                    language_head: prior.head().clone(),
                    parent_samples: before,
                    result_samples: samples.object().hash().clone(),
                };
                (
                    prior.proof.clone(),
                    samples,
                    result,
                    RunEvidence::deterministic(),
                )
            }
        };
        if request.command_schema == COMMAND_SCHEMA_V6 {
            result = LedgerResult::ReferenceCommit {
                transition: Box::new(result),
                active_branch: history
                    .branch_state
                    .as_ref()
                    .map(|b| b.active().expect("valid branch").id().clone())
                    .unwrap_or_else(BranchId::main),
                parent_reference_workspace,
                result_reference_workspace: workspace
                    .as_ref()
                    .expect("v6 workspace")
                    .object()
                    .hash()
                    .clone(),
            };
        }
        ledger.entries.push(LedgerEntry {
            request,
            request_hash,
            run_evidence: evidence,
            result: result.clone(),
        });
        let root_spec = match &history
            .revisions
            .first()
            .ok_or_else(|| invalid("missing root"))?
            .action
        {
            LanguageAction::CreateRoot { spec } => spec.clone(),
            _ => return Err(invalid("missing root action")),
        };
        let project = FiniteProject {
            history,
            dependencies,
            proof,
            ledger,
            samples: after,
            states,
            root_spec,
            reference_workspace: workspace,
        };
        if let Some(prior) = current {
            project.verify_extension_of(prior)?;
        }
        Ok(Self {
            project,
            result,
            replayed: false,
        })
    }
}
