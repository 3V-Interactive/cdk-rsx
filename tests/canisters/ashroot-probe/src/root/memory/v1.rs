pub(in crate::root) const HYLIX_CONTRACT: [u8; 32] = [0x91; 32];
cdk_rsx_store::module_memory! {
    owner = crate::root,
    data = (),
    dependencies = [HYLIX_CONTRACT];
    pub struct Memory;
    pub struct Children {
        pub(in crate::root) fleet: crate::fleet::SourceMemory,
    }
}
