use cdk_rsx_engine_nyxus::NyxusData;

#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::notices) last_number: u64,
}

cdk_rsx_store::module_memory! {
    owner = crate::notices, data = Data, dependencies = [];
    pub struct Memory;
    pub struct Children {
        pub(in crate::notices) totals: crate::notices::totals::memory::v1::Memory,
        pub(in crate::notices) directory: crate::notices::directory::memory::v1::Memory,
    }
}
