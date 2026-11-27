//! Disposable before/after projections. The existing validated transaction is
//! evaluated in memory; no candidate objects, intents or receipts are published.
use super::{
    code_block, comparison::LexemeForm, readable_sentence, sentence_display, FiniteApplicationError,
};
use crate::preview::{gap_code, AnalysisReport, SentenceReport};
use serde::Serialize;
use telysta_core::{
    execution_identity::ProjectId,
    finite::{
        BranchId, CanonBinding, Confirmation, FiniteAuthorityHash, FiniteCommand, FiniteLexemeId,
        FiniteRequest, FiniteStateSemanticHash, FiniteTransaction, HistoryHead, LanguageAction,
        LanguageId, RequestHash, SampleEvaluation, SampleRecord,
    },
    preview::{Lexeme, Meaning, Noun, Predicate, PreviewLanguage},
};
use telysta_storage::finite::LoadedFiniteProject;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeImpact {
    pub schema_version: &'static str,
    pub project_id: ProjectId,
    pub language_id: LanguageId,
    pub authority_hash: FiniteAuthorityHash,
    pub active_branch: BranchId,
    pub request_hash: RequestHash,
    pub proposed_request: FiniteRequest,
    pub meaning: Meaning,
    pub before: ImpactView,
    pub after: ImpactView,
    pub samples: Vec<SampleImpact>,
    pub lexemes: Vec<LexemeImpact>,
    pub changed_samples: usize,
    pub changed_lexemes: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canon: Option<CanonImpact>,
    pub manual_markdown: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImpactView {
    pub history_head: HistoryHead,
    pub state_semantic_hash: FiniteStateSemanticHash,
    pub sentence: SentenceReport,
    pub reading: AnalysisReport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ImpactAspect {
    Spelling,
    Pronunciation,
    Segmentation,
    Meaning,
    Analysis,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SampleImpact {
    /// Immutable source input/annotation/evaluation, never a canon assertion.
    pub sample: SampleRecord,
    pub before: SampleView,
    pub after: SampleView,
    pub changes: Vec<ImpactAspect>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SampleView {
    pub evaluation: SampleEvaluation,
    pub sentence: Option<SentenceReport>,
    /// A generated MeaningRequest does not prove a unique surface reading.
    pub reading: Option<AnalysisReport>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LexemeImpact {
    pub id: FiniteLexemeId,
    pub gloss: &'static str,
    pub before: LexemeForm,
    pub after: LexemeForm,
    pub changes: Vec<ImpactAspect>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonImpact {
    pub confirmations: Vec<ConfirmationImpact>,
    pub changed_confirmations: usize,
    pub unresolved_confirmations: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmationImpact {
    pub confirmation: Confirmation,
    pub source_before: SampleView,
    pub source_after: SampleView,
    pub source_changes: Vec<ImpactAspect>,
    /// The linked expression is not a reading of the author's source spelling.
    pub intent: IntentImpact,
}

#[derive(Debug, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum IntentImpact {
    UndecidedSpelling {},
    Lexeme {
        id: FiniteLexemeId,
        gloss: &'static str,
        before: Box<LexemeIntentView>,
        after: Box<LexemeIntentView>,
        changes: Vec<ImpactAspect>,
    },
    Meaning {
        meaning: Meaning,
        before: Box<ImpactView>,
        after: Box<ImpactView>,
        changes: Vec<ImpactAspect>,
    },
}
impl IntentImpact {
    fn changes(&self) -> &[ImpactAspect] {
        match self {
            Self::UndecidedSpelling {} => &[],
            Self::Lexeme { changes, .. } | Self::Meaning { changes, .. } => changes,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LexemeIntentView {
    pub form: LexemeForm,
    /// Other typed identities, never aliases or a merged lexical identity.
    pub homophones: Vec<FiniteLexemeId>,
    pub homographs: Vec<FiniteLexemeId>,
}

fn all_lexemes() -> impl Iterator<Item = Lexeme> {
    Noun::ALL
        .into_iter()
        .map(Lexeme::Noun)
        .chain(Predicate::ALL.into_iter().map(Lexeme::Predicate))
}

fn lexeme_intent_view(
    project: &telysta_core::finite::FiniteProject,
    lexeme: Lexeme,
) -> LexemeIntentView {
    let language = project.bootstrap_language();
    let form: LexemeForm = language.lexeme_analysis(lexeme).into();
    let mut homophones = vec![];
    let mut homographs = vec![];
    for other in all_lexemes().filter(|other| *other != lexeme) {
        let other_form: LexemeForm = language.lexeme_analysis(other).into();
        if other_form.phonemic == form.phonemic {
            homophones.push(project.lexeme_id(other));
        }
        if other_form.spelling == form.spelling {
            homographs.push(project.lexeme_id(other));
        }
    }
    LexemeIntentView {
        form,
        homophones,
        homographs,
    }
}

fn invalid(error: impl ToString) -> FiniteApplicationError {
    FiniteApplicationError::new("invalid_change_preview", error.to_string())
}

pub(super) fn validate_request(request: &FiniteRequest) -> Result<(), FiniteApplicationError> {
    request.validate().map_err(invalid)?;
    if request.command_schema == telysta_core::finite::COMMAND_SCHEMA_V6 {
        return Err(super::unsupported_reference());
    }
    match &request.command {
        FiniteCommand::Language {
            action: LanguageAction::AppendSoundChanges { .. } | LanguageAction::SetSpelling { .. },
            sample_changes,
        } if sample_changes.is_empty() => Ok(()),
        _ => Err(invalid(
            "impact preview requires sound changes or spelling with no workspace edits",
        )),
    }
}

fn reading(language: &PreviewLanguage, surface: &str) -> AnalysisReport {
    match language.analyze(surface) {
        Ok(sentence) => AnalysisReport::Ok {
            sentence: sentence.into(),
        },
        Err(gap) => AnalysisReport::Gap {
            code: gap_code(&gap),
            message: gap.to_string(),
        },
    }
}

fn view(
    project: &telysta_core::finite::FiniteProject,
    meaning: &Meaning,
) -> Result<ImpactView, FiniteApplicationError> {
    let sentence = project
        .bootstrap_language()
        .realize(meaning)
        .map_err(invalid)?;
    Ok(ImpactView {
        history_head: project.head().clone(),
        state_semantic_hash: project.state_hash().clone(),
        reading: reading(project.bootstrap_language(), &sentence.surface()),
        sentence: sentence.into(),
    })
}

fn sample_view(
    sample: &SampleRecord,
    evaluation: SampleEvaluation,
    language: &PreviewLanguage,
) -> Result<SampleView, FiniteApplicationError> {
    let sentence = sentence_display(&sample.input, language, &evaluation)?;
    Ok(SampleView {
        reading: sentence.as_ref().map(|s| reading(language, &s.surface)),
        sentence,
        evaluation,
    })
}

// Compare observable structure and independently recovered meaning, not the
// utterance's revision fingerprint or trace: a no-hit rule changes provenance
// but must not falsely claim every sample's spelling/pronunciation changed.
fn analysis_key(view: &SampleView) -> serde_json::Value {
    let evaluation = match &view.evaluation {
        SampleEvaluation::Gap { code } => serde_json::json!({"gap":code}),
        SampleEvaluation::Accepted { .. } => serde_json::json!({"accepted":true}),
    };
    serde_json::json!({"evaluation":evaluation,"reading":reading_key(view.reading.as_ref())})
}

fn reading_key(reading: Option<&AnalysisReport>) -> serde_json::Value {
    match reading {
        Some(AnalysisReport::Ok { sentence }) => {
            serde_json::json!({"meaning":sentence.analysis.meaning()})
        }
        Some(AnalysisReport::Gap { code, .. }) => serde_json::json!({"gap":code}),
        None => serde_json::Value::Null,
    }
}

fn sentence_changes(a: &SentenceReport, b: &SentenceReport) -> Vec<ImpactAspect> {
    let mut changes = vec![];
    if a.surface != b.surface {
        changes.push(ImpactAspect::Spelling);
    }
    if a.phonemic != b.phonemic {
        changes.push(ImpactAspect::Pronunciation);
    }
    if (&a.segmentation, &a.gloss) != (&b.segmentation, &b.gloss) {
        changes.push(ImpactAspect::Segmentation);
    }
    if a.analysis.meaning() != b.analysis.meaning() {
        changes.push(ImpactAspect::Meaning);
    }
    changes
}

fn sample_changes(before: &SampleView, after: &SampleView) -> Vec<ImpactAspect> {
    // Losing a reading does not delete or respell its preserved source text.
    let mut changes = match (&before.sentence, &after.sentence) {
        (Some(a), Some(b)) => sentence_changes(a, b),
        _ => vec![],
    };
    if analysis_key(before) != analysis_key(after) {
        changes.push(ImpactAspect::Analysis);
    }
    changes
}

fn canon_impact(
    project: &telysta_core::finite::FiniteProject,
    candidate: &telysta_core::finite::FiniteProject,
    samples: &[SampleImpact],
) -> Result<Option<CanonImpact>, FiniteApplicationError> {
    let Some(journal) = project.canon() else {
        return Ok(None);
    };
    let confirmations = journal
        .active()
        .into_iter()
        .map(|confirmation| {
            let sample = samples
                .iter()
                .find(|s| s.sample == confirmation.source)
                .ok_or_else(|| invalid("active canon source missing from snapshot"))?;
            let intent = match &confirmation.binding {
                CanonBinding::NamedReferent { .. } | CanonBinding::ReferenceMeaning { .. } => {
                    return Err(super::unsupported_reference())
                }
                CanonBinding::Sense { .. } | CanonBinding::LexicalMeaning { .. } => {
                    return Err(invalid("requires lexical impact protocol"))
                }
                CanonBinding::UndecidedSpelling {} => IntentImpact::UndecidedSpelling {},
                CanonBinding::Lexeme { id } => {
                    let before = lexeme_intent_view(project, id.lexeme());
                    let after = lexeme_intent_view(candidate, id.lexeme());
                    let mut changes = vec![];
                    if before.form.spelling != after.form.spelling {
                        changes.push(ImpactAspect::Spelling);
                    }
                    if before.form.phonemic != after.form.phonemic {
                        changes.push(ImpactAspect::Pronunciation);
                    }
                    if before.homophones != after.homophones
                        || before.homographs != after.homographs
                    {
                        changes.push(ImpactAspect::Analysis);
                    }
                    IntentImpact::Lexeme {
                        id: id.clone(),
                        gloss: id.lexeme().gloss(),
                        before: Box::new(before),
                        after: Box::new(after),
                        changes,
                    }
                }
                CanonBinding::Meaning { meaning } => {
                    let before = view(project, meaning)?;
                    let after = view(candidate, meaning)?;
                    let mut changes = sentence_changes(&before.sentence, &after.sentence);
                    if reading_key(Some(&before.reading)) != reading_key(Some(&after.reading)) {
                        changes.push(ImpactAspect::Analysis);
                    }
                    IntentImpact::Meaning {
                        meaning: meaning.clone(),
                        before: Box::new(before),
                        after: Box::new(after),
                        changes,
                    }
                }
            };
            Ok(ConfirmationImpact {
                confirmation: confirmation.clone(),
                source_before: sample_view(
                    &sample.sample,
                    sample.before.evaluation.clone(),
                    project.bootstrap_language(),
                )?,
                source_after: sample_view(
                    &sample.sample,
                    sample.after.evaluation.clone(),
                    candidate.bootstrap_language(),
                )?,
                source_changes: sample.changes.clone(),
                intent,
            })
        })
        .collect::<Result<Vec<_>, FiniteApplicationError>>()?;
    Ok(Some(CanonImpact {
        changed_confirmations: confirmations
            .iter()
            .filter(|c| !c.source_changes.is_empty() || !c.intent.changes().is_empty())
            .count(),
        unresolved_confirmations: confirmations
            .iter()
            .filter(|c| matches!(c.intent, IntentImpact::UndecidedSpelling {}))
            .count(),
        confirmations,
    }))
}

pub(super) fn build(
    loaded: &LoadedFiniteProject,
    request: FiniteRequest,
    meaning: Meaning,
) -> Result<ChangeImpact, FiniteApplicationError> {
    validate_request(&request)?;
    if request.expected_authority.as_ref() != Some(&loaded.authority) {
        return Err(FiniteApplicationError::new(
            "stale_project",
            "本地档案已更新，请重新打开后预览影响。",
        ));
    }
    let project = &loaded.project;
    let transaction = FiniteTransaction::apply(project, request.clone()).map_err(invalid)?;
    if transaction.is_replay() {
        return Err(invalid(
            "request was already committed; reopen the saved project",
        ));
    }
    let candidate = transaction.project();
    let before = project.current_samples().map_err(invalid)?;
    let after = candidate.current_samples().map_err(invalid)?;
    // The closed action whitelist guarantees exact sample preservation.
    let samples = project
        .samples()
        .iter()
        .zip(before)
        .zip(after)
        .map(|((sample, a), b)| {
            let before = sample_view(sample, a.evaluation, project.bootstrap_language())?;
            let after = sample_view(sample, b.evaluation, candidate.bootstrap_language())?;
            Ok(SampleImpact {
                changes: sample_changes(&before, &after),
                sample: sample.clone(),
                before,
                after,
            })
        })
        .collect::<Result<Vec<_>, FiniteApplicationError>>()?;
    let lexemes = all_lexemes()
        .map(|lexeme| {
            let before: LexemeForm = project.bootstrap_language().lexeme_analysis(lexeme).into();
            let after: LexemeForm = candidate
                .bootstrap_language()
                .lexeme_analysis(lexeme)
                .into();
            let mut changes = vec![];
            if before.spelling != after.spelling {
                changes.push(ImpactAspect::Spelling);
            }
            if before.phonemic != after.phonemic {
                changes.push(ImpactAspect::Pronunciation);
            }
            LexemeImpact {
                id: project.lexeme_id(lexeme),
                gloss: lexeme.gloss(),
                before,
                after,
                changes,
            }
        })
        .collect::<Vec<_>>();
    let canon = canon_impact(project, candidate, &samples)?;
    let mut report = ChangeImpact {
        schema_version: if canon.is_some() {
            "telysta-change-impact.v2"
        } else {
            "telysta-change-impact.v1"
        },
        project_id: project.project_id().clone(),
        language_id: project.language_id().clone(),
        authority_hash: loaded.authority.clone(),
        active_branch: project.active_branch(),
        request_hash: request.request_hash().map_err(invalid)?,
        proposed_request: request,
        meaning: meaning.clone(),
        before: view(project, &meaning)?,
        after: view(candidate, &meaning)?,
        changed_samples: samples.iter().filter(|s| !s.changes.is_empty()).count(),
        changed_lexemes: lexemes.iter().filter(|s| !s.changes.is_empty()).count(),
        samples,
        lexemes,
        canon,
        manual_markdown: String::new(),
    };
    report.manual_markdown = manual(&report);
    Ok(report)
}

fn sample_text(view: &SampleView) -> String {
    match &view.sentence {
        Some(sentence) => format!(
            "{}\n/{}/\n{}\n{}",
            sentence.surface, sentence.phonemic, sentence.segmentation, sentence.gloss
        ),
        None => format!("无法分析：{:?}", view.evaluation),
    }
}

fn manual(report: &ChangeImpact) -> String {
    let scope = if report.canon.is_some() {
        "尚未提交的只读候选；比较已保存样例与活跃确认。来源原文和关联表达分别检查；关联不赋予原文读音或语义等价性。"
    } else {
        "尚未提交的只读候选；仅检查已保存样例，尚不提供作者 canon 保护。"
    };
    let mut out = format!("# 修改影响预览\n\n{scope}\n\n项目：`{}`\n\n语言：`{}`\n\n分支：`{}`\n\n来源 authority：`{}`\n\n请求 hash：`{}`\n\n{} / {} 条样例、{} / {} 个词项的拼写、读音或分析发生变化；未变化不表示未知材料已获支持。\n\n", report.project_id, report.language_id.as_str(), report.active_branch.as_str(), report.authority_hash, report.request_hash, report.changed_samples, report.samples.len(), report.changed_lexemes, report.lexemes.len());
    for (label, view) in [("修改前", &report.before), ("候选结果", &report.after)] {
        out.push_str(&format!(
            "## {label}\n\n候选/来源 head：`{}`\n\n",
            view.history_head
        ));
        out.push_str(&readable_sentence(&view.sentence));
        out.push_str(&code_block(
            &serde_json::to_string_pretty(&view.reading).expect("reading projection"),
            "json",
        ));
    }
    out.push_str("\n## 已保存样例\n\n来源原文与原分析保留。意义生成与独立表面分析分别列出。\n\n");
    for sample in &report.samples {
        out.push_str(&code_block(
            &format!(
                "样例 {}\n来源 {}\n原始输入 {:?}\n备注 {}\n变化 {:?}\n\n修改前\n{}\n\n候选\n{}",
                sample.sample.id,
                sample.sample.source_head,
                sample.sample.input,
                sample.sample.annotation,
                sample.changes,
                sample_text(&sample.before),
                sample_text(&sample.after)
            ),
            "text",
        ));
    }
    if let Some(canon) = &report.canon {
        out.push_str(&format!("\n## 活跃作者确认的影响\n\n{} / {} 条确认的来源分析或关联表达改变；{}条含义未定。撤销记录仍留在正式项目日志中，不列作活跃确认。\n\n", canon.changed_confirmations, canon.confirmations.len(), canon.unresolved_confirmations));
        for item in &canon.confirmations {
            let linked = match &item.intent {
                IntentImpact::UndecidedSpelling {} => "仅保留原拼写；含义与读音未定，没有推测关联表达。".into(),
                IntentImpact::Lexeme { gloss, before, after, changes, .. } => format!(
                    "关联词根 {gloss}（不是原文读音）\n{} /{}/ → {} /{}/\n变化 {changes:?}\n同音伙伴 {} → {}；同形伙伴 {} → {}",
                    before.form.spelling, before.form.phonemic, after.form.spelling, after.form.phonemic,
                    before.homophones.len(), after.homophones.len(), before.homographs.len(), after.homographs.len()),
                IntentImpact::Meaning { before, after, changes, .. } => format!(
                    "关联意义的表达（不是原文的释读证明）\n修改前\n{}\n候选\n{}\n变化 {changes:?}\n独立分析 {:?} → {:?}",
                    readable_sentence(&before.sentence), readable_sentence(&after.sentence),
                    before.reading, after.reading),
            };
            out.push_str(&code_block(&format!("确认 {}\n原始输入 {:?}\n作者原因 {}\n来源分析变化 {:?}\n来源修改前\n{}\n来源候选\n{}\n\n{linked}",
                item.confirmation.id.as_str(), item.confirmation.source.input, item.confirmation.at.reason,
                item.source_changes, sample_text(&item.source_before), sample_text(&item.source_after)), "text"));
        }
    }
    out.push_str("\n## 词项拼写与读音\n\n");
    for lexeme in &report.lexemes {
        out.push_str(&format!(
            "- {}：{} /{}/ → {} /{}/\n",
            lexeme.gloss,
            lexeme.before.spelling,
            lexeme.before.phonemic,
            lexeme.after.spelling,
            lexeme.after.phonemic
        ));
    }
    out.push_str("\n## 完整候选请求与分析证据\n\n由现有事务计算；提交仍须使用原请求并通过当前 authority/head/branch 检查。\n\n");
    // Export exactly the same evidence, excluding only this Markdown field.
    let mut evidence = serde_json::to_value(report).expect("impact projection");
    evidence
        .as_object_mut()
        .expect("report object")
        .remove("manualMarkdown");
    out.push_str(&code_block(
        &serde_json::to_string_pretty(&evidence).expect("impact evidence"),
        "json",
    ));
    out
}
