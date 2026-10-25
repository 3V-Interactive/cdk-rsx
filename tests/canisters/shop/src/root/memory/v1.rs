//! Complete persisted root contract; parents see only Memory.
cdk_rsx_store::module_children! {
 pub struct Children{
  pub(in crate::root) branches:cdk_rsx_store::ChildSlot<crate::branches::memory::v1::Memory>,
  pub(in crate::root) settings:cdk_rsx_store::ChildSlot<crate::settings::memory::v1::Memory>,
 }
}

#[cdk_rsx_store::memory(owner = crate::root, data = (), children = Children)]
pub struct Memory;
