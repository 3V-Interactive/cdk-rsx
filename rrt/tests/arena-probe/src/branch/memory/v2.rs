use cdk_rsx_collections::nyxus::NyxusData;
#[repr(C)]
#[derive(NyxusData)]
pub struct State {
    pub(in crate::branch) value: u64,
    pub(in crate::branch) added: u64,
}
cdk_rsx_store::module_children! {
    pub struct Children {
        pub(in crate::branch) leaf:cdk_rsx_store::ChildSlot<crate::leaf::memory::v2::Memory>,
        pub(in crate::branch) nested:cdk_rsx_store::ChildSlot<Memory>,
    }
}
#[cdk_rsx_store::memory(owner = crate::branch, data = State, children = Children)]
pub struct Memory;
