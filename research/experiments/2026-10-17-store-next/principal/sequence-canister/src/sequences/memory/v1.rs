use cdk_rsx_collections::{
    log::AppendLog,
    sequence::{Deque, HistoryRing},
};
use cdk_rsx_store::{MemoryContract, Persistent, codec::Principal, module::ModuleRef};

#[derive(Persistent, MemoryContract)]
pub struct State {
    pub(in crate::sequences) principals: Deque<Principal>,
    pub(in crate::sequences) principal_ring: HistoryRing<Principal>,
    pub(in crate::sequences) principal_log: AppendLog<Principal>,
    pub(in crate::sequences) controls: Deque<u64>,
    pub(in crate::sequences) control_ring: HistoryRing<u64>,
    pub(in crate::sequences) control_log: AppendLog<u64>,
    pub(in crate::sequences) scalar: u64,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::sequences) inner: ModuleRef<State>,
}
