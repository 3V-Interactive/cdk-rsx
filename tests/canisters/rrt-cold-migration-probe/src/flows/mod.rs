pub mod v1;
#[cfg(feature = "revision2")]
pub mod v2;
#[cfg(not(feature = "revision2"))]
pub use v1::{Flow as Current, input};
#[cfg(feature = "revision2")]
pub use v2::{Flow as Current, input};
pub type Data = <Current as cdk_rsx_takt::Definition>::Data;
