cdk_rsx_store::module_memory! {
    owner = crate::root,
    data = (),
    dependencies = [];
    pub struct Memory;
    pub struct Children {
        pub(in crate::root) source: crate::accounts::memory::v1::Memory,
        pub(in crate::root) destination: crate::accounts::memory::v1::Memory,
    }
}
