use crate::{
    execution_identity::{OperationId, ProjectId, RunId},
    identity::{EntityId, EntityKind},
    preview::{
        history::{BuiltinChange, SpellingMode},
        PreviewLanguage, ProfileId,
    },
    rng,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::{Digest, Sha256};
use std::{error::Error, fmt};

pub const HISTORY_SCHEMA: &str = "telysta-finite-history.v1";
pub const HISTORY_SCHEMA_V2: &str = "telysta-finite-history.v2";
pub const PROOF_SCHEMA: &str = "telysta-finite-state-proof.v1";
pub const PROOF_SCHEMA_V2: &str = "telysta-finite-state-proof.v2";
pub(super) fn state_proof_schema(profile: ProfileId) -> &'static str {
    match profile {
        ProfileId::AgglutinativeV1 => PROOF_SCHEMA,
        ProfileId::IsolatingSvoV1 => PROOF_SCHEMA_V2,
    }
}
pub const DEPENDENCIES_SCHEMA: &str = "telysta-finite-dependencies.v1";
pub const LEDGER_SCHEMA: &str = "telysta-finite-ledger.v1";
pub const LEDGER_SCHEMA_V2: &str = "telysta-finite-ledger.v2";
pub const SAMPLES_SCHEMA: &str = "telysta-finite-samples.v1";
pub const COMMAND_SCHEMA: &str = "telysta-finite-command.v1";
pub const COMMAND_SCHEMA_V2: &str = "telysta-finite-command.v2";
pub const ROOT_RAW_DRAW_BUDGET: u64 = 4096;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FiniteError {
    Invalid(String),
    ReplayMismatch(&'static str),
    IdempotencyConflict,
    OperationConflict,
    ExpectedHeadMismatch,
    PrefixMismatch,
    RngStreamExhausted,
}
impl fmt::Display for FiniteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "finite project error: {self:?}")
    }
}
impl Error for FiniteError {}
pub(super) fn invalid(message: impl Into<String>) -> FiniteError {
    FiniteError::Invalid(message.into())
}
pub(super) fn text(value: &str, label: &str, max: usize) -> Result<(), FiniteError> {
    if value.trim().is_empty() || value.len() > max {
        Err(invalid(label))
    } else {
        Ok(())
    }
}
pub(super) fn json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).expect("closed finite projection")
}
pub(super) fn domain<T: Serialize>(name: &str, value: &T) -> String {
    let mut h = Sha256::new();
    h.update(name.as_bytes());
    h.update([0]);
    h.update(json(value).as_bytes());
    format!("{:x}", h.finalize())
}
pub(super) fn required_option<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    Option::<T>::deserialize(d)
}
pub(super) fn parse<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, FiniteError> {
    serde_json::from_slice(bytes).map_err(|e| invalid(e.to_string()))
}

macro_rules! hash_type {
    ($name:ident) => {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
        #[serde(transparent)]
        pub struct $name(String);
        impl $name {
            pub fn parse(raw: impl Into<String>) -> Result<Self, FiniteError> {
                let raw = raw.into();
                if raw.len() == 64
                    && raw
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                {
                    Ok(Self(raw))
                } else {
                    Err(invalid(concat!(
                        stringify!($name),
                        " must be lowercase SHA256"
                    )))
                }
            }
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                Self::parse(String::deserialize(d)?).map_err(serde::de::Error::custom)
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}
hash_type!(ObjectHash);
hash_type!(FiniteAuthorityHash);
hash_type!(HistoryHead);
hash_type!(FiniteStateSemanticHash);
hash_type!(RequestHash);
hash_type!(BranchStateHash);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct LanguageId(EntityId);
impl LanguageId {
    pub fn new(local: impl AsRef<str>) -> Result<Self, FiniteError> {
        EntityId::new(EntityKind::Language, local)
            .map(Self)
            .map_err(|e| invalid(e.to_string()))
    }
    pub fn parse(raw: impl Into<String>) -> Result<Self, FiniteError> {
        let id = EntityId::parse(raw).map_err(|e| invalid(e.to_string()))?;
        if id.kind() != EntityKind::Language {
            return Err(invalid("expected LanguageId"));
        }
        Ok(Self(id))
    }
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}
impl<'de> Deserialize<'de> for LanguageId {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Self::parse(String::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

/// Profile-local enum tags retain identity through changes and homophony.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FiniteLexemeId {
    language_id: LanguageId,
    profile: String,
    lexeme: crate::preview::Lexeme,
}
impl FiniteLexemeId {
    pub(super) fn new(
        language_id: LanguageId,
        profile: ProfileId,
        lexeme: crate::preview::Lexeme,
    ) -> Self {
        Self {
            language_id,
            profile: profile.as_str().into(),
            lexeme,
        }
    }
    pub fn language_id(&self) -> &LanguageId {
        &self.language_id
    }
    pub fn profile(&self) -> &str {
        &self.profile
    }
    pub fn lexeme(&self) -> crate::preview::Lexeme {
        self.lexeme
    }
}

/// Seeds have a single lossless decimal string representation, including above 2^53.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RootSeed(u64);
impl RootSeed {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }
    pub fn value(self) -> u64 {
        self.0
    }
}
impl Serialize for RootSeed {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0.to_string())
    }
}
impl<'de> Deserialize<'de> for RootSeed {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(d)?;
        let seed = raw.parse::<u64>().map_err(serde::de::Error::custom)?;
        if raw != seed.to_string() {
            return Err(serde::de::Error::custom("noncanonical u64 seed"));
        }
        Ok(Self(seed))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RootSpec {
    profile: String,
    seed: RootSeed,
    creative_origin: String,
    spelling: SpellingMode,
}
impl RootSpec {
    pub fn new(
        seed: u64,
        creative_origin: impl Into<String>,
        spelling: SpellingMode,
    ) -> Result<Self, FiniteError> {
        Self::for_profile(ProfileId::AgglutinativeV1, seed, creative_origin, spelling)
    }
    pub fn for_profile(
        profile: ProfileId,
        seed: u64,
        creative_origin: impl Into<String>,
        spelling: SpellingMode,
    ) -> Result<Self, FiniteError> {
        let value = Self {
            profile: profile.as_str().into(),
            seed: RootSeed(seed),
            creative_origin: creative_origin.into(),
            spelling,
        };
        value.validate()?;
        Ok(value)
    }
    pub fn seed(&self) -> u64 {
        self.seed.0
    }
    pub fn profile(&self) -> &str {
        &self.profile
    }
    pub fn profile_id(&self) -> Result<ProfileId, FiniteError> {
        ProfileId::parse(&self.profile).map_err(invalid)
    }
    pub fn creative_origin(&self) -> &str {
        &self.creative_origin
    }
    pub fn spelling(&self) -> SpellingMode {
        self.spelling
    }
    pub(super) fn validate(&self) -> Result<(), FiniteError> {
        self.profile_id()?;
        text(&self.creative_origin, "creative origin", 2048)
    }
}

/// The exact built-in rule payload is locked, including its creative provenance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DependencyLock {
    schema_version: String,
    profile: String,
    grammar_algorithm: String,
    realization_algorithm: String,
    analysis_algorithm: String,
    history_algorithm: String,
    materialization_schema: String,
    rng_tree: String,
    raw_distribution: String,
    uniform_distribution: String,
    rng_stream: String,
    root_raw_draw_budget: u64,
    builtin_rule_definitions: Vec<String>,
    empirical_data: Vec<String>,
}
impl DependencyLock {
    pub fn current() -> Self {
        Self::for_profile(ProfileId::AgglutinativeV1)
    }
    pub fn for_profile(profile: ProfileId) -> Self {
        Self {
            schema_version: DEPENDENCIES_SCHEMA.into(),
            profile: profile.as_str().into(),
            grammar_algorithm: profile.grammar_algorithm().into(),
            realization_algorithm: profile.realization_algorithm().into(),
            analysis_algorithm: profile.analysis_algorithm().into(),
            history_algorithm: "telysta-word-history-snapshot.v1".into(),
            materialization_schema: profile.materialization_schema().into(),
            rng_tree: rng::RNG_TREE_SCHEMA.into(),
            raw_distribution: rng::RAW_DISTRIBUTION_SCHEMA.into(),
            uniform_distribution: rng::UNIFORM_DISTRIBUTION_SCHEMA.into(),
            rng_stream: profile.lexicon_rng_path().into(),
            root_raw_draw_budget: ROOT_RAW_DRAW_BUDGET,
            builtin_rule_definitions: [
                BuiltinChange::IntervocalicVoicing,
                BuiltinChange::FinalFrontVowelLoss,
                BuiltinChange::SibilantStopMerger,
            ]
            .into_iter()
            .map(|c| json(&c.rule()))
            .collect(),
            empirical_data: vec![],
        }
    }
    pub fn validate(&self) -> Result<(), FiniteError> {
        let profile = self.profile_id()?;
        if self != &Self::for_profile(profile) {
            return Err(invalid("unsupported or altered dependency lock"));
        }
        Ok(())
    }
    pub(super) fn profile_id(&self) -> Result<ProfileId, FiniteError> {
        ProfileId::parse(&self.profile).map_err(invalid)
    }
    pub fn object(&self) -> CanonicalObject {
        CanonicalObject::new(self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum LanguageAction {
    CreateRoot { spec: RootSpec },
    AppendSoundChanges { changes: Vec<BuiltinChange> },
    SetSpelling { spelling: SpellingMode },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunEvidence {
    #[serde(deserialize_with = "required_option")]
    pub rng_stream: Option<String>,
    #[serde(deserialize_with = "required_option")]
    pub raw_draw_budget: Option<u64>,
    pub consumed_raw_draws: u64,
}
impl RunEvidence {
    pub(super) fn deterministic() -> Self {
        Self {
            rng_stream: None,
            raw_draw_budget: None,
            consumed_raw_draws: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Revision {
    pub sequence: u64,
    #[serde(deserialize_with = "required_option")]
    pub parent_head: Option<HistoryHead>,
    pub operation_id: OperationId,
    pub run_id: RunId,
    pub author_reason: String,
    pub action: LanguageAction,
    pub dependencies: ObjectHash,
    pub request_hash: RequestHash,
    pub result_state: FiniteStateSemanticHash,
    pub run_evidence: RunEvidence,
    pub head: HistoryHead,
}
impl Revision {
    pub(super) fn calculated_head(&self) -> HistoryHead {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body<'a> {
            sequence: u64,
            parent_head: &'a Option<HistoryHead>,
            operation_id: &'a OperationId,
            run_id: &'a RunId,
            author_reason: &'a str,
            action: &'a LanguageAction,
            dependencies: &'a ObjectHash,
            request_hash: &'a RequestHash,
            result_state: &'a FiniteStateSemanticHash,
            run_evidence: &'a RunEvidence,
        }
        HistoryHead(domain(
            "telysta-finite-history-head.v1",
            &Body {
                sequence: self.sequence,
                parent_head: &self.parent_head,
                operation_id: &self.operation_id,
                run_id: &self.run_id,
                author_reason: &self.author_reason,
                action: &self.action,
                dependencies: &self.dependencies,
                request_hash: &self.request_hash,
                result_state: &self.result_state,
                run_evidence: &self.run_evidence,
            },
        ))
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct HistoryDocument {
    pub schema_version: String,
    pub project_id: ProjectId,
    pub language_id: LanguageId,
    pub dependencies: ObjectHash,
    pub revisions: Vec<Revision>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch_state: Option<super::branches::BranchState>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ProofDocument {
    pub schema_version: String,
    pub project_id: ProjectId,
    pub language_id: LanguageId,
    pub history_head: HistoryHead,
    pub state_semantic_hash: FiniteStateSemanticHash,
    pub dependencies: ObjectHash,
    pub materialization: String,
}

pub(super) fn semantic(
    project: &ProjectId,
    language: &LanguageId,
    spec: &RootSpec,
    preview: &PreviewLanguage,
) -> Result<(FiniteStateSemanticHash, String), FiniteError> {
    if spec.profile_id()? != preview.profile() {
        return Err(invalid("root/materialization profile mismatch"));
    }
    let proof = preview
        .materialization_proof()
        .map_err(|e| invalid(e.to_string()))?;
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct State<'a> {
        project_id: &'a ProjectId,
        language_id: &'a LanguageId,
        root_spec: &'a RootSpec,
        materialization: &'a str,
    }
    Ok((
        FiniteStateSemanticHash(domain(
            "telysta-finite-state-semantic.v1",
            &State {
                project_id: project,
                language_id: language,
                root_spec: spec,
                materialization: proof.json(),
            },
        )),
        proof.json().into(),
    ))
}

/// Exact canonical payload bytes and their raw SHA256. A storage loader must
/// hash the bytes it actually read before parsing, never just reserialize input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonicalObject {
    bytes: Vec<u8>,
    hash: ObjectHash,
}
impl CanonicalObject {
    pub(super) fn new<T: Serialize>(value: &T) -> Self {
        Self::from_bytes(json(value).into_bytes())
    }
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        let hash = ObjectHash(format!("{:x}", Sha256::digest(&bytes)));
        Self { bytes, hash }
    }
    pub fn checked(bytes: Vec<u8>, expected: &ObjectHash) -> Result<Self, FiniteError> {
        let object = Self::from_bytes(bytes);
        if &object.hash != expected {
            return Err(FiniteError::ReplayMismatch("raw object hash"));
        }
        Ok(object)
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn hash(&self) -> &ObjectHash {
        &self.hash
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FiniteObjects {
    pub history: CanonicalObject,
    pub proof: CanonicalObject,
    pub dependencies: CanonicalObject,
    pub ledger: CanonicalObject,
    pub samples: CanonicalObject,
}
