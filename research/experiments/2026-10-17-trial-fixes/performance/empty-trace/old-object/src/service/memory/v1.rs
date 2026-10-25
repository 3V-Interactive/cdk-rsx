use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};
type Data = cdk_rsx_collections::cell::Cell<cdk_rsx_store::codec::BoundedBytes<262144>>;
fn create(tx: &mut impl StoreWrite, size: u64) -> Result<Data> {
    let _ = size;
    Ok(Data::new(
        tx,
        cdk_rsx_store::codec::BoundedBytes::new(vec![])?,
    )?)
}
#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::service) data: Data,
}
#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::service) inner: ModuleRef<Memory>,
}
pub fn new(tx: &mut impl StoreWrite, placement: Storage, size: u64) -> Result<MemoryHandle> {
    let inner = ModuleRef::new_in(tx, placement, |tx| {
        let data = create(tx, size)?;
        // Verify placement outside the measured application operations.
        cdk_rsx_store::Codec::visit_references(&data, &mut |id| {
            assert_eq!(tx.storage(id).unwrap(), placement);
        });
        Ok(Memory { data })
    })?;
    assert_eq!(tx.storage(inner.resource())?, placement);
    Ok(MemoryHandle { inner })
}
