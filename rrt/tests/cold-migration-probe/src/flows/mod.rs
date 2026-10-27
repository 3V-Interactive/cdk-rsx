pub mod v1;
pub mod v2;
#[cfg(not(feature = "revision2"))]
pub use v1::Flow as Current;
#[cfg(feature = "revision2")]
pub use v2::Flow as Current;
pub type Data = <Current as cdk_rsx_takt::Definition>::Data;
#[cfg(not(feature = "revision2"))]
pub fn input(at: u64) -> Data {
    at
}
#[cfg(feature = "revision2")]
pub fn input(at: u64) -> Data {
    u128::from(at) + 7
}
