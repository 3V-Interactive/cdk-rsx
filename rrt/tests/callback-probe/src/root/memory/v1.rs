use cdk_rsx_store::{ChildSlot};
#[cdk_rsx_store::memory(owner = crate::root, data = (), children = Children)]
pub struct Memory;
cdk_rsx_store::module_children! {
    pub struct Children {
        pub(crate) observer: ChildSlot<crate::memory::v1::Memory>,
        pub(crate) reactor_runtime: ChildSlot<cdk_rsx_reactor::memory::v1::RuntimeMemory>,
        pub(crate) reactor: ChildSlot<cdk_rsx_reactor::memory::v1::ReactorMemory>,
        pub(crate) takt_runtime: ChildSlot<cdk_rsx_takt::memory::v1::RuntimeMemory>,
        pub(crate) workflow: ChildSlot<cdk_rsx_takt::memory::v1::Workflow<u64,u32>>,
    }
}
