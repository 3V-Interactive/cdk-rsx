use cdk_rsx_collections::{blob::Blob, cell::Cell, log::AppendLog};
use cdk_rsx_store::{
    Error, HybridMemory, OwnerId, Result, Storage, Store, StoreRead, StoreWrite, VecMemory,
};

const OWNER: OwnerId = OwnerId(0x4c4f4743);

fn store() -> Result<Store<HybridMemory<VecMemory, VecMemory>>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}

#[test]
fn absolute_seeks_cross_chunks_after_prefix_pruning_and_reopen() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let log = store.write(OWNER, |write| {
            write.with_storage(storage, |write| {
                let log = AppendLog::<u64>::new(write)?;
                for position in 0..385 {
                    log.append(write, position * 7)?;
                }
                assert!(log.prune_before(write, 43, 43)?.done);
                Ok(log)
            })
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            assert_eq!(log.cursor(read)?.next(read)?, Some(43 * 7));
            for start in [43, 44, 63, 64, 65, 127, 128, 129, 350, 384, 385] {
                let mut cursor = log.cursor_from(read, start)?;
                assert_eq!(cursor.remaining(), 385 - start);
                let first_end = (start + 65).min(385);
                assert_eq!(
                    cursor.read_page(read, 65)?,
                    (start..first_end).map(|n| n * 7).collect::<Vec<_>>()
                );
                for position in first_end..385 {
                    assert_eq!(cursor.next(read)?, Some(position * 7));
                }
                assert_eq!(cursor.remaining(), 0);
                assert_eq!(cursor.next(read)?, None);
                assert!(cursor.read_page(read, 8)?.is_empty());
            }
            for start in [0, 42, 386, u64::MAX] {
                assert!(matches!(log.cursor_from(read, start), Err(Error::Bounds)));
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn empty_and_fully_pruned_logs_keep_the_absolute_end_boundary() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let log = store.write(OWNER, |write| {
            write.with_storage(storage, AppendLog::<u64>::new)
        })?;
        store.read(OWNER, |read| {
            assert_eq!(log.cursor(read)?.next(read)?, None);
            assert_eq!(log.cursor_from(read, 0)?.remaining(), 0);
            assert!(matches!(log.cursor_from(read, 1), Err(Error::Bounds)));
            Ok(())
        })?;
        store.write(OWNER, |write| {
            log.append(write, 11)?;
            log.append(write, 22)?;
            assert!(log.prune_before(write, 2, 2)?.done);
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            assert_eq!(log.cursor(read)?.next(read)?, None);
            assert_eq!(log.cursor_from(read, 2)?.remaining(), 0);
            for start in [0, 1, 3] {
                assert!(matches!(log.cursor_from(read, start), Err(Error::Bounds)));
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn append_and_prune_invalidate_cursors_but_unrelated_writes_do_not() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (log, other) = store.write(OWNER, |write| {
            write.with_storage(storage, |write| {
                let log = AppendLog::<u64>::new(write)?;
                log.append(write, 10)?;
                log.append(write, 20)?;
                Ok((log, Cell::new(write, 0u64)?))
            })
        })?;
        let (mut cursor, mut exhausted) = store.read(OWNER, |read| {
            Ok((log.cursor(read)?, log.cursor_from(read, 2)?))
        })?;
        store.write(OWNER, |write| other.set(write, 1))?;
        store.read(OWNER, |read| {
            assert_eq!(cursor.next(read)?, Some(10));
            assert_eq!(exhausted.next(read)?, None);
            Ok(())
        })?;
        store.write(OWNER, |write| log.append(write, 30))?;
        store.read(OWNER, |read| {
            assert_eq!(cursor.next(read), Err(Error::StaleCursor));
            assert_eq!(exhausted.read_page(read, 0), Err(Error::StaleCursor));
            Ok(())
        })?;
        let mut fresh = store.read(OWNER, |read| log.cursor_from(read, 2))?;
        store.write(OWNER, |write| log.prune_before(write, 1, 1))?;
        store.read(OWNER, |read| {
            assert_eq!(fresh.next(read), Err(Error::StaleCursor));
            assert_eq!(log.cursor(read)?.next(read)?, Some(20));
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn transient_cursor_and_decoded_handles_do_not_pin_resources() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (log, blob) = store.write(OWNER, |write| {
            write.with_storage(storage, |write| {
                let blob = Blob::new(write, b"payload")?;
                let log = AppendLog::<Blob>::new(write)?;
                log.append(write, blob)?;
                log.append(write, blob)?;
                Ok((log, blob))
            })
        })?;
        let (mut cursor, snapshot) = store.read(OWNER, |read| {
            let mut cursor = log.cursor(read)?;
            let snapshot = cursor.next(read)?.unwrap();
            assert_eq!(read.inbound_refs(blob.resource_id())?, 2);
            assert_eq!(read.inbound_refs(log.id())?, 0);
            Ok((cursor, snapshot))
        })?;
        store.write(OWNER, |write| {
            log.retire(write)?;
            while write.reclaim_step(8)? != 0 {}
            assert_eq!(write.inbound_refs(blob.resource_id())?, 0);
            assert_eq!(snapshot.len(write)?, 7);
            Ok(())
        })?;
        store.read(OWNER, |read| {
            assert!(matches!(
                cursor.next(read),
                Err(Error::Retired | Error::StaleHandle)
            ));
            Ok(())
        })?;
    }
    Ok(())
}
