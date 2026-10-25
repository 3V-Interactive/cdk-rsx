//! Root attachments and immutable startup configuration.
use cdk_rsx_collections::nyxus::NyxusData;
use cdk_rsx_store::{ChildSlot};
#[repr(C)]
#[derive(Clone, Copy, NyxusData)]
pub struct Data {
    pub(in crate::root) canister: cdk_rsx::Principal,
    pub(in crate::root) settings: cdk_rsx_reactor::memory::v1::Settings,
}
cdk_rsx_store::module_children! {pub struct Children{
 pub(in crate::root) runtime:ChildSlot<cdk_rsx_reactor::memory::v1::RuntimeMemory>,
 pub(in crate::root) reactor:ChildSlot<cdk_rsx_reactor::memory::v1::ReactorMemory>,
 pub(in crate::root) rechain:ChildSlot<cdk_rsx_rechain::memory::v1::Memory>,
 pub(in crate::root) counter:ChildSlot<crate::counter::memory::v1::Memory>,
 pub(in crate::root) objects:ChildSlot<crate::objects::memory::v1::Memory>,
}}
#[cdk_rsx_store::memory(owner = crate::root, children = Children)]
pub struct Memory;
