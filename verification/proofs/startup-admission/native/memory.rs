pub mod memory {
    pub mod v1 {
        #[cdk_rsx_store::memory(owner = crate::app, data = ())]
        pub struct Memory;
    }
    pub mod v2 {
        pub type Data = u64;
        #[cdk_rsx_store::memory(owner = crate::app)]
        pub struct Memory;
    }
}
