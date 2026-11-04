//! Closed, versioned creative profiles. A profile identity is not permission to
//! reinterpret an existing project or a claim of natural-language universality.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProfileId {
    #[serde(rename = "telysta-preview-agglutinative.v1")]
    AgglutinativeV1,
    #[serde(rename = "telysta-isolating-svo.v1")]
    IsolatingSvoV1,
}
impl ProfileId {
    pub fn parse(value: &str) -> Result<Self, &'static str> {
        match value {
            super::PROFILE => Ok(Self::AgglutinativeV1),
            "telysta-isolating-svo.v1" => Ok(Self::IsolatingSvoV1),
            _ => Err("unsupported versioned language profile"),
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AgglutinativeV1 => super::PROFILE,
            Self::IsolatingSvoV1 => "telysta-isolating-svo.v1",
        }
    }
    pub fn lexicon_rng_path(self) -> &'static str {
        match self {
            Self::AgglutinativeV1 => super::LEXICON_RNG_PATH,
            Self::IsolatingSvoV1 => "preview.isolating_svo_v1.lexicon",
        }
    }
    pub fn materialization_schema(self) -> &'static str {
        match self {
            Self::AgglutinativeV1 => super::proof::MATERIALIZATION_PROOF_SCHEMA,
            Self::IsolatingSvoV1 => "telysta-finite-materialization-proof.v2",
        }
    }
    pub fn grammar_algorithm(self) -> &'static str {
        match self {
            Self::AgglutinativeV1 => "telysta-finite-grammar.v1",
            Self::IsolatingSvoV1 => "telysta-finite-grammar.isolating-svo.v1",
        }
    }
    pub fn realization_algorithm(self) -> &'static str {
        match self {
            Self::AgglutinativeV1 => "telysta-finite-realization.v1",
            Self::IsolatingSvoV1 => "telysta-finite-realization.isolating-svo.v1",
        }
    }
    pub fn analysis_algorithm(self) -> &'static str {
        match self {
            Self::AgglutinativeV1 => "telysta-finite-analysis.v2",
            Self::IsolatingSvoV1 => "telysta-finite-analysis.isolating-svo.v1",
        }
    }
}
