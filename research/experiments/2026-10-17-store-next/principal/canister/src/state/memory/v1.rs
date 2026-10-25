use cdk_rsx_collections::map::Map;
use cdk_rsx_store::codec::{BoundedBytes, Principal};
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{MemoryContract, Persistent};

#[derive(Persistent)]
pub(in crate::state) struct Summary {
    pub(in crate::state) note: BoundedBytes<8192>,
    pub(in crate::state) total: u64,
}

#[derive(Persistent, MemoryContract)]
pub struct State {
    pub(in crate::state) owner: Principal,
    pub(in crate::state) writer: Principal,
    pub(in crate::state) count: u64,
    pub(in crate::state) summary: Summary,
    pub(in crate::state) principals: Map<Principal, u64>,
    pub(in crate::state) controls: Map<u64, u64>,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::state) inner: ModuleRef<State>,
}
