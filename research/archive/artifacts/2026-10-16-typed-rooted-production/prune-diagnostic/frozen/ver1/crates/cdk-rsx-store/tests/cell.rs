mod support;
use cdk_rsx_store::codec::{BoundedBytes, BoundedString, to_bytes};
use cdk_rsx_store::collections::cell::Cell;
use cdk_rsx_store::{Codec, Error, OwnerId, ResourceId, Store, StoreRead, StoreWrite, VecMemory};

const OWNER: OwnerId = OwnerId(40);

#[test]
fn typed_identity_and_variable_value_survive_reopen() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let cell = store
        .write(OWNER, |tx| {
            Cell::<BoundedString<512>>::new(tx, BoundedString::new("initial")?)
        })
        .unwrap();
    let encoded_handle = to_bytes(&cell).unwrap();
    store
        .write(OWNER, |tx| {
            cell.set(tx, BoundedString::new("expanded value".repeat(24))?)
        })
        .unwrap();
    let store = Store::open(store.into_memory()).unwrap();
    let reopened = Cell::<BoundedString<512>>::decode(&encoded_handle).unwrap();
    assert_eq!(cell, reopened);
    assert_eq!(
        store
            .read(OWNER, |read| reopened.get(read))
            .unwrap()
            .as_str(),
        "expanded value".repeat(24)
    );
    assert_eq!(
        store.read(OwnerId(41), |read| reopened.get(read)),
        Err(Error::WrongOwner)
    );
    assert_eq!(
        store.read(OWNER, |read| Cell::<u64>::from_resource(cell.resource())
            .get(read)),
        Err(Error::SchemaMismatch)
    );
}

#[test]
fn fitting_replacements_reuse_capacity_and_empty_values_free_the_block() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let cell = store
        .write(OWNER, |tx| {
            Cell::<BoundedBytes<256>>::new(tx, BoundedBytes::new([7; 90])?)
        })
        .unwrap();
    let before = store
        .read(OWNER, |read| read.meta(cell.resource()))
        .unwrap();
    store
        .write(OWNER, |tx| cell.set(tx, BoundedBytes::new([9; 100])?))
        .unwrap();
    let after = store
        .read(OWNER, |read| read.meta(cell.resource()))
        .unwrap();
    assert_eq!(before.root, after.root);
    assert!(after.revision > before.revision);
    assert_eq!(after.len, 100);
    store
        .write(OWNER, |tx| cell.set(tx, BoundedBytes::new([])?))
        .unwrap();
    let after = store
        .read(OWNER, |read| read.meta(cell.resource()))
        .unwrap();
    assert_eq!(after.root, None);
    assert_eq!(after.len, 0);
    assert!(
        store
            .read(OWNER, |read| read
                .block_len(cell.resource(), before.root.unwrap()))
            .is_err()
    );
    assert!(store.read(OWNER, |read| cell.get(read)).unwrap().is_empty());
}

#[test]
fn edit_error_performs_no_writes_even_when_caught_inside_transaction() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let cell = store.write(OWNER, |tx| Cell::new(tx, 11u64)).unwrap();
    let before = store
        .read(OWNER, |read| read.meta(cell.resource()))
        .unwrap();
    store
        .write(OWNER, |tx| {
            let result: cdk_rsx_store::Result<()> = cell.edit(tx, |value| {
                *value = 99;
                Err(Error::InvalidInput("reject staged edit"))
            });
            assert_eq!(result, Err(Error::InvalidInput("reject staged edit")));
            assert_eq!(cell.get(tx)?, 11);
            Ok(())
        })
        .unwrap();
    assert_eq!(
        store
            .read(OWNER, |read| read.meta(cell.resource()))
            .unwrap(),
        before
    );
    let doubled = store
        .write(OWNER, |tx| {
            cell.edit(tx, |value| {
                *value *= 2;
                Ok(*value)
            })
        })
        .unwrap();
    assert_eq!(doubled, 22);
    let store = Store::open(store.into_memory()).unwrap();
    assert_eq!(store.read(OWNER, |read| cell.get(read)), Ok(22));
}

#[test]
fn replacements_preserve_reference_multiplicity_and_release_final_pin() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (child, parent) = store
        .write(OWNER, |tx| {
            let child = Cell::new(tx, 27u64)?;
            let parent = Cell::new(tx, (Some(child), Some(child)))?;
            Ok((child, parent))
        })
        .unwrap();
    assert_eq!(
        support::write(&mut store, OWNER, |tx| child.retire(tx)),
        Err(Error::Busy)
    );
    store
        .write(OWNER, |tx| parent.set(tx, (Some(child), None)))
        .unwrap();
    store = Store::open(store.into_memory()).unwrap();
    assert_eq!(
        support::write(&mut store, OWNER, |tx| child.retire(tx)),
        Err(Error::Busy)
    );
    // Replacing one occurrence by the same occurrence must neither leak a pin
    // nor accidentally drop the existing one.
    store
        .write(OWNER, |tx| parent.set(tx, (None, Some(child))))
        .unwrap();
    assert_eq!(
        support::write(&mut store, OWNER, |tx| child.retire(tx)),
        Err(Error::Busy)
    );
    store
        .write(OWNER, |tx| parent.set(tx, (None, None)))
        .unwrap();
    store.write(OWNER, |tx| child.retire(tx)).unwrap();
    assert_eq!(store.read(OWNER, |read| parent.get(read)), Ok((None, None)));
}

#[test]
fn cycle_failure_rolls_back_value_allocation_and_reference_changes() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let a = store
        .write(OWNER, |tx| Cell::<Option<ResourceId>>::new(tx, None))
        .unwrap();
    let b = store
        .write(OWNER, |tx| Cell::new(tx, Some(a.resource())))
        .unwrap();
    let before = store.read(OWNER, |read| read.meta(a.resource())).unwrap();
    assert!(support::write(&mut store, OWNER, |tx| a.set(tx, Some(b.resource()))).is_err());
    store = Store::open(store.into_memory()).unwrap();
    assert_eq!(store.read(OWNER, |read| a.get(read)), Ok(None));
    assert_eq!(
        store.read(OWNER, |read| read.meta(a.resource())).unwrap(),
        before
    );
    store.write(OWNER, |tx| b.retire(tx)).unwrap();
}

#[test]
fn retiring_parent_releases_pins_but_does_not_retire_child() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (child, parent) = store
        .write(OWNER, |tx| {
            let child = Cell::new(tx, 3u32)?;
            Ok((child, Cell::new(tx, child)?))
        })
        .unwrap();
    store.write(OWNER, |tx| parent.retire(tx)).unwrap();
    for _ in 0..32 {
        store = Store::open(store.into_memory()).unwrap();
        if store.write(OWNER, |tx| tx.reclaim_step(1)).unwrap() == 0 {
            break;
        }
    }
    assert_eq!(store.read(OWNER, |read| child.get(read)), Ok(3));
    store.write(OWNER, |tx| child.retire(tx)).unwrap();
}

#[test]
fn zero_size_values_need_no_payload_block_and_handles_are_copy_without_value_copy() {
    fn copies<T: Codec>(cell: Cell<T>) -> (Cell<T>, Cell<T>) {
        (cell, cell)
    }
    let mut store = Store::format(VecMemory::new()).unwrap();
    let cell = store.write(OWNER, |tx| Cell::new(tx, ())).unwrap();
    let (left, right) = copies(cell);
    assert_eq!(left, right);
    assert_eq!(
        store
            .read(OWNER, |read| read.meta(cell.resource()))
            .unwrap()
            .root,
        None
    );
    store.write(OWNER, |tx| left.set(tx, ())).unwrap();
    let store = Store::open(store.into_memory()).unwrap();
    assert_eq!(store.read(OWNER, |read| right.get(read)), Ok(()));
}

#[test]
fn caught_storage_failure_cannot_commit_partial_mutation() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (a, marker) = store
        .write(OWNER, |tx| {
            Ok((
                Cell::<Option<ResourceId>>::new(tx, None)?,
                Cell::new(tx, 4u64)?,
            ))
        })
        .unwrap();
    let b = store
        .write(OWNER, |tx| Cell::new(tx, Some(a.resource())))
        .unwrap();
    let failed = support::write(&mut store, OWNER, |tx| {
        marker.set(tx, 9)?;
        // This cannot become a successful transaction by swallowing its error.
        assert!(a.set(tx, Some(b.resource())).is_err());
        Ok(())
    });
    assert!(failed.is_err());
    let store = Store::open(store.into_memory()).unwrap();
    assert_eq!(store.read(OWNER, |read| a.get(read)), Ok(None));
    assert_eq!(store.read(OWNER, |read| marker.get(read)), Ok(4));
}

#[test]
fn optional_headroom_does_not_reject_a_large_legal_value() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let cell = store
        .write(OWNER, |tx| {
            Cell::<BoundedBytes<{ 1024 * 1024 }>>::new(
                tx,
                BoundedBytes::new(vec![0x5a; 600 * 1024])?,
            )
        })
        .unwrap();
    let store = Store::open(store.into_memory()).unwrap();
    let bytes = store.read(OWNER, |read| cell.get(read)).unwrap();
    assert_eq!(bytes.len(), 600 * 1024);
    assert!(bytes.iter().all(|byte| *byte == 0x5a));
}
