//! The root pins this exact counters version and owns its attachment.
cdk_rsx_store::module_children! {
    pub struct Children {
        pub(in crate::root) counters: cdk_rsx_store::ChildSlot<crate::counters::memory::v1::Memory>,
    }
}
#[cdk_rsx_store::memory(owner = crate::root, data = (), children = Children)]
pub struct Memory;
