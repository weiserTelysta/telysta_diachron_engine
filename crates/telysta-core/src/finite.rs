//! Validated, replayable finite projects (ADR-015). No filesystem authority lives
//! here: storage must verify raw object hashes and perform its own authority CAS.
//! The preview kernel remains the only language generator and evaluator.
mod branches;
mod model;
mod samples;
mod transaction;
pub use branches::{BranchId, BranchRecord};
pub use model::*;
pub use samples::*;
pub use transaction::*;
