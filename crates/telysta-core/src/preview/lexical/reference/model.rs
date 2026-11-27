use super::*;
use crate::execution_identity::ProjectId;
use serde::{Deserialize, Deserializer};

pub const KERNEL: &str = "telysta-reference-language.v1";
pub const SNAPSHOT: &str = "telysta-reference-snapshot.v1";
pub const MAX_NAMES: usize = 128;
pub const MAX_PRONOUNS: usize = 128;
pub const MAX_REFERENTS: usize = 128;
pub const MAX_NAMING_PAIRS: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "detail", rename_all = "camelCase")]
pub enum ReferenceError {
    Invalid(String),
    Lexical(LexicalError),
    ForeignReference,
    ReferentUnavailable(ReferentId),
    NameUnavailable(LexemeId),
    MissingNamingBinding,
    MissingRole(DeicticRole),
    DeicticWordsDisabled,
    MissingContext,
    IdAlreadyUsed,
    Capacity,
    NoChange,
    PrefixMismatch,
    InvalidCompleteWord,
    FormTooLong,
    UnsupportedSpeechAct,
    ValencyMismatch,
    AnimateSubjectRequired,
    UnknownWord(String),
    MalformedSentence,
    AmbiguousSurface,
    AnalysisBudgetExhausted,
    InputTooLong,
}
impl From<LexicalError> for ReferenceError {
    fn from(error: LexicalError) -> Self {
        match error {
            LexicalError::AnalysisBudgetExhausted => Self::AnalysisBudgetExhausted,
            other => Self::Lexical(other),
        }
    }
}
impl std::fmt::Display for ReferenceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "reference language: {self:?}")
    }
}
impl std::error::Error for ReferenceError {}
pub(super) type R<T> = std::result::Result<T, ReferenceError>;
pub(super) fn invalid(message: impl Into<String>) -> ReferenceError {
    ReferenceError::Invalid(message.into())
}

/// Project-scoped vocabulary, without extending the frozen EntityId parser.
/// A parsed ID does not prove that a project has declared the referent.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferentId {
    project_id: ProjectId,
    key: String,
}
impl ReferentId {
    pub fn new(project_id: ProjectId, key: impl Into<String>) -> R<Self> {
        let key = key.into();
        if key.is_empty()
            || key.len() > 128
            || !key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            return Err(invalid(
                "referent key must be1..128 ASCII letters/digits/-/_",
            ));
        }
        Ok(Self { project_id, key })
    }
    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }
    pub fn key(&self) -> &str {
        &self.key
    }
}
impl<'de> Deserialize<'de> for ReferentId {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase", deny_unknown_fields)]
        struct Input {
            project_id: ProjectId,
            key: String,
        }
        let input = Input::deserialize(d)?;
        Self::new(input.project_id, input.key).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeicticRole {
    Speaker,
    Addressee,
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NamingBinding {
    pub name: LexemeId,
    pub referent: ReferentId,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ContextInput {
    #[serde(deserialize_with = "required_option")]
    pub speaker: Option<ReferentId>,
    #[serde(deserialize_with = "required_option")]
    pub addressee: Option<ReferentId>,
    pub names: Vec<NamingBinding>,
}
fn required_option<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> std::result::Result<Option<T>, D::Error> {
    Option::<T>::deserialize(d)
}

/// A checked pure input. `known` is caller-supplied; this is not a saved registry
/// or proof of declaration/reachability. Display metadata never enters it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceContext {
    project_id: ProjectId,
    input: ContextInput,
}
impl ReferenceContext {
    pub fn new(project_id: ProjectId, known: &[ReferentId], mut input: ContextInput) -> R<Self> {
        if known.len() > MAX_REFERENTS || input.names.len() > MAX_NAMING_PAIRS {
            return Err(ReferenceError::Capacity);
        }
        if known.iter().any(|r| r.project_id() != &project_id) {
            return Err(ReferenceError::ForeignReference);
        }
        let registry: std::collections::BTreeSet<_> = known.iter().collect();
        if registry.len() != known.len() {
            return Err(invalid("duplicate referent declaration input"));
        }
        for referent in input
            .speaker
            .iter()
            .chain(input.addressee.iter())
            .chain(input.names.iter().map(|pair| &pair.referent))
        {
            if referent.project_id() != &project_id {
                return Err(ReferenceError::ForeignReference);
            }
            if !registry.contains(referent) {
                return Err(ReferenceError::ReferentUnavailable(referent.clone()));
            }
        }
        input.names.sort();
        if input.names.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(invalid("duplicate naming pair"));
        }
        Ok(Self { project_id, input })
    }
    pub fn input(&self) -> &ContextInput {
        &self.input
    }
    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }
    pub(super) fn check_scope(&self, language: &ReferenceLanguage) -> R<()> {
        if self.project_id != language.project_id
            || self
                .input
                .names
                .iter()
                .any(|pair| pair.name.language_id() != language.lexical.language_id())
        {
            return Err(ReferenceError::ForeignReference);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Mention {
    Common {
        phrase: LexicalNounPhrase,
    },
    Named {
        name: LexemeId,
        referent: ReferentId,
    },
    Deictic {
        role: DeicticRole,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReferenceMeaning {
    pub subject: Mention,
    pub predicate: PredicateRef,
    #[serde(deserialize_with = "required_option")]
    pub object: Option<Mention>,
    pub tense: Tense,
    pub polarity: Polarity,
    pub speech_act: SpeechAct,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum NameFormation {
    Root { phones: Vec<Segment> },
    FromNominal { expression: NominalExpr },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CoinName {
    pub id: LexemeId,
    pub formation: NameFormation,
    pub animate: bool,
    pub label: String,
    pub definition: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeicticWordInput {
    pub id: LexemeId,
    pub phones: Vec<Segment>,
    pub animate: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeicticWords {
    pub speaker: DeicticWordInput,
    pub addressee: DeicticWordInput,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceWord {
    pub owner: LexemeId,
    pub birth: BirthContext,
    pub parts: Vec<Vec<Segment>>,
    pub canonical_spelling: String,
    pub spelling: String,
    pub traces: Vec<AbsoluteTrace>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ReferenceToken {
    Lexical {
        word: LexicalWord,
    },
    Name {
        word: ReferenceWord,
    },
    Deictic {
        role: DeicticRole,
        word: ReferenceWord,
    },
}
impl ReferenceToken {
    pub fn spelling(&self) -> &str {
        match self {
            Self::Lexical { word } => &word.spelling,
            Self::Name { word } | Self::Deictic { word, .. } => &word.spelling,
        }
    }
    pub fn phones(&self) -> Vec<Segment> {
        match self {
            Self::Lexical { word } => word.phones(),
            Self::Name { word } | Self::Deictic { word, .. } => {
                word.parts.iter().flatten().copied().collect()
            }
        }
    }
    pub fn segmentation(&self) -> String {
        match self {
            Self::Lexical { word } => word.segmentation(),
            Self::Name { word } | Self::Deictic { word, .. } => word
                .parts
                .iter()
                .map(|part| {
                    if part.is_empty() {
                        "Ø".into()
                    } else {
                        spell(part)
                    }
                })
                .collect::<Vec<_>>()
                .join("-"),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceUtterance {
    pub schema_version: &'static str,
    pub snapshot: String,
    pub meaning: ReferenceMeaning,
    pub context: ContextInput,
    pub subject_referent: Option<ReferentId>,
    pub object_referent: Option<ReferentId>,
    pub words: Vec<ReferenceToken>,
}
impl ReferenceUtterance {
    pub fn surface(&self) -> String {
        self.words
            .iter()
            .map(ReferenceToken::spelling)
            .collect::<Vec<_>>()
            .join(" ")
    }
    pub fn phonemic(&self) -> String {
        self.words
            .iter()
            .map(|word| spell(&word.phones()))
            .collect::<Vec<_>>()
            .join(" ")
    }
    pub fn segmentation(&self) -> String {
        self.words
            .iter()
            .map(ReferenceToken::segmentation)
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct BirthForm {
    pub id: LexemeId,
    pub birth: BirthContext,
    pub parts: Vec<Vec<Segment>>,
    pub canonical: String,
    pub animate: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NameRecord {
    pub request: CoinName,
    pub(super) form: BirthForm,
}
impl NameRecord {
    pub fn birth(&self) -> &BirthContext {
        &self.form.birth
    }
}
