use cdk_rsx_store::{MemoryContract, Persistent, Result, StoreWrite};
use crate::probe::memory::v1::Payload;
use cdk_rsx_takt::memory::v1 as flow;
#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::root) runtime: flow::runtime::MemoryHandle,
    pub(in crate::root) engine: flow::MemoryHandle<Payload, Payload>,
    pub(in crate::root) fail: bool,
}
cdk_rsx_store::actor_memory!(Memory);
pub fn new(tx: &mut impl StoreWrite, fail: bool) -> Result<Memory> {
    Ok(Memory {
        runtime: flow::runtime::new(tx, Default::default())?,
        engine: flow::new(tx, cdk_rsx_takt::Settings {
            max_data_bytes: 70000, max_error_bytes: 70000,
            result_retention_nanos: 60_000_000_000, ..Default::default()
        })?, fail,
    })
}
