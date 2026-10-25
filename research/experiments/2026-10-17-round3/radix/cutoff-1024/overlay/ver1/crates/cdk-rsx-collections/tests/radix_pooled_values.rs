//! Value allocation boundaries, ownership and rollback for the RadixMap pool.
mod support;

use cdk_rsx_collections::{Cell, RadixMap};
use cdk_rsx_store::codec::{BoundedBytes, to_bytes};
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, ResourceId, Result, Storage, Store, StoreRead, StoreWrite,
    VecMemory,
};

const OWNER: OwnerId = OwnerId(829);
type Backing = HybridMemory<VecMemory, VecMemory>;
type Bytes = BoundedBytes<4096>;

fn store() -> Result<Store<Backing>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}

fn bytes(encoded_len: usize, byte: u8) -> Result<Bytes> {
    // BoundedBytes' wire codec contains raw bytes. Its four-byte length prefix
    // belongs only to the separate fixed object ABI, which RadixMap does not use.
    Bytes::new(vec![byte; encoded_len - 8])
}

fn reclaim(store: &mut Store<Backing>) -> Result<()> {
    for _ in 0..10_000 {
        let work = store.write(OWNER, |tx| tx.reclaim_step(13))?;
        assert!(work <= 13);
        if work == 0 {
            assert_eq!(store.stats()?.retired_resources, 0);
            return Ok(());
        }
    }
    panic!("bounded reclamation did not finish");
}

#[test]
fn exact_value_class_edges_survive_growth_shrink_reopen_and_disposal() -> Result<()> {
    let sizes = [
        8, 63, 64, 65, 127, 128, 129, 255, 256, 257, 511, 512, 513, 1023, 1024, 1025, 2047, 2048,
        2049, 4096,
    ];
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, RadixMap::<Bytes>::new)
        })?;
        // Reusable Store catalog metadata is not owned by the collection.
        let empty = store.stats()?;
        store.write(OWNER, |tx| map.put(tx, b"value", bytes(2049, 1)?))?;
        let node_slots = store.stats()?.private_slots;
        let node_slot_bytes = store.stats()?.private_slot_bytes;
        let mut prior = bytes(2049, 1)?;
        for (revision, &encoded_len) in sizes.iter().chain(sizes.iter().rev()).enumerate() {
            let value = bytes(encoded_len, revision as u8)?;
            assert_eq!(8 + to_bytes(&value)?.len(), encoded_len);
            assert_eq!(
                store.write(OWNER, |tx| map.swap(tx, b"value", value.clone()))?,
                Some(prior)
            );
            prior = value.clone();
            // Same key means unchanged routing slots. The value contributes
            // exactly one private slot below the pooling boundary, none above.
            assert_eq!(
                store.stats()?.private_slots,
                node_slots + u64::from(encoded_len <= 1024),
                "placement={placement:?}, encoded length={encoded_len}"
            );
            let value_capacity = if encoded_len <= 1024 {
                encoded_len.next_power_of_two().max(64) as u64
            } else {
                0
            };
            assert_eq!(
                store.stats()?.private_slot_bytes,
                node_slot_bytes + value_capacity,
                "slot capacity at placement={placement:?}, encoded length={encoded_len}"
            );
            store = Store::open(store.into_memory())?;
            assert_eq!(store.read(OWNER, |r| map.get(r, b"value"))?, Some(value));
            assert_eq!(store.read(OWNER, |r| map.len(r))?, 1);
        }
        assert_eq!(store.write(OWNER, |tx| map.clear(tx, 1))?, 1);
        assert_eq!(store.stats()?.private_slots, empty.private_slots);
        store.write(OWNER, |tx| map.put(tx, b"reuse", bytes(1024, 77)?))?;
        store.write(OWNER, |tx| map.dispose(tx))?;
        reclaim(&mut store)?;
        let final_stats = store.stats()?;
        assert_eq!(final_stats.private_slots, empty.private_slots);
        assert_eq!(final_stats.private_slot_bytes, empty.private_slot_bytes);
        assert_eq!(final_stats.pool_reserved_bytes, empty.pool_reserved_bytes);
        assert_eq!(final_stats.allocated_blocks, empty.allocated_blocks);
        assert_eq!(final_stats.allocated_bytes, empty.allocated_bytes);
    }
    Ok(())
}

#[derive(Debug, PartialEq)]
struct Held {
    left: Cell<u64>,
    right: Cell<u64>,
    bytes: Bytes,
}

impl Codec for Held {
    const SCHEMA: u64 = 0x5241_4458_504f_4f4c;
    const MAX_SIZE: usize = 2 * Cell::<u64>::MAX_SIZE + Bytes::MAX_SIZE;
    const REFERENCE_DEPTH: Option<u32> = Cell::<u64>::REFERENCE_DEPTH;

    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.left.encode(out)?;
        self.right.encode(out)?;
        self.bytes.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let width = Cell::<u64>::MAX_SIZE;
        if bytes.len() < 2 * width {
            return Err(Error::Codec("held value is short"));
        }
        Ok(Self {
            left: Cell::decode(&bytes[..width])?,
            right: Cell::decode(&bytes[width..2 * width])?,
            bytes: Bytes::decode(&bytes[2 * width..])?,
        })
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        self.left.visit_references(visitor);
        self.right.visit_references(visitor);
    }
}

fn held(left: Cell<u64>, right: Cell<u64>, encoded_len: usize, byte: u8) -> Result<Held> {
    // Two separately counted saved references and two codec handle fields.
    let overhead = 8 + 2 * ResourceId::MAX_SIZE + 2 * Cell::<u64>::MAX_SIZE;
    let value = Held {
        left,
        right,
        bytes: Bytes::new(vec![byte; encoded_len - overhead])?,
    };
    assert_eq!(
        8 + 2 * ResourceId::MAX_SIZE + to_bytes(&value)?.len(),
        encoded_len
    );
    Ok(value)
}

#[test]
fn reference_values_cross_pool_boundary_and_move_without_losing_duplicate_pins() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (map, a, b) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                Ok((
                    RadixMap::<Held>::new(tx)?,
                    Cell::new(tx, 11u64)?,
                    Cell::new(tx, 22u64)?,
                ))
            })
        })?;
        let empty_private = store.stats()?.private_slots;
        store.write(OWNER, |tx| {
            map.put(tx, b"first", held(a, a, 1024, 1)?)?;
            assert_eq!(tx.inbound_refs(a.resource())?, 2);
            // A pending disposal request must respect every saved alias.
            a.dispose(tx)
        })?;
        for (revision, encoded_len) in [1025, 256, 4096, 2048, 2049, 1024, 1025, 256]
            .into_iter()
            .enumerate()
        {
            store.write(OWNER, |tx| {
                map.put(tx, b"first", held(a, a, encoded_len, revision as u8)?)?;
                assert_eq!(tx.inbound_refs(a.resource())?, 2);
                assert_eq!(tx.inbound_refs(b.resource())?, 0);
                assert_eq!(a.get(tx)?, 11);
                Ok(())
            })?;
            store = Store::open(store.into_memory())?;
            assert_eq!(
                store.read(OWNER, |r| map.get(r, b"first"))?,
                Some(held(a, a, encoded_len, revision as u8)?)
            );
        }
        store.write(OWNER, |tx| {
            let moved = map.take(tx, b"first")?.unwrap();
            assert_eq!(tx.inbound_refs(a.resource())?, 0);
            assert_eq!(moved.left.get(tx)?, 11);
            map.put(tx, b"second", moved)?;
            assert_eq!(tx.inbound_refs(a.resource())?, 2);
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        assert_eq!(store.read(OWNER, |r| a.get(r))?, 11);
        store.write(OWNER, |tx| {
            let old = map.swap(tx, b"second", held(a, b, 2049, 9)?)?.unwrap();
            assert_eq!(
                (old.left.resource(), old.right.resource()),
                (a.resource(), a.resource())
            );
            assert_eq!(
                (
                    tx.inbound_refs(a.resource())?,
                    tx.inbound_refs(b.resource())?
                ),
                (1, 1)
            );
            // Shrink while replacing the final alias to a, whose pending
            // disposal is fulfilled only when this write scope finishes.
            map.put(tx, b"second", held(b, b, 256, 10)?)?;
            assert_eq!(
                (
                    tx.inbound_refs(a.resource())?,
                    tx.inbound_refs(b.resource())?
                ),
                (0, 2)
            );
            Ok(())
        })?;
        assert!(store.read(OWNER, |r| a.get(r)).is_err());
        assert_eq!(store.read(OWNER, |r| b.get(r))?, 22);
        store.write(OWNER, |tx| {
            assert_eq!(map.clear(tx, 1)?, 1);
            assert_eq!(tx.inbound_refs(b.resource())?, 0);
            b.dispose(tx)?;
            map.dispose(tx)
        })?;
        reclaim(&mut store)?;
        assert_eq!(store.stats()?.private_slots, empty_private);
        assert!(store.read(OWNER, |r| b.get(r)).is_err());
        assert!(store.read(OWNER, |r| map.len(r)).is_err());
    }
    Ok(())
}

#[test]
fn trap_restores_new_pooled_value_reference_pins_and_both_backings() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (map, a, b) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = RadixMap::<Held>::new(tx)?;
                let a = Cell::new(tx, 11u64)?;
                let b = Cell::new(tx, 22u64)?;
                map.put(tx, b"existing", held(a, a, 2049, 1)?)?;
                Ok((map, a, b))
            })
        })?;
        let before = store.stats()?;
        let metadata = store.read(OWNER, |r| r.meta(map.id()))?;
        let retained = store.memory().retained().as_bytes().to_vec();
        let stable = store.memory().stable().as_bytes().to_vec();
        let rejected = support::write(&mut store, OWNER, |tx| -> Result<()> {
            map.put(tx, b"new pool", held(b, b, 256, 2)?)?;
            assert_eq!(tx.inbound_refs(a.resource())?, 2);
            assert_eq!(tx.inbound_refs(b.resource())?, 2);
            assert_eq!(map.len(tx)?, 2);
            Err(Error::InvalidInput("trap after pool allocation and retain"))
        });
        assert_eq!(
            rejected,
            Err(Error::InvalidInput("trap after pool allocation and retain"))
        );
        assert_eq!(store.stats()?, before);
        assert_eq!(store.memory().retained().as_bytes(), retained);
        assert_eq!(store.memory().stable().as_bytes(), stable);
        assert_eq!(store.read(OWNER, |r| r.meta(map.id()))?, metadata);
        store.read(OWNER, |r| {
            assert_eq!(map.get(r, b"new pool")?, None);
            assert_eq!(map.get(r, b"existing")?, Some(held(a, a, 2049, 1)?));
            assert_eq!(
                (r.inbound_refs(a.resource())?, r.inbound_refs(b.resource())?),
                (2, 0)
            );
            Ok(())
        })?;
        store.write(OWNER, |tx| map.put(tx, b"new pool", held(b, b, 256, 2)?))?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            assert_eq!(map.get(r, b"new pool")?, Some(held(b, b, 256, 2)?));
            assert_eq!(r.inbound_refs(b.resource())?, 2);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn many_scalar_values_share_backing_blocks_and_clear_in_bounded_steps() -> Result<()> {
    const COUNT: u64 = 1000;
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let map = store.write(OWNER, |tx| tx.with_storage(placement, RadixMap::<u64>::new))?;
        let empty = store.stats()?;
        store.write(OWNER, |tx| {
            for key in 0..COUNT {
                map.put(tx, &key.to_be_bytes(), key * 17)?;
            }
            Ok(())
        })?;
        let full = store.stats()?;
        // This deliberately allows considerable metadata/slab overhead. It
        // rejects one ordinary allocation per scalar without fixing pool or
        // radix node counts, slab size, or an exact allocator implementation.
        assert!(full.allocated_blocks - empty.allocated_blocks < COUNT / 4);
        assert!(full.private_slots - empty.private_slots >= COUNT);
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            assert_eq!(map.len(r)?, COUNT);
            for key in [0u64, 1, 127, 128, 255, 256, 511, 512, 998, 999] {
                assert_eq!(map.get(r, &key.to_be_bytes())?, Some(key * 17));
            }
            Ok(())
        })?;
        let mut removed = 0;
        while removed < COUNT {
            let count = store.write(OWNER, |tx| map.clear(tx, 31))?;
            assert!((1..=31).contains(&count));
            removed += count as u64;
            store = Store::open(store.into_memory())?;
            assert_eq!(store.read(OWNER, |r| map.len(r))?, COUNT - removed);
        }
        assert_eq!(store.stats()?.private_slots, empty.private_slots);
        store.write(OWNER, |tx| map.dispose(tx))?;
        reclaim(&mut store)?;
        let final_stats = store.stats()?;
        assert_eq!(final_stats.private_slots, empty.private_slots);
        assert_eq!(final_stats.pool_reserved_bytes, empty.pool_reserved_bytes);
        assert_eq!(final_stats.allocated_blocks, empty.allocated_blocks);
        assert_eq!(final_stats.allocated_bytes, empty.allocated_bytes);
    }
    Ok(())
}
