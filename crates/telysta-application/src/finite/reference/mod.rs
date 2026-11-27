//! Full saved Reference relation and workspace projections; no second writer.
mod catalog;
mod compare;
mod manual;
mod model;
mod projection;
mod read;
#[cfg(test)]
mod tests;
mod workspace;
use super::{lexical, FiniteApplicationError as Error};
pub use model::*;
use projection::{evaluate, evaluate_source, snapshot};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use telysta_core::{
    finite::*,
    preview::{
        history::{SoundRule, SpellingMode},
        lexical::{reference::*, *},
        phonology::Segment,
        Lexeme, Meaning, Number, Tense, Utterance,
    },
};
use telysta_storage::finite::LoadedFiniteProject;
type Result<T> = std::result::Result<T, Error>;
fn invalid(error: impl ToString) -> Error {
    Error::new("invalid_reference_query", error.to_string())
}
#[cfg(test)]
pub(super) fn project(loaded: &LoadedFiniteProject) -> Result<ProjectReport> {
    workspace::project(loaded)
}
#[cfg(test)]
pub(super) fn compare_branches(
    loaded: &LoadedFiniteProject,
    other: &BranchId,
    input: &SampleInput,
) -> Result<Comparison> {
    compare::branches(loaded, other, input)
}
#[cfg(test)]
pub(super) fn preview_change(
    loaded: &LoadedFiniteProject,
    request: FiniteRequest,
    witness: Option<&SampleInput>,
) -> Result<Impact> {
    compare::impact(loaded, request, witness)
}
pub const REQUEST_SCHEMA: &str = "telysta-finite-project-request.v6";
pub(super) use compare::validate_request as validate_preview_request;
pub(super) use read::{legacy_comparison, legacy_impact};
pub(super) use read::{read, response};
