pub mod v1;
#[cfg(feature="v2")]pub mod v2;
#[cfg(not(feature="v2"))]pub use v1 as current;
#[cfg(feature="v2")]pub use v2 as current;
pub use current::Memory;
pub(super) use current::KEY;
#[derive(Clone,cdk_rsx_engine_nyxus::NyxusData)]
pub struct Data {
    #[cfg(feature="minima")]
    pub minima:Option<cdk_rsx_engine_minima::Root>,
}
