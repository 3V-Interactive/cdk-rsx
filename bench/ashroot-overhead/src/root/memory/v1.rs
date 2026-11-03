pub(in crate::root) const HYLIX_CONTRACT: [u8; 32] = [0xb6; 32];
cdk_rsx_store::module_memory! {
    owner = crate::root,
    data = super::Data,
    dependencies = [HYLIX_CONTRACT];
    pub struct Memory;
    pub struct Children {
        pub(in crate::root) domain: crate::domain::implementation::memory::v1::Memory,
        pub(in crate::root) components: crate::components::Memory,
        pub(in crate::root) scratch: crate::domain::implementation::memory::v1::Memory,
    }
}
