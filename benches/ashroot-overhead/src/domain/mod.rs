//! Owner-private matched implementations; the role is selected at compilation.
#[cfg(not(feature = "reference"))]
#[path = "checked/mod.rs"]
pub mod implementation;
#[cfg(feature = "reference")]
#[path = "reference/mod.rs"]
pub mod implementation;

pub use implementation::Resources;
#[cfg(feature = "minima")]
pub use implementation::minima_root;
pub use implementation::{Bench, Memory, create};
