//! Zero-IO deterministic open linguistic kernel for Telysta v3.0.

pub mod diagnostic;
pub mod entity;
pub mod id;
pub mod rng;

pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
