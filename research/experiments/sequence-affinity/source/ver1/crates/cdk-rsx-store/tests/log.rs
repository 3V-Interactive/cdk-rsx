mod support;
use cdk_rsx_store::codec::BoundedBytes;
use cdk_rsx_store::collections::blob::Blob;
use cdk_rsx_store::collections::log::{AppendLog, MAX_BATCH_ITEMS};
use cdk_rsx_store::{
    Codec, Error, FixedCodec, HybridMemory, OwnerId, Result, Storage, Store, StoreRead, StoreWrite,
    VecMemory,
};
use std::collections::VecDeque;

const OWNER: OwnerId = OwnerId(319);

#[test]
fn positions_and_indexed_pages_survive_reopen_across_chunk_boundaries() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let mut log = store.write(OWNER, |tx| AppendLog::<u64>::new(tx))?;
    for batch in 0..17 {
        store.write(OWNER, |tx| {
            for offset in 0..256 {
                let value = batch * 256 + offset;
                assert_eq!(log.append(tx, value * 3)?, value);
            }
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        let mut encoded = Vec::new();
        log.encode(&mut encoded)?;
        assert_eq!(encoded.len(), <AppendLog<u64> as FixedCodec>::SIZE);
        log = AppendLog::decode(&encoded)?;
    }
    store.read(OWNER, |read| {
        assert_eq!(log.first_position(read)?, 0);
        assert_eq!(log.next_position(read)?, 4352);
        for position in [0, 15, 16, 31, 32, 1000, 1023, 1024, 2047, 2048, 4351] {
            assert_eq!(log.get(read, position)?, Some(position * 3));
            let page = log.read_page(read, position, 17)?;
            assert_eq!(page.start, position);
            assert_eq!(page.next, (position + 17).min(4352));
            assert_eq!(page.end, 4352);
            assert_eq!(
                page.entries,
                (position..page.next).map(|n| n * 3).collect::<Vec<_>>()
            );
        }
        assert_eq!(log.get(read, 4352)?, None);
        assert!(log.read_page(read, 4352, 8)?.entries.is_empty());
        assert_eq!(log.read_page(read, 4353, 8), Err(Error::Bounds));
        Ok(())
    })
}

#[test]
fn partial_prefix_pruning_is_resumable_and_positions_never_reset() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let log = store.write(OWNER, |tx| AppendLog::<u64>::new(tx))?;
    store.write(OWNER, |tx| {
        for position in 0..150 {
            log.append(tx, position)?;
        }
        Ok(())
    })?;
    let mut expected_first = 0;
    loop {
        let progress = store.write(OWNER, |tx| log.prune_before(tx, 83, 7))?;
        expected_first = (expected_first + 7).min(83);
        assert_eq!(progress.first, expected_first);
        assert!(progress.removed <= 7);
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            assert_eq!(log.first_position(read)?, expected_first);
            assert_eq!(log.get(read, expected_first - 1)?, None);
            assert_eq!(log.get(read, expected_first)?, Some(expected_first));
            assert_eq!(log.len(read)?, 150 - expected_first);
            Ok(())
        })?;
        if progress.done {
            break;
        }
    }
    store.write(OWNER, |tx| {
        let old = log.prune_before(tx, 50, 1)?;
        assert_eq!(old.removed, 0);
        assert!(old.done);
        assert_eq!(log.append(tx, 150)?, 150);
        let last = log.prune_before(tx, 151, MAX_BATCH_ITEMS)?;
        assert!(last.done);
        assert!(log.is_empty(tx)?);
        assert_eq!(log.first_position(tx)?, 151);
        assert_eq!(log.next_position(tx)?, 151);
        assert_eq!(log.append(tx, 151)?, 151);
        Ok(())
    })?;
    store = Store::open(store.into_memory())?;
    store.read(OWNER, |read| {
        assert_eq!(log.read_page(read, 150, 1), Err(Error::Bounds));
        assert_eq!(log.read_page(read, 151, 1)?.entries, vec![151]);
        Ok(())
    })
}

#[test]
fn append_and_prune_match_model_during_churn_and_reuse_all_empty_chunks() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let log = store.write(OWNER, |tx| AppendLog::<u64>::new(tx))?;
    let baseline = store.stats()?.allocated_blocks;
    let mut model = VecDeque::new();
    let mut next = 0;
    for round in 0..16 {
        store.write(OWNER, |tx| {
            for _ in 0..200 {
                assert_eq!(log.append(tx, next * 7)?, next);
                model.push_back(next * 7);
                next += 1;
            }
            let before = next - 117;
            while !log.prune_before(tx, before, 11)?.done {}
            while model.len() > 117 {
                model.pop_front();
            }
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            let page = log.read_page(read, next - 117, 117)?;
            assert_eq!(page.entries, model.iter().copied().collect::<Vec<_>>());
            Ok(())
        })?;
        store.write(OWNER, |tx| {
            assert!(log.prune_before(tx, next, MAX_BATCH_ITEMS)?.done);
            Ok(())
        })?;
        model.clear();
        assert_eq!(
            store.stats()?.allocated_blocks,
            baseline + 2,
            "only the shared chunk/index control plus empty slab remain, round {round}"
        );
    }
    assert_eq!(store.stats()?.arena_count, 1);
    store.write(OWNER, |tx| {
        log.retire(tx)?;
        while tx.reclaim_step(8)? != 0 {}
        Ok(())
    })?;
    assert_eq!(store.stats()?.live_resources, 0);
    Ok(())
}

#[test]
fn shared_blob_pins_follow_entries_and_retirement_across_arenas() -> Result<()> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let (first, second, blob) = store.write(OWNER, |tx| {
        let first = AppendLog::<Blob>::new(tx)?;
        let second = tx.with_storage(Storage::Stable, AppendLog::<Blob>::new)?;
        let blob = tx.with_storage(Storage::Stable, |tx| Blob::new(tx, b"shared block bytes"))?;
        first.append(tx, blob)?;
        first.append(tx, blob)?;
        second.append(tx, blob)?;
        Ok((first, second, blob))
    })?;
    store = Store::open(store.into_memory())?;
    store.read(OWNER, |read| {
        assert_eq!(read.inbound_refs(blob.resource_id())?, 3);
        assert_eq!(read.storage(first.id())?, Storage::Retained);
        assert_eq!(read.storage(second.id())?, Storage::Stable);
        Ok(())
    })?;
    store.write(OWNER, |tx| {
        assert_eq!(first.prune_before(tx, 1, 1)?.removed, 1);
        assert_eq!(tx.inbound_refs(blob.resource_id())?, 2);
        first.retire(tx)?;
        while tx.reclaim_step(8)? != 0 {}
        assert_eq!(tx.inbound_refs(blob.resource_id())?, 1);
        let saved = second.get(tx, 0)?.unwrap();
        let mut bytes = [0; 18];
        assert_eq!(saved.read_range(tx, 0, &mut bytes)?, 18);
        assert_eq!(&bytes, b"shared block bytes");
        second.prune_before(tx, 1, 1)?;
        assert_eq!(tx.inbound_refs(blob.resource_id())?, 0);
        // Pruning releases ownership pins; payload disposal is explicit.
        assert_eq!(blob.len(tx)?, 18);
        blob.retire(tx)?;
        second.retire(tx)?;
        while tx.reclaim_step(8)? != 0 {}
        Ok(())
    })?;
    assert_eq!(store.stats()?.live_resources, 0);
    Ok(())
}

#[test]
fn failed_commands_restore_appends_pruning_and_reference_counts() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let (log, blob) = store.write(OWNER, |tx| {
        let log = AppendLog::<Blob>::new(tx)?;
        let blob = Blob::new(tx, b"body")?;
        for _ in 0..40 {
            log.append(tx, blob)?;
        }
        Ok((log, blob))
    })?;
    let baseline = store.stats()?.allocated_blocks;
    let result: Result<()> = support::write(&mut store, OWNER, |tx| {
        log.prune_before(tx, 35, 35)?;
        log.append(tx, blob)?;
        Err(Error::InvalidInput("abort application command"))
    });
    assert_eq!(
        result,
        Err(Error::InvalidInput("abort application command"))
    );
    store = Store::open(store.into_memory())?;
    store.read(OWNER, |read| {
        assert_eq!(log.first_position(read)?, 0);
        assert_eq!(log.next_position(read)?, 40);
        assert_eq!(log.len(read)?, 40);
        assert_eq!(read.inbound_refs(blob.resource_id())?, 40);
        assert_eq!(log.read_page(read, 0, 40)?.entries.len(), 40);
        Ok(())
    })?;
    assert_eq!(store.stats()?.allocated_blocks, baseline);
    // A mutation validation failure aborts before application code can catch it.
    let caught = support::write(&mut store, OWNER, |tx| {
        log.append(tx, blob)?;
        assert_eq!(log.prune_before(tx, 99, 1), Err(Error::Bounds));
        Ok(())
    });
    assert_eq!(caught, Err(Error::Bounds));
    assert_eq!(store.read(OWNER, |read| log.next_position(read))?, 40);
    Ok(())
}

#[test]
fn large_bounded_values_work_and_batch_schema_owner_limits_are_checked() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let log = store.write(OWNER, |tx| {
        let log = AppendLog::<BoundedBytes<1024>>::new(tx)?;
        log.append(tx, BoundedBytes::try_from(vec![42; 1000])?)?;
        log.append(tx, BoundedBytes::try_from(Vec::new())?)?;
        Ok(log)
    })?;
    store.read(OWNER, |read| {
        assert_eq!(log.get(read, 0)?.unwrap().as_ref(), &[42; 1000]);
        assert!(log.get(read, 1)?.unwrap().is_empty());
        assert!(matches!(
            log.read_page(read, 0, 0),
            Err(Error::InvalidInput(_))
        ));
        assert!(matches!(
            log.read_page(read, 0, 257),
            Err(Error::InvalidInput(_))
        ));
        assert_eq!(
            AppendLog::<u64>::from_id(log.id()).len(read),
            Err(Error::SchemaMismatch)
        );
        Ok(())
    })?;
    assert_eq!(
        store.read(OwnerId(320), |read| log.len(read)),
        Err(Error::WrongOwner)
    );
    let mut foreign = Store::format(VecMemory::new())?;
    assert_eq!(
        foreign.read(OWNER, |read| log.len(read)),
        Err(Error::WrongStore)
    );
    let foreign_blob = foreign.write(OWNER, |tx| Blob::new(tx, b"foreign"))?;
    let handles = store.write(OWNER, |tx| AppendLog::<Blob>::new(tx))?;
    assert_eq!(
        support::write(&mut store, OWNER, |tx| handles.append(tx, foreign_blob)),
        Err(Error::WrongStore)
    );
    assert_eq!(store.read(OWNER, |read| handles.len(read))?, 0);
    Ok(())
}

#[test]
fn position_exhaustion_rejects_before_writing_and_never_wraps() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let log = store.write(OWNER, |tx| {
        let log = AppendLog::<u64>::new(tx)?;
        // Trusted maintenance capability constructs the valid empty end state.
        let mut meta = tx.meta(log.id())?;
        meta.aux[0] = u64::MAX;
        meta.aux[1] = u64::MAX;
        tx.set_meta(log.id(), meta)?;
        Ok(log)
    })?;
    assert_eq!(
        support::write(&mut store, OWNER, |tx| log.append(tx, 10)),
        Err(Error::Overflow)
    );
    store.read(OWNER, |read| {
        assert_eq!(log.len(read)?, 0);
        assert_eq!(log.next_position(read)?, u64::MAX);
        assert!(log.read_page(read, u64::MAX, 1)?.entries.is_empty());
        Ok(())
    })
}

#[test]
fn saved_page_positions_survive_appends_and_reject_pruned_gaps() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let log = store.write(OWNER, |tx| {
        let log = AppendLog::<u64>::new(tx)?;
        for position in 0..3 {
            log.append(tx, position)?;
        }
        Ok(log)
    })?;
    let first = store.read(OWNER, |read| log.read_page(read, 0, 2))?;
    assert_eq!(first.entries, vec![0, 1]);
    assert_eq!(first.end, 3);
    store.write(OWNER, |tx| {
        log.append(tx, 3)?;
        log.append(tx, 4)?;
        Ok(())
    })?;
    store = Store::open(store.into_memory())?;
    let next = store.read(OWNER, |read| log.read_page(read, first.next, 5))?;
    assert_eq!(next.entries, vec![2, 3, 4]);
    assert_eq!(next.end, 5);
    store.write(OWNER, |tx| {
        log.prune_before(tx, 3, 3)?;
        Ok(())
    })?;
    assert_eq!(
        store.read(OWNER, |read| log.read_page(read, first.next, 5)),
        Err(Error::Bounds)
    );
    Ok(())
}

#[test]
fn oversized_encoded_entry_rolls_back_even_when_application_catches_the_error() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let log = store.write(OWNER, |tx| AppendLog::<BoundedBytes<20_000>>::new(tx))?;
    let baseline = store.stats()?.allocated_blocks;
    let result = support::write(&mut store, OWNER, |tx| {
        log.append(tx, BoundedBytes::try_from(vec![1; 10])?)?;
        assert_eq!(
            log.append(tx, BoundedBytes::try_from(vec![2; 17_000])?),
            Err(Error::Capacity)
        );
        Ok(())
    });
    assert_eq!(result, Err(Error::Capacity));
    assert_eq!(store.stats()?.allocated_blocks, baseline);
    store.read(OWNER, |read| {
        assert_eq!(log.first_position(read)?, 0);
        assert_eq!(log.next_position(read)?, 0);
        assert!(log.is_empty(read)?);
        Ok(())
    })
}

#[test]
fn independent_logs_reuse_shared_pool_capacity_after_prefix_pruning() -> Result<()> {
    const ENTRIES: u64 = 80_000;
    let mut store = Store::format(VecMemory::new())?;
    let logs = store.write(OWNER, |tx| {
        Ok([AppendLog::<u64>::new(tx)?, AppendLog::<u64>::new(tx)?])
    })?;
    // Establish the bounded empty class caches for both logs before checking
    // that their much larger working sets reuse the shared allocator's space.
    store.write(OWNER, |tx| {
        for log in logs {
            for value in 0..33 {
                log.append(tx, value)?;
            }
            assert!(log.prune_before(tx, 33, 33)?.done);
        }
        Ok(())
    })?;
    let empty_blocks = store.stats()?.allocated_blocks;
    let mut high_water = None;
    for round in 0..2 {
        for (log_index, log) in logs.iter().enumerate() {
            let start = store.read(OWNER, |read| log.next_position(read))?;
            for offset in (0..ENTRIES).step_by(MAX_BATCH_ITEMS) {
                store.write(OWNER, |tx| {
                    for position in offset..(offset + MAX_BATCH_ITEMS as u64).min(ENTRIES) {
                        assert_eq!(log.append(tx, position)?, start + position);
                    }
                    Ok(())
                })?;
            }
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |read| {
                assert_eq!(log.get(read, start)?, Some(0));
                assert_eq!(log.get(read, start + ENTRIES - 1)?, Some(ENTRIES - 1));
                assert!(logs[1 - log_index].is_empty(read)?);
                Ok(())
            })?;
            let stats = store.stats()?;
            // Compact pools may keep this population in one arena; reuse is
            // judged by physical high water, not the abandoned per-node size.
            if let Some(peak) = high_water {
                assert_eq!(
                    stats.physical_bytes, peak,
                    "new growth in log {log_index}, round {round}"
                );
            } else {
                high_water = Some(stats.physical_bytes);
            }
            while !store.write(OWNER, |tx| {
                Ok(log.prune_before(tx, start + ENTRIES, MAX_BATCH_ITEMS)?.done)
            })? {}
            assert_eq!(store.stats()?.allocated_blocks, empty_blocks);
        }
    }
    Ok(())
}
