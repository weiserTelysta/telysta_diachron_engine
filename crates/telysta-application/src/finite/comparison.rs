//! Read projections of one validated saved graph. No branch selection, writer,
//! grammar implementation, inferred historical dates or string-based cognates.
use super::{code_block, readable_sentence, FiniteApplicationError};
use crate::preview::{gap_code, AnalysisReport, SentenceReport};
use serde::Serialize;
use telysta_core::{
    execution_identity::ProjectId,
    finite::{
        BranchId, FiniteAuthorityHash, FiniteLexemeId, FiniteProject, FiniteStateSemanticHash,
        HistoryHead, LanguageId, Revision,
    },
    preview::{
        history::{SoundRule, SpellingMode},
        Lexeme, Meaning, Noun, Predicate, WordAnalysis,
    },
};
use telysta_storage::finite::LoadedFiniteProject;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BranchComparison {
    pub schema_version: &'static str,
    pub project_id: ProjectId,
    pub language_id: LanguageId,
    pub authority_hash: FiniteAuthorityHash,
    pub profile: &'static str,
    pub meaning: Meaning,
    pub current_branch: BranchId,
    pub other_branch: BranchId,
    pub ancestor: ComparisonView,
    pub current: ComparisonView,
    pub other: ComparisonView,
    pub shared_rule_count: usize,
    pub lexemes: Vec<LexemeComparison>,
    pub manual_markdown: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComparisonView {
    pub label: String,
    pub history_head: HistoryHead,
    pub state_semantic_hash: FiniteStateSemanticHash,
    pub spelling_mode: SpellingMode,
    pub sentence: SentenceReport,
    /// Independent analysis of the actual generated surface. Generation alone
    /// is not evidence that this reading is uniquely recoverable from spelling.
    pub reading: AnalysisReport,
    pub rules: Vec<SoundRule>,
    /// Only real parent-chain revisions strictly after the LCA, oldest first.
    pub revisions_after_ancestor: Vec<Revision>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LexemeComparison {
    pub id: FiniteLexemeId,
    pub gloss: &'static str,
    pub ancestor: LexemeForm,
    pub current: LexemeForm,
    pub other: LexemeForm,
}

/// Presentation is computed by Rust from the accompanying typed bare root.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LexemeForm {
    pub spelling: String,
    pub phonemic: String,
    pub analysis: WordAnalysis,
}
impl From<WordAnalysis> for LexemeForm {
    fn from(analysis: WordAnalysis) -> Self {
        Self {
            spelling: analysis.surface(),
            phonemic: analysis.segments().iter().map(|s| s.symbol()).collect(),
            analysis,
        }
    }
}

fn invalid(error: impl ToString) -> FiniteApplicationError {
    FiniteApplicationError::new("invalid_comparison", error.to_string())
}

fn view(
    project: &FiniteProject,
    label: &str,
    head: &HistoryHead,
    ancestor: &HistoryHead,
    path: &[HistoryHead],
    meaning: &Meaning,
) -> Result<ComparisonView, FiniteApplicationError> {
    let language = project
        .bootstrap_language_at(head)
        .ok_or_else(|| invalid("unknown view head"))?;
    let revision = project
        .revisions()
        .iter()
        .find(|r| &r.head == head)
        .ok_or_else(|| invalid("missing view revision"))?;
    let sentence = language.realize(meaning).map_err(invalid)?;
    let reading = match language.analyze(&sentence.surface()) {
        Ok(parsed) => AnalysisReport::Ok {
            sentence: parsed.into(),
        },
        Err(gap) => AnalysisReport::Gap {
            code: gap_code(&gap),
            message: gap.to_string(),
        },
    };
    let end = if head == ancestor {
        0
    } else {
        path.iter()
            .position(|h| h == ancestor)
            .ok_or_else(|| invalid("ancestor missing from view path"))?
    };
    let suffix = path[..end]
        .iter()
        .rev()
        .map(|h| {
            project
                .revisions()
                .iter()
                .find(|r| &r.head == h)
                .cloned()
                .ok_or_else(|| invalid("missing path revision"))
        })
        .collect::<Result<_, _>>()?;
    Ok(ComparisonView {
        label: label.into(),
        history_head: head.clone(),
        state_semantic_hash: revision.result_state.clone(),
        spelling_mode: language.spelling_mode(),
        sentence: sentence.into(),
        reading,
        rules: language.rules().to_vec(),
        revisions_after_ancestor: suffix,
    })
}

pub(super) fn build(
    loaded: &LoadedFiniteProject,
    other_id: &BranchId,
    meaning: Meaning,
) -> Result<BranchComparison, FiniteApplicationError> {
    let project = &loaded.project;
    let branches = project.branches();
    let current_id = project.active_branch();
    let current = branches
        .iter()
        .find(|b| b.id() == &current_id)
        .ok_or_else(|| invalid("missing current branch"))?;
    let other = branches
        .iter()
        .find(|b| b.id() == other_id)
        .ok_or_else(|| invalid("unknown comparison branch"))?;
    let ancestor_head = project
        .common_ancestor(&current_id, other_id)
        .map_err(invalid)?;
    let ancestor_language = project
        .bootstrap_language_at(&ancestor_head)
        .ok_or_else(|| invalid("missing ancestor"))?;
    let current_language = project
        .bootstrap_language_at(current.head())
        .ok_or_else(|| invalid("missing current language"))?;
    let other_language = project
        .bootstrap_language_at(other.head())
        .ok_or_else(|| invalid("missing other language"))?;
    let lexemes = Noun::ALL
        .into_iter()
        .map(Lexeme::Noun)
        .chain(Predicate::ALL.into_iter().map(Lexeme::Predicate))
        .map(|id| LexemeComparison {
            id: project.lexeme_id(id),
            gloss: id.gloss(),
            ancestor: ancestor_language.lexeme_analysis(id).into(),
            current: current_language.lexeme_analysis(id).into(),
            other: other_language.lexeme_analysis(id).into(),
        })
        .collect();
    let mut report = BranchComparison {
        schema_version: "telysta-branch-comparison.v1",
        project_id: project.project_id().clone(),
        language_id: project.language_id().clone(),
        authority_hash: loaded.authority.clone(),
        profile: project.bootstrap_language().profile().as_str(),
        ancestor: view(
            project,
            "最近共同祖先",
            &ancestor_head,
            &ancestor_head,
            &[],
            &meaning,
        )?,
        current: view(
            project,
            current.label(),
            current.head(),
            &ancestor_head,
            &project.branch_path(&current_id).map_err(invalid)?,
            &meaning,
        )?,
        other: view(
            project,
            other.label(),
            other.head(),
            &ancestor_head,
            &project.branch_path(other_id).map_err(invalid)?,
            &meaning,
        )?,
        shared_rule_count: ancestor_language.rules().len(),
        lexemes,
        current_branch: current_id,
        other_branch: other_id.clone(),
        meaning,
        manual_markdown: String::new(),
    };
    report.manual_markdown = manual(&report);
    Ok(report)
}

fn word_text(word: &LexemeForm) -> String {
    format!("{} /{}/", word.spelling, word.phonemic)
}
fn manual(report: &BranchComparison) -> String {
    let mut out = format!("# 已保存语言的三方对照\n\n只读证据；未切换分支或修改语言。当前范围是作者指定规则链，不是社群演化或真实年代预测。\n\n项目：`{}`\n\n语言：`{}`\n\nprofile：`{}`\n\n快照authority：`{}`\n\n共同规则前缀：{} 条（实际LCA，不按seed或创建序号猜测）。\n\n## 同一意义请求\n\n", report.project_id, report.language_id.as_str(), report.profile, report.authority_hash, report.shared_rule_count);
    out.push_str(&code_block(
        &serde_json::to_string_pretty(&report.meaning).expect("Meaning projection"),
        "json",
    ));
    out.push_str(&format!(
        "当前分支ID：`{}`\n\n比较分支ID：`{}`\n\n",
        report.current_branch.as_str(),
        report.other_branch.as_str()
    ));
    for (role, view) in [
        ("最近共同祖先", &report.ancestor),
        ("当前分支", &report.current),
        ("比较分支", &report.other),
    ] {
        out.push_str(&format!("## {role}\n\n"));
        out.push_str(&code_block(
            &format!(
                "名称：{}\nhead：{}\nstate：{}\n拼写策略：{:?}",
                view.label, view.history_head, view.state_semantic_hash, view.spelling_mode
            ),
            "text",
        ));
        out.push_str("### 完整有序音变规则\n\n");
        out.push_str(&code_block(
            &serde_json::to_string_pretty(&view.rules).expect("rule projection"),
            "json",
        ));
        out.push_str(&readable_sentence(&view.sentence));
        out.push_str("### 生成句的完整词形与音变证据\n\n");
        out.push_str(&code_block(
            &serde_json::to_string_pretty(&view.sentence.analysis).expect("sentence projection"),
            "json",
        ));
        out.push_str(
            "生成保留输入意义；下面是从实际表面文本独立分析的结果，不用目标意义消歧。\n\n",
        );
        out.push_str(&code_block(
            &serde_json::to_string_pretty(&view.reading).expect("reading projection"),
            "json",
        ));
        out.push_str("### LCA之后的实际修订（路径顺序，非年代）\n\n");
        out.push_str(&code_block(
            &serde_json::to_string_pretty(&view.revisions_after_ancestor)
                .expect("revision projection"),
            "json",
        ));
    }
    out.push_str("## 同源词项的词根形式\n\n按LanguageId/profile/Lexeme身份对应，不根据同形合并。表中是词根；带语法贡献的完整词形、真实词界和规则trace见上方句子分析。顺序为祖先 → 当前支 → 比较支。\n\n");
    for row in &report.lexemes {
        out.push_str(&format!(
            "- {}：{} → {} → {}\n",
            row.gloss,
            word_text(&row.ancestor),
            word_text(&row.current),
            word_text(&row.other)
        ));
    }
    out.push_str("\n## 完整词项及逐规则音段证据\n\n");
    out.push_str(&code_block(
        &serde_json::to_string_pretty(&report.lexemes).expect("lexical projection"),
        "json",
    ));
    out
}
