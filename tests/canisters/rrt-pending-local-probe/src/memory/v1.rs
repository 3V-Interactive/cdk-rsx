//! Fixture-owned controls, separate from workflow execution memory.
use cdk_rsx_collections::nyxus::NyxusData;
use cdk_rsx_store::{MemoryKey, ModuleMemory};
#[repr(C)]
#[derive(NyxusData)]
pub struct State {
    pub(crate) peer: cdk_rsx::Principal,
    pub(crate) hold_native: bool,
    pub(crate) fault_reply: bool,
    pub(crate) trap_restore: bool,
    pub(crate) native_calls: u64,
    pub(crate) timer_fires: u64,
    pub(crate) sentinel: u64,
}
impl Default for State {
    fn default() -> Self {
        Self {
            peer: crate::self_id(),
            hold_native: false,
            fault_reply: false,
            trap_restore: false,
            native_calls: 0,
            timer_fires: 0,
            sentinel: 0,
        }
    }
}
pub struct Memory;
pub(crate) const KEY: MemoryKey<Memory> = unsafe { MemoryKey::new() };
pub const ABI: cdk_rsx_memory_abi::Physical =
    cdk_rsx_memory_abi::physical::<cdk_rsx_store::PhysicalModule<Memory>>();
unsafe impl ModuleMemory for Memory {
    type Data = State;
    type Children = ();
    const CONTRACT: [u8; 32] =
        cdk_rsx_memory_abi::semantic_source("pending-local/observer/v1", &[include_str!("v1.rs")]);
    fn physical_contract() -> [u8; 32] {
        ABI.digest()
    }
}
