cdk_rsx_store::module_children! { pub struct Children {
    pub(in crate::root) counter: cdk_rsx_store::ChildSlot<crate::counter::memory::v1::Memory>,
    pub(in crate::root) records: cdk_rsx_store::ChildSlot<crate::records::memory::v1::Memory>,
} }
#[cdk_rsx_store::memory(owner = crate::root, data = (), children = Children)]
pub struct Memory;
