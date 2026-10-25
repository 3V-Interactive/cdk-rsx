//! Select the complete current inventory memory contract in one place.
pub mod v1;
#[cfg(feature = "revision-two")]
pub mod v2;
#[cfg(not(feature = "revision-two"))]
pub use v1 as current;
#[cfg(feature = "revision-two")]
pub use v2 as current;
