use cdk_rsx::Principal;
use cdk_rsx_engine_nyxus::NyxusData;

#[repr(C)]
#[derive(Clone, Copy, NyxusData)]
pub struct Data {
    pub(in crate::root) role: u8,
    pub(in crate::root) me: Principal,
    pub(in crate::root) source: Principal,
    pub(in crate::root) archive: Principal,
}

cdk_rsx_store::module_memory! {
    owner = crate::root,
    data = Data,
    sources = [include_str!("../../api.rs"), include_str!("../../records.rs"), include_str!("../../records/v1.rs"), include_str!("../../service.rs")],
    dependencies = [];
    pub struct Memory;
    pub struct Children {
        pub(in crate::root) transport: cdk_rsx_reactor::memory::v1::RuntimeMemory,
        pub(in crate::root) history: cdk_rsx_rechain::memory::v1::Memory,
        pub(in crate::root) coordinator: cdk_rsx_rechain::archive::coordinator::memory::v1::Memory,
        pub(in crate::root) archived: cdk_rsx_rechain::archive::memory::v1::Memory,
        pub(in crate::root) reader: cdk_rsx_rechain::reader::memory::v1::Memory,
        pub(in crate::root) projection: crate::projection::memory::v1::Memory,
    }
}
