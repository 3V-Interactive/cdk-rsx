//! Immutable configuration and opaque owned child attachments.
use cdk_rsx_collections::nyxus::NyxusData;
use cdk_rsx_store::{ChildSlot};
#[repr(C)]
#[derive(Clone, Copy, NyxusData)]
pub struct Data {
    pub(in crate::root) owner: cdk_rsx::Principal,
    pub(in crate::root) canister: cdk_rsx::Principal,
    pub(in crate::root) concurrent: u32,
    pub(in crate::root) settings: cdk_rsx_reactor::memory::v1::Settings,
}
cdk_rsx_store::module_children! {pub struct Children{
 pub(in crate::root) runtime:ChildSlot<cdk_rsx_reactor::memory::v1::RuntimeMemory>,
 pub(in crate::root) reactor:ChildSlot<cdk_rsx_reactor::memory::v1::ReactorMemory>,
 pub(in crate::root) rechain:ChildSlot<cdk_rsx_rechain::memory::v1::Memory>,
 pub(in crate::root) flow:ChildSlot<cdk_rsx_takt::memory::v1::RuntimeMemory>,
 pub(in crate::root) chat:ChildSlot<crate::chat::memory::v1::Memory>,
 pub(in crate::root) send:ChildSlot<crate::workflows::send::memory::v1::Memory>,
}}
#[cdk_rsx_store::memory(owner = crate::root, children = Children)]
pub struct Memory;
