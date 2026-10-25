//! The compiled sequence profile keeps similarly sized index/data slots together
//! while preserving compact directory slots for narrower and wider chunks.
use cdk_rsx_collections::sequence::Deque;
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, Result, Storage, Store, StoreWrite, VecMemory,
};

const OWNER: OwnerId = OwnerId(0x53455141);

#[derive(Clone, Debug, PartialEq, Eq)]
struct Fixed<const N: usize>([u8; N]);

impl<const N: usize> Codec for Fixed<N> {
    const SCHEMA: u64 = 0x534551410000 + N as u64;
    const MAX_SIZE: usize = N;
    const FIXED_SIZE: Option<usize> = Some(N);
    const REFERENCE_DEPTH: Option<u32> = Some(0);

    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        out.extend_from_slice(&self.0);
        Ok(())
    }

    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        if out.len() != N {
            return Err(Error::Codec("fixed affinity test width"));
        }
        out.copy_from_slice(&self.0);
        Ok(())
    }

    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(
            bytes
                .try_into()
                .map_err(|_| Error::Codec("fixed affinity test width"))?,
        ))
    }
}

fn value<const N: usize>(index: u64) -> Fixed<N> {
    Fixed(core::array::from_fn(|offset| {
        (index >> ((offset % 8) * 8)) as u8
    }))
}

fn check<const N: usize>(
    storage: Storage,
    chunk_stride: u64,
    index_stride: u64,
    classes: u64,
) -> Result<()> {
    const COUNT: u64 = 2048;
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let queue = store.write(OWNER, |write| {
        write.with_storage(storage, Deque::<Fixed<N>>::new)
    })?;
    let empty = store.stats()?;

    // Repeated drain/refill exercises slots changing between index and chunk
    // roles in shared classes, including reopening the persisted directory.
    for round in 0..2 {
        store.write(OWNER, |write| {
            for index in 0..COUNT {
                queue.push_back(write, value(index + round * COUNT))?;
            }
            Ok(())
        })?;
        let full = store.stats()?;
        let chunks = (COUNT + 16).div_ceil(32);
        let nodes = full.private_slots - chunks;
        assert!(nodes > 1, "fixture must grow the radix directory");
        assert_eq!(
            full.private_slot_bytes,
            chunks * chunk_stride + nodes * index_stride,
            "compiled slot classes: width={N}, storage={storage:?}, round={round}"
        );

        store = Store::open(store.into_memory())?;
        let mut stale = store.read(OWNER, |read| {
            for index in [0, 15, 16, 511, 1024, COUNT - 1] {
                assert_eq!(queue.get(read, index)?, Some(value(index + round * COUNT)));
            }
            let mut cursor = queue.cursor_at(read, 15)?;
            assert_eq!(
                cursor.read_page(read, 1057)?,
                (15..1072)
                    .map(|index| value(index + round * COUNT))
                    .collect::<Vec<_>>()
            );
            queue.cursor(read)
        })?;
        store.write(OWNER, |write| {
            assert_eq!(queue.truncate_front(write, COUNT as usize)?, COUNT as usize);
            assert!(queue.is_empty(write)?);
            Ok(())
        })?;
        assert_eq!(
            store.read(OWNER, |read| stale.next(read)),
            Err(Error::StaleCursor)
        );
        let drained = store.stats()?;
        assert_eq!(drained.private_slots, 0);
        assert_eq!(drained.private_slot_bytes, 0);
        assert_eq!(drained.pool_reserved_bytes, classes * 4096);
        assert_eq!(
            drained.allocated_blocks,
            empty.allocated_blocks + classes * 2
        );
        assert_eq!(
            drained.allocated_bytes,
            empty.allocated_bytes + classes * 4352
        );
        store = Store::open(store.into_memory())?;
    }

    store.write(OWNER, |write| {
        queue.retire(write)?;
        while write.reclaim_step(2)? != 0 {}
        Ok(())
    })?;
    let retired = store.stats()?;
    assert_eq!(retired.private_slots, 0);
    assert_eq!(retired.private_slot_bytes, 0);
    assert_eq!(retired.pool_reserved_bytes, 0);
    assert_eq!(retired.live_resources, 0);
    assert_eq!(retired.retired_resources, 0);
    Ok(())
}

#[test]
fn compiled_affinity_boundaries_reuse_reopen_and_retire_in_both_placements() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        check::<7>(storage, 240, 256, 2)?; // Narrow chunk: compact separate index.
        check::<8>(storage, 272, 272, 1)?; // First eligible fixed width.
        check::<15>(storage, 496, 496, 1)?; // Last eligible fixed width.
        check::<16>(storage, 528, 256, 2)?; // Wider chunk: compact separate index.
        check::<1024>(storage, 528, 256, 2)?; // External values: 16-byte link slots.
    }
    Ok(())
}
