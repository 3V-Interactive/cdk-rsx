//! Select the complete current world memory contract in one place.
// This module has only a first version; add v2 when its schema actually changes.
pub mod v1;
pub use v1 as current;
