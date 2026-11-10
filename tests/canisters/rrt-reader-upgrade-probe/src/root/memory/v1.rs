use cdk_rsx_store::ChildSlot;

cdk_rsx_store::module_children! {
    pub struct Children {
        pub(in crate::root) observer: ChildSlot<crate::observer::memory::v1::Memory>,
        pub(in crate::root) runtime: ChildSlot<cdk_rsx_reactor::memory::v1::RuntimeMemory>,
        pub(in crate::root) reactor: ChildSlot<cdk_rsx_reactor::memory::v1::ReactorMemory>,
    }
}
#[cdk_rsx_store::memory(owner = crate::root, data = (), children = Children)]
pub struct Memory;
