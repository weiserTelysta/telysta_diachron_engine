//! Bounded raw-JSON use cases for formal finite projects. Paths belong to the
//! application envelope; semantic requests and hashes never contain them.
use crate::preview::{report_from_language, PreviewReport, SentenceReport};
use serde::{Deserialize, Serialize};
use std::{fmt, fs, io::ErrorKind};
use telysta_core::{
    execution_identity::ProjectId,
    finite::{
        BranchId, BranchRecord, CurrentSampleEvaluation, FiniteAuthorityHash, FiniteError,
        FiniteProject, FiniteRequest, FiniteStateSemanticHash, HistoryHead, LanguageId,
        LedgerEntry, LedgerResult, Revision, RootSpec, SampleEvaluation, SampleInput, SampleRecord,
    },
    preview::{sound_design::SoundDesignReport, Meaning, PreviewLanguage},
    CommandResponse,
};
use telysta_storage::finite::{
    FiniteProjectStore, FiniteStorageError, LoadedFiniteProject, RecoveryOutcome,
};
mod comparison;
mod reference;
pub use comparison::BranchComparison;
pub use reference::ProjectReport as ReferenceProjectReport;
mod impact;
pub use impact::{ChangeImpact, ImpactAspect};
mod lexical;
pub use lexical::LexicalProjectReport;
mod author_canon;
pub use author_canon::AuthorCanonReport;

pub const REQUEST_SCHEMA: &str = "telysta-finite-project-request.v1";
pub const REQUEST_SCHEMA_V2: &str = "telysta-finite-project-request.v2";
pub const REQUEST_SCHEMA_V3: &str = "telysta-finite-project-request.v3";
pub const REQUEST_SCHEMA_V4: &str = "telysta-finite-project-request.v4";
pub const RESPONSE_SCHEMA: &str = "telysta-finite-project-response.v1";
pub const RESPONSE_SCHEMA_V2: &str = "telysta-finite-project-response.v2";
pub const RESPONSE_SCHEMA_V3: &str = "telysta-finite-project-response.v3";
pub const RESPONSE_SCHEMA_V4: &str = "telysta-finite-project-response.v4";
pub const RESPONSE_SCHEMA_V5: &str = "telysta-finite-project-response.v5";
pub const RESPONSE_SCHEMA_V6: &str = "telysta-finite-project-response.v6";
pub const RESPONSE_SCHEMA_V7: &str = "telysta-finite-project-response.v7";
pub const REQUEST_SCHEMA_V5: &str = lexical::REQUEST_SCHEMA;
pub const REQUEST_SCHEMA_V6: &str = reference::REQUEST_SCHEMA;
pub const RESPONSE_SCHEMA_V8: &str = "telysta-finite-project-response.v8";
pub const MAX_REQUEST_BYTES: usize = 128 * 1024;
const PREVIEW_MANUAL_PREFIX: &str = "# 语言预览说明\n\n非权威内存预览；尚未保存为项目。\n\n";

fn required_option<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    Option::<T>::deserialize(d)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Request {
    schema_version: String,
    action: Action,
    #[serde(deserialize_with = "required_option")]
    query: Option<Query>,
}
#[derive(Debug, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum Action {
    Open {
        project_root: String,
    },
    Recover {
        project_root: String,
    },
    Submit {
        project_root: String,
        request: Box<FiniteRequest>,
    },
    CompareBranches {
        project_root: String,
        expected_authority: FiniteAuthorityHash,
        other_branch: BranchId,
        meaning: Meaning,
    },
    PreviewChange {
        project_root: String,
        request: Box<FiniteRequest>,
        meaning: Meaning,
    },
    InspectCanon {
        project_root: String,
        expected_authority: FiniteAuthorityHash,
    },
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Query {
    meaning: Meaning,
    #[serde(deserialize_with = "required_option")]
    analyze_text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FiniteApplicationError {
    pub code: &'static str,
    pub message: String,
}
impl FiniteApplicationError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}
impl fmt::Display for FiniteApplicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}
impl std::error::Error for FiniteApplicationError {}
impl From<FiniteStorageError> for FiniteApplicationError {
    fn from(error: FiniteStorageError) -> Self {
        let code = match &error {
            FiniteStorageError::WriteConflict => "write_conflict",
            FiniteStorageError::WriteLocked => "write_locked",
            FiniteStorageError::RecoveryRequired(_) => "recovery_required",
            FiniteStorageError::NotPublished(_) => "not_published",
            FiniteStorageError::CommitOutcomeUnknown(_) => "commit_outcome_unknown",
            FiniteStorageError::UnsupportedPlatform => "unsupported_platform",
            FiniteStorageError::Core(FiniteError::IdempotencyConflict) => "idempotency_conflict",
            FiniteStorageError::Core(FiniteError::OperationConflict) => "operation_conflict",
            FiniteStorageError::Core(
                FiniteError::ExpectedHeadMismatch | FiniteError::PrefixMismatch,
            ) => "write_conflict",
            FiniteStorageError::Core(FiniteError::RngStreamExhausted) => "rng_stream_exhausted",
            FiniteStorageError::Io(_) => "io_error",
            FiniteStorageError::Invalid(_) | FiniteStorageError::Core(_) => "invalid_project",
        };
        Self::new(code, error.to_string())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FiniteRecoveryStatus {
    NoPendingPublication,
    NotPublished,
    Committed,
}
impl From<RecoveryOutcome> for FiniteRecoveryStatus {
    fn from(outcome: RecoveryOutcome) -> Self {
        match outcome {
            RecoveryOutcome::NoPendingPublication => Self::NoPendingPublication,
            RecoveryOutcome::NotPublished => Self::NotPublished,
            RecoveryOutcome::Committed => Self::Committed,
        }
    }
}

/// Disposable sentence display generated by the validated source/current kernel.
/// A gap has no sentence display; this never changes its authoritative verdict.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SampleDisplay {
    pub sample_id: String,
    pub source: Option<SentenceReport>,
    pub current: Option<SentenceReport>,
}

/// Recovery can succeed with no primary project: either no publication is
/// pending, or a prepared first creation was not published. Neither invents an
/// authority. Open/submit always return non-null identity/head/root fields.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FiniteProjectResponse {
    pub schema_version: &'static str,
    pub project_id: Option<ProjectId>,
    pub language_id: Option<LanguageId>,
    pub history_head: Option<HistoryHead>,
    pub state_semantic_hash: Option<FiniteStateSemanticHash>,
    pub authority_hash: Option<FiniteAuthorityHash>,
    pub root_spec: Option<RootSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub write_context: Option<WriteContext>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound_design: Option<SoundDesignReport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch_context: Option<BranchContext>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comparison: Option<BranchComparison>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub impact: Option<ChangeImpact>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_canon: Option<AuthorCanonReport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lexical: Option<LexicalProjectReport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<reference::ProjectReport>,
    pub revisions: Vec<Revision>,
    pub ledger: Vec<LedgerEntry>,
    pub samples: Vec<SampleRecord>,
    pub current_samples: Vec<CurrentSampleEvaluation>,
    pub sample_displays: Vec<SampleDisplay>,
    pub original_result: Option<LedgerResult>,
    pub replayed: bool,
    pub cleanup_warning: Option<String>,
    pub recovery: Option<FiniteRecoveryStatus>,
    pub projection_error: Option<FiniteApplicationError>,
    pub preview: Option<PreviewReport>,
    pub manual_markdown: Option<String>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BranchContext {
    pub active_branch: BranchId,
    pub branches: Vec<BranchRecord>,
    pub current_path: Vec<HistoryHead>,
}

/// The command version and actual canon state are independent facts. A v4
/// language may still be linear and have no confirmations.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteContext {
    pub command_schema: &'static str,
    pub has_canon_history: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lexical_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_enabled: Option<bool>,
}
fn write_context(project: &FiniteProject) -> Option<WriteContext> {
    (project.is_configured() || project.has_lexical_history() || project.is_reference_format())
        .then(|| WriteContext {
            command_schema: project.command_schema(),
            has_canon_history: project.has_canon_history(),
            lexical_enabled: (project.has_lexical_history() || project.is_reference_format())
                .then(|| project.lexical_component().is_some()),
            reference_enabled: project
                .is_reference_format()
                .then(|| project.reference_language().is_some()),
        })
}
fn response_schema(project: &FiniteProject) -> &'static str {
    if project.is_reference_format() {
        RESPONSE_SCHEMA_V8
    } else if project.has_lexical_history() {
        RESPONSE_SCHEMA_V7
    } else if project.is_configured() {
        RESPONSE_SCHEMA_V6
    } else if project.has_canon_history() {
        RESPONSE_SCHEMA_V5
    } else if project.is_branched() {
        RESPONSE_SCHEMA_V2
    } else {
        RESPONSE_SCHEMA
    }
}
fn branch_context(project: &FiniteProject) -> Option<BranchContext> {
    project.is_branched().then(|| BranchContext {
        active_branch: project.active_branch(),
        branches: project.branches(),
        current_path: project
            .branch_path(&project.active_branch())
            .expect("validated branch ancestry"),
    })
}
impl FiniteProjectResponse {
    fn empty_recovery(status: FiniteRecoveryStatus) -> Self {
        Self {
            schema_version: RESPONSE_SCHEMA,
            project_id: None,
            language_id: None,
            history_head: None,
            state_semantic_hash: None,
            authority_hash: None,
            root_spec: None,
            write_context: None,
            sound_design: None,
            branch_context: None,
            comparison: None,
            impact: None,
            author_canon: None,
            lexical: None,
            reference: None,
            revisions: vec![],
            ledger: vec![],
            samples: vec![],
            current_samples: vec![],
            sample_displays: vec![],
            original_result: None,
            replayed: false,
            cleanup_warning: None,
            recovery: Some(status),
            projection_error: None,
            preview: None,
            manual_markdown: None,
        }
    }
}

/// This is the JSON boundary used by local CLI and desktop IPC. All parsing and
/// action/query compatibility checks happen before a storage method is called.
pub fn finite_project(
    request_json: &str,
) -> Result<CommandResponse<FiniteProjectResponse>, FiniteApplicationError> {
    if request_json.len() > MAX_REQUEST_BYTES {
        return Err(FiniteApplicationError::new(
            "input_too_long",
            "finite project request exceeds 128 KiB",
        ));
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Version {
        schema_version: String,
    }
    let version: Version = serde_json::from_str(request_json)
        .map_err(|e| FiniteApplicationError::new("invalid_request", e.to_string()))?;
    if version.schema_version == REQUEST_SCHEMA_V6 {
        return reference::read(request_json);
    }
    if version.schema_version == REQUEST_SCHEMA_V5 {
        return lexical::read(request_json);
    }
    let request: Request = serde_json::from_str(request_json)
        .map_err(|e| FiniteApplicationError::new("invalid_request", e.to_string()))?;
    let expected_schema = match &request.action {
        Action::CompareBranches { .. } => REQUEST_SCHEMA_V2,
        Action::PreviewChange { .. } => REQUEST_SCHEMA_V3,
        Action::InspectCanon { .. } => REQUEST_SCHEMA_V4,
        _ => REQUEST_SCHEMA,
    };
    if request.schema_version != expected_schema {
        return Err(FiniteApplicationError::new(
            "unsupported_schema",
            "unsupported finite project request schema",
        ));
    }
    if request.query.is_some() && !matches!(request.action, Action::Open { .. }) {
        return Err(FiniteApplicationError::new(
            "invalid_request",
            "only open accepts query; all other actions require query:null",
        ));
    }
    let data = match request.action {
        Action::InspectCanon {
            project_root,
            expected_authority,
        } => {
            let loaded = FiniteProjectStore::new(project_root)?.load()?;
            if loaded.authority != expected_authority {
                return Err(FiniteApplicationError::new(
                    "stale_project",
                    "本地档案已更新，请重新打开后查看作者材料。",
                ));
            }
            if loaded.project.is_reference_format() {
                return Ok(CommandResponse::new(
                    "finite_project",
                    reference::response(&loaded, None, None, false, None, None)?,
                ));
            }
            if loaded.project.has_lexical_history() {
                return Ok(CommandResponse::new(
                    "finite_project",
                    response_v7(&loaded, None, None, false, None, None)?,
                ));
            }
            let mut data = response(&loaded, None, None, false, None, None)?;
            data.schema_version = RESPONSE_SCHEMA_V5;
            if data.author_canon.is_none() {
                data.author_canon = Some(author_canon::build(&loaded)?);
            }
            data
        }
        Action::PreviewChange {
            project_root,
            request,
            meaning,
        } => {
            // Validate the proposal before any filesystem access. The report is
            // disposable; publication remains the existing submit use case.
            if request.command_schema == telysta_core::finite::COMMAND_SCHEMA_V6 {
                reference::validate_preview_request(&request)?;
            } else {
                impact::validate_request(&request)?;
            }
            let loaded = FiniteProjectStore::new(project_root)?.load()?;
            if loaded.project.is_reference_format()
                || request.command_schema == telysta_core::finite::COMMAND_SCHEMA_V6
            {
                return Ok(CommandResponse::new(
                    "finite_project",
                    reference::legacy_impact(&loaded, *request, meaning)?,
                ));
            }
            if loaded.project.has_lexical_history() {
                let mut data = response_v7(&loaded, None, None, false, None, None)?;
                let report = data.lexical.as_mut().expect("v7 report");
                report.impact = Some(lexical::legacy_impact(&loaded, *request, meaning)?);
                data.manual_markdown = Some(lexical::manual(&loaded, report)?);
                return Ok(CommandResponse::new("finite_project", data));
            }
            legacy_protocol(&loaded.project)?;
            let impact = impact::build(&loaded, *request, meaning)?;
            let mut data = response(&loaded, None, None, false, None, None)?;
            data.schema_version = RESPONSE_SCHEMA_V4;
            data.impact = Some(impact);
            data
        }
        Action::CompareBranches {
            project_root,
            expected_authority,
            other_branch,
            meaning,
        } => {
            let loaded = FiniteProjectStore::new(project_root)?.load()?;
            if loaded.authority != expected_authority {
                return Err(FiniteApplicationError::new(
                    "stale_project",
                    "本地档案已更新，请重新打开后对照。",
                ));
            }
            if loaded.project.is_reference_format() {
                return Ok(CommandResponse::new(
                    "finite_project",
                    reference::legacy_comparison(&loaded, &other_branch, meaning)?,
                ));
            }
            if loaded.project.has_lexical_history() {
                let mut data = response_v7(&loaded, None, None, false, None, None)?;
                let report = data.lexical.as_mut().expect("v7 report");
                report.comparison =
                    Some(lexical::legacy_comparison(&loaded, &other_branch, meaning)?);
                data.manual_markdown = Some(lexical::manual(&loaded, report)?);
                return Ok(CommandResponse::new("finite_project", data));
            }
            legacy_protocol(&loaded.project)?;
            let comparison = comparison::build(&loaded, &other_branch, meaning)?;
            let mut data = response(&loaded, None, None, false, None, None)?;
            data.schema_version = RESPONSE_SCHEMA_V3;
            data.comparison = Some(comparison);
            data
        }
        Action::Open { project_root } => {
            let store = FiniteProjectStore::new(project_root)?;
            response(&store.load()?, request.query, None, false, None, None)?
        }
        Action::Submit {
            project_root,
            request,
        } => {
            // Validate the typed request before even creating a target directory.
            request
                .validate()
                .map_err(|e| FiniteApplicationError::new("invalid_request", e.to_string()))?;
            if request.command_schema == telysta_core::finite::COMMAND_SCHEMA_V6 {
                match fs::symlink_metadata(&project_root) {
                    Err(error) if error.kind() == ErrorKind::NotFound => {
                        return Err(FiniteApplicationError::new(
                            "invalid_project",
                            "指称修改需要已存在的语言项目。",
                        ))
                    }
                    Err(error) => {
                        return Err(FiniteApplicationError::new("io_error", error.to_string()))
                    }
                    Ok(_) => {}
                }
            }
            let saved = FiniteProjectStore::new(project_root)?.submit(*request)?;
            // The candidate has been reloaded and accepted by storage. Any later
            // coordination cleanup warning accompanies its known-success receipt.
            match response(
                &saved.loaded,
                None,
                Some(saved.original_result.clone()),
                saved.replayed,
                saved.cleanup_warning.clone(),
                None,
            ) {
                Ok(data) => data,
                Err(error) => receipt_without_projection(
                    &saved.loaded,
                    Some(saved.original_result),
                    saved.replayed,
                    saved.cleanup_warning,
                    None,
                    error,
                ),
            }
        }
        Action::Recover { project_root } => {
            let store = FiniteProjectStore::new(project_root)?;
            let outcome = store.recover()?;
            let no_project = match fs::symlink_metadata(store.root().join("project.json")) {
                Ok(_) => false,
                Err(e)
                    if e.kind() == ErrorKind::NotFound && outcome != RecoveryOutcome::Committed =>
                {
                    true
                }
                Err(e) => return Err(FiniteApplicationError::new("io_error", e.to_string())),
            };
            if no_project {
                FiniteProjectResponse::empty_recovery(outcome.into())
            } else {
                let loaded = store.load()?;
                let status = Some(outcome.into());
                match response(&loaded, None, None, false, None, status) {
                    Ok(data) => data,
                    Err(error) => {
                        receipt_without_projection(&loaded, None, false, None, status, error)
                    }
                }
            }
        }
    };
    Ok(CommandResponse::new("finite_project", data))
}

// The v1-v4 client must not present a bootstrap-only projection as the full
// lexical language. Lexical archives use the full v7 projection.
fn legacy_protocol(project: &FiniteProject) -> Result<(), FiniteApplicationError> {
    reference_protocol(project)?;
    if project.has_lexical_history() {
        return Err(FiniteApplicationError::new(
            "unsupported_lexical_protocol",
            "此接口尚不能展示词汇扩展项目；需要词汇扩展版应用接口。",
        ));
    }
    Ok(())
}
pub(super) fn unsupported_reference() -> FiniteApplicationError {
    FiniteApplicationError::new(
        "unsupported_reference_protocol",
        "此应用接口尚不能完整展示名字、指称及场景项目，需要指称版接口。",
    )
}
pub(super) fn reference_protocol(project: &FiniteProject) -> Result<(), FiniteApplicationError> {
    if project.is_reference_format() {
        Err(unsupported_reference())
    } else {
        Ok(())
    }
}

fn response(
    loaded: &LoadedFiniteProject,
    query: Option<Query>,
    original_result: Option<LedgerResult>,
    replayed: bool,
    cleanup_warning: Option<String>,
    recovery: Option<FiniteRecoveryStatus>,
) -> Result<FiniteProjectResponse, FiniteApplicationError> {
    let project = &loaded.project;
    if project.is_reference_format() {
        return reference::response(
            loaded,
            query.map(|q| {
                (
                    SampleInput::MeaningRequest { meaning: q.meaning },
                    q.analyze_text,
                )
            }),
            original_result,
            replayed,
            cleanup_warning,
            recovery,
        );
    }
    reference_protocol(project)?;
    if project.has_lexical_history() {
        return response_v7(
            loaded,
            query.map(|q| {
                (
                    SampleInput::MeaningRequest { meaning: q.meaning },
                    q.analyze_text,
                )
            }),
            original_result,
            replayed,
            cleanup_warning,
            recovery,
        );
    }
    legacy_protocol(project)?;
    let mut preview = query
        .map(|query| {
            let first = project.revisions().first().expect("validated root");
            let ancestor = project
                .bootstrap_language_at(&first.head)
                .expect("validated root state");
            report_from_language(
                project.bootstrap_language(),
                ancestor,
                project.root_spec().seed(),
                query.meaning,
                query.analyze_text,
                true,
            )
            .map_err(|e| FiniteApplicationError::new(e.code, e.message))
        })
        .transpose()?;
    let current_samples = project
        .current_samples()
        .map_err(|e| FiniteApplicationError::new("invalid_project", e.to_string()))?;
    let sample_displays = sample_displays(project, &current_samples)?;
    let base_manual = match &preview {
        Some(report) => report.manual_markdown.clone(),
        None => project
            .bootstrap_language()
            .manual(&[])
            .map_err(|e| FiniteApplicationError::new("invalid_project", e.to_string()))?,
    };
    let manual_markdown = formal_manual(
        project,
        &loaded.authority,
        &current_samples,
        &sample_displays,
        &base_manual,
    )?;
    if let Some(report) = &mut preview {
        report.manual_markdown = manual_markdown.clone();
    }
    Ok(FiniteProjectResponse {
        schema_version: response_schema(project),
        project_id: Some(project.project_id().clone()),
        language_id: Some(project.language_id().clone()),
        history_head: Some(project.head().clone()),
        state_semantic_hash: Some(project.state_hash().clone()),
        authority_hash: Some(loaded.authority.clone()),
        root_spec: Some(project.root_spec().clone()),
        write_context: write_context(project),
        sound_design: if project.has_lexical_history() {
            None
        } else {
            project.bootstrap_language().sound_design_report()
        },
        branch_context: branch_context(project),
        comparison: None,
        impact: None,
        author_canon: if project.has_canon_history() {
            Some(author_canon::build(loaded)?)
        } else {
            None
        },
        revisions: project.revisions().to_vec(),
        ledger: project.ledger().to_vec(),
        samples: project.samples().to_vec(),
        lexical: None,
        reference: None,
        current_samples,
        sample_displays,
        original_result,
        replayed,
        cleanup_warning,
        recovery,
        projection_error: None,
        preview,
        manual_markdown: Some(manual_markdown),
    })
}

fn response_v7(
    loaded: &LoadedFiniteProject,
    query: Option<(SampleInput, Option<String>)>,
    original_result: Option<LedgerResult>,
    replayed: bool,
    cleanup_warning: Option<String>,
    recovery: Option<FiniteRecoveryStatus>,
) -> Result<FiniteProjectResponse, FiniteApplicationError> {
    reference_protocol(&loaded.project)?;
    let project = &loaded.project;
    let report = lexical::project(loaded, query)?;
    let manual_markdown = Some(lexical::manual(loaded, &report)?);
    Ok(FiniteProjectResponse {
        schema_version: RESPONSE_SCHEMA_V7,
        project_id: Some(project.project_id().clone()),
        language_id: Some(project.language_id().clone()),
        history_head: Some(project.head().clone()),
        state_semantic_hash: Some(project.state_hash().clone()),
        authority_hash: Some(loaded.authority.clone()),
        root_spec: Some(project.root_spec().clone()),
        write_context: Some(WriteContext {
            command_schema: project.command_schema(),
            has_canon_history: project.has_canon_history(),
            lexical_enabled: Some(project.lexical_component().is_some()),
            reference_enabled: None,
        }),
        sound_design: None,
        branch_context: Some(BranchContext {
            active_branch: project.active_branch(),
            branches: project.branches(),
            current_path: project
                .branch_path(&project.active_branch())
                .map_err(|e| FiniteApplicationError::new("invalid_project", e.to_string()))?,
        }),
        comparison: None,
        impact: None,
        author_canon: None,
        lexical: Some(report),
        reference: None,
        revisions: project.revisions().to_vec(),
        ledger: project.ledger().to_vec(),
        samples: project.samples().to_vec(),
        current_samples: project
            .current_samples()
            .map_err(|e| FiniteApplicationError::new("invalid_project", e.to_string()))?,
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

fn sentence_display(
    input: &SampleInput,
    language: &PreviewLanguage,
    evaluation: &SampleEvaluation,
) -> Result<Option<SentenceReport>, FiniteApplicationError> {
    match evaluation {
        SampleEvaluation::Gap { .. } => Ok(None),
        SampleEvaluation::Accepted { evidence_json } => {
            let utterance = match input {
                SampleInput::ReferenceSurfaceText { .. }
                | SampleInput::ReferenceMeaningRequest { .. } => {
                    return Err(unsupported_reference())
                }
                SampleInput::MeaningRequest { meaning } => language.realize(meaning),
                SampleInput::SurfaceText { text } => language.analyze(text),
                SampleInput::LexicalMeaningRequest { .. } => {
                    return Err(FiniteApplicationError::new(
                        "unsupported_lexical_protocol",
                        "需要词汇扩展版样例投影。",
                    ))
                }
            }
            .map_err(|e| FiniteApplicationError::new("invalid_project", e.to_string()))?;
            if serde_json::to_string(&utterance).expect("Utterance projection") != *evidence_json {
                return Err(FiniteApplicationError::new(
                    "invalid_project",
                    "sample display differs from the validated evaluator result",
                ));
            }
            Ok(Some(utterance.into()))
        }
    }
}
fn sample_displays(
    project: &FiniteProject,
    current: &[CurrentSampleEvaluation],
) -> Result<Vec<SampleDisplay>, FiniteApplicationError> {
    if project.samples().len() != current.len() {
        return Err(FiniteApplicationError::new(
            "invalid_project",
            "sample display/evaluation count mismatch",
        ));
    }
    project
        .samples()
        .iter()
        .zip(current)
        .map(|(sample, derived)| {
            let source = project
                .bootstrap_language_at(&sample.source_head)
                .ok_or_else(|| {
                    FiniteApplicationError::new(
                        "invalid_project",
                        "sample source revision unavailable",
                    )
                })?;
            Ok(SampleDisplay {
                sample_id: sample.id.clone(),
                source: sentence_display(&sample.input, source, &sample.original_evaluation)?,
                current: sentence_display(
                    &sample.input,
                    project.bootstrap_language(),
                    &derived.evaluation,
                )?,
            })
        })
        .collect()
}

// A rendering defect after a confirmed publication must never erase its receipt.
fn receipt_without_projection(
    loaded: &LoadedFiniteProject,
    original_result: Option<LedgerResult>,
    replayed: bool,
    cleanup_warning: Option<String>,
    recovery: Option<FiniteRecoveryStatus>,
    error: FiniteApplicationError,
) -> FiniteProjectResponse {
    let project = &loaded.project;
    FiniteProjectResponse {
        schema_version: response_schema(project),
        project_id: Some(project.project_id().clone()),
        language_id: Some(project.language_id().clone()),
        history_head: Some(project.head().clone()),
        state_semantic_hash: Some(project.state_hash().clone()),
        authority_hash: Some(loaded.authority.clone()),
        root_spec: Some(project.root_spec().clone()),
        write_context: write_context(project),
        sound_design: if project.has_lexical_history() {
            None
        } else {
            project.bootstrap_language().sound_design_report()
        },
        branch_context: branch_context(project),
        comparison: None,
        impact: None,
        author_canon: None,
        lexical: None,
        reference: None,
        revisions: project.revisions().to_vec(),
        ledger: project.ledger().to_vec(),
        samples: project.samples().to_vec(),
        current_samples: vec![],
        sample_displays: vec![],
        original_result,
        replayed,
        cleanup_warning,
        recovery,
        projection_error: Some(error),
        preview: None,
        manual_markdown: None,
    }
}

// Every user-authored field is fenced with a delimiter longer than every run of
// backticks in its content. Annotation and source text cannot become headings,
// HTML, links or a fabricated authoritative statement in the exported manual.
fn code_block(text: &str, language: &str) -> String {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(3.max(longest + 1));
    format!("{fence}{language}\n{text}\n{fence}\n\n")
}
fn readable_sentence(sentence: &SentenceReport) -> String {
    code_block(
        &format!(
            "表面句：{}\n读音：/{}/\n词素分段：{}\n释义：{}",
            sentence.surface, sentence.phonemic, sentence.segmentation, sentence.gloss
        ),
        "text",
    )
}
fn evaluation_text(evaluation: &SampleEvaluation) -> String {
    match evaluation {
        SampleEvaluation::Accepted { evidence_json } => {
            // This is display formatting of a projection already regenerated by
            // core; parsing it never creates a language or changes its verdict.
            let value: serde_json::Value =
                serde_json::from_str(evidence_json).expect("validated evaluator JSON");
            format!(
                "Accepted\n{}",
                serde_json::to_string_pretty(&value).expect("JSON display")
            )
        }
        SampleEvaluation::Gap { code } => format!("Gap: {code:?}"),
    }
}
fn formal_manual(
    project: &FiniteProject,
    authority: &FiniteAuthorityHash,
    current: &[CurrentSampleEvaluation],
    displays: &[SampleDisplay],
    base: &str,
) -> Result<String, FiniteApplicationError> {
    let body = base.strip_prefix(PREVIEW_MANUAL_PREFIX).ok_or_else(|| {
        FiniteApplicationError::new(
            "unsupported_manual_schema",
            "the frozen kernel manual prefix changed",
        )
    })?;
    let mut out = format!("# 有限语言项目说明\n\n本说明来自已加载并完整重放验证的有限项目。\n\n项目：`{}`\n\n语言：`{}`\n\n语言历史 head：`{}`\n\n语言语义状态：`{}`\n\n项目 authority：`{authority}`\n\n{body}",project.project_id(),project.language_id().as_str(),project.head(),project.state_hash());
    if project.is_branched() {
        out.push_str("## 已保存的命名分支\n\n同一词项谱系的创作变体；创建顺序不代表真实年代。\n\n");
        for branch in project.branches() {
            let ancestor = project
                .common_ancestor(&project.active_branch(), branch.id())
                .map_err(|e| FiniteApplicationError::new("invalid_project", e.to_string()))?;
            out.push_str(&code_block(&format!("分支：{}\n显示名：{}\n当前选中：{}\n来源分支：{}\n分叉 head：{}\n当前 head：{}\n与选中支的最近共同祖先：{}",
                branch.id().as_str(), branch.label(), branch.id() == &project.active_branch(),
                branch.source_branch().map(BranchId::as_str).unwrap_or("祖语根"),
                branch.fork_head(), branch.head(), ancestor), "text"));
        }
    }
    out.push_str("\n## Workspace 样例（非语言权威）\n\n原文、Meaning 请求、annotation、来源修订旧分析与当前派生重验证各自保留；annotation 不能消除歧义或扩大此 profile 的意义范围。样例不自动成为 AuthorCanon。\n\n");
    if project.samples().is_empty() {
        out.push_str("当前没有 workspace 样例。\n");
    }
    for (index, ((sample, derived), display)) in project
        .samples()
        .iter()
        .zip(current)
        .zip(displays)
        .enumerate()
    {
        out.push_str(&format!("### 样例 {}\n\n**样例 ID**\n\n", index + 1));
        out.push_str(&code_block(&sample.id, "text"));
        out.push_str(&format!(
            "来源语言：`{}`；来源 head：`{}`；profile：`{}`；依赖：`{}`。\n\n",
            sample.source_language.as_str(),
            sample.source_head,
            sample.source_profile,
            sample.source_dependencies
        ));
        match &sample.input {
            SampleInput::ReferenceSurfaceText { .. }
            | SampleInput::ReferenceMeaningRequest { .. } => return Err(unsupported_reference()),
            SampleInput::LexicalMeaningRequest { .. } => {
                return Err(FiniteApplicationError::new(
                    "unsupported_lexical_protocol",
                    "需要词汇扩展版手册。",
                ))
            }
            SampleInput::SurfaceText { text } => {
                out.push_str("**来源原文（原 UTF-8；未替换为当前表达）**\n\n");
                out.push_str(&code_block(text, "text"));
            }
            SampleInput::MeaningRequest { meaning } => {
                out.push_str("**来源 Meaning 请求（typed；已经验证支持）**\n\n");
                out.push_str(&code_block(
                    &serde_json::to_string_pretty(meaning).expect("Meaning projection"),
                    "json",
                ));
            }
        }
        out.push_str("**Annotation（非权威作者文字）**\n\n");
        out.push_str(&code_block(&sample.annotation, "text"));
        let (source_label, current_label) = match sample.input {
            SampleInput::ReferenceSurfaceText { .. }
            | SampleInput::ReferenceMeaningRequest { .. } => return Err(unsupported_reference()),
            SampleInput::MeaningRequest { .. } | SampleInput::LexicalMeaningRequest { .. } => (
                "来源修订生成结果（不证明表面唯一可分析）",
                "当前派生生成结果（不证明表面唯一可分析）",
            ),
            SampleInput::SurfaceText { .. } => {
                ("来源修订原文独立分析（不可改写）", "当前派生原文独立分析")
            }
        };
        out.push_str(&format!("**{source_label}**\n\n"));
        if let Some(sentence) = &display.source {
            out.push_str(&readable_sentence(sentence));
        }
        out.push_str(&code_block(
            &evaluation_text(&sample.original_evaluation),
            "text",
        ));
        out.push_str(&format!(
            "**{current_label}**（head：`{}`）\n\n",
            derived.current_head
        ));
        if let Some(sentence) = &display.current {
            out.push_str(&readable_sentence(sentence));
        }
        out.push_str(&code_block(&evaluation_text(&derived.evaluation), "text"));
    }
    if let Some(journal) = project.canon() {
        use telysta_core::finite::CanonDecision;
        out.push_str("\n## 作者确认与撤销\n\n确认记录表达作者选择，独立于语言生成与原文分析。关联词项或Meaning不会把未知文本加入词库、消除歧义或指定其读音。来源快照及历史决定保持；撤销另行记录。\n\n");
        for (index, decision) in journal.decisions().iter().enumerate() {
            match decision {
                CanonDecision::Confirm { confirmation } => {
                    let active = journal.active().iter().any(|c| c.id == confirmation.id);
                    out.push_str(&format!(
                        "### 决定 {}：确认（{}）\n\n",
                        index + 1,
                        if active {
                            "当前有效"
                        } else {
                            "后来已撤销"
                        }
                    ));
                    out.push_str(&code_block(&format!("CanonId：{}\nSampleId：{}\n来源head：{}\n确认时head：{}\n确认时分支：{}\n作者原因：{}\n来源原文/Meaning：{:?}\n来源备注：{}",
                        confirmation.id.as_str(), confirmation.source.id, confirmation.source.source_head,
                        confirmation.at.head, confirmation.at.branch.as_str(), confirmation.at.reason,
                        confirmation.source.input, confirmation.source.annotation), "text"));
                    out.push_str("**作者确认的关联意图**\n\n");
                    out.push_str(&code_block(
                        &serde_json::to_string_pretty(&confirmation.binding)
                            .expect("canon binding projection"),
                        "json",
                    ));
                    out.push_str("**来源原分析（保留）**\n\n");
                    out.push_str(&code_block(
                        &evaluation_text(&confirmation.source.original_evaluation),
                        "text",
                    ));
                    if let Some(evaluation) = current
                        .iter()
                        .find(|s| s.sample_id == confirmation.source.id)
                    {
                        out.push_str("**当前派生分析/生成（与作者意图区分）**\n\n");
                        if let Some(sentence) = displays
                            .iter()
                            .find(|d| d.sample_id == confirmation.source.id)
                            .and_then(|d| d.current.as_ref())
                        {
                            out.push_str(&readable_sentence(sentence));
                        }
                        out.push_str(&code_block(
                            &evaluation_text(&evaluation.evaluation),
                            "text",
                        ));
                    } else {
                        out.push_str("来源样例已在撤销后删除；原始快照仍保存在确认记录。\n\n");
                    }
                }
                CanonDecision::Revoke { id, at } => {
                    out.push_str(&format!("### 决定 {}：撤销\n\n", index + 1));
                    out.push_str(&code_block(
                        &format!(
                            "CanonId：{}\n撤销时head：{}\n撤销时分支：{}\n作者原因：{}",
                            id.as_str(),
                            at.head,
                            at.branch.as_str(),
                            at.reason
                        ),
                        "text",
                    ));
                }
            }
        }
        out.push_str("**完整作者决定证据**\n\n");
        out.push_str(&code_block(
            &serde_json::to_string_pretty(journal).expect("canon journal projection"),
            "json",
        ));
    }
    Ok(out)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use telysta_core::{
        execution_identity::{OperationId, RunId},
        finite::{FiniteCommand, LanguageAction},
        preview::{
            history::SpellingMode,
            sound_design::{RootShape, SoundDesign},
            ProfileId,
        },
    };

    #[test]
    fn projection_failure_preserves_configured_write_context_and_receipt() {
        let root =
            std::env::temp_dir().join(format!("telysta-configured-receipt-{}", std::process::id()));
        let store = FiniteProjectStore::new(&root).unwrap();
        let request = FiniteRequest::new(
            ProjectId::new("receipt").unwrap(),
            LanguageId::new("receipt").unwrap(),
            "root",
            OperationId::new("root").unwrap(),
            RunId::new("root").unwrap(),
            None,
            None,
            "create",
            FiniteCommand::Language {
                action: LanguageAction::CreateRoot {
                    spec: RootSpec::configured(
                        ProfileId::AgglutinativeV1,
                        42,
                        "test",
                        SpellingMode::Phonemic,
                        SoundDesign::all_sounds([(RootShape::Cv, 1)]),
                    )
                    .unwrap(),
                },
                sample_changes: vec![],
            },
        )
        .unwrap();
        let saved = store.submit(request).unwrap();
        let result = saved.original_result;
        let response = receipt_without_projection(
            &saved.loaded,
            Some(result.clone()),
            false,
            None,
            None,
            FiniteApplicationError::new("test_projection_failure", "display failed"),
        );
        assert_eq!(response.schema_version, RESPONSE_SCHEMA_V6);
        assert_eq!(response.original_result, Some(result));
        let context = response.write_context.unwrap();
        assert_eq!(
            context.command_schema,
            telysta_core::finite::COMMAND_SCHEMA_V4
        );
        assert!(!context.has_canon_history);
        assert_eq!(response.authority_hash, Some(saved.loaded.authority));
        assert!(response.sound_design.is_some());
        assert!(response.preview.is_none());
        assert!(response.manual_markdown.is_none());
        assert!(response.projection_error.is_some());
        fs::remove_dir_all(root).unwrap();
    }
}
