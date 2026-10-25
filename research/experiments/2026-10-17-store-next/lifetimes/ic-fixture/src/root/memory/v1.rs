use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::object::Object;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct Pair {
    pub a: u64,
    pub b: u64,
}

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub a: u64,
    pub b: u64,
    pub child: ModuleRef<Pair>,
    pub stable: Object<u64>,
    pub child_alias: Option<Object<ModuleRef<Pair>>>,
}
cdk_rsx_store::actor_memory!(Memory);

pub fn new(write: &mut impl StoreWrite) -> Result<Memory> {
    Ok(Memory {
        a: 0,
        b: 0,
        child: ModuleRef::new_in(write, Storage::Stable, |_| Ok(Pair { a: 0, b: 0 }))?,
        stable: write.with_storage(Storage::Stable, |write| Object::new(write, 0))?,
        child_alias: None,
    })
}
