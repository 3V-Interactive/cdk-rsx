// Paste inside storage.rs's existing test module (`use super::*`).
// Uses ordinary group alloc/free APIs; private reads only select/check geometry.
#[test]
fn predecessor_links_cross_inline_and_side_arenas() -> Result<()> {
    use crate::{HybridMemory, StoreRead, StoreWrite, VecMemory};

    type Backing = HybridMemory<VecMemory, VecMemory>;
    const OWNER: OwnerId = OwnerId(918);
    const ORDER: u64 = 4;
    const CHUNK: u64 = MIN_BLOCK << ORDER;

    fn stamp(
        write: &mut impl StoreWrite,
        resource: ResourceId,
        block: BlockId,
        len: u64,
        marker: u64,
    ) -> Result<()> {
        write.write_block(resource, block, 0, &marker.to_le_bytes())?;
        write.write_block(
            resource,
            block,
            len - 8,
            &marker.wrapping_mul(17).to_le_bytes(),
        )
    }

    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let bases =
            [0, 1, 2].map(|index| storage.address(arena_data_offset(index).unwrap()).unwrap());
        let len = CHUNK - BLOCK_HEADER;
        let (resource, group, sentinel, allocations) = store.write(OWNER, |write| {
            write.set_storage(storage)?;
            let resource = write.create(918, 1)?;
            let group = write.new_group(resource, AllocationRole::Index)?;
            let other = write.new_group(resource, AllocationRole::Payload)?;
            let sentinel = write.alloc_in(resource, other, 64)?;
            stamp(write, resource, sentinel, 64, u64::MAX)?;
            let mut allocations = Vec::new();
            let mut counts = [0; 3];
            for marker in 1..=1024 {
                let block = write.alloc_in(resource, group, len)?;
                let base = write.store.arena(block.offset)?.data;
                let slot = bases
                    .iter()
                    .position(|base_id| *base_id == base)
                    .expect("fixture passed arena 2");
                counts[slot] += 1;
                stamp(write, resource, block, len, marker)?;
                allocations.push((block, slot, marker));
                // Keep the first arena-2 block interior to the allocation list,
                // with live neighboring buddies rather than a partial frontier.
                if counts[2] >= 8 {
                    return Ok((resource, group, sentinel, allocations));
                }
            }
            panic!("fixture did not reach arena 2");
        })?;

        let b1 = allocations
            .iter()
            .find(|(_, slot, _)| *slot == 1)
            .unwrap()
            .0;
        let b2 = allocations
            .iter()
            .find(|(_, slot, _)| *slot == 2)
            .unwrap()
            .0;
        // Select b0 through the actual resource link, not a physical-order guess.
        let b0_offset = store.u64(b1.offset + B_NEXT)?;
        let b0 = allocations
            .iter()
            .find(|(id, _, _)| id.offset == b0_offset)
            .unwrap()
            .0;
        assert_eq!(store.arena(b0.offset)?.data, bases[0]);
        assert_eq!(store.arena(store.u64(b2.offset + B_NEXT)?)?.data, bases[1]);
        let b2_predecessor = allocations
            .iter()
            .find(|(id, _, _)| store.u64(id.offset + B_NEXT).unwrap() == b2.offset)
            .unwrap()
            .0;
        assert_eq!(store.arena(b2_predecessor.offset)?.data, bases[2]);

        let arena1 = store.arena(b1.offset)?;
        let buddy_offset = arena1.data + (arena1.relative ^ CHUNK);
        let buddy = allocations
            .iter()
            .find(|(id, _, _)| id.offset == buddy_offset)
            .unwrap()
            .0;
        assert!(![b0, b1, b2].contains(&buddy));
        let merged_offset = b1.offset.min(buddy.offset);
        let merged_relative = merged_offset - arena1.data;
        // Stop after exactly one merge, so automatic large-group trimming is
        // deliberately outside this fixture and accounting has an exact result.
        assert_ne!(
            store.node_state(arena1.data + (merged_relative ^ (2 * CHUNK)), ORDER + 1)?,
            FREE
        );
        for block in [b0, b1, b2] {
            let arena = store.arena(block.offset)?;
            assert_ne!(
                store.node_state(arena.data + (arena.relative ^ CHUNK), ORDER)?,
                FREE
            );
        }

        let verify =
            |store: &Store<Backing>, freed: &[BlockId], replacements: &[(BlockId, u64)]| {
                // Verify membership itself, not only surviving payloads. The
                // resource owns two group controls and the independent sentinel.
                let expected = allocations.len() + 3 - freed.len() + replacements.len();
                let mut seen = std::collections::BTreeSet::new();
                let mut next = store
                    .descriptor_slot(resource.slot)?
                    .head
                    .map_or(0, |id| id.offset);
                while next != 0 {
                    assert!(
                        seen.len() < expected && seen.insert(next),
                        "allocation-list cycle or extra member"
                    );
                    let block = store.raw_block(next)?;
                    assert_eq!(block.resource, resource);
                    next = block.next;
                }
                assert_eq!(seen.len(), expected);
                store.read(OWNER, |read| {
                    for (block, _, marker) in &allocations {
                        if !freed.contains(block) {
                            assert!(seen.contains(&block.offset));
                            let mut first = [0; 8];
                            let mut last = [0; 8];
                            read.read_block(resource, *block, 0, &mut first)?;
                            read.read_block(resource, *block, len - 8, &mut last)?;
                            assert_eq!(u64::from_le_bytes(first), *marker);
                            assert_eq!(u64::from_le_bytes(last), marker.wrapping_mul(17));
                        }
                    }
                    let mut first = [0; 8];
                    let mut last = [0; 8];
                    assert!(seen.contains(&sentinel.offset));
                    read.read_block(resource, sentinel, 0, &mut first)?;
                    read.read_block(resource, sentinel, 56, &mut last)?;
                    assert_eq!(u64::from_le_bytes(first), u64::MAX);
                    assert_eq!(u64::from_le_bytes(last), u64::MAX.wrapping_mul(17));
                    for block in freed {
                        assert!(read.block_len(resource, *block).is_err());
                    }
                    for (block, len) in replacements {
                        assert!(seen.contains(&block.offset));
                        let mut bytes = vec![0xff; *len as usize];
                        read.read_block(resource, *block, 0, &mut bytes)?;
                        assert!(bytes.iter().all(|byte| *byte == 0));
                    }
                    Ok(())
                })
            };
        verify(&store, &[], &[])?;
        let before = store.stats()?;
        let head_address = Store::<Backing>::group_head(storage, Some(group), ORDER);
        let previous_head = store.u64(head_address)?;
        store.write(OWNER, |write| {
            for block in [b0, b1, b2] {
                write.free(resource, block)?;
            }
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        // Other free fragments may follow the prefix; preserve that exact tail.
        assert_eq!(store.u64(head_address)?, b2.offset);
        assert_eq!(store.u64(b2.offset + B_NEXT)?, b1.offset);
        assert_eq!(store.u64(b1.offset + B_NEXT)?, b0.offset);
        assert_eq!(store.u64(b0.offset + B_NEXT)?, previous_head);
        verify(&store, &[b0, b1, b2], &[])?;

        // Coalescing removes the middle side-arena node from the free list,
        // changing the side-2 forward link and inline-0 predecessor link.
        store.write(OWNER, |write| write.free(resource, buddy))?;
        assert_eq!(store.u64(head_address)?, b2.offset);
        assert_eq!(store.u64(b2.offset + B_NEXT)?, b0.offset);
        assert_eq!(store.u64(b0.offset + B_NEXT)?, previous_head);
        let replacements = store.write(OWNER, |write| {
            Ok([
                (write.alloc_in(resource, group, len)?, len),
                (write.alloc_in(resource, group, len)?, len),
                (
                    write.alloc_in(resource, group, 2 * CHUNK - BLOCK_HEADER)?,
                    2 * CHUNK - BLOCK_HEADER,
                ),
            ])
        })?;
        assert_eq!(replacements[0].0.offset, b2.offset);
        assert_eq!(replacements[1].0.offset, b0.offset);
        assert_eq!(replacements[2].0.offset, merged_offset);
        let after = store.stats()?;
        assert_eq!(after.allocated_blocks + 1, before.allocated_blocks);
        assert_eq!(after.allocated_bytes, before.allocated_bytes);
        assert_eq!(after.group_reserved_bytes, before.group_reserved_bytes);
        verify(&store, &[b0, b1, b2, buddy], &replacements)?;
        store = Store::open(store.into_memory())?;
        verify(&store, &[b0, b1, b2, buddy], &replacements)?;
        let reopened = store.stats()?;
        assert_eq!(reopened.allocated_blocks, after.allocated_blocks);
        assert_eq!(reopened.allocated_bytes, after.allocated_bytes);
        assert_eq!(reopened.group_reserved_bytes, after.group_reserved_bytes);

        // Drain through the ordinary bounded retirement path, including both
        // group controls, cross-arena coalescing and return to shared free lists.
        store.write(OWNER, |write| write.retire(resource))?;
        for _ in 0..allocations.len() + 128 {
            if store.write(OWNER, |write| write.reclaim_step(17))? == 0 {
                break;
            }
        }
        store = Store::open(store.into_memory())?;
        let cleaned = store.stats()?;
        assert_eq!(cleaned.live_resources, 0);
        assert_eq!(cleaned.retired_resources, 0);
        assert_eq!(cleaned.allocation_groups, 0);
        assert_eq!(cleaned.group_reserved_bytes, 0);
        assert!(store.read(OWNER, |read| read.meta(resource)).is_err());
    }
    Ok(())
}
