#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
pub struct Data {
    pub(in crate::counter) value: u64,
    #[cfg(feature = "bad-codec")]
    pub(in crate::counter) unexpected: u64,
}
cdk_rsx_store::module_children! { pub struct Children {
    pub(in crate::counter) leaf: cdk_rsx_store::ChildSlot<crate::leaf::memory::v1::Memory>,
} }
#[cdk_rsx_store::memory(owner = crate::counter, hylix, children = Children, dependencies = [if cfg!(feature = "bad-codec") { [0xff; 32] } else { [0; 32] }])]
pub struct Memory;
