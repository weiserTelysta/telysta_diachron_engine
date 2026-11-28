//! Stateless, bounded preview use case. No project/storage access or writers.
use serde::{Deserialize, Serialize};
use telysta_core::{
    preview::{
        history::{BuiltinChange, SoundRule, SpellingMode, HISTORY_SCHEMA},
        sound_design::{self, SoundDesign, SoundDesignReport},
        ExpressionGap, Lexeme, Meaning, Noun, Predicate, PreviewLanguage, ProfileId, Utterance,
    },
    CommandResponse,
};

pub const REQUEST_SCHEMA: &str = "telysta-language-preview-request.v1";
pub const REQUEST_SCHEMA_V2: &str = "telysta-language-preview-request.v2";
pub const REQUEST_SCHEMA_V3: &str = "telysta-language-preview-request.v3";
pub const REQUEST_SCHEMA_V4: &str = "telysta-language-preview-request.v4";
pub const REQUEST_SCHEMA_V5: &str = "telysta-language-preview-request.v5";
const REPORT_SCHEMA: &str = "telysta-language-preview-report.v1";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PreviewRequest {
    schema_version: String,
    root_seed: String,
    meaning: Meaning,
    analyze_text: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RequestVersion {
    schema_version: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PreviewRequestV2 {
    schema_version: String,
    root_seed: String,
    meaning: Meaning,
    analyze_text: Option<String>,
    sound_changes: Vec<BuiltinChange>,
    spelling_mode: SpellingMode,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PreviewRequestV3 {
    schema_version: String,
    profile: ProfileId,
    root_seed: String,
    meaning: Meaning,
    analyze_text: Option<String>,
    sound_changes: Vec<BuiltinChange>,
    spelling_mode: SpellingMode,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PreviewRequestV4 {
    schema_version: String,
    profile: ProfileId,
    root_seed: String,
    meaning: Meaning,
    analyze_text: Option<String>,
    sound_changes: Vec<BuiltinChange>,
    spelling_mode: SpellingMode,
    generation: SoundDesign,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PreviewRequestV5 {
    schema_version: String,
    profile: ProfileId,
    root_seed: String,
    meaning: Meaning,
    analyze_text: Option<String>,
    sound_changes: Vec<BuiltinChange>,
    spelling_mode: SpellingMode,
    generation: Option<SoundDesign>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewError {
    pub code: &'static str,
    pub message: String,
}

impl PreviewError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LexiconEntry {
    pub id: Lexeme,
    pub gloss: &'static str,
    pub spelling: String,
    pub animate: Option<bool>,
    pub transitive: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pronunciation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ancestor_spelling: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SentenceReport {
    pub surface: String,
    pub phonemic: String,
    pub segmentation: String,
    pub gloss: String,
    pub analysis: Utterance,
}
impl From<Utterance> for SentenceReport {
    fn from(analysis: Utterance) -> Self {
        Self {
            surface: analysis.surface(),
            phonemic: analysis.phonemic(),
            segmentation: analysis.segmentation(),
            gloss: analysis.gloss(),
            analysis,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum AnalysisReport {
    Ok { sentence: SentenceReport },
    Gap { code: &'static str, message: String },
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewReport {
    pub schema_version: &'static str,
    pub profile: &'static str,
    pub root_seed: String,
    pub preview_sha256: String,
    pub lexicon: Vec<LexiconEntry>,
    pub sentence: SentenceReport,
    pub analyzed: Option<AnalysisReport>,
    pub manual_markdown: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history: Option<HistoryReport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound_design: Option<SoundDesignReport>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryReport {
    pub schema_version: &'static str,
    pub ancestor_sha256: String,
    pub rules: Vec<SoundRule>,
    pub spelling_mode: SpellingMode,
    pub ancestor_sentence: SentenceReport,
    pub replay_verified: bool,
    pub trace: Vec<TraceReport>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TraceReport {
    pub word_index: usize,
    pub stage: usize,
    pub rule_id: String,
    pub before: String,
    pub after: String,
    pub effects: Vec<telysta_core::preview::history::SegmentEffect>,
}

pub(crate) fn gap_code(gap: &ExpressionGap) -> &'static str {
    match gap {
        ExpressionGap::UnsupportedSpeechAct(_) => "unsupported_speech_act",
        ExpressionGap::ValencyMismatch(_) => "valency_mismatch",
        ExpressionGap::AnimateSubjectRequired(_) => "animate_subject_required",
        ExpressionGap::UnknownWord(_) => "unknown_word",
        ExpressionGap::MalformedSentence => "malformed_sentence",
        ExpressionGap::InputTooLong => "input_too_long",
        ExpressionGap::AmbiguousSurface => "ambiguous_surface",
    }
}

/// Raw input preserves duplicate fields and exact decimal seeds until Rust
/// validation. A returned report cannot be imported as a project or Genesis.
pub fn preview_language(
    request_json: &str,
) -> Result<CommandResponse<PreviewReport>, PreviewError> {
    if request_json.len() > 8192 {
        return Err(PreviewError::new("input_too_long", "预览请求过长。"));
    }
    let version: RequestVersion = serde_json::from_str(request_json)
        .map_err(|e| PreviewError::new("invalid_request", e.to_string()))?;
    let (request, changes, spelling, v2, profile, generation) =
        match version.schema_version.as_str() {
            REQUEST_SCHEMA => (
                serde_json::from_str::<PreviewRequest>(request_json)
                    .map_err(|e| PreviewError::new("invalid_request", e.to_string()))?,
                Vec::new(),
                SpellingMode::Phonemic,
                false,
                ProfileId::AgglutinativeV1,
                None,
            ),
            REQUEST_SCHEMA_V2 => {
                let raw: PreviewRequestV2 = serde_json::from_str(request_json)
                    .map_err(|e| PreviewError::new("invalid_request", e.to_string()))?;
                (
                    PreviewRequest {
                        schema_version: raw.schema_version,
                        root_seed: raw.root_seed,
                        meaning: raw.meaning,
                        analyze_text: raw.analyze_text,
                    },
                    raw.sound_changes,
                    raw.spelling_mode,
                    true,
                    ProfileId::AgglutinativeV1,
                    None,
                )
            }
            REQUEST_SCHEMA_V3 => {
                let raw: PreviewRequestV3 = serde_json::from_str(request_json)
                    .map_err(|e| PreviewError::new("invalid_request", e.to_string()))?;
                (
                    PreviewRequest {
                        schema_version: raw.schema_version,
                        root_seed: raw.root_seed,
                        meaning: raw.meaning,
                        analyze_text: raw.analyze_text,
                    },
                    raw.sound_changes,
                    raw.spelling_mode,
                    true,
                    raw.profile,
                    None,
                )
            }
            REQUEST_SCHEMA_V4 => {
                let raw: PreviewRequestV4 = serde_json::from_str(request_json)
                    .map_err(|e| PreviewError::new("invalid_request", e.to_string()))?;
                (
                    PreviewRequest {
                        schema_version: raw.schema_version,
                        root_seed: raw.root_seed,
                        meaning: raw.meaning,
                        analyze_text: raw.analyze_text,
                    },
                    raw.sound_changes,
                    raw.spelling_mode,
                    true,
                    raw.profile,
                    Some(raw.generation),
                )
            }
            REQUEST_SCHEMA_V5 => {
                let raw: PreviewRequestV5 = serde_json::from_str(request_json)
                    .map_err(|e| PreviewError::new("invalid_request", e.to_string()))?;
                (
                    PreviewRequest {
                        schema_version: raw.schema_version,
                        root_seed: raw.root_seed,
                        meaning: raw.meaning,
                        analyze_text: raw.analyze_text,
                    },
                    raw.sound_changes,
                    raw.spelling_mode,
                    true,
                    raw.profile,
                    raw.generation,
                )
            }
            _ => {
                return Err(PreviewError::new(
                    "unsupported_schema",
                    "不支持的预览请求版本。",
                ))
            }
        };
    debug_assert!([
        REQUEST_SCHEMA,
        REQUEST_SCHEMA_V2,
        REQUEST_SCHEMA_V3,
        REQUEST_SCHEMA_V4,
        REQUEST_SCHEMA_V5,
    ]
    .contains(&request.schema_version.as_str()));
    let seed = request
        .root_seed
        .parse::<u64>()
        .ok()
        .filter(|seed| seed.to_string() == request.root_seed)
        .ok_or_else(|| {
            PreviewError::new(
                "invalid_seed",
                "Seed 必须是 0–18446744073709551615 的规范十进制整数。",
            )
        })?;
    let ancestor = if let Some(generation) = generation {
        PreviewLanguage::generate_configured_for(profile, seed, generation, 4096)
            .map_err(|e| {
                let code = if matches!(e, sound_design::Error::Random(_)) {
                    "rng_stream_exhausted"
                } else {
                    "invalid_sound_design"
                };
                PreviewError::new(code, e.to_string())
            })?
            .0
    } else {
        PreviewLanguage::generate_for(profile, seed)
    };
    let rules: Vec<_> = changes.into_iter().map(BuiltinChange::rule).collect();
    let language = ancestor
        .evolve(&rules, spelling)
        .map_err(|e| PreviewError::new("invalid_history", e.to_string()))?;
    let v3 = request.schema_version == REQUEST_SCHEMA_V3;
    let mut report = build_report(
        &language,
        &ancestor,
        seed,
        request.meaning,
        request.analyze_text,
        v2,
        request.schema_version == REQUEST_SCHEMA_V5,
    )?;
    if v3 {
        report.schema_version = "telysta-language-preview-report.v3";
    }
    Ok(CommandResponse::new("preview_language", report))
}

/// A read projection over an already validated language. Formal projects call
/// this with their loaded state and original root; no second generator owns it.
pub(crate) fn report_from_language(
    language: &PreviewLanguage,
    ancestor: &PreviewLanguage,
    seed: u64,
    meaning: Meaning,
    analyze_text: Option<String>,
    v2: bool,
) -> Result<PreviewReport, PreviewError> {
    build_report(language, ancestor, seed, meaning, analyze_text, v2, false)
}

fn build_report(
    language: &PreviewLanguage,
    ancestor: &PreviewLanguage,
    seed: u64,
    meaning: Meaning,
    analyze_text: Option<String>,
    v2: bool,
    polar_questions: bool,
) -> Result<PreviewReport, PreviewError> {
    let realize: fn(&PreviewLanguage, &Meaning) -> Result<Utterance, ExpressionGap> =
        if polar_questions {
            PreviewLanguage::realize_with_polar_questions
        } else {
            PreviewLanguage::realize
        };
    let analyze: fn(&PreviewLanguage, &str) -> Result<Utterance, ExpressionGap> = if polar_questions
    {
        PreviewLanguage::analyze_with_polar_questions
    } else {
        PreviewLanguage::analyze
    };
    let history = if v2 {
        let replayed = ancestor
            .evolve(language.rules(), language.spelling_mode())
            .map_err(|e| PreviewError::new("invalid_history", e.to_string()))?;
        Some(HistoryReport {
            schema_version: HISTORY_SCHEMA,
            ancestor_sha256: ancestor.fingerprint(),
            rules: language.rules().to_vec(),
            spelling_mode: language.spelling_mode(),
            ancestor_sentence: realize(ancestor, &meaning)
                .map_err(|gap| PreviewError::new(gap_code(&gap), gap.to_string()))?
                .into(),
            replay_verified: replayed.report_json() == language.report_json(),
            trace: Vec::new(),
        })
    } else {
        None
    };
    let sentence = realize(language, &meaning)
        .map_err(|gap| PreviewError::new(gap_code(&gap), gap.to_string()))?;
    let history = history.map(|mut history| {
        history.trace = sentence
            .words()
            .iter()
            .enumerate()
            .flat_map(|(word_index, word)| {
                word.traces()
                    .iter()
                    .enumerate()
                    .map(move |(stage, trace)| TraceReport {
                        word_index,
                        stage,
                        rule_id: trace.rule_id.clone(),
                        before: trace.before.iter().map(|s| s.symbol()).collect(),
                        after: trace.after.iter().map(|s| s.symbol()).collect(),
                        effects: trace.effects.clone(),
                    })
            })
            .collect();
        history
    });
    let mut examples = vec![meaning];
    if matches!(
        examples[0].speech_act,
        telysta_core::preview::SpeechAct::Question
    ) {
        let mut statement = examples[0].clone();
        statement.speech_act = telysta_core::preview::SpeechAct::Statement;
        examples.push(statement);
    }
    let analyzed = analyze_text.map(|text| match analyze(language, &text) {
        Ok(utterance) => {
            if !examples.contains(utterance.meaning()) {
                examples.push(utterance.meaning().clone());
            }
            AnalysisReport::Ok {
                sentence: utterance.into(),
            }
        }
        Err(gap) => AnalysisReport::Gap {
            code: gap_code(&gap),
            message: gap.to_string(),
        },
    });
    let lexicon = Noun::ALL
        .into_iter()
        .map(Lexeme::Noun)
        .chain(Predicate::ALL.into_iter().map(Lexeme::Predicate))
        .map(|id| LexiconEntry {
            pronunciation: v2.then(|| {
                language
                    .pronunciation(id)
                    .iter()
                    .map(|s| s.symbol())
                    .collect()
            }),
            ancestor_spelling: v2.then(|| ancestor.spelling(id)),
            id,
            gloss: id.gloss(),
            spelling: language.spelling(id),
            animate: match id {
                Lexeme::Noun(n) => Some(n.is_animate()),
                _ => None,
            },
            transitive: match id {
                Lexeme::Predicate(p) => Some(p.is_transitive()),
                _ => None,
            },
        })
        .collect();
    let manual_markdown = if polar_questions {
        language.manual_with_polar_questions(&examples)
    } else {
        language.manual(&examples)
    }
    .map_err(|gap| PreviewError::new(gap_code(&gap), gap.to_string()))?;
    Ok(PreviewReport {
        schema_version: if polar_questions {
            "telysta-language-preview-report.v5"
        } else if language.generation().is_some() {
            "telysta-language-preview-report.v4"
        } else if language.profile() == ProfileId::IsolatingSvoV1 {
            "telysta-language-preview-report.v3"
        } else if v2 {
            "telysta-language-preview-report.v2"
        } else {
            REPORT_SCHEMA
        },
        profile: language.profile().as_str(),
        root_seed: seed.to_string(),
        preview_sha256: language.fingerprint(),
        lexicon,
        sentence: sentence.into(),
        analyzed,
        manual_markdown,
        history,
        sound_design: language.sound_design_report(),
    })
}
