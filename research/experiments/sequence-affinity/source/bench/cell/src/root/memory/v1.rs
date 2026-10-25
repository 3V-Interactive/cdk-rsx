use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};
pub type Data = cdk_rsx_store::collections::cell::Cell<cdk_rsx_store::codec::BoundedBytes<262144>>;
pub fn create(tx: &mut impl StoreWrite, size: u64) -> Result<Data> {
    let _ = size;
    Ok(Data::new(
        tx,
        cdk_rsx_store::codec::BoundedBytes::new(vec![])?,
    )?)
}
#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub data: Data,
}
cdk_rsx_store::actor_memory!(Memory);
pub fn new(tx: &mut impl StoreWrite, size: u64) -> Result<Memory> {
    let placement = if cfg!(feature = "stable") {
        Storage::Stable
    } else {
        Storage::Retained
    };
    let data = cdk_rsx_store::storage::with_storage(tx, placement, |tx| create(tx, size))?;
    // Fixture verification is outside every timed operation. Check persisted
    // placement of every constituent resource, including both NodeStore parts.
    cdk_rsx_store::Codec::visit_references(&data, &mut |id| {
        assert_eq!(tx.storage(id).unwrap(), placement);
    });
    Ok(Memory { data })
}
