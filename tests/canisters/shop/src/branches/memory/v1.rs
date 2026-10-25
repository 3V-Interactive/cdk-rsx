//! Complete persisted branches contract; parents see only Memory.
cdk_rsx_store::module_children! {
 pub struct Children {pub(in crate::branches) items:cdk_rsx_store::ChildMap<u64,crate::inventory::memory::v1::Memory>}
}

#[cdk_rsx_store::memory(owner = crate::branches, data = (), children = Children)]
pub struct Memory;
