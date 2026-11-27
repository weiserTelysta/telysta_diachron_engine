//! Read-only basic speech from an explicitly identified saved revision.
use crate::{finite::FiniteApplicationError, preview::SentenceReport};
use serde::{Deserialize, Serialize};
use telysta_core::{
    execution_identity::ProjectId,
    finite::{FiniteAuthorityHash, FiniteStateSemanticHash, HistoryHead, LanguageId, SampleInput},
    speech::PronunciationPlan,
    CommandResponse,
};
use telysta_storage::finite::FiniteProjectStore;

pub const REQUEST_SCHEMA: &str = "telysta-basic-speech-request.v1";
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Request {
    schema_version: String,
    project_root: String,
    project_id: ProjectId,
    language_id: LanguageId,
    history_head: HistoryHead,
    state_semantic_hash: FiniteStateSemanticHash,
    input: SampleInput,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioReport {
    pub schema_version: &'static str,
    pub project_id: ProjectId,
    pub language_id: LanguageId,
    pub history_head: HistoryHead,
    pub state_semantic_hash: FiniteStateSemanticHash,
    pub authority_hash: FiniteAuthorityHash,
    pub plan: PronunciationPlan,
    pub sentence: SentenceReport,
    pub wav_sha256: String,
    pub wav_bytes: Vec<u8>,
}
fn error(code: &'static str, message: impl Into<String>) -> FiniteApplicationError {
    FiniteApplicationError {
        code,
        message: message.into(),
    }
}
pub fn render_speech(
    request_json: &str,
) -> Result<CommandResponse<AudioReport>, FiniteApplicationError> {
    if request_json.len() > 8192 {
        return Err(error("input_too_long", "语音请求超过8KiB。"));
    }
    let r: Request =
        serde_json::from_str(request_json).map_err(|e| error("invalid_request", e.to_string()))?;
    if r.schema_version != REQUEST_SCHEMA {
        return Err(error("unsupported_schema", "不支持的基础语音请求版本。"));
    }
    let loaded = FiniteProjectStore::new(r.project_root)?.load()?;
    crate::finite::reference_protocol(&loaded.project)?;
    if loaded.project.project_id() != &r.project_id
        || loaded.project.language_id() != &r.language_id
    {
        return Err(error("source_mismatch", "档案身份与语音来源不一致。"));
    }
    let revision = loaded
        .project
        .revisions()
        .iter()
        .find(|rev| rev.head == r.history_head)
        .ok_or_else(|| error("unknown_revision", "来源修订不存在；请重新打开档案。"))?;
    if revision.result_state != r.state_semantic_hash {
        return Err(error("source_mismatch", "来源修订的状态证明不匹配。"));
    }
    if loaded
        .project
        .lexical_component_at(&r.history_head)
        .is_some()
    {
        return Err(error(
            "unsupported_lexical_protocol",
            "词汇扩展的语音输出尚未接入。",
        ));
    }
    let language = loaded
        .project
        .bootstrap_language_at(&r.history_head)
        .expect("validated history revision state");
    let utterance = match r.input {
        SampleInput::ReferenceSurfaceText { .. } | SampleInput::ReferenceMeaningRequest { .. } => {
            return Err(error(
                "unsupported_reference_protocol",
                "指称项目的语音输出尚未接入。",
            ))
        }
        SampleInput::MeaningRequest { meaning } => language.realize(&meaning),
        SampleInput::SurfaceText { text } => language.analyze(&text),
        SampleInput::LexicalMeaningRequest { .. } => {
            return Err(error(
                "unsupported_lexical_protocol",
                "需要词汇扩展版语音请求。",
            ))
        }
    }
    .map_err(|gap| error("unpronounceable_input", gap.to_string()))?;
    let plan = PronunciationPlan::from_utterance(&utterance).map_err(|e| {
        error(
            if matches!(e, telysta_core::speech::SpeechError::UnsupportedSegment(_)) {
                "unsupported_segment"
            } else {
                "speech_budget_exceeded"
            },
            e.to_string(),
        )
    })?;
    let sound = plan.render();
    Ok(CommandResponse::new(
        "render_speech",
        AudioReport {
            schema_version: "telysta-basic-speech-report.v1",
            project_id: r.project_id,
            language_id: r.language_id,
            history_head: r.history_head,
            state_semantic_hash: r.state_semantic_hash,
            authority_hash: loaded.authority,
            plan,
            sentence: utterance.into(),
            wav_sha256: sound.wav_sha256(),
            wav_bytes: sound.wav(),
        },
    ))
}
