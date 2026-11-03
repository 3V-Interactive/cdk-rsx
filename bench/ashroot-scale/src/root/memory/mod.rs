pub mod v1;
pub use v1::Memory;
pub(super) use v1::KEY;
#[derive(Clone,cdk_rsx_engine_nyxus::NyxusData)]
pub struct Data {
    #[cfg(feature="minima")]
    pub minima:Option<cdk_rsx_engine_minima::Root>,
}
