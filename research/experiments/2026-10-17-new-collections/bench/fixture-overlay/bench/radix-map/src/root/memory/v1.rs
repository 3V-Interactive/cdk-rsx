use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};
#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub bench: crate::service::memory::v1::MemoryHandle,
}
cdk_rsx_store::actor_memory!(Memory);
pub fn new(tx: &mut impl StoreWrite, size: u64) -> Result<Memory> {
    let placement = if cfg!(feature = "stable") {
        Storage::Stable
    } else {
        Storage::Retained
    };
    let bench = crate::service::memory::v1::new(tx, placement, size)?;
    // Verify the module placement outside every timed operation.
    cdk_rsx_store::Codec::visit_references(&bench, &mut |id| {
        assert_eq!(tx.storage(id).unwrap(), placement);
    });
    Ok(Memory { bench })
}
