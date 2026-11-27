use super::*;
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub history_head: HistoryHead,
    pub state_semantic_hash: FiniteStateSemanticHash,
    pub lexical_enabled: bool,
    pub reference_enabled: bool,
    pub rules: Vec<SoundRule>,
    pub spelling: SpellingMode,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SentencePlan {
    Bootstrap { utterance: Utterance },
    Lexical { utterance: Box<LexicalUtterance> },
    Reference { utterance: Box<ReferenceUtterance> },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SentenceView {
    pub surface: String,
    pub phonemic: String,
    pub segmentation: String,
    pub plan: SentencePlan,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ReadingView {
    Bootstrap {
        meaning: Meaning,
    },
    Lexical {
        meaning: Box<LexicalMeaning>,
    },
    Reference {
        meaning: Box<ReferenceMeaning>,
        subject_referent: Option<ReferentId>,
        object_referent: Option<ReferentId>,
    },
    Gap {
        code: SampleGap,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvaluationView {
    pub input: SampleInput,
    pub snapshot: Snapshot,
    pub evaluation: SampleEvaluation,
    pub sentence: Option<SentenceView>,
    pub reading: Option<ReadingView>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NameChoice {
    pub record: NameRecord,
    pub form: lexical::FormView,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeicticChoice {
    pub role: DeicticRole,
    pub reference: LexemeId,
    pub form: lexical::FormView,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub reference_enabled: bool,
    pub enable_spec: ReferenceContract,
    pub lexical_component: lexical::Catalog,
    pub names: Vec<NameChoice>,
    pub deictic_words: Vec<DeicticChoice>,
    /// Full kernel birth plans include retired words. This is derived evidence,
    /// never an input or an alternative project loader.
    pub reference_evidence: Option<serde_json::Value>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum IntentView {
    UndecidedSpelling {},
    Sense {
        value: lexical::SenseProjection,
    },
    Predicate {
        value: Box<lexical::PredicateChoice>,
    },
    Meaning {
        value: Box<EvaluationView>,
    },
    NamedReferent {
        name: LexemeId,
        referent: ReferentId,
        context: Box<ContextSnapshot>,
        form: Box<lexical::FormView>,
    },
    Gap {
        code: SampleGap,
    },
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceView {
    pub source: SampleRecord,
    pub source_hash: ObjectHash,
    pub working: bool,
    pub retained_by_scene: bool,
    pub source_view: EvaluationView,
    pub current_view: EvaluationView,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmationView {
    pub confirmation: Confirmation,
    pub source_view: EvaluationView,
    pub current_source: EvaluationView,
    pub intent: IntentView,
}
#[derive(Debug, Serialize)]
pub struct CanonView {
    pub active: Vec<ConfirmationView>,
    pub decisions: Vec<CanonDecision>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectReport {
    pub schema_version: &'static str,
    pub is_reference_format: bool,
    pub has_canon_history: bool,
    pub snapshot: Snapshot,
    pub contract: Option<ReferenceContract>,
    pub workspace_root: Option<ObjectHash>,
    pub catalog: Catalog,
    pub referents: Vec<ReferentRevision>,
    pub referent_history: Vec<ReferentRevision>,
    pub scenes: Vec<SceneRevision>,
    pub scene_history: Vec<SceneRevision>,
    pub sources: Vec<SourceView>,
    pub canon: CanonView,
    pub query: Option<EvaluationView>,
    pub analysis: Option<EvaluationView>,
    pub formation: Option<lexical::FormationResult>,
    pub lessons: Vec<EvaluationAttempt>,
    pub selected_scene: Option<SceneRevision>,
    pub prepared_command: Option<FiniteCommand>,
    pub comparison: Option<Comparison>,
    pub impact: Option<Impact>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum EvaluationAttempt {
    View { value: Box<EvaluationView> },
    InputError { error: Error },
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComparisonSide {
    pub label: String,
    pub snapshot: Snapshot,
    pub sentence: EvaluationView,
    pub catalog: Catalog,
    pub revisions_after_ancestor: Vec<Revision>,
}
#[derive(Debug, Serialize)]
pub struct WordComparison {
    pub reference: lexical::FormPeer,
    pub ancestor: Option<lexical::FormView>,
    pub current: Option<lexical::FormView>,
    pub other: Option<lexical::FormView>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Comparison {
    pub schema_version: &'static str,
    pub input: SampleInput,
    pub current_branch: BranchId,
    pub other_branch: BranchId,
    pub ancestor: ComparisonSide,
    pub current: ComparisonSide,
    pub other: ComparisonSide,
    pub words: Vec<WordComparison>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ChangeAspect {
    Availability,
    Spelling,
    Pronunciation,
    Segmentation,
    Meaning,
    Analysis,
    Context,
    Metadata,
    SceneLines,
    ConfirmationStatus,
}
#[derive(Debug, Serialize)]
pub struct WordImpact {
    pub reference: lexical::FormPeer,
    pub before: Option<lexical::FormView>,
    pub after: Option<lexical::FormView>,
    pub changes: Vec<ChangeAspect>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceImpact {
    pub source_id: String,
    pub before: Option<SourceView>,
    pub after: Option<SourceView>,
    pub changes: Vec<ChangeAspect>,
}
#[derive(Debug, Serialize)]
pub struct ConfirmationImpact {
    pub id: CanonId,
    pub before: Option<ConfirmationView>,
    pub after: Option<ConfirmationView>,
    pub changes: Vec<ChangeAspect>,
}
#[derive(Debug, Serialize)]
pub struct ReferentImpact {
    pub id: ReferentId,
    pub before: Option<ReferentRevision>,
    pub after: Option<ReferentRevision>,
    pub changes: Vec<ChangeAspect>,
}
#[derive(Debug, Serialize)]
pub struct SceneImpact {
    pub id: SceneId,
    pub before: Option<SceneRevision>,
    pub after: Option<SceneRevision>,
    pub changes: Vec<ChangeAspect>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Impact {
    pub schema_version: &'static str,
    pub proposed_request: FiniteRequest,
    pub request_hash: RequestHash,
    pub candidate_result: LedgerResult,
    pub before: Snapshot,
    pub after: Snapshot,
    pub before_workspace_root: Option<ObjectHash>,
    pub after_workspace_root: Option<ObjectHash>,
    pub witness_input: Option<SampleInput>,
    pub witness_before: Option<EvaluationAttempt>,
    pub witness_after: Option<EvaluationAttempt>,
    pub witness_changes: Vec<ChangeAspect>,
    pub words: Vec<WordImpact>,
    pub sources: Vec<SourceImpact>,
    pub canon: Vec<ConfirmationImpact>,
    pub referents: Vec<ReferentImpact>,
    pub scenes: Vec<SceneImpact>,
    pub changed_words: usize,
    pub changed_sources: usize,
    pub changed_confirmations: usize,
    pub changed_referents: usize,
    pub changed_scenes: usize,
}
