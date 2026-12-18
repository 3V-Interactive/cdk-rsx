cdk_rsx_store::module_memory! {
    owner = crate::root,
    data = (),
    dependencies = [];
    pub struct Memory;
    pub struct Children {
        pub(in crate::root) credits: crate::credits::memory::v1::Memory,
        pub(in crate::root) replay: cdk_rsx_rechain::idempotency::memory::Memory,
        pub(in crate::root) history: cdk_rsx_rechain::stable::Memory,
    }
}
