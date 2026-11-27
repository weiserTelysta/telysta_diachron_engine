//! Pure materialization proof for a future finite project validator. It is not
//! a loaded language, project authority hash, signature or scientific score.
use super::{
    history::{paradigm_kinds, paradigm_word_specs, SoundRule, SpellingMode},
    phonology::{Features, Segment},
    ExpressionGap, IdentityReport, Meaning, MorphKind, Noun, NounPhrase, Number, Polarity,
    Predicate, PreviewLanguage, ProfileId, SpeechAct, Tense, WordAnalysis,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{error::Error, fmt};

pub const MATERIALIZATION_PROOF_SCHEMA: &str = "telysta-finite-materialization-proof.v1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterializationProof {
    json: String,
    sha256: String,
}
impl MaterializationProof {
    pub fn json(&self) -> &str {
        &self.json
    }
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}
#[derive(Debug, PartialEq, Eq)]
pub enum ProofError {
    Expression(ExpressionGap),
    InconsistentReading,
}
impl fmt::Display for ProofError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "materialization proof error: {self:?}")
    }
}
impl Error for ProofError {}
impl From<ExpressionGap> for ProofError {
    fn from(gap: ExpressionGap) -> Self {
        Self::Expression(gap)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProofDocument<'a, F> {
    schema_version: &'static str,
    realization_algorithm: &'static str,
    analysis_algorithm: &'static str,
    history_algorithm: &'static str,
    ancestor: IdentityReport,
    rules: &'a [SoundRule],
    spelling_mode: SpellingMode,
    noun_frames: Vec<NounFrame>,
    predicate_frames: Vec<PredicateFrame>,
    segment_definitions: Vec<SegmentDefinition>,
    paradigms: Vec<F>,
    construction_witnesses: Vec<ConstructionProof>,
}
#[derive(Serialize)]
struct NounFrame {
    noun: Noun,
    animate: bool,
}
#[derive(Serialize)]
struct PredicateFrame {
    predicate: Predicate,
    transitive: bool,
}
#[derive(Serialize)]
struct SegmentDefinition {
    segment: Segment,
    features: Features,
    symbol: &'static str,
}
#[derive(Serialize)]
struct FormProof {
    slot: Vec<MorphKind>,
    surface: String,
    pronunciation: Vec<Segment>,
    analysis: WordAnalysis,
}
#[derive(Serialize)]
struct PhraseFormProof {
    slot: Vec<MorphKind>,
    surface: String,
    pronunciation_words: Vec<Vec<Segment>>,
    words: Vec<WordAnalysis>,
}
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum ReadingProof {
    Unique { meaning: Meaning },
    Ambiguous,
}
#[derive(Serialize)]
struct ConstructionProof {
    meaning: Meaning,
    surface: String,
    pronunciation: String,
    words: Vec<WordAnalysis>,
    reading: ReadingProof,
}

impl PreviewLanguage {
    /// Includes every finite inflectional slot, not just user-selected examples.
    /// Construction witnesses bind actual word order and analysis behavior;
    /// they do not replace the version contract or held-out capability tests.
    /// No project/language identity is inferred by this pure component hash.
    pub fn materialization_proof(&self) -> Result<MaterializationProof, ProofError> {
        if self.profile() == ProfileId::IsolatingSvoV1 {
            let paradigms = paradigm_kinds()
                .into_iter()
                .map(|slot| {
                    let words: Vec<_> = paradigm_word_specs(self.profile(), &slot)
                        .iter()
                        .map(|kinds| WordAnalysis::new(self, kinds))
                        .collect();
                    PhraseFormProof {
                        slot,
                        surface: words
                            .iter()
                            .map(WordAnalysis::surface)
                            .collect::<Vec<_>>()
                            .join(" "),
                        pronunciation_words: words.iter().map(WordAnalysis::segments).collect(),
                        words,
                    }
                })
                .collect();
            self.proof_document(paradigms)
        } else {
            let paradigms = paradigm_kinds()
                .into_iter()
                .map(|slot| {
                    let analysis = WordAnalysis::new(self, &slot);
                    FormProof {
                        slot,
                        surface: analysis.surface(),
                        pronunciation: analysis.segments(),
                        analysis,
                    }
                })
                .collect();
            self.proof_document(paradigms)
        }
    }

    fn proof_document<F: Serialize>(
        &self,
        paradigms: Vec<F>,
    ) -> Result<MaterializationProof, ProofError> {
        // Includes intermediate historical phones even if later rules delete them.
        let mut segments = if self.generation().is_some() {
            Segment::CONFIGURABLE_ALL.to_vec()
        } else {
            Segment::ALL.to_vec()
        };
        segments.sort();
        let mut constructions = Vec::new();
        for (subject, object) in [(Noun::Hunter, Noun::Child), (Noun::Child, Noun::Hunter)] {
            for predicate in Predicate::ALL {
                for number in [Number::Singular, Number::Plural] {
                    for polarity in [Polarity::Positive, Polarity::Negative] {
                        for tense in [Tense::Present, Tense::Past] {
                            let object_numbers = if self.profile() == ProfileId::IsolatingSvoV1
                                && predicate.is_transitive()
                            {
                                &[Number::Singular, Number::Plural][..]
                            } else {
                                &[Number::Singular][..]
                            };
                            for object_number in object_numbers {
                                let meaning = Meaning {
                                    subject: NounPhrase {
                                        noun: subject,
                                        number,
                                    },
                                    predicate,
                                    object: predicate.is_transitive().then_some(NounPhrase {
                                        noun: object,
                                        number: *object_number,
                                    }),
                                    polarity,
                                    tense,
                                    speech_act: SpeechAct::Statement,
                                };
                                let utterance = self.realize(&meaning)?;
                                let reading = match self.analyze(&utterance.surface()) {
                                    Ok(parsed) if parsed.meaning() == &meaning => {
                                        ReadingProof::Unique {
                                            meaning: parsed.meaning().clone(),
                                        }
                                    }
                                    Ok(_) => return Err(ProofError::InconsistentReading),
                                    Err(ExpressionGap::AmbiguousSurface) => ReadingProof::Ambiguous,
                                    Err(gap) => return Err(gap.into()),
                                };
                                constructions.push(ConstructionProof {
                                    meaning,
                                    surface: utterance.surface(),
                                    pronunciation: utterance.phonemic(),
                                    words: utterance.words().to_vec(),
                                    reading,
                                });
                            }
                        }
                    }
                }
            }
        }
        let document = ProofDocument {
            schema_version: self.materialization_schema(),
            realization_algorithm: self.profile().realization_algorithm(),
            analysis_algorithm: self.profile().analysis_algorithm(),
            history_algorithm: "telysta-word-history-snapshot.v1",
            ancestor: self.identity_report(),
            rules: &self.rules,
            spelling_mode: self.spelling_mode,
            noun_frames: Noun::ALL
                .into_iter()
                .map(|noun| NounFrame {
                    noun,
                    animate: noun.is_animate(),
                })
                .collect(),
            predicate_frames: Predicate::ALL
                .into_iter()
                .map(|predicate| PredicateFrame {
                    predicate,
                    transitive: predicate.is_transitive(),
                })
                .collect(),
            segment_definitions: segments
                .into_iter()
                .map(|segment| SegmentDefinition {
                    segment,
                    features: segment.features(),
                    symbol: segment.symbol(),
                })
                .collect(),
            paradigms,
            construction_witnesses: constructions,
        };
        let json = serde_json::to_string(&document).expect("closed materialization projection");
        let mut hash = Sha256::new();
        hash.update(self.materialization_schema().as_bytes());
        hash.update([0]);
        hash.update(json.as_bytes());
        Ok(MaterializationProof {
            json,
            sha256: format!("{:x}", hash.finalize()),
        })
    }
}
