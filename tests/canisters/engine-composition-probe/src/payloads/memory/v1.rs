use cdk_rsx_collections_minima::{FixedVec, SlotArena, SlotId};
#[repr(C)]
#[derive(cdk_rsx_engine_nyxus::NyxusData)]
pub struct Data {
    pub(in crate::payloads) arena: cdk_rsx_engine_minima::Root,
    pub(in crate::payloads) values: FixedVec<u64>,
    pub(in crate::payloads) slots: SlotArena<u64>,
    pub(in crate::payloads) current: Option<SlotId>,
    pub(in crate::payloads) previous: Option<SlotId>,
    pub(in crate::payloads) revision: u64,
}
#[cdk_rsx_store::memory(owner = crate::payloads, dependencies = [
    FixedVec::<u64>::CONTRACT,
    SlotArena::<u64>::CONTRACT,
    if cfg!(feature = "reject-contract") { [0xe1; 32] } else { [0xe0; 32] },
])]
pub struct Memory;
