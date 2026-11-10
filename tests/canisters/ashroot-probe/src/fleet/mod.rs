//! Domain service over private managed tables or the handwritten control.
#[cfg(not(feature = "manual"))]
#[path = "checked.rs"]
mod implementation;
#[cfg(feature = "manual")]
#[path = "manual.rs"]
mod implementation;
pub mod memory;
pub use implementation::{Memory, Probe, create};
#[cfg(not(feature = "manual"))]
pub type SourceMemory = cdk_rsx_ashroot::Memory<crate::fleet::memory::v1::Fleet>;
#[cfg(feature = "manual")]
pub type SourceMemory = implementation::Memory;
#[cfg(feature = "mixed")]
pub use implementation::minima_root;
