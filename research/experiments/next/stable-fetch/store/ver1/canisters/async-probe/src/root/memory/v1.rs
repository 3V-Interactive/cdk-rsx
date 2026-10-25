use cdk_rsx_store::collections::cell::Cell;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub started: u64,
    pub completed: u64,
    pub touches: u64,
    pub timer_ticks: u64,
    pub stable: Cell<u64>,
}
cdk_rsx_store::actor_memory!(Memory);
pub fn new(tx: &mut impl StoreWrite) -> Result<Memory> {
    Ok(Memory {
        started: 0,
        completed: 0,
        touches: 0,
        timer_ticks: 0,
        stable: tx.with_storage(Storage::Stable, |tx| Cell::new(tx, 0))?,
    })
}
