//! Black-box allocation-group safety and placement tests.
//!
//! Address-region counts describe layout, not measured IC page faults or timing.
mod support;
use cdk_rsx_store::storage::{AllocationGroup, AllocationRole};
use cdk_rsx_store::{BlockId, Error, OwnerId, ResourceId, Store, StoreRead, StoreWrite, VecMemory};
use std::collections::BTreeSet;

const OWNER: OwnerId = OwnerId(37);
const OTHER_OWNER: OwnerId = OwnerId(41);

fn resource(store: &mut Store<VecMemory>) -> ResourceId {
    store.write(OWNER, |tx| tx.create(70, 1)).unwrap()
}

#[test]
fn automatic_groups_exceed_255_and_survive_reopen() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let owner_resource = resource(&mut store);
    let mut groups = Vec::new();
    for batch in 0..30_u64 {
        let next = store
            .write(OWNER, |tx| {
                let mut next = Vec::new();
                for item in 0..10_u64 {
                    let group = tx.new_group(owner_resource, AllocationRole::General)?;
                    let block = tx.alloc_in(owner_resource, group, 8)?;
                    let value = batch * 10 + item;
                    tx.write_block(owner_resource, block, 0, &value.to_le_bytes())?;
                    next.push((group, block, value));
                }
                Ok(next)
            })
            .unwrap();
        groups.extend(next);
    }
    let unique: BTreeSet<_> = groups
        .iter()
        .map(|(group, _, _)| group.to_words())
        .collect();
    assert_eq!(unique.len(), 300);
    assert_eq!(store.stats().unwrap().allocation_groups, 300);
    store = Store::open(store.into_memory()).unwrap();
    store
        .read(OWNER, |read| {
            for (group, block, value) in &groups {
                assert_eq!(
                    AllocationGroup::from_words(owner_resource, group.to_words())?,
                    *group
                );
                let mut actual = [0; 8];
                read.read_block(owner_resource, *block, 0, &mut actual)?;
                assert_eq!(u64::from_le_bytes(actual), *value);
            }
            Ok(())
        })
        .unwrap();
    // Decoding does not itself authorize the handle; actual use checks its owner
    // and durable incarnation. It remains usable after a fresh store opens.
    let last = groups.last().unwrap().0;
    store
        .write(OWNER, |tx| tx.alloc_in(owner_resource, last, 1))
        .unwrap();
}

#[test]
fn group_ownership_is_checked_for_allocation_and_trimming() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let first = resource(&mut store);
    let second = resource(&mut store);
    let group = store
        .write(OWNER, |tx| tx.new_group(first, AllocationRole::Index))
        .unwrap();
    assert!(support::write(&mut store, OWNER, |tx| tx.alloc_in(second, group, 20)).is_err());
    assert!(support::write(&mut store, OWNER, |tx| tx.trim_group(second, group, 1)).is_err());
    assert_eq!(
        support::write(&mut store, OTHER_OWNER, |tx| tx.alloc_in(first, group, 20)),
        Err(Error::WrongOwner)
    );
    assert_eq!(
        support::write(&mut store, OTHER_OWNER, |tx| tx.trim_group(first, group, 1)),
        Err(Error::WrongOwner)
    );
    store
        .write(OWNER, |tx| tx.alloc_in(first, group, 20))
        .unwrap();
}

#[test]
fn catching_group_allocation_failure_cannot_commit_partial_work() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let first = resource(&mut store);
    let second = resource(&mut store);
    let group = store
        .write(OWNER, |tx| tx.new_group(first, AllocationRole::Index))
        .unwrap();
    let original = store.read(OWNER, |read| read.meta(second)).unwrap();
    let result = support::write(&mut store, OWNER, |tx| {
        let mut meta = tx.meta(second)?;
        meta.len = 42;
        tx.set_meta(second, meta)?;
        assert!(tx.alloc_in(second, group, 512).is_err());
        Ok(())
    });
    assert!(result.is_err());
    assert_eq!(
        store.read(OWNER, |read| read.meta(second)).unwrap(),
        original
    );
}

#[test]
fn ordinary_blocks_cannot_impersonate_allocation_groups() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let owner_resource = resource(&mut store);
    let block = store
        .write(OWNER, |tx| tx.alloc(owner_resource, 144))
        .unwrap();
    let fabricated =
        AllocationGroup::from_words(owner_resource, [block.offset, block.incarnation]).unwrap();
    assert!(
        support::write(&mut store, OWNER, |tx| tx.alloc_in(
            owner_resource,
            fabricated,
            1
        ))
        .is_err()
    );
    assert!(AllocationGroup::from_words(owner_resource, [0, 0]).is_err());
}

#[test]
fn public_writes_and_resource_roots_cannot_mutate_group_control_blocks() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let owner_resource = resource(&mut store);
    let (group, ordinary) = store
        .write(OWNER, |tx| {
            let group = tx.new_group(owner_resource, AllocationRole::General)?;
            let ordinary = tx.alloc(owner_resource, 6)?;
            tx.write_block(owner_resource, ordinary, 0, b"before")?;
            Ok((group, ordinary))
        })
        .unwrap();
    let [offset, incarnation] = group.to_words();
    let control = BlockId {
        offset,
        incarnation,
    };
    let result = support::write(&mut store, OWNER, |tx| {
        tx.write_block(owner_resource, ordinary, 0, b"after!")?;
        tx.block_len(owner_resource, control)?;
        assert_eq!(
            tx.write_block(owner_resource, control, 0, &[0; 8]),
            Err(Error::WrongKind)
        );
        Ok(())
    });
    assert_eq!(result, Err(Error::WrongKind));
    store
        .read(OWNER, |read| {
            let mut bytes = [0; 6];
            read.read_block(owner_resource, ordinary, 0, &mut bytes)?;
            assert_eq!(&bytes, b"before");
            Ok(())
        })
        .unwrap();

    let original = store.read(OWNER, |read| read.meta(owner_resource)).unwrap();
    let result = support::write(&mut store, OWNER, |tx| {
        let mut changed = original.clone();
        changed.len = 19;
        tx.set_meta(owner_resource, changed.clone())?;
        changed.root = Some(control);
        tx.block_len(owner_resource, control)?;
        assert_eq!(tx.set_meta(owner_resource, changed), Err(Error::WrongKind));
        Ok(())
    });
    assert_eq!(result, Err(Error::WrongKind));
    assert_eq!(
        store.read(OWNER, |read| read.meta(owner_resource)).unwrap(),
        original
    );
    store
        .write(OWNER, |tx| tx.alloc_in(owner_resource, group, 32))
        .unwrap();
}

#[test]
fn groups_from_different_stores_do_not_alias_matching_offsets_and_incarnations() {
    let mut first = Store::format(VecMemory::new()).unwrap();
    let mut second = Store::format(VecMemory::new()).unwrap();
    let first_resource = resource(&mut first);
    let second_resource = resource(&mut second);
    let first_group = first
        .write(OWNER, |tx| {
            tx.new_group(first_resource, AllocationRole::General)
        })
        .unwrap();
    let second_group = second
        .write(OWNER, |tx| {
            tx.new_group(second_resource, AllocationRole::General)
        })
        .unwrap();
    assert_eq!(first_group.to_words(), second_group.to_words());
    assert_ne!(first_group, second_group);
    assert_eq!(
        support::write(&mut first, OWNER, |tx| tx.alloc_in(
            first_resource,
            second_group,
            32
        )),
        Err(Error::WrongStore)
    );
    assert_eq!(
        support::write(&mut first, OWNER, |tx| tx.trim_group(
            first_resource,
            second_group,
            1
        )),
        Err(Error::WrongStore)
    );
    first
        .write(OWNER, |tx| tx.alloc_in(first_resource, first_group, 32))
        .unwrap();
    second
        .write(OWNER, |tx| tx.alloc_in(second_resource, second_group, 32))
        .unwrap();
}

#[test]
fn abort_restores_group_contents_freelists_and_reservations() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let owner_resource = resource(&mut store);
    let (group, block) = store
        .write(OWNER, |tx| {
            let group = tx.new_group(owner_resource, AllocationRole::General)?;
            let block = tx.alloc_in(owner_resource, group, 20)?;
            tx.write_block(owner_resource, block, 0, b"before")?;
            Ok((group, block))
        })
        .unwrap();
    let before = store.stats().unwrap();
    let mut escaped = None;
    let result: cdk_rsx_store::Result<()> = support::write(&mut store, OWNER, |tx| {
        tx.write_block(owner_resource, block, 0, b"after!")?;
        tx.free(owner_resource, block)?;
        tx.trim_group(owner_resource, group, 8)?;
        escaped = Some(tx.alloc_in(owner_resource, group, 128 * 1024)?);
        Err(Error::InvalidInput("abort grouped changes"))
    });
    assert!(result.is_err());
    let after = store.stats().unwrap();
    assert_eq!(after.group_reserved_bytes, before.group_reserved_bytes);
    assert_eq!(after.allocated_bytes, before.allocated_bytes);
    assert_eq!(after.allocated_blocks, before.allocated_blocks);
    store = Store::open(store.into_memory()).unwrap();
    store
        .read(OWNER, |read| {
            let mut actual = [0; 6];
            read.read_block(owner_resource, block, 0, &mut actual)?;
            assert_eq!(&actual, b"before");
            assert!(read.block_len(owner_resource, escaped.unwrap()).is_err());
            Ok(())
        })
        .unwrap();
    // Reusing this group's restored free capacity must not corrupt its live block.
    store
        .write(OWNER, |tx| tx.alloc_in(owner_resource, group, 300))
        .unwrap();
}

#[test]
fn trim_is_bounded_returns_free_capacity_and_preserves_live_blocks() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let owner_resource = resource(&mut store);
    let (group, blocks) = store
        .write(OWNER, |tx| {
            let group = tx.new_group(owner_resource, AllocationRole::General)?;
            let mut blocks = Vec::new();
            for value in 0..20_u8 {
                let block = tx.alloc_in(owner_resource, group, 512)?;
                tx.write_block(owner_resource, block, 0, &[value])?;
                blocks.push(block);
            }
            Ok((group, blocks))
        })
        .unwrap();
    store
        .write(OWNER, |tx| {
            for block in &blocks[..19] {
                tx.free(owner_resource, *block)?;
            }
            Ok(())
        })
        .unwrap();
    let before = store.stats().unwrap().group_reserved_bytes;
    assert_eq!(
        support::write(&mut store, OWNER, |tx| tx.trim_group(
            owner_resource,
            group,
            0
        )),
        Ok(0)
    );
    assert_eq!(store.stats().unwrap().group_reserved_bytes, before);
    assert_eq!(
        support::write(&mut store, OWNER, |tx| tx.trim_group(
            owner_resource,
            group,
            1
        )),
        Ok(1)
    );
    assert!(store.stats().unwrap().group_reserved_bytes < before);
    store
        .read(OWNER, |read| {
            let mut value = [0];
            read.read_block(owner_resource, blocks[19], 0, &mut value)?;
            assert_eq!(value, [19]);
            Ok(())
        })
        .unwrap();
    store
        .write(OWNER, |tx| tx.free(owner_resource, blocks[19]))
        .unwrap();
    for _ in 0..64 {
        let progress = store
            .write(OWNER, |tx| tx.trim_group(owner_resource, group, 1))
            .unwrap();
        assert!(progress <= 1);
        if progress == 0 {
            break;
        }
    }
    assert_eq!(store.stats().unwrap().group_reserved_bytes, 0);
    // A trimmed group remains a live identity and can obtain capacity again.
    store
        .write(OWNER, |tx| tx.alloc_in(owner_resource, group, 512))
        .unwrap();
}

#[test]
fn tiny_groups_do_not_reserve_large_regions_and_large_frees_are_returned() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let owner_resource = resource(&mut store);
    let (group, tiny) = store
        .write(OWNER, |tx| {
            let group = tx.new_group(owner_resource, AllocationRole::Payload)?;
            let tiny = tx.alloc_in(owner_resource, group, 1)?;
            Ok((group, tiny))
        })
        .unwrap();
    let tiny_reservation = store.stats().unwrap().group_reserved_bytes;
    assert!(tiny_reservation > 0 && tiny_reservation <= 4096);
    let large = store
        .write(OWNER, |tx| tx.alloc_in(owner_resource, group, 128 * 1024))
        .unwrap();
    assert!(store.stats().unwrap().group_reserved_bytes > tiny_reservation);
    store
        .write(OWNER, |tx| tx.free(owner_resource, large))
        .unwrap();
    assert_eq!(
        store.stats().unwrap().group_reserved_bytes,
        tiny_reservation
    );
    assert_eq!(
        store.read(OWNER, |read| read.block_len(owner_resource, tiny)),
        Ok(1)
    );
}

#[test]
fn retiring_resource_reclaims_groups_and_invalidates_their_handles() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let owner_resource = resource(&mut store);
    let baseline = store.stats().unwrap();
    let groups = store
        .write(OWNER, |tx| {
            let mut groups = Vec::new();
            for role in [
                AllocationRole::General,
                AllocationRole::Index,
                AllocationRole::Payload,
            ] {
                groups.push(tx.new_group(owner_resource, role)?);
            }
            for _ in 0..20 {
                for group in &groups {
                    tx.alloc_in(owner_resource, *group, 512)?;
                }
            }
            Ok(groups)
        })
        .unwrap();
    assert!(store.stats().unwrap().group_reserved_bytes > 0);
    store.write(OWNER, |tx| tx.retire(owner_resource)).unwrap();
    assert!(
        support::write(&mut store, OWNER, |tx| tx.alloc_in(
            owner_resource,
            groups[0],
            10
        ))
        .is_err()
    );
    for _ in 0..512 {
        let progress = store.write(OWNER, |tx| tx.reclaim_step(1)).unwrap();
        assert!(progress <= 1);
        if store.stats().unwrap().retired_resources == 0 {
            break;
        }
        store = Store::open(store.into_memory()).unwrap();
    }
    let stats = store.stats().unwrap();
    assert_eq!(stats.retired_resources, 0);
    assert_eq!(stats.allocation_groups, 0);
    assert_eq!(stats.group_reserved_bytes, 0);
    assert_eq!(stats.allocated_blocks, baseline.allocated_blocks);
    assert_eq!(stats.allocated_bytes, baseline.allocated_bytes);
    let replacement = resource(&mut store);
    assert_ne!(replacement, owner_resource);
    for group in groups {
        assert!(
            support::write(&mut store, OWNER, |tx| tx.alloc_in(replacement, group, 10)).is_err()
        );
    }
}

fn regions(blocks: &[BlockId], region_size: u64) -> BTreeSet<u64> {
    blocks
        .iter()
        .map(|block| block.offset / region_size)
        .collect()
}

fn interleaved(grouped: bool) -> [Vec<BlockId>; 3] {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let resources = [
        resource(&mut store),
        resource(&mut store),
        resource(&mut store),
    ];
    let groups = if grouped {
        Some(
            store
                .write(OWNER, |tx| {
                    Ok([
                        tx.new_group(resources[0], AllocationRole::Index)?,
                        tx.new_group(resources[1], AllocationRole::Index)?,
                        tx.new_group(resources[2], AllocationRole::Index)?,
                    ])
                })
                .unwrap(),
        )
    } else {
        None
    };
    let mut blocks = [Vec::new(), Vec::new(), Vec::new()];
    for _ in 0..16 {
        store
            .write(OWNER, |tx| {
                for _ in 0..32 {
                    for map in 0..3 {
                        let block = if let Some(groups) = groups {
                            tx.alloc_in(resources[map], groups[map], 512)?
                        } else {
                            tx.alloc(resources[map], 512)?
                        };
                        blocks[map].push(block);
                    }
                }
                Ok(())
            })
            .unwrap();
    }
    blocks
}

#[test]
fn alternating_resources_use_fewer_address_regions_with_groups() {
    let shared = interleaved(false);
    let grouped = interleaved(true);
    for map in 0..3 {
        for region_size in [4096, 65_536] {
            let shared_regions = regions(&shared[map], region_size).len();
            let grouped_regions = regions(&grouped[map], region_size).len();
            eprintln!(
                "resource {map}, {region_size}-byte regions: shared {shared_regions}, grouped {grouped_regions}"
            );
            assert!(
                grouped_regions < shared_regions,
                "group placement should improve this alternating workload; it does not promise exclusive pages for every small group"
            );
        }
    }
}

#[test]
fn growing_index_and_payload_groups_acquire_separate_small_extents() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let owner_resource = resource(&mut store);
    let (index, payload) = store
        .write(OWNER, |tx| {
            Ok((
                tx.new_group(owner_resource, AllocationRole::Index)?,
                tx.new_group(owner_resource, AllocationRole::Payload)?,
            ))
        })
        .unwrap();
    let mut index_blocks = Vec::new();
    let mut payload_blocks = Vec::new();
    for _ in 0..8 {
        store
            .write(OWNER, |tx| {
                for _ in 0..32 {
                    index_blocks.push(tx.alloc_in(owner_resource, index, 512)?);
                    payload_blocks.push(tx.alloc_in(owner_resource, payload, 512)?);
                }
                Ok(())
            })
            .unwrap();
    }
    // Once each group grows beyond its tiny initial extents, 4 KiB address
    // regions for later allocations do not mix the index and payload streams.
    // Small groups deliberately may share a page rather than reserve 64 KiB.
    let indexes = regions(&index_blocks[128..], 4096);
    let payloads = regions(&payload_blocks[128..], 4096);
    assert!(indexes.is_disjoint(&payloads));
    assert!(store.stats().unwrap().group_reserved_bytes < 1024 * 1024);
}

#[test]
fn mixed_global_and_grouped_churn_preserves_live_bytes_and_reclaims_capacity() {
    struct Live {
        resource: ResourceId,
        block: BlockId,
        bytes: Vec<u8>,
    }

    let mut store = Store::format(VecMemory::new()).unwrap();
    let resources = [
        resource(&mut store),
        resource(&mut store),
        resource(&mut store),
    ];
    let baseline = store.stats().unwrap();
    let mut groups = Vec::new();
    for owner_resource in resources {
        groups.push(
            store
                .write(OWNER, |tx| {
                    Ok([
                        tx.new_group(owner_resource, AllocationRole::Index)?,
                        tx.new_group(owner_resource, AllocationRole::Payload)?,
                    ])
                })
                .unwrap(),
        );
    }
    let mut live: Vec<Live> = Vec::new();
    let mut seed = 0xbab5_5eed_u64;
    for turn in 0..1500 {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        if live.len() >= 128 || (live.len() > 64 && seed >> 32 & 1 == 0) {
            let old = live.swap_remove((seed >> 16) as usize % live.len());
            store
                .write(OWNER, |tx| tx.free(old.resource, old.block))
                .unwrap();
            assert!(
                store
                    .read(OWNER, |read| read.block_len(old.resource, old.block))
                    .is_err()
            );
        } else {
            let owner_index = (seed >> 8) as usize % resources.len();
            let owner_resource = resources[owner_index];
            let lengths = [16, 160, 416, 4000, 16_000, 32_000, 128_000];
            let len = lengths[(seed >> 24) as usize % lengths.len()];
            let stream = (seed >> 40) as usize % 3;
            let mut bytes = vec![seed as u8; len];
            bytes[..8].copy_from_slice(&seed.to_le_bytes());
            let block = store
                .write(OWNER, |tx| {
                    let block = if stream == 2 {
                        tx.alloc(owner_resource, len as u64)?
                    } else {
                        tx.alloc_in(owner_resource, groups[owner_index][stream], len as u64)?
                    };
                    tx.write_block(owner_resource, block, 0, &bytes)?;
                    Ok(block)
                })
                .unwrap();
            live.push(Live {
                resource: owner_resource,
                block,
                bytes,
            });
        }
        if turn % 41 == 0 {
            store = Store::open(store.into_memory()).unwrap();
        }
        if turn % 97 == 0 || turn == 1499 {
            store
                .read(OWNER, |read| {
                    for allocation in &live {
                        let mut actual = vec![0; allocation.bytes.len()];
                        read.read_block(allocation.resource, allocation.block, 0, &mut actual)?;
                        assert_eq!(actual, allocation.bytes);
                    }
                    Ok(())
                })
                .unwrap();
        }
    }
    store
        .write(OWNER, |tx| {
            for owner_resource in resources {
                tx.retire(owner_resource)?;
            }
            Ok(())
        })
        .unwrap();
    for _ in 0..1024 {
        let progress = store.write(OWNER, |tx| tx.reclaim_step(7)).unwrap();
        assert!(progress <= 7);
        if store.stats().unwrap().retired_resources == 0 {
            break;
        }
    }
    let after = store.stats().unwrap();
    assert_eq!(after.live_resources, 0);
    assert_eq!(after.retired_resources, 0);
    assert_eq!(after.allocation_groups, 0);
    assert_eq!(after.group_reserved_bytes, 0);
    assert_eq!(after.allocated_blocks, baseline.allocated_blocks);
    assert_eq!(after.allocated_bytes, baseline.allocated_bytes);

    // Reclamation must return coalescible global capacity, not just decrement
    // counters. A full arena allocation should reuse the warmed backing space.
    let replacement = resource(&mut store);
    let largest = store
        .write(OWNER, |tx| {
            tx.alloc(replacement, cdk_rsx_store::storage::MAX_ALLOCATION)
        })
        .unwrap();
    assert_eq!(store.stats().unwrap().arena_count, after.arena_count);
    assert_eq!(store.stats().unwrap().logical_bytes, after.logical_bytes);
    store
        .write(OWNER, |tx| tx.free(replacement, largest))
        .unwrap();
}
