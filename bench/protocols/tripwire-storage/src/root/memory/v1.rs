cdk_rsx_store::module_children! {
    pub struct Children {
        pub(in crate::root) heap: cdk_rsx_store::ChildSlot<crate::heap::memory::v1::Memory>,
        pub(in crate::root) stable: cdk_rsx_store::ChildSlot<crate::stable::memory::v1::Memory>,
    }
}
#[cdk_rsx_store::memory(owner = crate::root, data = (), children = Children)]
pub struct Memory;
