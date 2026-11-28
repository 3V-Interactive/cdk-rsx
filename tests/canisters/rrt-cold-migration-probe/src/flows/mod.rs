pub mod v1;
#[cfg(feature = "revision2")]
pub mod v2;
#[cfg(any(not(feature = "revision2"), feature = "side-by-side"))]
pub use v1::{Flow as Current, input};
#[cfg(all(feature = "revision2", not(feature = "side-by-side")))]
pub use v2::{Flow as Current, input};
pub type Data = <Current as cdk_rsx_takt::Definition>::Data;
