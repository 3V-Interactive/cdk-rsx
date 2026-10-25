pub type Data = ();
cdk_rsx_store::module_children! {
    pub struct Children {
        pub(in crate::root) scores: cdk_rsx_store::ChildSlot<crate::scores::memory::v1::Memory>,
    }
}
#[cdk_rsx_store::memory(owner = crate::root, children = Children)]
pub struct Memory;
