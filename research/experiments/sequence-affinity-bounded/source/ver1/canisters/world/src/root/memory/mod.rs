//! Select the complete current actor-root contract in one place.
// This root has only a first version; add v2 when its composition actually changes.
pub mod v1;
pub use v1 as current;
