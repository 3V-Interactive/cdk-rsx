//! Identical public fixture operations over checked and handwritten storage.
#[cfg(not(feature = "manual"))]
#[path = "ashroot_driver.rs"]
mod implementation;
#[cfg(feature = "manual")]
#[path = "manual.rs"]
mod implementation;
pub use implementation::{Memory, Probe, create};
#[cfg(not(feature = "manual"))]
pub type SourceMemory = ashroot::Memory<crate::schema::v1::Fleet>;
#[cfg(feature = "manual")]
pub type SourceMemory = implementation::Memory;
#[cfg(feature = "mixed")]
pub use implementation::minima_root;
