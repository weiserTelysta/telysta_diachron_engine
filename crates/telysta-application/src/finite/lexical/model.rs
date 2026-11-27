use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum WordPlan {
    Reference {
        words: Vec<telysta_core::preview::lexical::reference::ReferenceToken>,
    },
    Bootstrap {
        words: Vec<WordAnalysis>,
    },
    Lexical {
        words: Vec<LexicalWord>,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FormPeer {
    Name {
        reference: LexemeId,
    },
    Deictic {
        reference: LexemeId,
        role: telysta_core::preview::lexical::reference::DeicticRole,
    },
    Noun {
        reference: SenseRef,
        number: Number,
    },
    Predicate {
        reference: PredicateRef,
        tense: Tense,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FormView {
    pub collision_scope: &'static str,
    pub surface: String,
    pub phonemic: String,
    pub segmentation: String,
    pub plan: WordPlan,
    pub homophones: Vec<FormPeer>,
    pub homographs: Vec<FormPeer>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SentencePlan {
    Bootstrap { utterance: Utterance },
    Lexical { utterance: Box<LexicalUtterance> },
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
pub enum MeaningIdentity {
    Bootstrap { meaning: Meaning },
    Lexical { meaning: Box<LexicalMeaning> },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ReadingView {
    Unique { meaning: MeaningIdentity },
    Gap { code: SampleGap },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvaluationView {
    pub input: SampleInput,
    pub history_head: HistoryHead,
    pub state_semantic_hash: FiniteStateSemanticHash,
    pub evaluation: SampleEvaluation,
    pub sentence: Option<SentenceView>,
    pub reading: Option<ReadingView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SenseView {
    pub reference: SenseRef,
    pub owner: LexemeRef,
    pub label: String,
    pub definition: String,
    pub animate: bool,
    pub record: Option<SenseRecord>,
    pub singular: FormView,
    pub plural: FormView,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SenseProjection {
    Available { entry: Box<SenseView> },
    Gap { code: SampleGap },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PredicateChoice {
    pub reference: PredicateRef,
    pub label: &'static str,
    pub transitive: bool,
    pub root: FormView,
    pub present: FormView,
    pub past: FormView,
}
#[derive(Debug, Serialize)]
pub struct SoundChoice {
    pub segment: Segment,
    pub symbol: &'static str,
    pub features: Features,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub lexical_enabled: bool,
    pub enable_spec: LexicalContract,
    pub senses: Vec<SenseView>,
    pub predicates: Vec<PredicateChoice>,
    pub sounds: Vec<SoundChoice>,
    pub numbers: [Number; 2],
    pub tenses: [Tense; 2],
    pub polarities: [Polarity; 2],
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedSampleView {
    pub source: SampleRecord,
    pub source_hash: ObjectHash,
    pub source_view: EvaluationView,
    pub current_view: EvaluationView,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum IntentView {
    UndecidedSpelling {},
    Sense { value: SenseProjection },
    Predicate { value: Box<PredicateChoice> },
    Meaning { value: Box<EvaluationView> },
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
#[serde(rename_all = "camelCase")]
pub struct CanonView {
    pub active: Vec<ConfirmationView>,
    pub decisions: Vec<CanonDecision>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub history_head: HistoryHead,
    pub state_semantic_hash: FiniteStateSemanticHash,
    pub lexical_enabled: bool,
    pub rules: Vec<SoundRule>,
    pub spelling: SpellingMode,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComparisonSide {
    pub label: String,
    pub snapshot: Snapshot,
    pub sentence: EvaluationView,
    pub revisions_after_ancestor: Vec<Revision>,
}
#[derive(Debug, Serialize)]
pub struct SenseComparison {
    pub reference: SenseRef,
    pub ancestor: SenseProjection,
    pub current: SenseProjection,
    pub other: SenseProjection,
}
#[derive(Debug, Serialize)]
pub struct PredicateComparison {
    pub reference: PredicateRef,
    pub ancestor: PredicateChoice,
    pub current: PredicateChoice,
    pub other: PredicateChoice,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LexicalComparison {
    pub schema_version: &'static str,
    pub meaning: LexicalMeaning,
    pub input: SampleInput,
    pub current_branch: BranchId,
    pub other_branch: BranchId,
    pub ancestor: ComparisonSide,
    pub current: ComparisonSide,
    pub other: ComparisonSide,
    pub senses: Vec<SenseComparison>,
    pub predicates: Vec<PredicateComparison>,
}
#[derive(Debug, Serialize)]
pub struct SampleImpact {
    pub source: SampleRecord,
    pub before: EvaluationView,
    pub after: EvaluationView,
    pub changes: Vec<ImpactAspect>,
}
#[derive(Debug, Serialize)]
pub struct SenseImpact {
    pub reference: SenseRef,
    pub before: SenseProjection,
    pub after: SenseProjection,
    pub changes: Vec<ImpactAspect>,
}
#[derive(Debug, Serialize)]
pub struct PredicateImpact {
    pub reference: PredicateRef,
    pub before: PredicateChoice,
    pub after: PredicateChoice,
    pub changes: Vec<ImpactAspect>,
}
#[derive(Debug, Serialize)]
pub struct CanonImpact {
    pub confirmation: Confirmation,
    pub source_before: EvaluationView,
    pub source_after: EvaluationView,
    pub intent_before: IntentView,
    pub intent_after: IntentView,
    pub changes: Vec<ImpactAspect>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LexicalImpact {
    pub schema_version: &'static str,
    pub proposed_request: FiniteRequest,
    pub request_hash: RequestHash,
    pub candidate_result: LedgerResult,
    pub before: Snapshot,
    pub after: Snapshot,
    pub witness_input: Option<SampleInput>,
    pub sentence_before: Option<EvaluationView>,
    pub sentence_after: Option<EvaluationView>,
    pub samples: Vec<SampleImpact>,
    pub senses: Vec<SenseImpact>,
    pub predicates: Vec<PredicateImpact>,
    pub canon: Vec<CanonImpact>,
    pub changed_samples: usize,
    pub changed_senses: usize,
    pub changed_predicates: usize,
    pub changed_confirmations: usize,
}
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FormationResult {
    Form {
        expression: NominalExpr,
        number: Number,
        animate: bool,
        form: Box<FormView>,
    },
    Gap {
        code: SampleGap,
    },
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LexicalProjectReport {
    pub schema_version: &'static str,
    pub snapshot: Snapshot,
    pub contract: Option<LexicalContract>,
    pub catalog: Catalog,
    pub samples: Vec<SavedSampleView>,
    pub canon: CanonView,
    pub query: Option<EvaluationView>,
    pub analysis: Option<EvaluationView>,
    pub formation: Option<FormationResult>,
    /// Proposed inputs only: IDs are not reserved until the normal writer.
    pub prepared_command: Option<FiniteCommand>,
    pub comparison: Option<LexicalComparison>,
    pub impact: Option<LexicalImpact>,
}
