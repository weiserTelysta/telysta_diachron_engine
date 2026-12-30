//! Stable entity identities independent of display spelling, gloss, or locale.

use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

macro_rules! define_id {
    ($name:ident, $prefix:literal) => {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            pub fn new(raw: impl Into<String>) -> Result<Self, String> {
                let raw = raw.into();
                if raw.is_empty() || raw.len() > 128 || raw.trim() != raw {
                    return Err(format!("invalid {}: {raw:?}", stringify!($name)));
                }
                Ok(Self(raw))
            }

            pub fn generate() -> Self {
                Self(format!("{}_{}", $prefix, Uuid::new_v4().simple()))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

define_id!(ProjectId, "prj");
define_id!(LectId, "lct");
define_id!(StageId, "stg");
define_id!(EventId, "evt");
define_id!(LexemeId, "lex");
define_id!(SenseId, "sns");
define_id!(ReferentId, "ref");
define_id!(DocumentId, "doc");
define_id!(BlockId, "blk");
define_id!(OccurrenceId, "occ");
define_id!(RevisionId, "rev");
define_id!(OperationId, "op");
define_id!(ConstraintId, "cst");
define_id!(EditionId, "ed");
define_id!(RuleId, "rul");
define_id!(CandidateId, "cnd");
define_id!(WatchId, "wat");
