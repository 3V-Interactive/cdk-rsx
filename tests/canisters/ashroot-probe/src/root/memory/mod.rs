pub mod v1;
#[cfg(feature = "v2")]
pub mod v2;
#[cfg(feature = "v3")]
pub mod v3;
#[cfg(not(feature = "v2"))]
pub use v1 as current;
#[cfg(all(feature = "v2", not(feature = "v3")))]
pub use v2 as current;
#[cfg(feature = "v3")]
pub use v3 as current;
