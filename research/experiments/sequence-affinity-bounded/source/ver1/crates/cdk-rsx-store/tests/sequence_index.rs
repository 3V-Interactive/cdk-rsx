mod support;
use cdk_rsx_store::collections::map::Map;
use cdk_rsx_store::collections::sequence::{Deque, HistoryRing};
use cdk_rsx_store::{
    BlockId, Error, FixedCodec, OwnerId, ResourceId, ResourceMeta, Result, Storage, Store, StoreId,
    StoreRead, VecMemory,
};
use std::cell::Cell;

const OWNER: OwnerId = OwnerId(913);

struct Counted<'a> {
    store: &'a dyn StoreRead,
    block_reads: Cell<usize>,
    meta_reads: Cell<usize>,
}
impl StoreRead for Counted<'_> {
    fn store_id(&self) -> StoreId {
        self.store.store_id()
    }
    fn owner(&self) -> OwnerId {
        self.store.owner()
    }
    fn storage(&self, resource: ResourceId) -> Result<Storage> {
        self.store.storage(resource)
    }
    fn inbound_refs(&self, resource: ResourceId) -> Result<u64> {
        self.store.inbound_refs(resource)
    }
    fn reference_depth(&self, resource: ResourceId) -> Result<Option<u32>> {
        self.store.reference_depth(resource)
    }
    fn meta(&self, id: ResourceId) -> Result<ResourceMeta> {
        self.meta_reads.set(self.meta_reads.get() + 1);
        self.store.meta(id)
    }
    fn read_block(
        &self,
        resource: ResourceId,
        block: BlockId,
        offset: u64,
        out: &mut [u8],
    ) -> Result<()> {
        self.block_reads.set(self.block_reads.get() + 1);
        self.store.read_block(resource, block, offset, out)
    }
    unsafe fn read_private_block(
        &self,
        resource: ResourceId,
        address: u64,
        offset: u64,
        out: &mut [u8],
    ) -> Result<()> {
        self.block_reads.set(self.block_reads.get() + 1);
        // SAFETY: transparent instrumentation preserves the caller's proof.
        unsafe {
            self.store
                .read_private_block(resource, address, offset, out)
        }
    }
    unsafe fn with_private_bytes(
        &self,
        resource: ResourceId,
        address: u64,
        offset: u64,
        len: usize,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        self.block_reads.set(self.block_reads.get() + 1);
        // SAFETY: transparent instrumentation preserves the caller's proof.
        unsafe {
            self.store
                .with_private_bytes(resource, address, offset, len, f)
        }
    }
    fn block_len(&self, resource: ResourceId, block: BlockId) -> Result<u64> {
        self.store.block_len(resource, block)
    }
}

#[test]
fn indexed_middle_and_seek_reads_do_not_walk_the_queue() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let queue = store.write(OWNER, |write| Deque::<u64>::new(write))?;
    for batch in 0..128 {
        store.write(OWNER, |write| {
            for i in batch * 256..(batch + 1) * 256 {
                queue.push_back(write, i)?;
            }
            Ok(())
        })?;
    }
    store = Store::open(store.into_memory())?;
    store.read(OWNER, |read| {
        let counted = Counted {
            store: read,
            block_reads: Cell::new(0),
            meta_reads: Cell::new(0),
        };
        for index in [0, 1, 777, 16_384, 30_001, 32_767] {
            counted.block_reads.set(0);
            assert_eq!(queue.get(&counted, index)?, Some(index));
            assert!(
                counted.block_reads.get() <= 6,
                "indexed read used {} block reads",
                counted.block_reads.get()
            );
        }
        counted.block_reads.set(0);
        let mut cursor = queue.cursor_at(&counted, 16_384)?;
        assert!(counted.block_reads.get() <= 5);
        counted.block_reads.set(0);
        for index in 16_384..16_640 {
            assert_eq!(cursor.next(&counted)?, Some(index));
        }
        assert!(
            counted.block_reads.get() <= 265,
            "cursor must follow links, not seek repeatedly"
        );
        counted.meta_reads.set(0);
        assert_eq!(
            cursor.read_page(&counted, 256)?,
            (16_640..16_896).collect::<Vec<_>>()
        );
        assert_eq!(
            counted.meta_reads.get(),
            1,
            "immutable page validates revision once"
        );
        Ok(())
    })
}

#[test]
fn indexed_history_survives_rollover_and_seek() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let ring = store.write(OWNER, |write| HistoryRing::<u64>::new(write, 4096))?;
    for batch in 0..64 {
        store.write(OWNER, |write| {
            for i in batch * 256..(batch + 1) * 256 {
                assert_eq!(ring.push(write, i * 7)?, i);
            }
            Ok(())
        })?;
        if batch % 7 == 0 {
            store = Store::open(store.into_memory())?;
        }
    }
    store.read(OWNER, |read| {
        let counted = Counted {
            store: read,
            block_reads: Cell::new(0),
            meta_reads: Cell::new(0),
        };
        assert_eq!(ring.oldest_sequence(read)?, 12_288);
        assert_eq!(ring.get(read, 12_287)?, None);
        for seq in [12_288, 13_777, 15_000, 16_383] {
            counted.block_reads.set(0);
            assert_eq!(ring.get(&counted, seq)?, Some(seq * 7));
            assert!(counted.block_reads.get() <= 6);
        }
        let mut cursor = ring.cursor_from(read, 14_000)?;
        for seq in 14_000..14_128 {
            assert_eq!(cursor.next(read)?, Some(seq * 7));
        }
        assert_eq!(ring.cursor_from(read, u64::MAX)?.next(read)?, None);
        assert_eq!(ring.cursor_from(read, 0)?.next(read)?, Some(12_288 * 7));
        Ok(())
    })
}

#[test]
fn index_paths_are_reclaimed_during_small_rolling_history() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let ring = store.write(OWNER, |write| HistoryRing::<u64>::new(write, 37))?;
    let empty_blocks = store.stats()?.allocated_blocks;
    for batch in 0..160 {
        store.write(OWNER, |write| {
            for value in batch * 128..(batch + 1) * 128 {
                ring.push(write, value)?;
            }
            Ok(())
        })?;
        assert!(
            store.stats()?.allocated_blocks <= empty_blocks + 8,
            "rolling index leaked old paths"
        );
    }
    let mut cursor = store.read(OWNER, |read| ring.cursor(read))?;
    let result = support::write(&mut store, OWNER, |write| {
        for value in 0..80 {
            ring.push(write, value)?;
        }
        Err::<(), _>(Error::InvalidInput(
            "abort after chunk retirement and replacement",
        ))
    });
    assert!(result.is_err());
    store.read(OWNER, |read| {
        for value in 20_443..20_480 {
            assert_eq!(cursor.next(read)?, Some(value));
        }
        assert_eq!(cursor.next(read)?, None);
        Ok(())
    })
}

#[test]
fn fixed_sequence_handles_can_be_nested_in_maps() -> Result<()> {
    fn fixed<T: FixedCodec>() {
        assert_eq!(T::SIZE, ResourceId::ENCODED_SIZE);
    }
    fixed::<Deque<u64>>();
    fixed::<HistoryRing<u64>>();
    let mut store = Store::format(VecMemory::new())?;
    let (queues, rings) = store.write(OWNER, |write| {
        let queues = Map::<u64, Deque<u64>>::new(write)?;
        let rings = Map::<u64, HistoryRing<u64>>::new(write)?;
        let queue = Deque::new(write)?;
        queue.push_front(write, 15)?;
        let ring = HistoryRing::new(write, 9)?;
        ring.push(write, 19)?;
        queues.put(write, 3, queue)?;
        rings.put(write, 4, ring)?;
        Ok((queues, rings))
    })?;
    store = Store::open(store.into_memory())?;
    store.read(OWNER, |read| {
        assert_eq!(queues.get(read, &3)?.unwrap().front(read)?, Some(15));
        assert_eq!(rings.get(read, &4)?.unwrap().get(read, 0)?, Some(19));
        Ok(())
    })
}

#[test]
fn front_growth_and_mixed_end_contraction_preserve_chunk_ordinals() -> Result<()> {
    use std::collections::VecDeque;
    let mut store = Store::format(VecMemory::new())?;
    let queue = store.write(OWNER, |write| Deque::<u64>::new(write))?;
    let empty_blocks = store.stats()?.allocated_blocks;
    let mut expected = VecDeque::new();
    for batch in 0..128 {
        store.write(OWNER, |write| {
            for value in batch * 256..(batch + 1) * 256 {
                queue.push_front(write, value)?;
                expected.push_front(value);
            }
            Ok(())
        })?;
    }
    store = Store::open(store.into_memory())?;
    for batch in 0..96 {
        store.write(OWNER, |write| {
            for value in batch * 256..(batch + 1) * 256 {
                assert_eq!(queue.pop_back(write)?, expected.pop_back());
                queue.push_back(write, 40_000 + value)?;
                expected.push_back(40_000 + value);
            }
            Ok(())
        })?;
    }
    store.read(OWNER, |read| {
        for index in [0, 1, 31, 32, 1023, 1024, 16_001, 32_767] {
            assert_eq!(
                queue.get(read, index)?,
                expected.get(index as usize).copied()
            );
        }
        let mut cursor = queue.cursor(read)?;
        for value in &expected {
            assert_eq!(cursor.next(read)?, Some(*value));
        }
        Ok(())
    })?;
    for batch in 0..128 {
        store.write(OWNER, |write| {
            for i in 0..256 {
                if (batch + i) % 2 == 0 {
                    assert_eq!(queue.pop_front(write)?, expected.pop_front());
                } else {
                    assert_eq!(queue.pop_back(write)?, expected.pop_back());
                }
            }
            Ok(())
        })?;
        if batch % 11 == 0 {
            store = Store::open(store.into_memory())?;
        }
    }
    assert!(expected.is_empty());
    // The shared structural class retains one control and one empty slab.
    assert_eq!(store.stats()?.allocated_blocks, empty_blocks + 2);
    Ok(())
}
