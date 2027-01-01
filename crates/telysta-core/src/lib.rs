//! Zero-IO deterministic open linguistic kernel for Telysta v3.0.

pub mod choices;
pub mod diagnostic;
pub mod entity;
pub mod history;
pub mod id;
pub mod linked;
pub mod morphology;
pub mod phonology;
pub mod rng;
pub mod sound_change;
pub mod variant;

pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
