use cdk_rsx_store::{MemoryContract, Persistent, ResourceId, Result, StoreWrite, codec::BoundedVec};
#[derive(Persistent, MemoryContract)]
pub struct Memory { pub marker: u64, pub resources: BoundedVec<ResourceId, 256> }
cdk_rsx_store::actor_memory!(Memory);
pub fn new(_: &mut impl StoreWrite) -> Result<Memory> { Ok(Memory { marker: 17, resources: BoundedVec::default() }) }
