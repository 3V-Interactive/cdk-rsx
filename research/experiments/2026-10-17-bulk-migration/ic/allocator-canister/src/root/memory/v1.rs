use cdk_rsx_store::{codec::BoundedVec, object::Object, MemoryContract, Persistent, ResourceId, Result, Storage, StoreWrite};
#[derive(Clone, Persistent, MemoryContract)]
pub struct Memory {
    pub source: Option<ResourceId>,
    pub target: Option<ResourceId>,
    pub source_groups: [[u64;2];2],
    pub target_groups: [[u64;2];2],
    pub live: BoundedVec<[u64;2],128>,
    pub old: BoundedVec<[u64;2],128>,
    pub replaced: BoundedVec<[u64;2],128>,
    pub opposite: Object<u64>,
    pub case: u8,
    pub done: bool,
}
cdk_rsx_store::actor_memory!(Memory);
pub fn new(write:&mut impl StoreWrite) -> Result<Memory> {
    let opposite=if cfg!(feature="stable") {Storage::Retained} else {Storage::Stable};
    Ok(Memory {source:None,target:None,source_groups:[[0;2];2],target_groups:[[0;2];2],
        live:Default::default(),old:Default::default(),replaced:Default::default(),
        opposite:write.with_storage(opposite,|write|Object::new(write,0))?,case:255,done:false})
}
