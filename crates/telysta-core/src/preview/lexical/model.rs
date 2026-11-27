use super::super::{history::*, phonology::Segment, *};
use crate::{
    finite::{BranchId, FiniteLexemeId, HistoryHead, LanguageId},
    identity::{EntityId, EntityKind},
};
use serde::{Deserialize, Deserializer, Serialize};

pub const KERNEL: &str = "telysta-word-formation.v1";
pub const SNAPSHOT: &str = "telysta-lexical-snapshot.v1";
pub const MAX_LEXEMES: usize = 128;
pub const MAX_SENSES: usize = 128;
pub const MAX_DEPTH: usize = 8;
pub const ANALYSIS_BUDGET: usize = 65_536;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "detail", rename_all = "camelCase")]
pub enum LexicalError {
    Invalid(String),
    ForeignReference,
    SenseUnavailableAtHead(SenseRef),
    LexemeUnavailableAtHead(LexemeRef),
    LexicalLayerNotEnabled,
    NounRequired,
    PredicateRequired,
    IdAlreadyUsed,
    Capacity,
    FormationDepth,
    FormTooLong,
    InvalidCompleteWord,
    PrefixMismatch,
    UnsupportedHistory,
    UnsupportedSpeechAct,
    ValencyMismatch,
    AnimateSubjectRequired,
    InputTooLong,
    MalformedSentence,
    AmbiguousSurface,
    AnalysisBudgetExhausted,
}
impl std::fmt::Display for LexicalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "lexical: {self:?}")
    }
}
impl std::error::Error for LexicalError {}
pub(super) type Result<T> = std::result::Result<T, LexicalError>;
pub(super) fn invalid(s: impl Into<String>) -> LexicalError {
    LexicalError::Invalid(s.into())
}

macro_rules! scoped_id {
    ($name:ident, $kind:ident) => {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
        #[serde(rename_all = "camelCase")]
        pub struct $name {
            language_id: LanguageId,
            id: EntityId,
        }
        impl $name {
            /// A non-display key scoped to the language, never a spelling/gloss.
            pub fn new(language_id: LanguageId, stable_key: &str) -> Result<Self> {
                if stable_key.is_empty()
                    || stable_key.len() > 128
                    || !stable_key
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
                {
                    return Err(invalid("stable key must be1..128 ASCII letters/digits/-/_"));
                }
                let namespace =
                    EntityId::parse(language_id.as_str()).map_err(|e| invalid(e.to_string()))?;
                Ok(Self {
                    language_id,
                    id: EntityId::derive(EntityKind::$kind, &namespace, stable_key),
                })
            }
            pub fn language_id(&self) -> &LanguageId {
                &self.language_id
            }
            pub fn entity_id(&self) -> &EntityId {
                &self.id
            }
        }
        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
                #[derive(Deserialize)]
                #[serde(rename_all = "camelCase", deny_unknown_fields)]
                struct Wire {
                    language_id: LanguageId,
                    id: EntityId,
                }
                let wire = Wire::deserialize(d)?;
                if wire.id.kind() != EntityKind::$kind {
                    return Err(serde::de::Error::custom("wrong entity kind"));
                }
                Ok(Self {
                    language_id: wire.language_id,
                    id: wire.id,
                })
            }
        }
    };
}
scoped_id!(LexemeId, Lexeme);
scoped_id!(SenseId, Sense);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum LexemeRef {
    Builtin { id: FiniteLexemeId },
    Authored { id: LexemeId },
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum SenseRef {
    Builtin { id: FiniteLexemeId },
    Authored { id: SenseId },
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PredicateRef(pub FiniteLexemeId);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum NominalExpr {
    Sense { sense: SenseRef },
    MadeOf { head: SenseRef, material: SenseRef },
    SubjectParticipantOf { predicate: PredicateRef },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LexicalNounPhrase {
    pub nominal: NominalExpr,
    pub number: Number,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LexicalMeaning {
    pub subject: LexicalNounPhrase,
    pub predicate: PredicateRef,
    pub object: Option<LexicalNounPhrase>,
    pub polarity: Polarity,
    pub tense: Tense,
    pub speech_act: SpeechAct,
}
/// Declared formation context; the future finite aggregate must verify that
/// head/branch belong to its accepted graph. This pure kernel grants no lease,
/// project authority or report-import capability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FormationPoint {
    pub head: HistoryHead,
    pub branch: BranchId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Formation {
    Root { phones: Vec<Segment>, animate: bool },
    MadeOf { head: SenseRef, material: SenseRef },
    SubjectParticipantOf { predicate: PredicateRef },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CoinNoun {
    pub lexeme_id: LexemeId,
    pub sense_id: SenseId,
    pub formation: Formation,
    pub label: String,
    pub definition: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AddNounSense {
    pub id: SenseId,
    pub owner: LexemeRef,
    pub label: String,
    pub definition: String,
    pub animate: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SenseMeaning {
    Atomic {},
    MadeOf { head: SenseRef, material: SenseRef },
    SubjectParticipantOf { predicate: PredicateRef },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SenseRecord {
    pub id: SenseId,
    pub owner: LexemeRef,
    pub meaning: SenseMeaning,
    pub label: String,
    pub definition: String,
    pub animate: bool,
    pub at: FormationPoint,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BirthContext {
    pub at: FormationPoint,
    pub rule_prefix: Vec<SoundRule>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SourceRole {
    Root,
    Material,
    Head,
    Predicate,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Contribution {
    Root {
        owner: LexemeRef,
    },
    Source {
        sense: Option<SenseRef>,
        predicate: Option<PredicateRef>,
        role: SourceRole,
    },
    Number {
        number: Number,
    },
    Nominalizer {
        morpheme: EntityId,
        construction: EntityId,
    },
    Legacy {
        contribution: MorphKind,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LexicalPart {
    pub contribution: Contribution,
    pub phones: Vec<Segment>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AbsoluteTrace {
    pub step: usize,
    pub trace: RuleTrace,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum WordOrigin {
    Builtin {},
    Dictionary {
        owner: LexemeId,
        birth: BirthContext,
        number: Number,
    },
    Productive {
        expression: NominalExpr,
        snapshot: String,
        number: Number,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LexicalWord {
    pub parts: Vec<LexicalPart>,
    pub canonical_spelling: String,
    pub spelling: String,
    pub traces: Vec<AbsoluteTrace>,
    pub origin: WordOrigin,
}
impl LexicalWord {
    pub fn phones(&self) -> Vec<Segment> {
        self.parts
            .iter()
            .flat_map(|p| p.phones.iter().copied())
            .collect()
    }
    pub fn phonemic(&self) -> String {
        super::super::phonology::spell(&self.phones())
    }
    pub fn segmentation(&self) -> String {
        self.parts
            .iter()
            .map(|p| {
                if p.phones.is_empty() {
                    "Ø".into()
                } else {
                    super::super::phonology::spell(&p.phones)
                }
            })
            .collect::<Vec<_>>()
            .join("-")
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LexicalUtterance {
    pub schema_version: &'static str,
    pub snapshot: String,
    pub meaning: LexicalMeaning,
    pub words: Vec<LexicalWord>,
}
impl LexicalUtterance {
    pub fn surface(&self) -> String {
        self.words
            .iter()
            .map(|w| w.spelling.clone())
            .collect::<Vec<_>>()
            .join(" ")
    }
    pub fn phonemic(&self) -> String {
        self.words
            .iter()
            .map(LexicalWord::phonemic)
            .collect::<Vec<_>>()
            .join(" ")
    }
    pub fn segmentation(&self) -> String {
        self.words
            .iter()
            .map(LexicalWord::segmentation)
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct BirthWord {
    pub parts: Vec<LexicalPart>,
    pub canonical_spelling: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct Forms {
    pub singular: Vec<BirthWord>,
    pub plural: Vec<BirthWord>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Entry {
    pub id: LexemeId,
    pub birth: BirthContext,
    pub formation: Formation,
    pub depth: usize,
    pub forms: Forms,
}
