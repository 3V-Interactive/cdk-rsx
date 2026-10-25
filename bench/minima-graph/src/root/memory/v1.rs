cdk_rsx_store::module_children! {
    pub struct Children {
        pub(in crate::root) lab: cdk_rsx_store::ChildSlot<crate::lab::memory::v1::Memory>,
    }
}
#[cdk_rsx_store::memory(owner = crate::root, data = (), children = Children)]
pub struct Memory;
