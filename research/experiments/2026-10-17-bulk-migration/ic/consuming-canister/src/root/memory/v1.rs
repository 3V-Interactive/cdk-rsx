use cdk_rsx_collections::Map;
use cdk_rsx_store::{MemoryContract,Persistent,Result,Storage,StoreWrite};
pub(crate) type Scalar=u64;
pub(crate) type Payload=[u8;2048];
#[derive(Persistent,MemoryContract)]
pub struct Memory {
    pub(crate) items:Map<u64,Scalar>,
    pub(crate) changed:Map<u64,Payload>,
    pub(crate) kept:Map<u64,[u8;2048]>,
    pub(crate) kept_alias:Option<Map<u64,[u8;2048]>>,
    pub(crate) changed_alias:Option<Map<u64,Payload>>,
}
cdk_rsx_store::actor_memory!(Memory);
pub fn new(write:&mut impl StoreWrite)->Result<Memory> {
    write.with_storage(if cfg!(feature="stable") {Storage::Stable} else {Storage::Retained},|write| {
        let kept=Map::new(write)?;
        Ok(Memory {items:Map::new(write)?,changed:Map::new(write)?,kept,kept_alias:Some(kept),changed_alias:None})
    })
}
pub(crate) fn payload(key:u64)->Payload {crate::catalog::bytes(key)}
pub(crate) fn check_payload(key:u64,v:&Payload)->bool {*v==payload(key)}
