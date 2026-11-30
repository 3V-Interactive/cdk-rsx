//! The root owns the attachment and pins the exact counter version.
cdk_rsx_store::module_memory! {
    owner = crate::root,
    data = (),
    dependencies = [];
    pub struct Memory;
    pub struct Children {
        pub(in crate::root) counter: crate::counter::memory::v1::Memory,
    }
}
