//! Terminal mutations preserve routing bytes, object values and saved references.
mod support;

use cdk_rsx_collections::{Cell, RadixMap};
use cdk_rsx_store::codec::BoundedBytes;
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, ResourceId, Result, Storage, Store, StoreRead, StoreWrite,
    VecMemory,
};
use core::{fmt::Debug, ops::Bound::Unbounded};
use std::collections::BTreeMap;

const OWNER: OwnerId = OwnerId(941);
type Backing = HybridMemory<VecMemory, VecMemory>;

fn store() -> Result<Store<Backing>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}

fn prefix() -> Vec<u8> {
    let mut key = vec![0x80];
    key.extend_from_slice(&[0, 0xff].repeat(24));
    key
}

fn child(rank: u8) -> Vec<u8> {
    let mut key = prefix();
    key.extend_from_slice(&[rank.wrapping_mul(157), 0xff, 0]);
    key
}

fn check<V: Codec + Clone + Debug + PartialEq>(
    store: &Store<Backing>,
    map: RadixMap<V>,
    model: &BTreeMap<Vec<u8>, V>,
) -> Result<()> {
    store.read(OWNER, |read| {
        assert_eq!(map.len(read)?, model.len() as u64);
        assert_eq!(
            map.page(read, None, usize::MAX)?,
            model
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<Vec<_>>()
        );
        for (key, value) in model {
            assert_eq!(map.get(read, key)?, Some(value.clone()));
        }
        Ok(())
    })
}

fn terminal_shapes<V: Codec + Clone + Debug + PartialEq>(value: impl Fn(u8) -> V) -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        for internal in [false, true] {
            for fanout in [0, 2, 5, 17, 65] {
                let mut store = store()?;
                let map =
                    store.write(OWNER, |tx| tx.with_storage(placement, RadixMap::<V>::new))?;
                let key = prefix();
                let mut model = BTreeMap::new();
                if internal {
                    model.insert(vec![0x10], value(9));
                }
                for rank in 0..fanout {
                    model.insert(child(rank), value(rank));
                }
                // A leaf with no children necessarily already has a value.
                if fanout == 0 {
                    model.insert(key.clone(), value(0));
                }
                store.write(OWNER, |tx| {
                    for (key, value) in &model {
                        map.put(tx, key, value.clone())?;
                    }
                    Ok(())
                })?;
                let before = store.stats()?;
                assert_eq!(
                    store.write(OWNER, |tx| map.insert(tx, &key, value(0)))?,
                    fanout != 0
                );
                model.insert(key.clone(), value(0));
                for replacement in [1, 0] {
                    assert!(!store.write(OWNER, |tx| map.insert(tx, &key, value(replacement)))?);
                    model.insert(key.clone(), value(replacement));
                }
                let after = store.stats()?;
                assert_eq!(after.private_slots, before.private_slots);
                assert_eq!(after.private_slot_bytes, before.private_slot_bytes);
                assert_eq!(after.allocated_blocks, before.allocated_blocks);
                assert_eq!(after.allocated_bytes, before.allocated_bytes);
                store = Store::open(store.into_memory())?;
                check(&store, map, &model)?;

                assert!(store.write(OWNER, |tx| map.remove(tx, &key))?);
                model.remove(&key);
                store = Store::open(store.into_memory())?;
                assert!(!store.read(OWNER, |read| map.contains_key(read, &key))?);
                check(&store, map, &model)?;
                if fanout != 0 {
                    // Removing only the terminal leaves every child intact;
                    // later removals compress that same long prefix to a leaf.
                    for rank in 1..fanout {
                        assert!(store.write(OWNER, |tx| map.remove(tx, &child(rank)))?);
                        model.remove(&child(rank));
                    }
                    store = Store::open(store.into_memory())?;
                    check(&store, map, &model)?;
                    assert!(store.write(OWNER, |tx| map.remove(tx, &child(0)))?);
                    model.remove(&child(0));
                }
                store.write(OWNER, |tx| map.put(tx, &key, value(0)))?;
                model.insert(key, value(0));
                store = Store::open(store.into_memory())?;
                check(&store, map, &model)?;
            }
        }
    }
    Ok(())
}

#[test]
fn root_and_internal_terminals_keep_zero_width_and_all_object_bytes() -> Result<()> {
    terminal_shapes(|_| ())?;
    terminal_shapes::<[u8; 16]>(|rank| if rank == 0 { [0; 16] } else { [0xff; 16] })
}

#[derive(Debug, PartialEq)]
struct Held {
    left: Cell<u64>,
    right: Cell<u64>,
    bytes: BoundedBytes<4096>,
}
impl Codec for Held {
    const SCHEMA: u64 = 0x5241_444d_5245_4631;
    const MAX_SIZE: usize = 2 * Cell::<u64>::MAX_SIZE + BoundedBytes::<4096>::MAX_SIZE;
    const REFERENCE_DEPTH: Option<u32> = Cell::<u64>::REFERENCE_DEPTH;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.left.encode(out)?;
        self.right.encode(out)?;
        self.bytes.encode(out)
    }
    fn decode(_: &[u8]) -> Result<Self> {
        Err(Error::Codec("terminal decoder must not run"))
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        self.left.visit_references(visitor);
        self.right.visit_references(visitor);
    }
}
fn held(left: Cell<u64>, right: Cell<u64>, large: bool) -> Result<Held> {
    Ok(Held {
        left,
        right,
        bytes: BoundedBytes::new(vec![0x5a; if large { 2000 } else { 16 }])?,
    })
}

#[test]
fn external_terminal_resize_and_removal_use_saved_reference_ledgers() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (map, a, b) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = RadixMap::<Held>::new(tx)?;
                let a = Cell::new(tx, 11u64)?;
                let b = Cell::new(tx, 22u64)?;
                map.put(tx, &[0x10], held(b, b, false)?)?;
                for rank in 0..65 {
                    map.put(tx, &child(rank), held(b, b, false)?)?;
                }
                Ok((map, a, b))
            })
        })?;
        let key = prefix();
        store.write(OWNER, |tx| {
            assert!(map.insert(tx, &key, held(a, a, false)?)?);
            assert_eq!(tx.inbound_refs(a.resource())?, 2);
            assert_eq!(tx.inbound_refs(b.resource())?, 132);
            a.dispose(tx)
        })?;
        store.write(OWNER, |tx| {
            assert!(!map.insert(tx, &key, held(a, a, true)?)?);
            assert_eq!(tx.inbound_refs(a.resource())?, 2);
            assert_eq!(a.get(tx)?, 11);
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            assert!(map.contains_key(read, &key)?);
            assert_eq!(map.get(read, b"absent")?, None);
            assert_eq!(
                map.get(read, &key),
                Err(Error::Codec("terminal decoder must not run"))
            );
            Ok(())
        })?;
        store.write(OWNER, |tx| {
            map.put(tx, &key, held(a, b, false)?)?;
            assert_eq!(tx.inbound_refs(a.resource())?, 1);
            assert_eq!(tx.inbound_refs(b.resource())?, 133);
            map.put(tx, &key, held(b, b, true)?)?;
            assert_eq!(tx.inbound_refs(a.resource())?, 0);
            assert_eq!(tx.inbound_refs(b.resource())?, 134);
            Ok(())
        })?;
        assert!(store.read(OWNER, |read| a.get(read)).is_err());
        store.write(OWNER, |tx| {
            assert!(map.remove(tx, &key)?);
            assert_eq!(tx.inbound_refs(b.resource())?, 132);
            b.dispose(tx)
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            assert!(!map.contains_key(read, &key)?);
            let mut cursor = map.cursor(read, Unbounded, Unbounded)?;
            let mut remaining = 0;
            while cursor.next_key(read)?.is_some() {
                remaining += 1;
            }
            assert_eq!(remaining, 66);
            Ok(())
        })?;
        let mut removed = 0;
        for _ in 0..7 {
            let count = store.write(OWNER, |tx| map.clear(tx, 11))?;
            assert!(count <= 11);
            removed += count;
            if count == 0 {
                break;
            }
        }
        assert_eq!(removed, 66);
        assert!(store.read(OWNER, |read| b.get(read)).is_err());
        assert!(store.read(OWNER, |read| map.is_empty(read))?);
    }
    Ok(())
}

#[test]
fn narrow_terminal_mutations_invalidate_cursors_and_rollback_with_structural_edits() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let key = prefix();
        let mut model = BTreeMap::from([(key.clone(), [0; 16]), (vec![0x10], [7; 16])]);
        for rank in 0..65 {
            model.insert(child(rank), [rank; 16]);
        }
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = RadixMap::<[u8; 16]>::new(tx)?;
                for (key, &value) in &model {
                    map.put(tx, key, value)?;
                }
                Ok(map)
            })
        })?;
        let mut cursor = store.read(OWNER, |read| map.cursor(read, Unbounded, Unbounded))?;
        let before = store.stats()?;
        let retained = store.memory().retained().as_bytes().to_vec();
        let stable = store.memory().stable().as_bytes().to_vec();
        let result = support::write(&mut store, OWNER, |tx| -> Result<()> {
            map.put(tx, &key, [0xff; 16])?;
            assert!(map.remove(tx, &child(64))?);
            map.put(tx, &key[..24], [0x80; 16])?;
            map.put(tx, &child(66), [66; 16])?;
            assert!(map.remove(tx, &key)?);
            Err(Error::InvalidInput(
                "trap after terminal and structural edits",
            ))
        });
        assert_eq!(
            result,
            Err(Error::InvalidInput(
                "trap after terminal and structural edits"
            ))
        );
        assert_eq!(store.stats()?, before);
        assert_eq!(store.memory().retained().as_bytes(), retained);
        assert_eq!(store.memory().stable().as_bytes(), stable);
        check(&store, map, &model)?;
        assert_eq!(
            store.read(OWNER, |read| cursor.next(read))?,
            Some((vec![0x10], [7; 16]))
        );
        store.write(OWNER, |tx| map.put(tx, &key, [0xff; 16]))?;
        model.insert(key.clone(), [0xff; 16]);
        assert_eq!(
            store.read(OWNER, |read| cursor.next(read)),
            Err(Error::StaleCursor)
        );
        assert_eq!(store.read(OWNER, |read| cursor.next_key(read))?, None);
        let mut cursor = store.read(OWNER, |read| map.cursor(read, Unbounded, Unbounded))?;
        store.write(OWNER, |tx| map.remove(tx, &key))?;
        model.remove(&key);
        assert_eq!(
            store.read(OWNER, |read| cursor.next_key(read)),
            Err(Error::StaleCursor)
        );
        store = Store::open(store.into_memory())?;
        check(&store, map, &model)?;
    }
    Ok(())
}
