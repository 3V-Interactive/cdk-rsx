cdk_rsx_store::module_children! { pub struct Children {
    pub(in crate::root) tables: cdk_rsx_store::ChildSlot<crate::tables::memory::v1::Memory>,
    pub(in crate::root) sketches: cdk_rsx_store::ChildSlot<crate::sketches::memory::v1::Memory>,
} }
#[cdk_rsx_store::memory(owner = crate::root, data = (), children = Children)]
pub struct Memory;
