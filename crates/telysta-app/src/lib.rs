//! Application service layer orchestrating project sessions, drafts, commits,
//! dual-scope undo, publishing, standalone backups, and pure zero-IO sound-change previews.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use telysta_core::choices::{
    check_canon_constraints, evaluate_entry_in_stage, AuthorChoices, CanonCheckOutcome,
    CanonConstraint, FormAttribute, FormValue,
};
use telysta_core::diagnostic::{Diagnostic, DiagnosticCode};
use telysta_core::entity::{
    BlockKind, Document, DocumentBlock, Lexeme, Occurrence, PersistedCanonRule,
    PersistedRuleConfig, ProjectSummary, PublishedEdition, Referent, ReferentKind, Sense,
    WatchedPassage, WorkingDraft,
};
use telysta_core::history::{FormationAnchor, HistoricalStage};
use telysta_core::id::{
    BlockId, ConstraintId, DocumentId, EditionId, EventId, LectId, LexemeId, OccurrenceId,
    OperationId, ProjectId, ReferentId, RevisionId, RuleId, SenseId, StageId, WatchId,
};
use telysta_core::phonology::{
    generate_roots, search_lexemes, LexiconSearchMode, PhonologyProfile, RootGenerationReport,
    RootGenerationRequest,
};
use telysta_core::sound_change::{SoundChangeRule, StepResult};
use telysta_core::variant::VariantRuleSet;
use telysta_data::{CoreConcept, IpaReferenceEntry, PhonologyStylePreset};
pub use telysta_storage::{
    AdoptCandidateRequest, CommitReceipt, CommitRequest, Mutation, ProjectSnapshot, ProjectStore,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceCatalog {
    pub swadesh_100: Vec<CoreConcept>,
    pub ipa_catalog: Vec<IpaReferenceEntry>,
    pub style_presets: Vec<PhonologyStylePreset>,
}

pub fn reference_catalog() -> ReferenceCatalog {
    ReferenceCatalog {
        swadesh_100: telysta_data::swadesh_100(),
        ipa_catalog: telysta_data::ipa_reference_catalog(),
        style_presets: telysta_data::phonology_style_presets(),
    }
}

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchedPassageEval {
    pub watch_id: WatchId,
    pub occurrence_id: OccurrenceId,
    pub label: String,
    pub watch_spelling: bool,
    pub watch_pronunciation: bool,
    pub watch_referent: bool,
    pub needs_review: bool,
    pub current_spelling: String,
    pub formal_a_pronunciation: Option<String>,
    pub temp_b_pronunciation: Option<String>,
    #[serde(default)]
    pub formal_a_eval_error: Option<String>,
    #[serde(default)]
    pub temp_b_eval_error: Option<String>,
    pub current_referent_id: Option<ReferentId>,
    pub spelling_changed: bool,
    pub pronunciation_changed_vs_baseline: bool,
    pub pronunciation_differs_a_vs_b: bool,
    pub referent_changed: bool,
    pub any_watched_alert: bool,
}

fn find_char_span(haystack: &str, needle: &str, nth: usize) -> (Option<u32>, Option<u32>) {
    let h: Vec<char> = haystack.chars().collect();
    let n: Vec<char> = needle.chars().collect();
    if n.is_empty() || n.len() > h.len() {
        return (None, None);
    }
    let mut seen = 0usize;
    let mut i = 0usize;
    while i + n.len() <= h.len() {
        if h[i..i + n.len()] == n[..] {
            if seen == nth {
                return (Some(i as u32), Some((i + n.len()) as u32));
            }
            seen += 1;
            i += n.len();
            continue;
        }
        i += 1;
    }
    (None, None)
}

fn eval_ipa_with_rule(
    underlying: Option<&str>,
    rule_source: Option<&str>,
    vowels: &[String],
    active: bool,
) -> Result<Option<String>, String> {
    let Some(raw) = underlying.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let tokens: Vec<String> = if raw.contains(' ') {
        raw.split_whitespace().map(str::to_string).collect()
    } else {
        raw.chars().map(|c| c.to_string()).collect()
    };
    if !active {
        return Ok(Some(tokens.join(" ")));
    }
    let Some(src) = rule_source else {
        return Ok(Some(tokens.join(" ")));
    };
    let vowel_set: BTreeSet<String> = vowels
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    match SoundChangeRule::parse_minimal(
        RuleId::new("rul_watch").unwrap(),
        EventId::new("evt_watch").unwrap(),
        src,
        &vowel_set,
    ) {
        Ok(rule) => Ok(Some(rule.apply(&tokens).output.join(" "))),
        Err(diag) => Err(diag
            .params
            .get("detail")
            .cloned()
            .unwrap_or_else(|| "rule_parse_error".into())),
    }
}

/// Evaluate all `WatchedPassage` entries strictly against their checked attributes (`A06`, `C23`).
/// Parse errors on active Formal A or Temp B rules are surfaced explicitly (NEVER silently masked as original IPA).
pub fn evaluate_watched_passages_on_snapshot(snap: &ProjectSnapshot) -> Vec<WatchedPassageEval> {
    let formal_rule = snap.stage_rules.first();
    let temp_b = snap.temp_candidate.as_ref();

    snap.watched_passages
        .iter()
        .filter_map(|w| {
            let occ = snap.occurrences.iter().find(|o| o.id == w.occurrence_id)?;
            let lex = occ
                .lexeme_id
                .as_ref()
                .and_then(|lid| snap.lexemes.iter().find(|l| &l.id == lid));
            let underlying = lex.and_then(|l| l.underlying_ipa.as_deref());

            let (formal_a_pron, formal_a_eval_error) = match eval_ipa_with_rule(
                underlying,
                formal_rule.map(|r| r.rule_source.as_str()),
                formal_rule.map(|r| r.vowels.as_slice()).unwrap_or(&[]),
                formal_rule.map(|r| r.active).unwrap_or(false),
            ) {
                Ok(val) => (val, None),
                Err(reason) => (None, Some(reason)),
            };
            let (temp_b_pron, temp_b_eval_error) = match temp_b {
                None => (None, None),
                Some(b) => {
                    match eval_ipa_with_rule(underlying, Some(&b.rule_source), &b.vowels, !b.paused)
                    {
                        Ok(val) => (val, None),
                        Err(reason) => (None, Some(reason)),
                    }
                }
            };

            let spelling_changed = w.watch_spelling && occ.surface != w.baseline_spelling;
            let pron_eval_failed = w.watch_pronunciation
                && (formal_a_eval_error.is_some() || temp_b_eval_error.is_some());
            let pronunciation_changed_vs_baseline = w.watch_pronunciation
                && formal_a_eval_error.is_none()
                && formal_a_pron != w.baseline_pronunciation;
            let pronunciation_differs_a_vs_b = w.watch_pronunciation
                && formal_a_eval_error.is_none()
                && temp_b_eval_error.is_none()
                && temp_b_pron.is_some()
                && temp_b_pron != formal_a_pron;
            let referent_changed = w.watch_referent && occ.referent_id != w.baseline_referent_id;
            let any_watched_alert = occ.needs_review
                || spelling_changed
                || pron_eval_failed
                || pronunciation_changed_vs_baseline
                || pronunciation_differs_a_vs_b
                || referent_changed;

            Some(WatchedPassageEval {
                watch_id: w.id.clone(),
                occurrence_id: w.occurrence_id.clone(),
                label: w.label.clone(),
                watch_spelling: w.watch_spelling,
                watch_pronunciation: w.watch_pronunciation,
                watch_referent: w.watch_referent,
                needs_review: occ.needs_review,
                current_spelling: occ.surface.clone(),
                formal_a_pronunciation: formal_a_pron,
                temp_b_pronunciation: temp_b_pron,
                formal_a_eval_error,
                temp_b_eval_error,
                current_referent_id: occ.referent_id.clone(),
                spelling_changed,
                pronunciation_changed_vs_baseline,
                pronunciation_differs_a_vs_b,
                referent_changed,
                any_watched_alert,
            })
        })
        .collect()
}

#[derive(Default)]
pub struct AppSession {
    active: Option<ProjectStore>,
    active_project_id: Option<ProjectId>,
    session_token: u64,
    last_draft_client_seq: BTreeMap<String, u64>,
}

impl AppSession {
    fn activate_store(&mut self, store: ProjectStore) -> Result<ProjectSnapshot, Diagnostic> {
        let mut snap = store.snapshot()?;
        self.session_token = self.session_token.saturating_add(1).max(1);
        self.active_project_id = Some(snap.project_id.clone());
        self.last_draft_client_seq.clear();
        snap.session_token = self.session_token;
        self.active = Some(store);
        Ok(snap)
    }

    pub fn create_project(
        &mut self,
        path: impl AsRef<Path>,
        name: impl Into<String>,
        default_lang: impl Into<String>,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        self.close_project()?;
        let store = ProjectStore::create(path, name, default_lang)?;
        self.activate_store(store)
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

        let occ_city_story = OccurrenceId::generate();
        let occ_person_story = OccurrenceId::generate();
        let occ_ancient_story = OccurrenceId::generate();
        let occ_city_gaz = OccurrenceId::generate();

        let (city_s, city_e) = find_char_span(story_text, "Apa", 0);
        let (person_s, person_e) = find_char_span(story_text, "Apa", 1);
        let (anc_s, anc_e) = find_char_span(story_text, "apa", 0);
        let (gaz_s, gaz_e) = find_char_span(gaz_text, "Apa", 0);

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
                    semantic_note: Some(
                        "古义指河流浅滩，后引申为要塞渡口 / Old river shoal -> fortified ford"
                            .into(),
                    ),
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
                    semantic_note: None,
                    retired: false,
                }),
                Mutation::UpsertOccurrence(Occurrence {
                    id: occ_city_story.clone(),
                    block_id: blk_story.clone(),
                    surface: "Apa".into(),
                    char_start: city_s,
                    char_end: city_e,
                    spelling_confirmed: true,
                    lexeme_id: None,
                    sense_id: None,
                    referent_id: Some(ref_city.clone()),
                    needs_review: false,
                }),
                Mutation::UpsertOccurrence(Occurrence {
                    id: occ_person_story.clone(),
                    block_id: blk_story.clone(),
                    surface: "Apa".into(),
                    char_start: person_s,
                    char_end: person_e,
                    spelling_confirmed: true,
                    lexeme_id: Some(lex_person),
                    sense_id: None,
                    referent_id: Some(ref_person.clone()),
                    needs_review: false,
                }),
                Mutation::UpsertOccurrence(Occurrence {
                    id: occ_ancient_story.clone(),
                    block_id: blk_story,
                    surface: "apa".into(),
                    char_start: anc_s,
                    char_end: anc_e,
                    spelling_confirmed: true,
                    lexeme_id: Some(lex_ancient),
                    sense_id: None,
                    referent_id: None,
                    needs_review: false,
                }),
                Mutation::UpsertOccurrence(Occurrence {
                    id: occ_city_gaz,
                    block_id: blk_gaz,
                    surface: "Apa".into(),
                    char_start: gaz_s,
                    char_end: gaz_e,
                    spelling_confirmed: true,
                    lexeme_id: None,
                    sense_id: None,
                    referent_id: Some(ref_city),
                    needs_review: false,
                }),
                Mutation::UpsertStageRule(PersistedRuleConfig {
                    id: RuleId::new("rul_primary").unwrap(),
                    label: if is_en {
                        "Intervocalic Voicing (R)".into()
                    } else {
                        "元音间清塞音浊化 (R)".into()
                    },
                    rule_source: "p -> b / V _ V".into(),
                    vowels: vec!["a".into(), "u".into()],
                    active: true,
                }),
                Mutation::UpsertCanonRule(PersistedCanonRule {
                    id: ConstraintId::generate(),
                    occurrence_id: occ_city_story.clone(),
                    attribute: FormAttribute::Spelling,
                    expected_text: "Apa".into(),
                }),
                Mutation::UpsertWatchedPassage(WatchedPassage {
                    id: WatchId::generate(),
                    occurrence_id: occ_city_story,
                    label: if is_en {
                        "City ⟨Apa⟩ spelling".into()
                    } else {
                        "城名 ⟨Apa⟩ 拼写".into()
                    },
                    watch_spelling: true,
                    watch_pronunciation: false,
                    watch_referent: false,
                    baseline_spelling: "Apa".into(),
                    baseline_pronunciation: None,
                    baseline_referent_id: None,
                }),
                Mutation::UpsertWatchedPassage(WatchedPassage {
                    id: WatchId::generate(),
                    occurrence_id: occ_person_story,
                    label: if is_en {
                        "Traveler Apa referent".into()
                    } else {
                        "旅人 Apa 所指".into()
                    },
                    watch_spelling: false,
                    watch_pronunciation: false,
                    watch_referent: true,
                    baseline_spelling: "Apa".into(),
                    baseline_pronunciation: None,
                    baseline_referent_id: Some(ref_person),
                }),
                Mutation::UpsertWatchedPassage(WatchedPassage {
                    id: WatchId::generate(),
                    occurrence_id: occ_ancient_story,
                    label: if is_en {
                        "Ancient apa pronunciation".into()
                    } else {
                        "古词 apa 读音".into()
                    },
                    watch_spelling: false,
                    watch_pronunciation: true,
                    watch_referent: false,
                    baseline_spelling: "apa".into(),
                    baseline_pronunciation: Some("a b a".into()),
                    baseline_referent_id: None,
                }),
            ],
        })?;
        store.save_draft("rule_draft", "p -> b / V _ V")?;

        self.activate_store(store)
    }

    pub fn open_project(&mut self, path: impl AsRef<Path>) -> Result<ProjectSnapshot, Diagnostic> {
        self.close_project()?;
        let store = ProjectStore::open(path)?;
        self.activate_store(store)
    }

    pub fn snapshot(&self) -> Result<ProjectSnapshot, Diagnostic> {
        let mut snap = self.store()?.snapshot()?;
        snap.session_token = self.session_token;
        Ok(snap)
    }

    /// Saves a working draft strictly scoped to `(expected_project_id, expected_session_token, client_seq)`.
    /// Rejects delayed saves from a previously closed/switched project or superseded client sequence (`C17`, `C34`).
    pub fn save_draft_checked(
        &mut self,
        expected_project_id: &ProjectId,
        expected_session_token: u64,
        client_seq: u64,
        key: &str,
        content: &str,
    ) -> Result<WorkingDraft, Diagnostic> {
        let current_proj = self.active_project_id.as_ref().ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                .with_param("detail", "no_active_project_session")
        })?;
        if current_proj != expected_project_id
            || expected_session_token == 0
            || self.session_token != expected_session_token
        {
            return Err(Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                .with_param("detail", "stale_session_draft")
                .with_param("expectedProject", expected_project_id.as_str())
                .with_param("activeProject", current_proj.as_str()));
        }
        if client_seq > 0 {
            let last_seq = self.last_draft_client_seq.get(key).copied().unwrap_or(0);
            if client_seq <= last_seq {
                return Err(Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                    .with_param("detail", "stale_draft_seq"));
            }
        }
        let saved = self.store_mut()?.save_draft(key, content)?;
        if client_seq > 0 {
            self.last_draft_client_seq
                .insert(key.to_owned(), client_seq);
        }
        Ok(saved)
    }

    pub fn save_draft(&mut self, key: &str, content: &str) -> Result<WorkingDraft, Diagnostic> {
        let project_id = self.active_project_id.clone().ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", "no open project")
        })?;
        let token = self.session_token;
        self.save_draft_checked(&project_id, token, 0, key, content)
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

    pub fn split_block(
        &mut self,
        block_id: &BlockId,
        split_char: usize,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        self.store_mut()?.split_block(block_id, split_char)?;
        self.snapshot()
    }

    pub fn duplicate_block(&mut self, block_id: &BlockId) -> Result<ProjectSnapshot, Diagnostic> {
        self.store_mut()?.duplicate_block(block_id)?;
        self.snapshot()
    }

    pub fn move_block(
        &mut self,
        block_id: &BlockId,
        move_up: bool,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        self.store_mut()?.move_block(block_id, move_up)?;
        self.snapshot()
    }

    pub fn update_block_text(
        &mut self,
        block_id: &BlockId,
        new_text: String,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        self.store_mut()?.update_block_text(block_id, new_text)?;
        self.snapshot()
    }

    pub fn start_temp_candidate(
        &mut self,
        label: String,
        rule_source: String,
        vowels: Vec<String>,
        paused: bool,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        self.store_mut()?
            .start_temp_candidate(label, rule_source, vowels, paused)?;
        self.snapshot()
    }

    pub fn discard_temp_candidate(&mut self) -> Result<ProjectSnapshot, Diagnostic> {
        self.store_mut()?.discard_temp_candidate()?;
        self.snapshot()
    }

    pub fn adopt_temp_candidate(
        &mut self,
        req: AdoptCandidateRequest,
    ) -> Result<CommitReceipt, Diagnostic> {
        self.store_mut()?.adopt_temp_candidate(req)
    }

    pub fn evaluate_watched_passages(&self) -> Result<Vec<WatchedPassageEval>, Diagnostic> {
        let snap = self.snapshot()?;
        Ok(evaluate_watched_passages_on_snapshot(&snap))
    }

    pub fn update_phonology(
        &mut self,
        profile: PhonologyProfile,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        let rev = self.store()?.current_revision()?;
        self.store_mut()?.commit_operation(CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: rev,
            summary: "update phonology profile".into(),
            mutations: vec![Mutation::UpsertPhonology(profile)],
        })?;
        self.snapshot()
    }

    /// Pure zero-IO deterministic root candidate generator (`B01B`, `C34`).
    pub fn generate_root_candidates(
        &self,
        req: &RootGenerationRequest,
    ) -> Result<RootGenerationReport, Diagnostic> {
        let snap = self.snapshot()?;
        let existing: BTreeSet<String> = snap
            .lexemes
            .iter()
            .map(|l| l.citation_spelling.clone())
            .collect();
        Ok(generate_roots(&snap.phonology, &existing, req))
    }

    /// One-click starter dictionary fill for missing Swadesh 100 core concepts (`B01B`).
    /// Atomically commits all generated entries marked `register: "auto_generated"` so
    /// Formal Undo reverts the entire batch in one step and authors can edit/lock any word later.
    pub fn auto_seed_core_lexicon(
        &mut self,
        seed: u64,
        count: usize,
        min_syllables: usize,
        max_syllables: usize,
    ) -> Result<ProjectSnapshot, Diagnostic> {
        let snap = self.snapshot()?;
        let concepts = telysta_data::swadesh_100();

        let covered_en: BTreeSet<String> = snap
            .senses
            .iter()
            .filter(|s| !s.retired)
            .filter_map(|s| s.glosses.get("en"))
            .map(|g| g.trim().to_lowercase())
            .collect();

        let missing: Vec<&CoreConcept> = concepts
            .iter()
            .filter(|c| !covered_en.contains(&c.en.to_lowercase()))
            .take(count.clamp(1, 100))
            .collect();
        if missing.is_empty() {
            return Ok(snap);
        }

        let existing: BTreeSet<String> = snap
            .lexemes
            .iter()
            .map(|l| l.citation_spelling.clone())
            .collect();
        let report = generate_roots(
            &snap.phonology,
            &existing,
            &RootGenerationRequest {
                seed,
                count: missing.len(),
                min_syllables,
                max_syllables,
                max_attempts: (missing.len() as u64).saturating_mul(60).max(500),
            },
        );

        let mut mutations = Vec::new();
        for (concept, cand) in missing.into_iter().zip(report.candidates.into_iter()) {
            let lex_id = LexemeId::generate();
            let mut glosses = BTreeMap::new();
            glosses.insert("zh-CN".into(), concept.zh.clone());
            glosses.insert("en".into(), concept.en.clone());

            mutations.push(Mutation::UpsertLexeme(Lexeme {
                id: lex_id.clone(),
                citation_spelling: cand.spelling,
                underlying_ipa: Some(cand.ipa_spaced),
                pos: Some(concept.pos.clone()),
                retired: false,
                private_note: None,
            }));
            mutations.push(Mutation::UpsertSense(Sense {
                id: SenseId::generate(),
                lexeme_id: lex_id,
                glosses,
                register: Some("auto_generated".into()),
                semantic_note: None,
                retired: false,
            }));
        }

        if !mutations.is_empty() {
            self.store_mut()?.commit_operation(CommitRequest {
                operation_id: OperationId::generate(),
                expected_revision: snap.current_revision,
                summary: format!("auto-seed {} core lexicon roots", mutations.len() / 2),
                mutations,
            })?;
        }
        self.snapshot()
    }

    pub fn search_lexicon(
        &self,
        mode: LexiconSearchMode,
        query: &str,
    ) -> Result<Vec<LexemeId>, Diagnostic> {
        let snap = self.snapshot()?;
        Ok(
            search_lexemes(&snap.lexemes, &snap.senses, &snap.phonology, mode, query)
                .into_iter()
                .map(|l| l.id.clone())
                .collect(),
        )
    }

    pub fn guess_ipa_from_spelling(&self, spelling: &str) -> Result<Vec<String>, Diagnostic> {
        let snap = self.snapshot()?;
        Ok(snap.phonology.guess_ipa_from_spelling(spelling))
    }

    pub fn close_project(&mut self) -> Result<(), Diagnostic> {
        self.active_project_id = None;
        self.last_draft_client_seq.clear();
        // Bump token on close so any late async save from the closed session is permanently rejected.
        self.session_token = self.session_token.saturating_add(1);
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
        assert_eq!(info.storage_format, 3);
        assert_eq!(info.bundled_manifest_count, 3);
    }

    #[test]
    fn b01b_auto_seed_core_lexicon_populates_and_undoes_atomically() {
        let dir = std::env::temp_dir().join(format!(
            "telysta_seed_{}",
            telysta_core::id::OperationId::generate()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("forge.telysta");
        let mut session = AppSession::default();
        session.create_project(&path, "Forge", "zh-CN").unwrap();

        let seeded = session.auto_seed_core_lexicon(42, 15, 1, 2).unwrap();
        assert_eq!(seeded.lexemes.len(), 15);
        assert_eq!(seeded.senses.len(), 15);
        assert!(seeded
            .senses
            .iter()
            .all(|s| s.register.as_deref() == Some("auto_generated")));

        // One Formal Undo cleanly reverts the entire starter batch!
        session.undo().unwrap();
        assert_eq!(session.snapshot().unwrap().lexemes.len(), 0);

        session.close_project().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn c23_watched_passages_only_alert_on_selected_attributes() {
        let dir = std::env::temp_dir().join(format!(
            "telysta_watch_c23_{}",
            telysta_core::id::OperationId::generate()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("watch.telysta");
        let mut session = AppSession::default();
        session.seed_apa_demo(&path, "zh-CN").unwrap();

        // Initially all 3 watched passages match baseline cleanly
        let initial = session.evaluate_watched_passages().unwrap();
        assert_eq!(initial.len(), 3);
        assert!(initial.iter().all(|w| !w.any_watched_alert));

        // Start Temp Candidate B pausing rule R -> ONLY the pronunciation-watched passage alerts!
        session
            .start_temp_candidate(
                "Pause R".into(),
                "p -> b / V _ V".into(),
                vec!["a".into(), "u".into()],
                true,
            )
            .unwrap();
        let with_b = session.evaluate_watched_passages().unwrap();
        let pron_watch = with_b.iter().find(|w| w.watch_pronunciation).unwrap();
        let sp_watch = with_b.iter().find(|w| w.watch_spelling).unwrap();
        let ref_watch = with_b.iter().find(|w| w.watch_referent).unwrap();

        assert!(pron_watch.pronunciation_differs_a_vs_b);
        assert!(pron_watch.any_watched_alert);
        assert!(!sp_watch.any_watched_alert);
        assert!(!ref_watch.any_watched_alert);

        // Staging a BROKEN Temp B rule MUST surface an explicit temp_b_eval_error instead of
        // silently falling back to original IPA, while keeping Formal A intact (`C10`, `C23`)!
        let snap_bad = session
            .start_temp_candidate(
                "Broken B".into(),
                "p,t,k -> b,d / V _ V".into(),
                vec!["a".into(), "u".into()],
                false,
            )
            .unwrap();
        let with_broken = session.evaluate_watched_passages().unwrap();
        let broken_pron = with_broken.iter().find(|w| w.watch_pronunciation).unwrap();
        assert_eq!(broken_pron.formal_a_pronunciation.as_deref(), Some("a b a"));
        assert!(broken_pron.temp_b_pronunciation.is_none());
        assert!(broken_pron.temp_b_eval_error.is_some());
        assert!(broken_pron.any_watched_alert);

        // Attempting to adopt the broken candidate via AppSession MUST fail without advancing revision
        let bad_cand = snap_bad.temp_candidate.unwrap();
        let adopt_err = session
            .adopt_temp_candidate(AdoptCandidateRequest {
                operation_id: OperationId::generate(),
                expected_revision: bad_cand.base_revision,
                candidate_id: bad_cand.id,
                candidate_digest: bad_cand.digest,
            })
            .unwrap_err();
        assert_eq!(adopt_err.code, DiagnosticCode::InvalidInput);

        session.close_project().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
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

    #[test]
    fn step2_cross_project_and_stale_seq_drafts_are_rejected() {
        let dir = std::env::temp_dir().join(format!(
            "telysta_step2_draft_{}",
            telysta_core::id::OperationId::generate()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path_a = dir.join("proj_a.telysta");
        let path_b = dir.join("proj_b.telysta");

        let mut session = AppSession::default();
        let snap_a = session.create_project(&path_a, "Alpha", "zh-CN").unwrap();
        assert!(snap_a.session_token >= 1);

        // Save seq 2 to Project A
        session
            .save_draft_checked(
                &snap_a.project_id,
                snap_a.session_token,
                2,
                "rule_draft",
                "p -> d / V _ V",
            )
            .unwrap();

        // Out-of-order delayed seq 1 to Project A MUST be rejected
        let stale_seq_err = session
            .save_draft_checked(
                &snap_a.project_id,
                snap_a.session_token,
                1,
                "rule_draft",
                "p -> b / V _ V",
            )
            .unwrap_err();
        assert_eq!(stale_seq_err.code, DiagnosticCode::StalePreviewRejected);

        // Switch quickly to Project B
        let snap_b = session.create_project(&path_b, "Beta", "zh-CN").unwrap();
        assert_ne!(snap_b.project_id, snap_a.project_id);
        assert!(snap_b.session_token > snap_a.session_token);

        // Delayed save carrying Project A's (project_id, session_token) MUST NOT pollute Project B!
        let cross_err = session
            .save_draft_checked(
                &snap_a.project_id,
                snap_a.session_token,
                3,
                "rule_draft",
                "p -> d / V _ V",
            )
            .unwrap_err();
        assert_eq!(cross_err.code, DiagnosticCode::StalePreviewRejected);
        assert!(session.snapshot().unwrap().drafts.is_empty());

        // Even guessing Project B's ID with Project A's old session token MUST be rejected!
        let bad_tok_err = session
            .save_draft_checked(
                &snap_b.project_id,
                snap_a.session_token,
                1,
                "rule_draft",
                "p -> d / V _ V",
            )
            .unwrap_err();
        assert_eq!(bad_tok_err.code, DiagnosticCode::StalePreviewRejected);

        // Valid save to Project B succeeds
        session
            .save_draft_checked(
                &snap_b.project_id,
                snap_b.session_token,
                1,
                "rule_draft",
                "k -> g / V _ V",
            )
            .unwrap();
        let final_b = session.snapshot().unwrap();
        assert_eq!(final_b.drafts.len(), 1);
        assert_eq!(final_b.drafts[0].content, "k -> g / V _ V");

        session.close_project().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
