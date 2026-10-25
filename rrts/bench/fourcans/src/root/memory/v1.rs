//! Complete actor root: immutable admitted configuration and opaque module owners.
use cdk_rsx::Principal;
use cdk_rsx_store::ChildSlot;
#[repr(C)]
#[derive(Clone, Copy, cdk_rsx_common::hylix::HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Data {
    pub(in crate::root) owner: Principal,
    pub(in crate::root) canister: Principal,
    pub(in crate::root) concurrent: u32,
    pub(in crate::root) settings: cdk_rsx_reactor::memory::v1::Settings,
}
cdk_rsx_store::module_children! {pub struct Children{
    pub(in crate::root) reactor_runtime:ChildSlot<cdk_rsx_reactor::memory::v1::RuntimeMemory>,
    pub(in crate::root) reactor:ChildSlot<cdk_rsx_reactor::memory::v1::ReactorMemory>,
    pub(in crate::root) rechain:ChildSlot<cdk_rsx_rechain::memory::v1::Memory>,
    pub(in crate::root) replay:ChildSlot<cdk_rsx_rechain::idempotency::memory::v1::Memory>,
    pub(in crate::root) work:ChildSlot<crate::ledger::memory::v1::Memory>,
    pub(in crate::root) config:ChildSlot<crate::config::memory::v1::Memory>,
    pub(in crate::root) admissions:ChildSlot<crate::admissions::memory::v1::Memory>,
    pub(in crate::root) flows:ChildSlot<crate::flows::memory::v1::Memory>,
}}
#[cdk_rsx_store::memory(owner = crate::root, children = Children, hylix, dependencies = [cdk_rsx_common::hylix::CARRIER_POLICY])]
pub struct Memory;
