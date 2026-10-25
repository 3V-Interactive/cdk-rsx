//! Complete owning composition for one shared Takt runtime and seven engines.
use cdk_rsx_store::ChildSlot;
#[repr(C)]
#[derive(cdk_rsx_common::hylix::HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Data {
    pub(in crate::flows) concurrent: u32,
}
cdk_rsx_store::module_children! {pub struct Children{
    pub(in crate::flows) runtime:ChildSlot<cdk_rsx_takt::memory::v1::RuntimeMemory>,
    pub(in crate::flows) local:ChildSlot<crate::workflows::local::memory::v1::Memory>,
    pub(in crate::flows) parallel:ChildSlot<crate::workflows::parallel::memory::v1::Memory>,
    pub(in crate::flows) sequence:ChildSlot<crate::workflows::sequence::memory::v1::Memory>,
    pub(in crate::flows) scheduled:ChildSlot<crate::workflows::scheduled::memory::v1::Memory>,
    pub(in crate::flows) child:ChildSlot<crate::workflows::child::memory::v1::Memory>,
    pub(in crate::flows) fanout:ChildSlot<crate::workflows::fanout::memory::v1::Memory>,
    pub(in crate::flows) relay:ChildSlot<crate::workflows::relay::memory::v1::Memory>,
}}
#[cdk_rsx_store::memory(owner = crate::flows, children = Children, hylix, dependencies = [cdk_rsx_common::hylix::CARRIER_POLICY])]
pub struct Memory;
