cdk_rsx_store::module_children! {
    pub struct Children {
        pub(in crate::root) bench: cdk_rsx_store::ChildSlot<crate::driver::memory::v1::Memory>,
    }
}
#[cdk_rsx_store::memory(owner = crate::root, data = (), children = Children)]
pub struct Memory;
