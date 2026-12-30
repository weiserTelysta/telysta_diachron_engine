//! Application service layer orchestrating project sessions, drafts, commits,
//! dual-scope undo, publishing, standalone backups, and pure zero-IO sound-change previews.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use telysta_core::choices::{
    check_canon_constraints, evaluate_entry_in_stage, AuthorChoices, CanonCheckOutcome,
    CanonConstraint, FormValue,
};
use telysta_core::diagnostic::{Diagnostic, DiagnosticCode};
use telysta_core::entity::{
    BlockKind, Document, DocumentBlock, Lexeme, Occurrence, ProjectSummary, PublishedEdition,
    Referent, ReferentKind, Sense, WorkingDraft,
};
use telysta_core::history::{FormationAnchor, HistoricalStage};
use telysta_core::id::{
    BlockId, ConstraintId, DocumentId, EditionId, EventId, LectId, LexemeId, OccurrenceId,
    OperationId, ReferentId, RevisionId, RuleId, SenseId, StageId,
};
use telysta_core::sound_change::{SoundChangeRule, StepResult};
use telysta_core::variant::VariantRuleSet;
pub use telysta_storage::{CommitReceipt, CommitRequest, Mutation, ProjectSnapshot, ProjectStore};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineInfo {
    pub version: String,
    pub storage_format: u32,
    pub bundled_manifest_count: usize,
}

pub fn engine_info() -> EngineInfo {
    EngineInfo {
        version: telysta_core::ENGINE_VERSION.to_owned(),
        storage_format: telysta_storage::SUPPORTED_SCHEMA_VERSION,
        bundled_manifest_count: telysta_data::bundled_manifests().len(),
    }
}

/// Pure, zero-IO sound-change preview across arbitrary tokenized test words.
/// NEVER writes to disk or mutates project state.
pub fn preview_sound_change_rule(
    rule_source: &str,
    vowels: &[String],
    sample_inputs: &[Vec<String>],
) -> Result<Vec<StepResult>, Diagnostic> {
    let vowel_set: BTreeSet<String> = vowels
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let rule = SoundChangeRule::parse_minimal(
        RuleId::new("rul_preview")
            .map_err(|d| Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", d))?,
        EventId::new("evt_preview")
            .map_err(|d| Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", d))?,
        rule_source,
        &vowel_set,
    )?;
    Ok(sample_inputs.iter().map(|w| rule.apply(w)).collect())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApaEntryComparison {
    pub case_id: String,
    pub anchor_kind: String,
    pub spelling: String,
    pub underlying_ipa: Vec<String>,
    pub formal_a_ipa: Vec<String>,
    pub temp_b_ipa: Vec<String>,
    pub changed_indices_a: Vec<usize>,
    pub differs_between_a_and_b: bool,
    pub step_a: Option<StepResult>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApaSandboxReport {
    pub rule_source: String,
    pub vowels: Vec<String>,
    pub pause_in_temp_b: bool,
    pub entries: Vec<ApaEntryComparison>,
    pub city_canon_checks: Vec<CanonCheckOutcome>,
    pub counterexamples: Vec<StepResult>,
}

/// Pure zero-IO evaluation of the `Apa` historical contract comparing Formal A vs Temp B
/// along with independent counterexamples (`/upu/`, `/pa/`, `/ap/`) and city Canon checks.
pub fn evaluate_apa_sandbox(
    rule_source: &str,
    vowels: &[String],
    pause_in_temp_b: bool,
    extra_pron_canon: bool,
) -> Result<ApaSandboxReport, Diagnostic> {
    let vowel_set: BTreeSet<String> = vowels
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let lect_id = LectId::new("lct_apa_main").unwrap();
    let stage_id = StageId::new("stg_modern").unwrap();
    let evt_r = EventId::new("R_intervocalic_voicing").unwrap();
    let rule_id = RuleId::new("rul_apa_main").unwrap();

    let rule = SoundChangeRule::parse_minimal(rule_id, evt_r.clone(), rule_source, &vowel_set)?;
    let mut stage = HistoricalStage::new(stage_id, lect_id, "Modern");
    stage.push_event(evt_r.clone());

    let formal_a = VariantRuleSet {
        rules: vec![rule.clone()],
        paused_events: BTreeSet::new(),
    };
    let mut paused = BTreeSet::new();
    if pause_in_temp_b {
        paused.insert(evt_r.clone());
    }
    let temp_b = VariantRuleSet {
        rules: vec![rule.clone()],
        paused_events: paused,
    };

    let choices = AuthorChoices::default();
    let apa_ipa = vec!["a".into(), "p".into(), "a".into()];

    let lex_ancient = LexemeId::new("lex_apa_ancient").unwrap();
    let ancient_a = evaluate_entry_in_stage(
        &lex_ancient,
        "apa",
        Some(&apa_ipa),
        &FormationAnchor::Before(evt_r.clone()),
        &stage,
        &formal_a,
        &choices,
    )?;
    let ancient_b = evaluate_entry_in_stage(
        &lex_ancient,
        "apa",
        Some(&apa_ipa),
        &FormationAnchor::Before(evt_r.clone()),
        &stage,
        &temp_b,
        &choices,
    )?;

    let lex_person = LexemeId::new("lex_apa_person").unwrap();
    let person_a = evaluate_entry_in_stage(
        &lex_person,
        "Apa",
        Some(&apa_ipa),
        &FormationAnchor::After(evt_r.clone()),
        &stage,
        &formal_a,
        &choices,
    )?;
    let person_b = evaluate_entry_in_stage(
        &lex_person,
        "Apa",
        Some(&apa_ipa),
        &FormationAnchor::After(evt_r),
        &stage,
        &temp_b,
        &choices,
    )?;

    let ancient_a_ipa = ancient_a
        .predicted_pronunciation
        .clone()
        .unwrap_or_default();
    let ancient_b_ipa = ancient_b
        .predicted_pronunciation
        .clone()
        .unwrap_or_default();
    let person_a_ipa = person_a.predicted_pronunciation.clone().unwrap_or_default();
    let person_b_ipa = person_b.predicted_pronunciation.clone().unwrap_or_default();

    let mut constraints = vec![CanonConstraint {
        id: ConstraintId::new("cst_city_spelling").unwrap(),
        target_label: "Apa".into(),
        expected: FormValue::Spelling("Apa".into()),
    }];
    if extra_pron_canon {
        constraints.push(CanonConstraint {
            id: ConstraintId::new("cst_city_pronunciation").unwrap(),
            target_label: "Apa".into(),
            expected: FormValue::Pronunciation(apa_ipa.clone()),
        });
    }
    let city_canon_checks =
        check_canon_constraints(&constraints, Some("Apa"), Some(&ancient_a_ipa));

    let counter_inputs: Vec<Vec<String>> = vec![
        vec!["u".into(), "p".into(), "u".into()],
        vec!["p".into(), "a".into()],
        vec!["a".into(), "p".into()],
    ];
    let counterexamples = counter_inputs.iter().map(|w| rule.apply(w)).collect();

    Ok(ApaSandboxReport {
        rule_source: rule_source.trim().to_string(),
        vowels: vowel_set.into_iter().collect(),
        pause_in_temp_b,
        entries: vec![
            ApaEntryComparison {
                case_id: "apa_ancient_word".into(),
                anchor_kind: "before_rule".into(),
                spelling: ancient_a.spelling,
                underlying_ipa: apa_ipa.clone(),
                differs_between_a_and_b: ancient_a_ipa != ancient_b_ipa,
                formal_a_ipa: ancient_a_ipa,
                temp_b_ipa: ancient_b_ipa,
                changed_indices_a: ancient_a.changed_indices_summary,
                step_a: ancient_a.steps.into_iter().next(),
            },
            ApaEntryComparison {
                case_id: "apa_late_borrowing_person".into(),
                anchor_kind: "after_rule".into(),
                spelling: person_a.spelling,
                underlying_ipa: apa_ipa,
                differs_between_a_and_b: person_a_ipa != person_b_ipa,
                formal_a_ipa: person_a_ipa,
                temp_b_ipa: person_b_ipa,
                changed_indices_a: person_a.changed_indices_summary,
                step_a: person_a.steps.into_iter().next(),
            },
        ],
        city_canon_checks,
        counterexamples,
    })
}

#[derive(Default)]
pub struct AppSession {
    active: Option<ProjectStore>,
}

impl AppSession {
    pub fn create_project(
        &mut self,
        path: impl AsRef<Path>,
        name: impl Into<String>,
        default_lang: impl Into<String>,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        self.close_project()?;
        let store = ProjectStore::create(path, name, default_lang)?;
        let snap = store.snapshot()?;
        self.active = Some(store);
        Ok(snap)
    }

    /// Create a fresh `.telysta` project pre-seeded with the localized `Apa` bilingual demo
    /// (story paragraph, gazetteer row, undecided city `Apa`, ancient word `apa`, late borrowing `Apa`,
    /// bilingual senses, and initial rule working draft).
    pub fn seed_apa_demo(
        &mut self,
        path: impl AsRef<Path>,
        ui_locale: &str,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        self.close_project()?;
        let path_ref = path.as_ref();
        if path_ref.exists() {
            std::fs::remove_file(path_ref)
                .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))?;
        }

        let is_en = ui_locale.starts_with("en");
        let default_lang = if is_en { "en" } else { "zh-CN" };
        let project_name = if is_en {
            "Apa Chronicle (Demo)"
        } else {
            "阿帕编年（Apa 示例）"
        };

        let mut store = ProjectStore::create(path_ref, project_name, default_lang)?;
        let rev0 = store.current_revision()?;

        let doc_id = DocumentId::generate();
        let blk_story = BlockId::generate();
        let blk_gaz = BlockId::generate();
        let ref_city = ReferentId::generate();
        let ref_person = ReferentId::generate();
        let lex_ancient = LexemeId::generate();
        let lex_person = LexemeId::generate();

        let mut doc_titles = BTreeMap::new();
        doc_titles.insert("zh-CN".into(), "第一卷 · 阿帕渡口".into());
        doc_titles.insert("en".into(), "Volume I · The Ford of Apa".into());

        let story_text = if is_en {
            "Setting out from Apa, Apa met the gatekeeper. On the stele, apa meant 'ford' (a\u{0301} / t\u{0361}ʃ)."
        } else {
            "从 Apa 出发，Apa 遇见了守门人。石碑上的 apa 意为渡口（a\u{0301} / t\u{0361}ʃ）。"
        };
        let gaz_text = if is_en {
            "Apa — River crossing citadel (spelling fixed on map; etymology & pronunciation pending)"
        } else {
            "Apa — 河口要塞城名（地图拼写已定，词源与读音待考）"
        };

        let mut city_labels = BTreeMap::new();
        city_labels.insert("zh-CN".into(), "阿帕城（地名）".into());
        city_labels.insert("en".into(), "City of Apa (Place)".into());

        let mut person_labels = BTreeMap::new();
        person_labels.insert("zh-CN".into(), "阿帕（旅人）".into());
        person_labels.insert("en".into(), "Apa (Traveler)".into());

        let mut gloss_ford = BTreeMap::new();
        gloss_ford.insert("zh-CN".into(), "渡口".into());
        gloss_ford.insert("en".into(), "ford, river crossing".into());

        let mut gloss_name = BTreeMap::new();
        gloss_name.insert("zh-CN".into(), "（晚借人名）阿帕".into());
        gloss_name.insert("en".into(), "(late-borrowed name) Apa".into());

        store.commit_operation(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: rev0,
            summary: "seed bilingual Apa demo".into(),
            mutations: vec![
                Mutation::UpsertDocument(Document {
                    id: doc_id.clone(),
                    titles: doc_titles,
                    default_lang: default_lang.into(),
                }),
                Mutation::UpsertBlock(DocumentBlock {
                    id: blk_story.clone(),
                    document_id: doc_id.clone(),
                    position: 0,
                    kind: BlockKind::Paragraph,
                    raw_text: story_text.into(),
                    lang_tag: default_lang.into(),
                }),
                Mutation::UpsertBlock(DocumentBlock {
                    id: blk_gaz.clone(),
                    document_id: doc_id,
                    position: 1,
                    kind: BlockKind::GazetteerRow,
                    raw_text: gaz_text.into(),
                    lang_tag: default_lang.into(),
                }),
                Mutation::UpsertReferent(Referent {
                    id: ref_city.clone(),
                    kind: ReferentKind::Place,
                    labels: city_labels,
                    private_note: None,
                }),
                Mutation::UpsertReferent(Referent {
                    id: ref_person.clone(),
                    kind: ReferentKind::Person,
                    labels: person_labels,
                    private_note: None,
                }),
                Mutation::UpsertLexeme(Lexeme {
                    id: lex_ancient.clone(),
                    citation_spelling: "apa".into(),
                    underlying_ipa: Some("a p a".into()),
                    pos: Some("noun".into()),
                    retired: false,
                    private_note: None,
                }),
                Mutation::UpsertSense(Sense {
                    id: SenseId::generate(),
                    lexeme_id: lex_ancient.clone(),
                    glosses: gloss_ford,
                    register: Some("archaic".into()),
                    retired: false,
                }),
                Mutation::UpsertLexeme(Lexeme {
                    id: lex_person.clone(),
                    citation_spelling: "Apa".into(),
                    underlying_ipa: Some("a p a".into()),
                    pos: Some("proper_noun".into()),
                    retired: false,
                    private_note: None,
                }),
                Mutation::UpsertSense(Sense {
                    id: SenseId::generate(),
                    lexeme_id: lex_person.clone(),
                    glosses: gloss_name,
                    register: Some("loan".into()),
                    retired: false,
                }),
                Mutation::UpsertOccurrence(Occurrence {
                    id: OccurrenceId::generate(),
                    block_id: blk_story.clone(),
                    surface: "Apa".into(),
                    spelling_confirmed: true,
                    lexeme_id: None,
                    sense_id: None,
                    referent_id: Some(ref_city.clone()),
                    needs_review: false,
                }),
                Mutation::UpsertOccurrence(Occurrence {
                    id: OccurrenceId::generate(),
                    block_id: blk_story,
                    surface: "apa".into(),
                    spelling_confirmed: true,
                    lexeme_id: Some(lex_ancient),
                    sense_id: None,
                    referent_id: None,
                    needs_review: false,
                }),
                Mutation::UpsertOccurrence(Occurrence {
                    id: OccurrenceId::generate(),
                    block_id: blk_gaz,
                    surface: "Apa".into(),
                    spelling_confirmed: true,
                    lexeme_id: None,
                    sense_id: None,
                    referent_id: Some(ref_city),
                    needs_review: false,
                }),
            ],
        })?;
        store.save_draft("rule_draft", "p -> b / V _ V")?;

        let snap = store.snapshot()?;
        self.active = Some(store);
        Ok(snap)
    }

    pub fn open_project(&mut self, path: impl AsRef<Path>) -> Result<ProjectSnapshot, Diagnostic> {
        self.close_project()?;
        let store = ProjectStore::open(path)?;
        let snap = store.snapshot()?;
        self.active = Some(store);
        Ok(snap)
    }

    pub fn snapshot(&self) -> Result<ProjectSnapshot, Diagnostic> {
        self.store()?.snapshot()
    }

    pub fn save_draft(&mut self, key: &str, content: &str) -> Result<WorkingDraft, Diagnostic> {
        self.store_mut()?.save_draft(key, content)
    }

    pub fn commit(&mut self, req: CommitRequest) -> Result<CommitReceipt, Diagnostic> {
        self.store_mut()?.commit_operation(req)
    }

    pub fn undo(&mut self) -> Result<RevisionId, Diagnostic> {
        self.store_mut()?.undo_formal()
    }

    pub fn redo(&mut self) -> Result<RevisionId, Diagnostic> {
        self.store_mut()?.redo_formal()
    }

    pub fn publish_edition(
        &mut self,
        edition_id: EditionId,
        label: impl Into<String>,
    ) -> Result<PublishedEdition, Diagnostic> {
        self.store_mut()?.publish_edition(edition_id, label)
    }

    pub fn export_backup(&self, dest: impl AsRef<Path>) -> Result<ProjectSummary, Diagnostic> {
        self.store()?.export_standalone_backup(dest)
    }

    pub fn close_project(&mut self) -> Result<(), Diagnostic> {
        if let Some(store) = self.active.take() {
            store.close()?;
        }
        Ok(())
    }

    fn store(&self) -> Result<&ProjectStore, Diagnostic> {
        self.active.as_ref().ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", "no open project")
        })
    }

    fn store_mut(&mut self) -> Result<&mut ProjectStore, Diagnostic> {
        self.active.as_mut().ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", "no open project")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use telysta_core::choices::CanonCheckStatus;

    #[test]
    fn engine_info_reports_workspace_metadata() {
        let info = engine_info();
        assert!(!info.version.is_empty());
        assert_eq!(info.storage_format, 1);
        assert_eq!(info.bundled_manifest_count, 3);
    }

    #[test]
    fn apa_sandbox_evaluates_formal_a_vs_temp_b_and_counterexamples() {
        let report =
            evaluate_apa_sandbox("p -> b / V _ V", &["a".into(), "u".into()], true, false).unwrap();
        assert_eq!(report.entries[0].formal_a_ipa, vec!["a", "b", "a"]);
        assert_eq!(report.entries[0].temp_b_ipa, vec!["a", "p", "a"]);
        assert!(report.entries[0].differs_between_a_and_b);
        assert_eq!(report.entries[1].formal_a_ipa, vec!["a", "p", "a"]);
        assert!(!report.entries[1].differs_between_a_and_b);
        assert_eq!(report.city_canon_checks.len(), 1);
        assert_eq!(report.city_canon_checks[0].status, CanonCheckStatus::Pass);
        assert_eq!(report.counterexamples[0].output, vec!["u", "b", "u"]);
        assert_eq!(report.counterexamples[1].output, vec!["p", "a"]);
        assert_eq!(report.counterexamples[2].output, vec!["a", "p"]);
    }
}
