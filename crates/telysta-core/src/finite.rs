//! Validated, replayable finite projects (ADR-015). No filesystem authority lives
//! here: storage must verify raw object hashes and perform its own authority CAS.
//! The preview kernel remains the only language generator and evaluator.
mod branches;
mod canon;
mod lexical;
mod model;
mod reference;
mod reference_workspace;
mod samples;
mod transaction;
pub use branches::{BranchId, BranchRecord};
pub use canon::{
    source_hash as canon_source_hash, CanonBinding, CanonDecision, CanonId, CanonJournal,
    Confirmation, DecisionContext,
};
pub use lexical::LexicalContract;
pub use model::*;
pub use reference::{ReferenceContract, ReferenceWorkspaceAction};
pub use reference_workspace::{
    ContextSnapshot, LineId, NewSceneSource, ReferenceWorkspace, ReferentRevision,
    ReferentRevisionId, SaveScene, SceneId, SceneLine, SceneLineRequest, SceneRevision,
    SceneRevisionId, SceneSource,
};
pub use samples::*;
pub use transaction::*;
