cdk_rsx_store::module_memory! {
    owner = crate::root,
    data = (),
    dependencies = [];
    pub struct Memory;
    pub struct Children {
        pub(in crate::root) runtime: cdk_rsx_takt::memory::v1::RuntimeMemory,
        pub(in crate::root) permits: crate::workflows::permit::memory::v1::Memory,
    }
}
