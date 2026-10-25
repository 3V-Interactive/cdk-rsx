mod support;
use cdk_rsx_store::codec::BoundedBytes;
use cdk_rsx_store::collections::sequence::{Deque, HistoryRing};
use cdk_rsx_store::{Codec, Error, OwnerId, Result, Store, StoreRead, StoreWrite, VecMemory};
use std::collections::VecDeque;

const OWNER: OwnerId = OwnerId(7);
fn store() -> Store<VecMemory> {
    Store::format(VecMemory::new()).unwrap()
}

#[test]
fn deque_matches_vecdeque_in_both_directions_and_reopens() -> Result<()> {
    let mut store = store();
    let queue = store.write(OWNER, |write| Deque::<u64>::new(write))?;
    let mut expected = VecDeque::new();
    let mut random = 0x1234_5678_abcd_ef01_u64;
    for step in 0..4000u64 {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        store.write(OWNER, |write| {
            match random % 6 {
                0 | 1 => {
                    queue.push_back(write, step)?;
                    expected.push_back(step);
                }
                2 | 3 => {
                    queue.push_front(write, step)?;
                    expected.push_front(step);
                }
                4 => assert_eq!(queue.pop_back(write)?, expected.pop_back()),
                _ => assert_eq!(queue.pop_front(write)?, expected.pop_front()),
            }
            assert_eq!(queue.len(write)?, expected.len() as u64);
            Ok(())
        })?;
        if step % 83 == 0 {
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |read| {
                let mut cursor = queue.cursor(read)?;
                for (index, value) in expected.iter().enumerate() {
                    assert_eq!(cursor.next(read)?, Some(*value));
                    assert_eq!(queue.get(read, index as u64)?, Some(*value));
                }
                assert_eq!(cursor.next(read)?, None);
                assert_eq!(queue.get(read, expected.len() as u64)?, None);
                Ok(())
            })?;
        }
    }
    support::write(&mut store, OWNER, |write| {
        while let Some(value) = expected.pop_front() {
            assert_eq!(queue.pop_front(write)?, Some(value));
        }
        assert_eq!(queue.pop_front(write)?, None);
        assert_eq!(queue.pop_back(write)?, None);
        queue.push_front(write, 11)?;
        assert_eq!(queue.pop_back(write)?, Some(11));
        queue.push_back(write, 12)?;
        assert_eq!(queue.pop_front(write)?, Some(12));
        Ok(())
    })
}

#[test]
fn cursor_rejects_mutation_and_wrong_schema_owner() -> Result<()> {
    let mut store = store();
    let queue = store.write(OWNER, |write| {
        let queue = Deque::<u64>::new(write)?;
        queue.push_back(write, 1)?;
        Ok(queue)
    })?;
    let mut cursor = store.read(OWNER, |read| queue.cursor(read))?;
    store.write(OWNER, |write| queue.push_front(write, 2))?;
    assert_eq!(
        store.read(OWNER, |read| cursor.next(read)),
        Err(Error::StaleCursor)
    );
    assert_eq!(
        store.read(OwnerId(8), |read| queue.len(read)),
        Err(Error::WrongOwner)
    );
    assert_eq!(
        store.read(OWNER, |read| Deque::<u32>::from_id(queue.id()).len(read)),
        Err(Error::SchemaMismatch)
    );
    Ok(())
}

#[test]
fn endpoints_and_prefix_pruning_reuse_chunks() -> Result<()> {
    let mut store = store();
    let queue = store.write(OWNER, |write| Deque::<u64>::new(write))?;
    let empty_blocks = store.stats()?.allocated_blocks;
    for round in 0..12 {
        store.write(OWNER, |write| {
            for value in 0..1000 {
                queue.push_back(write, value)?;
            }
            for _ in 0..10 {
                assert_eq!(queue.truncate_front(write, 100)?, 100);
            }
            assert!(queue.is_empty(write)?);
            Ok(())
        })?;
        assert_eq!(
            store.stats()?.allocated_blocks,
            empty_blocks + 2,
            "one control and one empty slab for the shared chunk/index class, round {round}"
        );
    }
    let after = store.stats()?;
    assert_eq!(after.arena_count, 1);
    store.write(OWNER, |write| {
        queue.retire(write)?;
        while write.reclaim_step(2)? != 0 {}
        Ok(())
    })?;
    assert_eq!(store.stats()?.live_resources, 0);
    Ok(())
}

#[test]
fn large_and_empty_values_use_bounded_out_of_line_storage() -> Result<()> {
    let mut store = store();
    let queue = store.write(OWNER, |write| Deque::<BoundedBytes<1024>>::new(write))?;
    let empty_blocks = store.stats()?.allocated_blocks;
    store.write(OWNER, |write| {
        queue.push_back(write, BoundedBytes::try_from(vec![7; 1000])?)?;
        queue.push_back(write, BoundedBytes::try_from(Vec::new())?)?;
        assert_eq!(queue.pop_front(write)?.unwrap().as_ref(), &[7; 1000]);
        assert!(queue.pop_front(write)?.unwrap().is_empty());
        Ok(())
    })?;
    // Only the chunk class was used: retain its control and one empty slab.
    assert_eq!(store.stats()?.allocated_blocks, empty_blocks + 2);
    Ok(())
}

#[test]
fn ring_sequences_survive_eviction_and_reopen() -> Result<()> {
    let mut store = store();
    assert!(support::write(&mut store, OWNER, |write| HistoryRing::<u64>::new(write, 0)).is_err());
    let ring = store.write(OWNER, |write| HistoryRing::<u64>::new(write, 75))?;
    for sequence in 0..1000 {
        store.write(OWNER, |write| {
            assert_eq!(ring.push(write, sequence * 3)?, sequence);
            let oldest = (sequence + 1).saturating_sub(75);
            assert_eq!(ring.oldest_sequence(write)?, oldest);
            assert_eq!(ring.next_sequence(write)?, sequence + 1);
            assert_eq!(ring.get(write, sequence)?, Some(sequence * 3));
            if oldest > 0 {
                assert_eq!(ring.get(write, oldest - 1)?, None);
            }
            Ok(())
        })?;
        if sequence % 71 == 0 {
            store = Store::open(store.into_memory())?;
        }
    }
    store.read(OWNER, |read| {
        assert_eq!(ring.len(read)?, 75);
        let mut cursor = ring.cursor(read)?;
        for sequence in 925..1000 {
            assert_eq!(cursor.next(read)?, Some(sequence * 3));
        }
        assert_eq!(cursor.next(read)?, None);
        Ok(())
    })
}

#[test]
fn ring_sequence_exhaustion_rolls_back_without_eviction() -> Result<()> {
    let mut store = store();
    let ring = store.write(OWNER, |write| {
        let ring = HistoryRing::<u64>::new(write, 1)?;
        ring.push(write, 4)?;
        let mut meta = write.meta(ring.id())?;
        meta.aux[1] = u64::MAX;
        write.set_meta(ring.id(), meta)?;
        Ok(ring)
    })?;
    assert_eq!(
        support::write(&mut store, OWNER, |write| ring.push(write, 5)),
        Err(Error::Overflow)
    );
    assert_eq!(
        store.read(OWNER, |read| ring.get(read, u64::MAX - 1))?,
        Some(4)
    );
    Ok(())
}

#[test]
fn stored_handles_retain_until_removed_not_until_copied() -> Result<()> {
    let mut store = store();
    let (child, parent) = store.write(OWNER, |write| {
        let child = Deque::<u64>::new(write)?;
        let parent = Deque::<Deque<u64>>::new(write)?;
        child.push_back(write, 99)?;
        parent.push_back(write, child)?;
        parent.push_back(write, child)?;
        Ok((child, parent))
    })?;
    assert!(support::write(&mut store, OWNER, |write| child.retire(write)).is_err());
    store.write(OWNER, |write| {
        parent.pop_front(write)?;
        Ok(())
    })?;
    assert!(support::write(&mut store, OWNER, |write| child.retire(write)).is_err());
    store.write(OWNER, |write| {
        parent.pop_front(write)?;
        child.retire(write)?;
        while write.reclaim_step(4)? != 0 {}
        Ok(())
    })?;
    assert!(store.read(OWNER, |read| child.len(read)).is_err());
    assert_eq!(store.read(OWNER, |read| parent.len(read))?, 0);
    Ok(())
}

#[test]
fn handle_codec_roundtrip_preserves_identity() -> Result<()> {
    let mut store = store();
    let queue = store.write(OWNER, |write| Deque::<u64>::new(write))?;
    let mut bytes = Vec::new();
    queue.encode(&mut bytes)?;
    assert_eq!(Deque::<u64>::decode(&bytes)?.id(), queue.id());
    let mut references = Vec::new();
    queue.visit_references(&mut |id| references.push(id));
    assert_eq!(references, vec![queue.id()]);
    Ok(())
}

#[test]
fn ignored_codec_failure_still_aborts_the_whole_command() -> Result<()> {
    let mut store = store();
    let queue = store.write(OWNER, |write| Deque::<BoundedBytes<20_000>>::new(write))?;
    let result = support::write(&mut store, OWNER, |write| {
        queue.push_back(write, BoundedBytes::try_from(vec![1; 100])?)?;
        assert_eq!(
            queue.push_front(write, BoundedBytes::try_from(vec![2; 17_000])?),
            Err(Error::Capacity)
        );
        Ok(()) // Catching the failed mutation cannot commit the previous push.
    });
    assert_eq!(result, Err(Error::Capacity));
    assert_eq!(store.read(OWNER, |read| queue.len(read))?, 0);
    Ok(())
}

#[test]
fn history_eviction_releases_only_the_evicted_reference() -> Result<()> {
    let mut store = store();
    let (first, second, ring) = store.write(OWNER, |write| {
        let first = Deque::<u64>::new(write)?;
        let second = Deque::<u64>::new(write)?;
        let ring = HistoryRing::<Deque<u64>>::new(write, 1)?;
        ring.push(write, first)?;
        Ok((first, second, ring))
    })?;
    assert!(support::write(&mut store, OWNER, |write| first.retire(write)).is_err());
    store.write(OWNER, |write| {
        ring.push(write, second)?;
        first.retire(write)?;
        while write.reclaim_step(4)? != 0 {}
        Ok(())
    })?;
    assert!(support::write(&mut store, OWNER, |write| second.retire(write)).is_err());
    assert_eq!(
        store.read(OWNER, |read| ring.get(read, 0).map(|v| v.map(|h| h.id())))?,
        None
    );
    assert_eq!(
        store.read(OWNER, |read| ring.get(read, 1).map(|v| v.map(|h| h.id())))?,
        Some(second.id())
    );
    Ok(())
}

#[test]
fn ring_push_and_overwrite_invalidate_cursors_in_each_storage() -> Result<()> {
    use cdk_rsx_store::{HybridMemory, Storage};
    for storage in [Storage::Retained, Storage::Stable] {
        for capacity in [1, 3] {
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let ring = store.write(OWNER, |w| {
                w.with_storage(storage, |w| HistoryRing::<u64>::new(w, capacity))
            })?;
            let mut empty = store.read(OWNER, |r| ring.cursor(r))?;
            assert_eq!(store.write(OWNER, |w| ring.push(w, 10))?, 0);
            assert_eq!(
                store.read(OWNER, |r| empty.next(r)),
                Err(Error::StaleCursor)
            );
            for sequence in 1..capacity {
                assert_eq!(
                    store.write(OWNER, |w| ring.push(w, sequence + 10))?,
                    sequence
                );
            }
            let mut full = store.read(OWNER, |r| ring.cursor(r))?;
            assert_eq!(
                store.write(OWNER, |w| ring.push(w, capacity + 10))?,
                capacity
            );
            assert_eq!(
                store.read(OWNER, |r| full.read_page(r, 8)),
                Err(Error::StaleCursor)
            );
            let store = Store::open(store.into_memory())?;
            store.read(OWNER, |r| {
                assert_eq!(ring.oldest_sequence(r)?, 1);
                assert_eq!(ring.next_sequence(r)?, capacity + 1);
                assert_eq!(ring.len(r)?, capacity);
                assert_eq!(ring.get(r, 0)?, None);
                for i in 1..=capacity {
                    assert_eq!(ring.get(r, i)?, Some(i + 10));
                }
                Ok(())
            })?;
        }
    }
    Ok(())
}
