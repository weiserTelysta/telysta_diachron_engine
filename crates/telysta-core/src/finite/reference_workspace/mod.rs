//! ADR-018 immutable workspace reducer. Only the future finite transaction may
//! attach it to accepted project objects. No alternate persistence/publication.
mod registry;
mod scenes;
#[cfg(test)]
mod tests;
use super::{canon::DecisionContext, model::*, samples::*};
use crate::{
    execution_identity::ProjectId,
    preview::lexical::reference::{ContextInput, ReferenceContext, ReferentId},
};
pub use registry::*;
pub use scenes::*;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub(super) const WORKSPACE_SCHEMA: &str = "telysta-finite-reference-workspace.v1";
pub(super) const CONTEXT_SCHEMA: &str = "telysta-reference-context-snapshot.v1";
pub(super) const MAX_REFERENTS: usize = 128;
pub(super) const MAX_REFERENT_REVISIONS: usize = 256;
pub(super) const MAX_SCENES: usize = 16;
pub(super) const MAX_SCENE_REVISIONS: usize = 64;
pub(super) const MAX_LINES: usize = 256;
pub(super) const MAX_SCENE_LINES: usize = 16;
pub(super) const MAX_SCENE_SOURCES: usize = 128;

macro_rules! project_id {
    ($name:ident) => {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
        #[serde(rename_all = "camelCase")]
        pub struct $name {
            project_id: ProjectId,
            key: String,
        }
        impl $name {
            pub fn new(project_id: ProjectId, key: impl Into<String>) -> Result<Self, FiniteError> {
                let key = key.into();
                if key.is_empty()
                    || key.len() > 128
                    || !key
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
                {
                    return Err(invalid(concat!(
                        stringify!($name),
                        " key must be1..128 ASCII letters/digits/-/_"
                    )));
                }
                Ok(Self { project_id, key })
            }
            pub fn project_id(&self) -> &ProjectId {
                &self.project_id
            }
        }
        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                #[derive(Deserialize)]
                #[serde(rename_all = "camelCase", deny_unknown_fields)]
                struct Input {
                    project_id: ProjectId,
                    key: String,
                }
                let v = Input::deserialize(d)?;
                Self::new(v.project_id, v.key).map_err(serde::de::Error::custom)
            }
        }
    };
}
project_id!(SceneId);
project_id!(LineId);

macro_rules! revision_id {
    ($name:ident) => {
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(ObjectHash);
        impl $name {
            fn calculate<T: Serialize>(name: &str, body: &T) -> Self {
                Self(ObjectHash::parse(domain(name, body)).expect("SHA256"))
            }
        }
    };
}
revision_id!(ReferentRevisionId);
revision_id!(SceneRevisionId);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReferenceWorkspace {
    schema_version: String,
    project_id: ProjectId,
    referents: Vec<ReferentRevision>,
    scenes: Vec<SceneRevision>,
    sources: Vec<SampleRecord>,
}
impl ReferenceWorkspace {
    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }
    pub fn referent_revisions(&self) -> &[ReferentRevision] {
        &self.referents
    }
    pub fn scene_revisions(&self) -> &[SceneRevision] {
        &self.scenes
    }
    pub fn retained_sources(&self) -> &[SampleRecord] {
        &self.sources
    }
    pub(super) fn verify_extension_of(&self, prior: &Self) -> Result<(), FiniteError> {
        if self.project_id != prior.project_id
            || !self.referents.starts_with(&prior.referents)
            || !self.scenes.starts_with(&prior.scenes)
            || !self.sources.starts_with(&prior.sources)
        {
            return Err(FiniteError::PrefixMismatch);
        }
        Ok(())
    }
    pub(super) fn empty(project_id: ProjectId) -> Self {
        Self {
            schema_version: WORKSPACE_SCHEMA.into(),
            project_id,
            referents: vec![],
            scenes: vec![],
            sources: vec![],
        }
    }
    pub(super) fn object(&self) -> CanonicalObject {
        CanonicalObject::new(self)
    }
    pub(super) fn check_context(&self, at: &DecisionContext) -> Result<(), FiniteError> {
        text(&at.reason, "reference decision author reason", 2048)
    }
}
