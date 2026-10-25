//! Persisted sequence endpoints must survive reopening at every chunk residue.
use cdk_rsx_collections::{
    log::AppendLog,
    sequence::{Deque, HistoryRing},
};
use cdk_rsx_store::{HybridMemory, OwnerId, Result, Storage, Store, StoreWrite, VecMemory};
use std::collections::VecDeque;

const OWNER: OwnerId = OwnerId(0x53455148);
type TestStore = Store<HybridMemory<VecMemory, VecMemory>>;

fn store() -> Result<TestStore> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}

fn check_deque(store: &TestStore, queue: Deque<u64>, expected: &VecDeque<u64>) -> Result<()> {
    store.read(OWNER, |r| {
        assert_eq!(queue.len(r)?, expected.len() as u64);
        assert_eq!(queue.front(r)?, expected.front().copied());
        assert_eq!(queue.back(r)?, expected.back().copied());
        let mut cursor = queue.cursor(r)?;
        for (index, value) in expected.iter().enumerate() {
            assert_eq!(queue.get(r, index as u64)?, Some(*value));
            assert_eq!(cursor.next(r)?, Some(*value));
        }
        assert_eq!(queue.get(r, expected.len() as u64)?, None);
        assert_eq!(cursor.next(r)?, None);
        Ok(())
    })
}

#[test]
fn deque_reopens_at_every_first_slot_and_length_boundary() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        for first in 0..32_u64 {
            for len in [1, 31, 32, 33, 63, 64, 65] {
                // A fresh back insertion starts at slot 16. Leave a nonempty
                // suffix so prefix pruning reaches each first-slot residue.
                let skip = (first + 16) % 32;
                let queue = store.write(OWNER, |w| {
                    w.with_storage(storage, |w| {
                        let queue = Deque::<u64>::new(w)?;
                        for value in 0..skip + len {
                            queue.push_back(w, value)?;
                        }
                        assert_eq!(queue.truncate_front(w, skip as usize)?, skip as usize);
                        Ok(queue)
                    })
                })?;
                let mut expected: VecDeque<_> = (skip..skip + len).collect();
                store = Store::open(store.into_memory())?;
                check_deque(&store, queue, &expected)?;
                for action in 0..8 {
                    store.write(OWNER, |w| {
                        match action {
                            0 | 1 => {
                                queue.push_back(w, 1000 + action)?;
                                expected.push_back(1000 + action);
                            }
                            2 | 6 => assert_eq!(queue.pop_back(w)?, expected.pop_back()),
                            3 | 7 => {
                                queue.push_front(w, 1000 + action)?;
                                expected.push_front(1000 + action);
                            }
                            _ => assert_eq!(queue.pop_front(w)?, expected.pop_front()),
                        }
                        Ok(())
                    })?;
                    // Reconstruct all transient state after every endpoint
                    // mutation, including ordinary appends within one chunk.
                    store = Store::open(store.into_memory())?;
                    check_deque(&store, queue, &expected)?;
                }
                store.write(OWNER, |w| {
                    assert_eq!(queue.truncate_front(w, 1000)?, expected.len());
                    queue.push_front(w, 777)?;
                    assert_eq!(queue.pop_back(w)?, Some(777));
                    queue.push_back(w, 888)?;
                    assert_eq!(queue.pop_front(w)?, Some(888));
                    Ok(())
                })?;
                store = Store::open(store.into_memory())?;
                check_deque(&store, queue, &VecDeque::new())?;
                store.write(OWNER, |w| {
                    queue.retire(w)?;
                    while w.reclaim_step(8)? != 0 {}
                    Ok(())
                })?;
            }
        }
    }
    Ok(())
}

#[test]
fn ring_reopens_through_wraps_on_both_sides_of_chunk_capacity() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        for capacity in [1, 16, 31, 32, 33, 64, 65] {
            let mut store = store()?;
            let ring = store.write(OWNER, |w| {
                w.with_storage(storage, |w| HistoryRing::<u64>::new(w, capacity))
            })?;
            // Three complete first-slot cycles after reaching capacity; size
            // one also exercises eviction to empty before each replacement.
            for sequence in 0..capacity + 96 {
                assert_eq!(
                    store.write(OWNER, |w| ring.push(w, sequence * 7))?,
                    sequence
                );
                store = Store::open(store.into_memory())?;
                store.read(OWNER, |r| {
                    let next = sequence + 1;
                    let oldest = next.saturating_sub(capacity);
                    assert_eq!(ring.len(r)?, next - oldest);
                    assert_eq!(ring.oldest_sequence(r)?, oldest);
                    assert_eq!(ring.next_sequence(r)?, next);
                    let mut cursor = ring.cursor(r)?;
                    for position in oldest..next {
                        assert_eq!(ring.get(r, position)?, Some(position * 7));
                        assert_eq!(cursor.next(r)?, Some(position * 7));
                    }
                    assert_eq!(cursor.next(r)?, None);
                    assert_eq!(ring.get(r, next)?, None);
                    if oldest != 0 {
                        assert_eq!(ring.get(r, oldest - 1)?, None);
                    }
                    Ok(())
                })?;
            }
        }
    }
    Ok(())
}

fn check_log(store: &TestStore, log: AppendLog<u64>, first: u64, next: u64) -> Result<()> {
    store.read(OWNER, |r| {
        assert_eq!(log.first_position(r)?, first);
        assert_eq!(log.next_position(r)?, next);
        assert_eq!(log.len(r)?, next - first);
        let mut cursor = log.cursor_from(r, first)?;
        for position in first..next {
            assert_eq!(log.get(r, position)?, Some(position * 7));
            assert_eq!(cursor.next(r)?, Some(position * 7));
        }
        assert_eq!(cursor.next(r)?, None);
        assert_eq!(log.cursor_from(r, next)?.next(r)?, None);
        assert_eq!(log.get(r, next)?, None);
        if first != 0 {
            assert_eq!(log.get(r, first - 1)?, None);
        }
        Ok(())
    })
}

#[test]
fn log_reopens_and_reappends_after_partial_and_complete_prefix_pruning() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        for first in 32..64 {
            let mut store = store()?;
            let log = store.write(OWNER, |w| w.with_storage(storage, AppendLog::<u64>::new))?;
            store.write(OWNER, |w| {
                for position in 0..96 {
                    assert_eq!(log.append(w, position * 7)?, position);
                }
                Ok(())
            })?;
            loop {
                let progress = store.write(OWNER, |w| log.prune_before(w, first, 17))?;
                store = Store::open(store.into_memory())?;
                check_log(&store, log, progress.first, 96)?;
                if progress.done {
                    break;
                }
            }
            for position in 96..131 {
                assert_eq!(
                    store.write(OWNER, |w| log.append(w, position * 7))?,
                    position
                );
                store = Store::open(store.into_memory())?;
                check_log(&store, log, first, position + 1)?;
            }
            loop {
                let progress = store.write(OWNER, |w| log.prune_before(w, 131, 17))?;
                store = Store::open(store.into_memory())?;
                check_log(&store, log, progress.first, 131)?;
                if progress.done {
                    break;
                }
            }
            // Absolute positions keep advancing even though the chunk graph
            // was emptied and its next insertion restarts the physical layout.
            for position in 131..166 {
                assert_eq!(
                    store.write(OWNER, |w| log.append(w, position * 7))?,
                    position
                );
                store = Store::open(store.into_memory())?;
                check_log(&store, log, 131, position + 1)?;
            }
        }
    }
    Ok(())
}
