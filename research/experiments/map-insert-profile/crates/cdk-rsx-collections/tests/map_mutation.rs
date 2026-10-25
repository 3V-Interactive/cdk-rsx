//! Rich mutations checked against independent models and reference accounting.
use cdk_rsx_collections::{Cell, Map, Set};
use cdk_rsx_store::StoreWrite;
use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, Result, Storage, Store, StoreRead, VecMemory,
};
use core::cmp::Ordering;
use core::ops::Bound::Unbounded;
use std::collections::BTreeMap;

const OWNER: OwnerId = OwnerId(745);
type Backing = HybridMemory<VecMemory, VecMemory>;
fn store() -> Store<Backing> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap()
}

#[test]
fn rich_mutations_match_ordered_model_across_splits_and_reopen() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let map = store
            .write(OWNER, |tx| {
                tx.with_storage(placement, |tx| {
                    Map::from_iter(tx, (0..1_200u64).map(|key| (key, key * 11)))
                })
            })
            .unwrap();
        let mut expected: BTreeMap<_, _> = (0..1_200u64).map(|key| (key, key * 11)).collect();
        let mut random = 0xa076_1d64_78bd_642fu64;
        for turn in 0..2_400u64 {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            let key = (random >> 8) % 1_600;
            store
                .write(OWNER, |tx| {
                    match random % 9 {
                        0 => assert_eq!(
                            map.insert(tx, key, turn)?,
                            expected.insert(key, turn).is_none()
                        ),
                        1 => assert_eq!(map.swap(tx, key, turn)?, expected.insert(key, turn)),
                        2 => {
                            let old = expected
                                .get_mut(&key)
                                .map(|old| std::mem::replace(old, turn));
                            assert_eq!(map.replace(tx, key, turn)?, old);
                        }
                        3 => {
                            let outcome = expected.get_mut(&key).map(|value| {
                                *value += 7;
                                *value
                            });
                            assert_eq!(
                                map.edit(tx, &key, |value| {
                                    *value += 7;
                                    Ok(*value)
                                })?,
                                outcome
                            );
                        }
                        4 => {
                            let was_new = !expected.contains_key(&key);
                            let new = expected.get(&key).map_or(turn, |value| value + turn);
                            expected.insert(key, new);
                            assert_eq!(
                                map.upsert(tx, key, |old| Ok(
                                    old.map_or(turn, |value| value + turn)
                                ))?,
                                was_new
                            );
                        }
                        5 => assert_eq!(map.take(tx, &key)?, expected.remove(&key)),
                        6 => assert_eq!(map.take_entry(tx, &key)?, expected.remove_entry(&key)),
                        7 => assert_eq!(map.pop_first(tx)?, expected.pop_first()),
                        _ => assert_eq!(map.pop_last(tx)?, expected.pop_last()),
                    }
                    Ok(())
                })
                .unwrap();
            if turn % 113 == 0 {
                store = Store::open(store.into_memory()).unwrap();
                assert_eq!(
                    store
                        .read(OWNER, |r| map.range(r, Unbounded, Unbounded, usize::MAX))
                        .unwrap(),
                    expected.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>()
                );
            }
        }
        while !expected.is_empty() {
            assert_eq!(
                store.write(OWNER, |tx| map.pop_first(tx)).unwrap(),
                expected.pop_first()
            );
            assert_eq!(
                store.write(OWNER, |tx| map.pop_last(tx)).unwrap(),
                expected.pop_last()
            );
        }
        assert_eq!(store.write(OWNER, |tx| map.pop_first(tx)).unwrap(), None);
        assert_eq!(store.write(OWNER, |tx| map.pop_last(tx)).unwrap(), None);
    }
}

#[test]
fn pure_edit_and_upsert_rejection_leave_revision_and_bytes_unchanged() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let map = store
            .write(OWNER, |tx| {
                tx.with_storage(placement, |tx| Map::from_iter(tx, [(4u64, 10u64)]))
            })
            .unwrap();
        let before = store.read(OWNER, |r| r.meta(map.id())).unwrap();
        let mut cursor = store.read(OWNER, |r| map.cursor(r, Unbounded)).unwrap();
        store
            .write(OWNER, |tx| {
                assert_eq!(
                    map.edit(tx, &4, |value| {
                        *value = 90;
                        Err::<(), _>(Error::InvalidInput("rejected"))
                    }),
                    Err(Error::InvalidInput("rejected"))
                );
                assert_eq!(
                    map.upsert(tx, 4, |_| Err(Error::InvalidInput("rejected"))),
                    Err(Error::InvalidInput("rejected"))
                );
                assert_eq!(
                    map.upsert(tx, 9, |_| Err(Error::InvalidInput("rejected"))),
                    Err(Error::InvalidInput("rejected"))
                );
                Ok(())
            })
            .unwrap();
        assert_eq!(
            store
                .write(OWNER, |tx| map.edit(tx, &99, |_| -> Result<()> {
                    panic!("missing key invokes callback")
                }))
                .unwrap(),
            None
        );
        assert_eq!(
            store.write(OWNER, |tx| map.replace(tx, 99, 44)).unwrap(),
            None
        );
        assert_eq!(store.read(OWNER, |r| r.meta(map.id())).unwrap(), before);
        assert_eq!(
            store.read(OWNER, |r| cursor.next(r)).unwrap(),
            Some((4, 10))
        );
    }
}

#[test]
fn edits_grow_and_shrink_bounded_values_across_leaf_slabs() {
    type Text = BoundedString<4096>;
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let map = store
            .write(OWNER, |tx| {
                tx.with_storage(placement, |tx| {
                    Map::from_iter(
                        tx,
                        (0..100u64).map(|key| (key, Text::new("small").unwrap())),
                    )
                })
            })
            .unwrap();
        store
            .write(OWNER, |tx| {
                for key in (0..100).step_by(3) {
                    assert_eq!(
                        map.edit(tx, &key, |value| {
                            *value = Text::new("X".repeat(4096))?;
                            Ok(())
                        })?,
                        Some(())
                    );
                }
                for key in (0..100).step_by(6) {
                    assert_eq!(
                        map.edit(tx, &key, |value| {
                            *value = Text::new("")?;
                            Ok(())
                        })?,
                        Some(())
                    );
                }
                Ok(())
            })
            .unwrap();
        store = Store::open(store.into_memory()).unwrap();
        store
            .read(OWNER, |r| {
                for key in 0..100 {
                    let expected = if key % 6 == 0 {
                        "".to_string()
                    } else if key % 3 == 0 {
                        "X".repeat(4096)
                    } else {
                        "small".to_string()
                    };
                    assert_eq!(map.get(r, &key)?.unwrap(), Text::new(expected)?);
                }
                Ok(())
            })
            .unwrap();
    }
}

#[derive(Debug)]
struct Key {
    rank: u64,
    label: u64,
    child: Cell<u64>,
}
impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        self.rank == other.rank
    }
}
impl Eq for Key {}
impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Key {
    fn cmp(&self, other: &Self) -> Ordering {
        self.rank.cmp(&other.rank)
    }
}
impl Codec for Key {
    const SCHEMA: u64 = 0x4d55_544b;
    const MAX_SIZE: usize = <(u64, u64, Cell<u64>)>::MAX_SIZE;
    const REFERENCE_DEPTH: Option<u32> = <Cell<u64> as Codec>::REFERENCE_DEPTH;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        (self.rank, self.label, self.child).encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let (rank, label, child) = <(u64, u64, Cell<u64>)>::decode(bytes)?;
        Ok(Self { rank, label, child })
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(cdk_rsx_store::ResourceId)) {
        self.child.visit_references(visitor);
    }
}

#[test]
fn equal_keys_and_value_aliases_keep_exact_reference_multiplicity() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        store
            .write(OWNER, |tx| {
                tx.with_storage(placement, |tx| {
                    let a = Cell::new(tx, 11u64)?;
                    let b = Cell::new(tx, 22u64)?;
                    let c = Cell::new(tx, 33u64)?;
                    let map = Map::<Key, Cell<u64>>::new(tx)?;
                    let key = |label, child| Key {
                        rank: 1,
                        label,
                        child,
                    };
                    assert!(map.insert(tx, key(10, a), a)?);
                    assert_eq!(tx.inbound_refs(a.resource())?, 2);
                    assert!(!map.insert(tx, key(20, b), a)?);
                    assert_eq!(
                        (
                            tx.inbound_refs(a.resource())?,
                            tx.inbound_refs(b.resource())?
                        ),
                        (1, 1)
                    );
                    assert_eq!(map.get_key_value(tx, &key(0, c))?.unwrap().0.label, 20);
                    assert_eq!(
                        map.replace(tx, key(30, c), c)?.unwrap().resource(),
                        a.resource()
                    );
                    assert_eq!(
                        (
                            tx.inbound_refs(a.resource())?,
                            tx.inbound_refs(b.resource())?,
                            tx.inbound_refs(c.resource())?
                        ),
                        (0, 0, 2)
                    );
                    map.edit(tx, &key(0, b), |value| {
                        *value = b;
                        Ok(())
                    })?;
                    let (stored, value) = map.get_key_value(tx, &key(0, a))?.unwrap();
                    assert_eq!(
                        (stored.label, stored.child.resource(), value.resource()),
                        (30, c.resource(), b.resource())
                    );
                    assert_eq!(
                        (
                            tx.inbound_refs(b.resource())?,
                            tx.inbound_refs(c.resource())?
                        ),
                        (1, 1)
                    );
                    assert_eq!(
                        map.swap(tx, key(40, b), b)?.unwrap().resource(),
                        b.resource()
                    );
                    assert_eq!(
                        (
                            tx.inbound_refs(b.resource())?,
                            tx.inbound_refs(c.resource())?
                        ),
                        (2, 0)
                    );
                    let (stored, value) = map.take_entry(tx, &key(0, c))?.unwrap();
                    assert_eq!((stored.label, value.resource()), (40, b.resource()));
                    assert_eq!(tx.inbound_refs(b.resource())?, 0);
                    Ok(())
                })
            })
            .unwrap();
    }
}

#[test]
fn set_insert_and_endpoint_operations_have_rust_result_semantics() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        store
            .write(OWNER, |tx| {
                tx.with_storage(placement, |tx| {
                    let set = Set::new(tx)?;
                    assert!(set.insert(tx, 3u64)?);
                    assert!(!set.insert(tx, 3)?);
                    set.extend(tx, [1, 5, 2, 4])?;
                    assert_eq!(set.get(tx, &3)?, Some(3));
                    assert_eq!(set.first(tx)?, Some(1));
                    assert_eq!(set.last(tx)?, Some(5));
                    assert_eq!(set.pop_first(tx)?, Some(1));
                    assert_eq!(set.pop_last(tx)?, Some(5));
                    assert_eq!(set.take(tx, &3)?, Some(3));
                    assert_eq!(set.reverse_range(tx, Unbounded, Unbounded, 10)?, vec![4, 2]);
                    assert_eq!(set.take(tx, &3)?, None);
                    Ok(())
                })
            })
            .unwrap();
    }
}
