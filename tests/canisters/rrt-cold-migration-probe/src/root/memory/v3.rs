//! Side-by-side alternative successor of root 1 with two independent owners.
use cdk_rsx_store::ChildSlot;
cdk_rsx_store::module_children! {
    pub struct Children {
        pub(in crate::root) reactor_runtime: ChildSlot<cdk_rsx_reactor::memory::RuntimeMemory>,
        pub(in crate::root) reactor: ChildSlot<cdk_rsx_reactor::memory::ReactorMemory>,
        pub(in crate::root) takt_runtime: ChildSlot<cdk_rsx_takt::memory::v1::RuntimeMemory>,
        pub(in crate::root) workflow: ChildSlot<cdk_rsx_takt::memory::v1::Workflow<u64, u32>>,
        pub(in crate::root) workflow_v2: ChildSlot<cdk_rsx_takt::memory::v1::Workflow<u128, u32>>,
    }
}
#[cdk_rsx_store::memory(
    owner = crate::root, data = (), children = Children,
    dependencies = [
        crate::flows::v1::CONTRACT,
        crate::flows::v2::CONTRACT,
        crate::configuration::v2::CONTRACT,
    ]
)]
pub struct Memory;
