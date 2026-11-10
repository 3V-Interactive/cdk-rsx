use cdk_rsx_collections_minima::{FixedVec, SlotArena, SlotId};
#[repr(C)]
#[derive(cdk_rsx_engine_nyxus::NyxusData)]
pub struct Data {
    pub(in crate::payloads) arena: cdk_rsx_engine_minima::Root,
    pub(in crate::payloads) values: FixedVec<u64>,
    pub(in crate::payloads) slots: SlotArena<u64>,
    pub(in crate::payloads) current: SlotId,
    pub(in crate::payloads) previous: SlotId,
    pub(in crate::payloads) initialized: bool,
    pub(in crate::payloads) has_previous: bool,
    pub(in crate::payloads) revision: u64,
    pub(in crate::payloads) migration: u64,
}
#[cdk_rsx_store::memory(owner = crate::payloads, dependencies = [
    FixedVec::<u64>::CONTRACT,
    SlotArena::<u64>::CONTRACT,
    if cfg!(feature = "reject-contract") { [0xe1; 32] } else { [0xe0; 32] },
])]
pub struct Memory;
pub(crate) fn upgrade<'s>(
    upgrade: &cdk_rsx_store::Upgrade<'s>,
    source: cdk_rsx_store::Detached<'s, super::v1::Memory>,
) -> cdk_rsx_store::Result<cdk_rsx_store::Detached<'s, Memory>> {
    upgrade.convert(
        source,
        &super::v1::KEY,
        &KEY,
        |_, old| {
            Ok(Data {
                arena: old.arena,
                values: old.values,
                slots: old.slots,
                current: old.current,
                previous: old.previous,
                initialized: old.initialized,
                has_previous: old.has_previous,
                revision: old.revision,
                migration: 2,
            })
        },
        |_, (), ()| Ok(()),
    )
}
