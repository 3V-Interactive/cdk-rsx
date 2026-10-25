use cdk_rsx_collections::Cell;
use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_store::{
    HybridMemory, OwnerId, Result, Storage, Store, StoreRead, StoreWrite, VecMemory,
};

const OWNER: OwnerId = OwnerId(197);

#[test]
fn replacement_returns_old_snapshot_and_grows_saved_value() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let cell = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                Cell::<BoundedString<1024>>::new(tx, BoundedString::new("old")?)
            })
        })?;
        let large = "expanded".repeat(100);
        let old = store.write(OWNER, |tx| cell.replace(tx, BoundedString::new(&large)?))?;
        assert_eq!(old.as_str(), "old");
        let store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            assert_eq!(cell.get(read)?.as_str(), large);
            assert_eq!(read.storage(cell.resource())?, placement);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn replacing_handles_counts_saved_edges_and_allows_reattaching_returned_value() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let (cell, spare, first, second) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let first = Cell::new(tx, 11_u64)?;
                let second = Cell::new(tx, 22_u64)?;
                let cell = Cell::new(tx, Some(first))?;
                let spare = Cell::<Option<Cell<u64>>>::new(tx, None)?;
                Ok((cell, spare, first, second))
            })
        })?;
        store.write(OWNER, |tx| {
            let previous = cell.replace(tx, Some(second))?;
            assert_eq!(previous, Some(first));
            assert_eq!(tx.inbound_refs(first.resource())?, 0);
            assert_eq!(tx.inbound_refs(second.resource())?, 1);
            spare.set(tx, previous)?;
            assert_eq!(tx.inbound_refs(first.resource())?, 1);
            assert_eq!(first.get(tx)?, 11);
            assert_eq!(second.get(tx)?, 22);
            // Replacing an edge with itself preserves its exact multiplicity.
            assert_eq!(cell.replace(tx, Some(second))?, Some(second));
            assert_eq!(tx.inbound_refs(second.resource())?, 1);
            Ok(())
        })?;
        store.read(OWNER, |read| {
            assert_eq!(cell.get(read)?, Some(second));
            assert_eq!(spare.get(read)?, Some(first));
            assert_eq!(first.get(read)?, 11);
            Ok(())
        })?;
    }
    Ok(())
}
