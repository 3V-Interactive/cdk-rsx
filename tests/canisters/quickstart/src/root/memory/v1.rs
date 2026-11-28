//! The root pins this exact scores version and owns its attachment.
cdk_rsx_store::module_memory! {
    owner = crate::root,
    data = (),
    dependencies = [];
    pub struct Memory;
    pub struct Children {
        pub(in crate::root) scores: crate::scores::memory::v1::Memory,
    }
}
