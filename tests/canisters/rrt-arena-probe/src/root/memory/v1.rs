use cdk_rsx_collections::nyxus::{NyxusData, Vec};
#[repr(C)]
#[derive(NyxusData)]
pub struct State {
    pub(in crate::root) value: u64,
    pub(in crate::root) values: Vec<u64>,
    pub(in crate::root) fail_upgrade: bool,
    #[cfg(feature = "incompatible-layout")]
    pub(in crate::root) incompatible: u64,
}
cdk_rsx_store::module_children! {
    pub struct Children {
        pub(in crate::root) items:cdk_rsx_store::ChildMap<u64,crate::leaf::memory::v1::Memory>,
        pub(in crate::root) branch:cdk_rsx_store::ChildSlot<crate::branch::memory::v1::Memory>,
        pub(in crate::root) scratch:cdk_rsx_store::ChildSlot<crate::branch::memory::v1::Memory>,
    }
}
#[cdk_rsx_store::memory(owner = crate::root, data = State, children = Children)]
pub struct Memory;
