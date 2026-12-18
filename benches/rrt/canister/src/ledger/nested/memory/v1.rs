//! The nested control has a separate installed layout and a fresh owner tree.
use cdk_rsx::Principal;
use cdk_rsx_collections::nyxus::NyxusData;
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::ledger) owner: Principal,
    pub(in crate::ledger) has_last_caller: bool,
    pub(in crate::ledger) last_caller: Principal,
}

cdk_rsx_store::module_memory! {
    owner = crate::ledger::nested, data = Data, dependencies = [];
    pub struct Memory;
    pub struct Children {
        pub(in crate::ledger::nested) totals: crate::ledger::nested::totals::memory::v1::Memory,
        pub(in crate::ledger::nested) counts: crate::ledger::nested::counts::memory::v1::Memory,
    }
}
