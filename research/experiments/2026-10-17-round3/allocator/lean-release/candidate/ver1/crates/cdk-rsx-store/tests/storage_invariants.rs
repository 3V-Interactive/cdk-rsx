//! Independent, black-box storage tests. No assumptions about node/header sizes.
mod support;
use cdk_rsx_store::{Error, OwnerId, Store, StoreRead, StoreWrite, VecMemory};

const ALICE: OwnerId = OwnerId(17);
const BOB: OwnerId = OwnerId(23);

#[test]
fn unknown_memory_is_not_silently_formatted() {
    assert!(Store::open(VecMemory::new()).is_err());
    assert!(Store::open(VecMemory::from_bytes(vec![0xa5; 4096])).is_err());
    assert!(Store::format(VecMemory::from_bytes(vec![0xa5; 4096])).is_err());
}

#[test]
fn formatting_existing_store_is_rejected() {
    let store = Store::format(VecMemory::new()).unwrap();
    assert!(Store::format(store.into_memory()).is_err());
}

#[test]
fn descriptor_ownership_survives_reopen() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let resource = store.write(ALICE, |tx| tx.create(41, 3)).unwrap();
    let store = Store::open(store.into_memory()).unwrap();
    let meta = store.read(ALICE, |read| read.meta(resource)).unwrap();
    assert_eq!(meta.kind, 41);
    assert_eq!(meta.schema, 3);
    assert_eq!(
        store.read(BOB, |read| read.meta(resource)),
        Err(Error::WrongOwner)
    );
}

#[test]
fn error_rolls_back_created_resources_and_metadata() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let resource = store.write(ALICE, |tx| tx.create(41, 3)).unwrap();
    let original = store.read(ALICE, |read| read.meta(resource)).unwrap();
    let mut escaped = None;
    let failed: cdk_rsx_store::Result<()> = support::write(&mut store, ALICE, |tx| {
        let mut meta = tx.meta(resource)?;
        meta.len = 1_234;
        tx.set_meta(resource, meta)?;
        escaped = Some(tx.create(52, 9)?);
        Err(Error::InvalidInput("abort test"))
    });
    assert_eq!(failed, Err(Error::InvalidInput("abort test")));
    assert_eq!(
        store.read(ALICE, |read| read.meta(resource)).unwrap(),
        original
    );
    assert!(
        store
            .read(ALICE, |read| read.meta(escaped.unwrap()))
            .is_err()
    );
    let store = Store::open(store.into_memory()).unwrap();
    assert_eq!(
        store.read(ALICE, |read| read.meta(resource)).unwrap(),
        original
    );
}

#[test]
fn panic_rolls_back_before_unwinding_to_caller() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let resource = store.write(ALICE, |tx| tx.create(41, 3)).unwrap();
    let original = store.read(ALICE, |read| read.meta(resource)).unwrap();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _: cdk_rsx_store::Result<()> = support::write(&mut store, ALICE, |tx| {
            let mut meta = tx.meta(resource)?;
            meta.len = 5;
            tx.set_meta(resource, meta)?;
            panic!("intentional transaction failure");
        });
    }));
    assert!(result.is_err());
    assert_eq!(
        store.read(ALICE, |read| read.meta(resource)).unwrap(),
        original
    );
    let store = Store::open(store.into_memory()).unwrap();
    assert_eq!(
        store.read(ALICE, |read| read.meta(resource)).unwrap(),
        original
    );
}

#[test]
fn block_contents_and_handles_survive_reopen() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (resource, block) = store
        .write(ALICE, |tx| {
            let resource = tx.create(41, 3)?;
            let block = tx.alloc(resource, 37)?;
            tx.write_block(resource, block, 7, b"persisted bytes")?;
            let mut meta = tx.meta(resource)?;
            meta.root = Some(block);
            meta.len = 1;
            meta.aux = [1, 2, 3, 4];
            tx.set_meta(resource, meta)?;
            Ok((resource, block))
        })
        .unwrap();
    let store = Store::open(store.into_memory()).unwrap();
    store
        .read(ALICE, |read| {
            assert_eq!(read.block_len(resource, block)?, 37);
            let mut bytes = [0_u8; 15];
            read.read_block(resource, block, 7, &mut bytes)?;
            assert_eq!(&bytes, b"persisted bytes");
            let meta = read.meta(resource)?;
            assert_eq!(meta.root, Some(block));
            assert_eq!(meta.len, 1);
            assert_eq!(meta.aux, [1, 2, 3, 4]);
            Ok(())
        })
        .unwrap();
    assert_eq!(
        store.read(BOB, |read| read.block_len(resource, block)),
        Err(Error::WrongOwner)
    );
}

#[test]
fn block_extent_checks_prevent_adjacent_resource_corruption() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (left, left_block, right, right_block) = store
        .write(ALICE, |tx| {
            let left = tx.create(41, 3)?;
            let right = tx.create(41, 3)?;
            let left_block = tx.alloc(left, 4)?;
            let right_block = tx.alloc(right, 4)?;
            tx.write_block(left, left_block, 0, b"left")?;
            tx.write_block(right, right_block, 0, b"safe")?;
            Ok((left, left_block, right, right_block))
        })
        .unwrap();
    assert!(
        support::write(&mut store, ALICE, |tx| tx.write_block(
            left,
            left_block,
            3,
            b"too long"
        ))
        .is_err()
    );
    assert!(
        support::write(&mut store, ALICE, |tx| tx.write_block(
            left,
            right_block,
            0,
            b"oops"
        ))
        .is_err()
    );
    assert!(
        store
            .read(ALICE, |read| read.block_len(left, right_block))
            .is_err()
    );
    store
        .read(ALICE, |read| {
            let mut value = [0; 4];
            read.read_block(left, left_block, 0, &mut value)?;
            assert_eq!(&value, b"left");
            read.read_block(right, right_block, 0, &mut value)?;
            assert_eq!(&value, b"safe");
            Ok(())
        })
        .unwrap();
}

#[test]
fn rollback_restores_writes_frees_and_allocation_state() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (resource, block) = store
        .write(ALICE, |tx| {
            let resource = tx.create(41, 3)?;
            let block = tx.alloc(resource, 4)?;
            tx.write_block(resource, block, 0, b"old!")?;
            Ok((resource, block))
        })
        .unwrap();
    let mut escaped_block = None;
    let result: cdk_rsx_store::Result<()> = support::write(&mut store, ALICE, |tx| {
        tx.write_block(resource, block, 0, b"new!")?;
        tx.free(resource, block)?;
        let allocated = tx.alloc(resource, 128 * 1024)?;
        tx.write_block(resource, allocated, 100, b"transient")?;
        escaped_block = Some(allocated);
        Err(Error::InvalidInput("cancel all mutations"))
    });
    assert!(result.is_err());
    let store = Store::open(store.into_memory()).unwrap();
    store
        .read(ALICE, |read| {
            let mut value = [0; 4];
            read.read_block(resource, block, 0, &mut value)?;
            assert_eq!(&value, b"old!");
            assert!(read.block_len(resource, escaped_block.unwrap()).is_err());
            Ok(())
        })
        .unwrap();
}

#[test]
fn freed_block_handle_never_aliases_a_replacement() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (resource, first) = store
        .write(ALICE, |tx| {
            let resource = tx.create(41, 3)?;
            Ok((resource, tx.alloc(resource, 48)?))
        })
        .unwrap();
    let second = store
        .write(ALICE, |tx| {
            tx.free(resource, first)?;
            let second = tx.alloc(resource, 48)?;
            tx.write_block(resource, second, 0, b"replacement")?;
            Ok(second)
        })
        .unwrap();
    assert_ne!(first, second);
    assert!(
        store
            .read(ALICE, |read| read.block_len(resource, first))
            .is_err()
    );
    assert!(support::write(&mut store, ALICE, |tx| tx.free(resource, first)).is_err());
    let store = Store::open(store.into_memory()).unwrap();
    store
        .read(ALICE, |read| {
            let mut bytes = [0; 11];
            read.read_block(resource, second, 0, &mut bytes)?;
            assert_eq!(&bytes, b"replacement");
            Ok(())
        })
        .unwrap();
}

#[test]
fn retirement_is_bounded_durable_and_owner_scoped() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let retiring = store
        .write(ALICE, |tx| {
            let resource = tx.create(41, 3)?;
            for _ in 0..7 {
                tx.alloc(resource, 128)?;
            }
            tx.retire(resource)?;
            Ok(resource)
        })
        .unwrap();
    let live = store.write(BOB, |tx| tx.create(52, 9)).unwrap();
    assert_eq!(
        support::write(&mut store, ALICE, |tx| tx.reclaim_step(0)),
        Ok(0)
    );
    assert_eq!(
        support::write(&mut store, BOB, |tx| tx.reclaim_step(100)),
        Ok(0)
    );
    let mut released = 0;
    for _ in 0..512 {
        store = Store::open(store.into_memory()).unwrap();
        let progress = store.write(ALICE, |tx| tx.reclaim_step(1)).unwrap();
        assert!(progress <= 1, "cleanup exceeded its unit budget");
        released += progress;
        if store.stats().unwrap().retired_resources == 0 {
            break;
        }
    }
    assert_eq!(store.stats().unwrap().retired_resources, 0);
    assert!(released > 0);
    assert_eq!(
        support::write(&mut store, ALICE, |tx| tx.reclaim_step(1)),
        Ok(0)
    );
    assert!(store.read(ALICE, |read| read.meta(retiring)).is_err());
    assert_eq!(store.read(BOB, |read| read.meta(live)).unwrap().schema, 9);
    let replacement = store.write(ALICE, |tx| tx.create(41, 4)).unwrap();
    assert_ne!(replacement, retiring);
    assert!(store.read(ALICE, |read| read.meta(retiring)).is_err());
    assert_eq!(
        store
            .read(ALICE, |read| read.meta(replacement))
            .unwrap()
            .schema,
        4
    );
}

#[test]
fn counted_retention_edges_block_retirement_until_released() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (parent, child) = store
        .write(ALICE, |tx| {
            let parent = tx.create(41, 3)?;
            let child = tx.create(41, 3)?;
            tx.retain(parent, child)?;
            tx.retain(parent, child)?;
            Ok((parent, child))
        })
        .unwrap();
    assert_eq!(
        support::write(&mut store, ALICE, |tx| tx.retire(child)),
        Err(Error::Busy)
    );
    store.write(ALICE, |tx| tx.release(parent, child)).unwrap();
    let mut store = Store::open(store.into_memory()).unwrap();
    assert_eq!(
        support::write(&mut store, ALICE, |tx| tx.retire(child)),
        Err(Error::Busy)
    );
    assert!(store.read(ALICE, |read| read.meta(child)).is_ok());
    store.write(ALICE, |tx| tx.release(parent, child)).unwrap();
    store.write(ALICE, |tx| tx.retire(child)).unwrap();
}

#[test]
fn reference_cycles_and_cross_owner_edges_are_rejected() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (a, b, c) = store
        .write(ALICE, |tx| {
            let a = tx.create(41, 3)?;
            let b = tx.create(41, 3)?;
            let c = tx.create(41, 3)?;
            tx.retain(a, b)?;
            tx.retain(b, c)?;
            Ok((a, b, c))
        })
        .unwrap();
    assert!(support::write(&mut store, ALICE, |tx| tx.retain(c, a)).is_err());
    assert!(support::write(&mut store, ALICE, |tx| tx.retain(a, a)).is_err());
    let foreign = store.write(BOB, |tx| tx.create(41, 3)).unwrap();
    assert_eq!(
        support::write(&mut store, ALICE, |tx| tx.retain(a, foreign)),
        Err(Error::WrongOwner)
    );
    assert_eq!(
        support::write(&mut store, ALICE, |tx| tx.retire(b)),
        Err(Error::Busy)
    );
    assert_eq!(
        support::write(&mut store, ALICE, |tx| tx.retire(c)),
        Err(Error::Busy)
    );
}

#[test]
fn retiring_source_releases_edges_before_target_can_retire() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (source, target) = store
        .write(ALICE, |tx| {
            let source = tx.create(41, 3)?;
            let target = tx.create(41, 3)?;
            tx.alloc(source, 16)?;
            tx.retain(source, target)?;
            Ok((source, target))
        })
        .unwrap();
    store.write(ALICE, |tx| tx.retire(source)).unwrap();
    for _ in 0..16 {
        store = Store::open(store.into_memory()).unwrap();
        if store.write(ALICE, |tx| tx.reclaim_step(1)).unwrap() == 0 {
            break;
        }
    }
    assert!(store.read(ALICE, |read| read.meta(target)).is_ok());
    store.write(ALICE, |tx| tx.retire(target)).unwrap();
}

#[test]
fn free_space_is_reused_across_allocation_sizes() {
    use cdk_rsx_store::Memory;
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (resource, large) = store
        .write(ALICE, |tx| {
            let resource = tx.create(41, 3)?;
            Ok((resource, tx.alloc(resource, 64 * 1024)?))
        })
        .unwrap();
    let memory = store.into_memory();
    let high_water = memory.len();
    let mut store = Store::open(memory).unwrap();
    store
        .write(ALICE, |tx| {
            tx.free(resource, large)?;
            for i in 0..16 {
                let block = tx.alloc(resource, 1024)?;
                tx.write_block(resource, block, 0, &[i])?;
            }
            Ok(())
        })
        .unwrap();
    assert_eq!(
        store.into_memory().len(),
        high_water,
        "smaller allocations should reuse the freed extent"
    );
}

#[test]
fn backing_write_failures_leave_preexisting_data_consistent() {
    use cdk_rsx_store::Memory;
    use std::{cell::Cell, rc::Rc};

    struct FailOnce {
        memory: VecMemory,
        writes_left: Rc<Cell<Option<usize>>>,
    }
    impl support::SnapshotMemory for FailOnce {
        type Snapshot = VecMemory;
        fn checkpoint(&self) -> VecMemory {
            self.memory.clone()
        }
        fn restore(&self, saved: VecMemory) -> Self {
            Self {
                memory: saved,
                writes_left: self.writes_left.clone(),
            }
        }
    }
    impl Memory for FailOnce {
        fn len(&self) -> u64 {
            self.memory.len()
        }
        fn grow_to(&mut self, len: u64) -> cdk_rsx_store::Result<()> {
            self.memory.grow_to(len)
        }
        fn read(&self, offset: u64, out: &mut [u8]) -> cdk_rsx_store::Result<()> {
            self.memory.read(offset, out)
        }
        fn write(&mut self, offset: u64, data: &[u8]) -> cdk_rsx_store::Result<()> {
            if let Some(left) = self.writes_left.get() {
                if left == 0 {
                    self.writes_left.set(None); // Undo writes can now succeed.
                    return Err(Error::Capacity);
                }
                self.writes_left.set(Some(left - 1));
            }
            self.memory.write(offset, data)
        }
    }

    let mut seed = Store::format(VecMemory::new()).unwrap();
    let (resource, original_block) = seed
        .write(ALICE, |tx| {
            let resource = tx.create(41, 3)?;
            let block = tx.alloc(resource, 8)?;
            tx.write_block(resource, block, 0, b"original")?;
            Ok((resource, block))
        })
        .unwrap();
    let baseline_stats = seed.stats().unwrap();
    let baseline = seed.into_memory().into_bytes();
    let mut failures = 0;
    for fail_after in 0..96 {
        let writes_left = Rc::new(Cell::new(None));
        let backing = FailOnce {
            memory: VecMemory::from_bytes(baseline.clone()),
            writes_left: writes_left.clone(),
        };
        let mut store = Store::open(backing).unwrap();
        writes_left.set(Some(fail_after));
        let result = support::write(&mut store, ALICE, |tx| {
            tx.write_block(resource, original_block, 0, b"modified")?;
            let child = tx.create(52, 9)?;
            let block = tx.alloc(child, 512)?;
            tx.write_block(child, block, 0, b"new child")?;
            tx.retain(resource, child)?;
            Ok(child)
        });
        writes_left.set(None);
        if result.is_err() {
            failures += 1;
            let store = Store::open(store.into_memory()).unwrap();
            let stats = store.stats().unwrap();
            assert_eq!(stats.logical_bytes, baseline_stats.logical_bytes);
            assert_eq!(stats.live_resources, baseline_stats.live_resources);
            assert_eq!(stats.retired_resources, baseline_stats.retired_resources);
            assert_eq!(stats.allocated_blocks, baseline_stats.allocated_blocks);
            assert_eq!(stats.allocated_bytes, baseline_stats.allocated_bytes);
            assert_eq!(stats.descriptor_pages, baseline_stats.descriptor_pages);
            store
                .read(ALICE, |read| {
                    let mut bytes = [0; 8];
                    read.read_block(resource, original_block, 0, &mut bytes)?;
                    assert_eq!(&bytes, b"original", "failure after {fail_after} writes");
                    assert_eq!(read.meta(resource)?.schema, 3);
                    Ok(())
                })
                .unwrap();
        }
    }
    assert!(
        failures > 8,
        "fault injection must cover several mutation stages"
    );
}

#[test]
fn mixed_size_churn_preserves_all_live_blocks_across_reopen() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let resources = store
        .write(ALICE, |tx| {
            Ok([tx.create(41, 3)?, tx.create(41, 3)?, tx.create(41, 3)?])
        })
        .unwrap();
    let mut live = Vec::new();
    let mut state = 0x2ec5_91a7_u64;
    for step in 0..1200_u64 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        if !live.is_empty() && (live.len() >= 96 || state & 3 == 0) {
            let index = (state as usize) % live.len();
            let (resource, block, _, _) = live.swap_remove(index);
            store.write(ALICE, |tx| tx.free(resource, block)).unwrap();
            assert!(
                store
                    .read(ALICE, |read| read.block_len(resource, block))
                    .is_err()
            );
        } else {
            let resource = resources[(state as usize) % resources.len()];
            let len = ((state >> 16) % 8192 + 1) as usize;
            let byte = (step % 251) as u8;
            let bytes = vec![byte; len];
            let block = store
                .write(ALICE, |tx| {
                    let block = tx.alloc(resource, len as u64)?;
                    tx.write_block(resource, block, 0, &bytes)?;
                    Ok(block)
                })
                .unwrap();
            live.push((resource, block, len, byte));
        }
        if step % 61 == 0 {
            store = Store::open(store.into_memory()).unwrap();
            store
                .read(ALICE, |read| {
                    for &(resource, block, len, byte) in &live {
                        let mut actual = vec![0; len];
                        read.read_block(resource, block, 0, &mut actual)?;
                        assert!(
                            actual.iter().all(|&b| b == byte),
                            "live block changed at step {step}"
                        );
                    }
                    Ok(())
                })
                .unwrap();
        }
    }
    store
        .write(ALICE, |tx| {
            for &(resource, block, _, _) in &live {
                tx.free(resource, block)?;
            }
            Ok(())
        })
        .unwrap();
    for resource in resources {
        assert!(store.read(ALICE, |read| read.meta(resource)).is_ok());
    }
}

#[test]
fn retention_tree_handles_branching_and_nonsequential_removal() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (parent, children) = store
        .write(ALICE, |tx| {
            let parent = tx.create(41, 3)?;
            let mut children = Vec::new();
            for _ in 0..96 {
                let child = tx.create(41, 3)?;
                tx.retain(parent, child)?;
                children.push(child);
            }
            Ok((parent, children))
        })
        .unwrap();
    // Multiplication by 37 permutes this 96-entry set.
    for step in 0..96 {
        let child = children[(step * 37) % 96];
        assert_eq!(
            support::write(&mut store, ALICE, |tx| tx.retire(child)),
            Err(Error::Busy)
        );
        store
            .write(ALICE, |tx| {
                tx.release(parent, child)?;
                tx.retire(child)
            })
            .unwrap();
        if step % 13 == 0 {
            store = Store::open(store.into_memory()).unwrap();
        }
    }
    assert!(store.read(ALICE, |read| read.meta(parent)).is_ok());
    store.write(ALICE, |tx| tx.retire(parent)).unwrap();
}

#[test]
fn caught_mutation_errors_still_abort_the_whole_command() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (resource, block) = store
        .write(ALICE, |tx| {
            let resource = tx.create(41, 3)?;
            let block = tx.alloc(resource, 4)?;
            tx.write_block(resource, block, 0, b"old!")?;
            Ok((resource, block))
        })
        .unwrap();
    let original = store.read(ALICE, |read| read.meta(resource)).unwrap();
    let result = support::write(&mut store, ALICE, |tx| {
        tx.write_block(resource, block, 0, b"new!")?;
        assert_eq!(
            tx.write_block(resource, block, 4, b"overflow"),
            Err(Error::Bounds)
        );
        // Deliberately swallow the error and continue: neither write may commit.
        tx.write_block(resource, block, 0, b"last")?;
        Ok(123)
    });
    assert_eq!(result, Err(Error::Bounds));
    let store = Store::open(store.into_memory()).unwrap();
    store
        .read(ALICE, |read| {
            let mut bytes = [0; 4];
            read.read_block(resource, block, 0, &mut bytes)?;
            assert_eq!(&bytes, b"old!");
            assert_eq!(read.meta(resource)?, original);
            Ok(())
        })
        .unwrap();
}

#[test]
fn collection_mutation_error_traps_and_restores_prior_writes() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let resource = store.write(ALICE, |tx| tx.create(41, 3)).unwrap();
    let original = store.read(ALICE, |read| read.meta(resource)).unwrap();
    let result = support::write(&mut store, ALICE, |tx| {
        let failure: cdk_rsx_store::Result<()> = cdk_rsx_store::storage::mutation(tx, |tx| {
            let mut meta = tx.meta(resource)?;
            meta.len = 99;
            tx.set_meta(resource, meta)?;
            Err(Error::Codec("failed after an earlier structural write"))
        });
        assert!(failure.is_err());
        Ok(())
    });
    assert_eq!(
        result,
        Err(Error::Codec("failed after an earlier structural write"))
    );
    assert_eq!(
        store.read(ALICE, |read| read.meta(resource)).unwrap(),
        original
    );
}

#[test]
fn interleaved_owner_retirement_queues_resume_without_false_zero() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    for owner in [ALICE, BOB, ALICE, BOB, ALICE] {
        store
            .write(owner, |tx| {
                let resource = tx.create(41, 3)?;
                tx.alloc(resource, 4)?;
                tx.retire(resource)
            })
            .unwrap();
    }
    assert_eq!(store.stats().unwrap().retired_resources, 5);
    for _ in 0..6 {
        // Three Alice allocations and their three descriptors.
        store = Store::open(store.into_memory()).unwrap();
        assert_eq!(
            support::write(&mut store, ALICE, |tx| tx.reclaim_step(1)),
            Ok(1)
        );
    }
    assert_eq!(store.stats().unwrap().retired_resources, 2);
    assert_eq!(
        support::write(&mut store, ALICE, |tx| tx.reclaim_step(1)),
        Ok(0)
    );
    for _ in 0..4 {
        store = Store::open(store.into_memory()).unwrap();
        assert_eq!(
            support::write(&mut store, BOB, |tx| tx.reclaim_step(1)),
            Ok(1)
        );
    }
    assert_eq!(store.stats().unwrap().retired_resources, 0);
    assert_eq!(
        support::write(&mut store, BOB, |tx| tx.reclaim_step(1)),
        Ok(0)
    );
}

#[test]
fn aborted_retirement_restores_both_durable_and_cached_queue_heads() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (older, newer) = store
        .write(ALICE, |tx| Ok((tx.create(41, 3)?, tx.create(41, 3)?)))
        .unwrap();
    store.write(ALICE, |tx| tx.retire(older)).unwrap();
    let result: cdk_rsx_store::Result<()> = support::write(&mut store, ALICE, |tx| {
        tx.retire(newer)?;
        tx.reclaim_step(1)?;
        Err(Error::InvalidInput("abort retirement and cleanup"))
    });
    assert!(result.is_err());
    assert!(store.read(ALICE, |read| read.meta(newer)).is_ok());
    assert_eq!(store.stats().unwrap().retired_resources, 1);
    assert_eq!(
        support::write(&mut store, ALICE, |tx| tx.reclaim_step(1)),
        Ok(1)
    );
    assert_eq!(
        support::write(&mut store, ALICE, |tx| tx.reclaim_step(1)),
        Ok(0)
    );
    let store = Store::open(store.into_memory()).unwrap();
    assert!(store.read(ALICE, |read| read.meta(newer)).is_ok());
    assert_eq!(store.stats().unwrap().retired_resources, 0);
}

#[test]
fn allocation_writes_and_frees_invalidate_resource_revision() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let resource = store.write(ALICE, |tx| tx.create(41, 3)).unwrap();
    let initial = store
        .read(ALICE, |read| read.meta(resource))
        .unwrap()
        .revision;
    let block = store.write(ALICE, |tx| tx.alloc(resource, 8)).unwrap();
    let allocated = store
        .read(ALICE, |read| read.meta(resource))
        .unwrap()
        .revision;
    assert!(allocated > initial);
    store
        .write(ALICE, |tx| tx.write_block(resource, block, 0, b"contents"))
        .unwrap();
    let written = store
        .read(ALICE, |read| read.meta(resource))
        .unwrap()
        .revision;
    assert!(written > allocated);
    store
        .write(ALICE, |tx| {
            let mut meta = tx.meta(resource)?;
            meta.root = Some(block);
            tx.set_meta(resource, meta)
        })
        .unwrap();
    let rooted = store
        .read(ALICE, |read| read.meta(resource))
        .unwrap()
        .revision;
    store.write(ALICE, |tx| tx.free(resource, block)).unwrap();
    let freed = store.read(ALICE, |read| read.meta(resource)).unwrap();
    assert!(freed.revision > rooted);
    assert_eq!(freed.root, None);
}

#[test]
fn every_retention_count_change_invalidates_both_resource_revisions() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (parent, child) = store
        .write(ALICE, |tx| Ok((tx.create(41, 3)?, tx.create(41, 3)?)))
        .unwrap();
    let mut previous = store
        .read(ALICE, |read| {
            Ok((read.meta(parent)?.revision, read.meta(child)?.revision))
        })
        .unwrap();
    for retain in [true, true, false, false] {
        store
            .write(ALICE, |tx| {
                if retain {
                    tx.retain(parent, child)
                } else {
                    tx.release(parent, child)
                }
            })
            .unwrap();
        store = Store::open(store.into_memory()).unwrap();
        let next = store
            .read(ALICE, |read| {
                Ok((read.meta(parent)?.revision, read.meta(child)?.revision))
            })
            .unwrap();
        assert!(next.0 > previous.0);
        assert!(next.1 > previous.1);
        previous = next;
    }
    assert_eq!(store.read(ALICE, |read| read.inbound_refs(child)), Ok(0));
}

#[test]
fn warmed_read_caches_still_validate_complete_resource_and_block_identities() {
    use cdk_rsx_store::{BlockId, Codec, ResourceId};
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (left, right, block) = store
        .write(ALICE, |tx| {
            let left = tx.create(41, 3)?;
            let right = tx.create(41, 3)?;
            let block = tx.alloc(right, 4)?;
            tx.write_block(right, block, 0, b"safe")?;
            Ok((left, right, block))
        })
        .unwrap();
    store
        .read(ALICE, |read| {
            read.meta(left)?;
            read.meta(right)?;
            assert_eq!(read.block_len(right, block)?, 4);
            let mut bytes = [0; 4];
            read.read_block(right, block, 0, &mut bytes)?;
            assert_eq!(&bytes, b"safe");
            assert!(read.block_len(left, block).is_err());
            assert!(read.read_block(left, block, 0, &mut bytes).is_err());
            let mut forged = cdk_rsx_store::codec::to_bytes(&right)?;
            forged[24..32].copy_from_slice(&(right.serial() + 1).to_le_bytes());
            assert!(read.meta(ResourceId::decode(&forged)?).is_err());
            assert!(
                read.block_len(
                    right,
                    BlockId {
                        offset: block.offset,
                        incarnation: block.incarnation + 1
                    }
                )
                .is_err()
            );
            // Failed checks do not evict or corrupt the valid identity.
            assert_eq!(read.block_len(right, block)?, 4);
            Ok(())
        })
        .unwrap();
}

#[test]
fn write_cache_rejects_freed_retired_and_reused_identities() {
    use cdk_rsx_store::storage::MAX_ALLOCATION;
    use cdk_rsx_store::{HybridMemory, Storage};
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store =
            Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap();
        store
            .write(ALICE, |write| {
                write.with_storage(storage, |write| {
                    let resource = write.create(41, 3)?;
                    let old = write.alloc(resource, MAX_ALLOCATION)?;
                    assert_eq!(write.block_len(resource, old)?, MAX_ALLOCATION);
                    write.free(resource, old)?;
                    assert_eq!(write.block_len(resource, old), Err(Error::StaleHandle));
                    let replacement = write.alloc(resource, MAX_ALLOCATION)?;
                    assert_eq!(replacement.offset, old.offset);
                    assert_ne!(replacement.incarnation, old.incarnation);
                    assert_eq!(write.block_len(resource, replacement)?, MAX_ALLOCATION);
                    assert_eq!(write.block_len(resource, old), Err(Error::StaleHandle));
                    write.retire(resource)?;
                    assert_eq!(write.block_len(resource, replacement), Err(Error::Retired));
                    assert_eq!(write.reclaim_step(8)?, 2);
                    let next = write.create(41, 3)?;
                    assert_eq!(next.slot(), resource.slot());
                    assert_ne!(next.serial(), resource.serial());
                    assert_eq!(write.meta(resource), Err(Error::StaleHandle));
                    assert_eq!(write.meta(next)?.kind, 41);
                    Ok(())
                })
            })
            .unwrap();
    }
}

#[test]
fn repeated_payload_writes_preserve_metadata_and_persist_current_revision() {
    use cdk_rsx_store::{HybridMemory, Storage};
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store =
            Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap();
        let (resource, block, expected) = store
            .write(ALICE, |write| {
                write.with_storage(storage, |write| {
                    let resource = write.create(41, 3)?;
                    let block = write.alloc(resource, 8)?;
                    let mut meta = write.meta(resource)?;
                    meta.root = Some(block);
                    meta.len = 73;
                    meta.aux = [11, 29, 47, 83];
                    write.set_meta(resource, meta)?;
                    let mut expected = write.meta(resource)?;
                    for bytes in [b"version1", b"version2"] {
                        write.write_block(resource, block, 0, bytes)?;
                        expected.revision += 1;
                        assert_eq!(write.meta(resource)?, expected);
                    }
                    Ok((resource, block, expected))
                })
            })
            .unwrap();
        let store = Store::open(store.into_memory()).unwrap();
        store
            .read(ALICE, |read| {
                assert_eq!(read.meta(resource)?, expected);
                let mut bytes = [0; 8];
                read.read_block(resource, block, 0, &mut bytes)?;
                assert_eq!(&bytes, b"version2");
                Ok(())
            })
            .unwrap();
    }
}

#[test]
fn freeing_head_tail_and_root_preserves_unrelated_metadata() {
    use cdk_rsx_store::{HybridMemory, Storage};
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store =
            Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap();
        let (resource, head, mut expected) = store
            .write(ALICE, |write| {
                write.with_storage(storage, |write| {
                    let resource = write.create(41, 3)?;
                    let tail = write.alloc(resource, 8)?;
                    let root = write.alloc(resource, 8)?;
                    let head = write.alloc(resource, 8)?;
                    let mut expected = write.meta(resource)?;
                    expected.root = Some(root);
                    expected.len = 73;
                    expected.aux = [11, 29, 47, 83];
                    write.set_meta(resource, expected)?;
                    expected = write.meta(resource)?;
                    write.free(resource, tail)?;
                    expected.revision += 1;
                    assert_eq!(write.meta(resource)?, expected);
                    write.free(resource, root)?;
                    expected.revision += 1;
                    expected.root = None;
                    assert_eq!(write.meta(resource)?, expected);
                    Ok((resource, head, expected))
                })
            })
            .unwrap();
        let mut store = Store::open(store.into_memory()).unwrap();
        assert_eq!(store.read(ALICE, |read| read.meta(resource)).unwrap(), expected);
        store.write(ALICE, |write| write.free(resource, head)).unwrap();
        expected.revision += 1;
        let mut store = Store::open(store.into_memory()).unwrap();
        assert_eq!(store.read(ALICE, |read| read.meta(resource)).unwrap(), expected);
        store
            .write(ALICE, |write| {
                write.retire(resource)?;
                assert_eq!(write.reclaim_step(8)?, 1);
                Ok(())
            })
            .unwrap();
    }
}
