use cdk_rsx_collections::{Cell, Map, Set};
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, Result, Storage, Store, StoreRead, StoreWrite, VecMemory,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Bound,
};

const OWNER: OwnerId = OwnerId(72);

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Key(u64);

// Deliberately no Clone/Copy: helpers must move decoded keys, not force an
// application key to acquire cloning semantics for storage traversal.
impl Codec for Key {
    const SCHEMA: u64 = 0xa17b_0103;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(u64::decode(bytes)?))
    }
}

struct WriteOnlyValue(u64);
impl Codec for WriteOnlyValue {
    const SCHEMA: u64 = 0xa17b_0104;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(_: &[u8]) -> Result<Self> {
        Err(Error::Codec("value decoder must not run during clear"))
    }
}

#[test]
fn bounded_clear_reads_only_keys_and_keeps_identity_reusable() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let map = store
        .write(OWNER, |tx| {
            Map::from_iter(tx, (0..100u64).map(|key| (key, WriteOnlyValue(key))))
        })
        .unwrap();
    store
        .write(OWNER, |tx| {
            assert_eq!(map.clear(tx, 7)?, 7);
            assert_eq!(map.len(tx)?, 93);
            assert!(!map.contains_key(tx, &6)?);
            assert!(map.contains_key(tx, &7)?);
            assert_eq!(map.clear(tx, 1000)?, 93);
            assert!(map.is_empty(tx)?);
            map.put(tx, 9, WriteOnlyValue(8))?;
            assert!(map.contains_key(tx, &9)?);
            Ok(())
        })
        .unwrap();
}

#[test]
fn build_extend_and_transform_stream_without_clone_bound() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (map, transformed) = store
        .write(OWNER, |tx| {
            let map = Map::from_iter(tx, [(Key(3), 30u64), (Key(1), 10), (Key(3), 31)])?;
            assert_eq!(
                map.extend(tx, [(Key(2), 20), (Key(3), 32), (Key(2), 21)])?,
                1
            );
            let transformed = map.filter_map(tx, |key, value| {
                Ok((key.0 != 2).then_some((Key(key.0 % 2), value + 100)))
            })?;
            Ok((map, transformed))
        })
        .unwrap();
    store
        .read(OWNER, |r| {
            assert_eq!(
                map.range(r, Bound::Unbounded, Bound::Unbounded, 10)?,
                vec![(Key(1), 10), (Key(2), 21), (Key(3), 32),]
            );
            // Source order controls last-wins when transformed keys collide.
            assert_eq!(
                transformed.range(r, Bound::Unbounded, Bound::Unbounded, 10)?,
                vec![(Key(1), 132)]
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn bounded_retain_resumes_after_removed_keys_across_reopen() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let map = store
        .write(OWNER, |tx| {
            Map::from_iter(tx, (0..83).map(|key| (Key(key), key * 10)))
        })
        .unwrap();
    let empty = store
        .write(OWNER, |tx| {
            map.retain(tx, Bound::Unbounded, 0, |_, _| panic!("zero budget"))
        })
        .unwrap();
    assert_eq!(
        (empty.scanned, empty.removed, empty.last_key, empty.has_more),
        (0, 0, None, true)
    );
    let mut last = None;
    let mut scanned = 0;
    let mut removed = 0;
    loop {
        let progress = store
            .write(OWNER, |tx| {
                map.retain(
                    tx,
                    last.as_ref().map_or(Bound::Unbounded, Bound::Excluded),
                    7,
                    |key, value| {
                        assert_eq!(*value, key.0 * 10);
                        Ok(key.0 % 3 == 0)
                    },
                )
            })
            .unwrap();
        assert!(progress.scanned <= 7);
        scanned += progress.scanned;
        removed += progress.removed;
        last = progress.last_key;
        store = Store::open(store.into_memory()).unwrap();
        if !progress.has_more {
            break;
        }
    }
    assert_eq!((scanned, removed), (83, 55));
    assert_eq!(
        store
            .read(OWNER, |r| map.keys(
                r,
                Bound::Unbounded,
                Bound::Unbounded,
                100
            ))
            .unwrap(),
        (0..83)
            .filter(|key| key % 3 == 0)
            .map(Key)
            .collect::<Vec<_>>()
    );
    assert_eq!(last, Some(Key(82)));
    let finished = store
        .write(OWNER, |tx| {
            map.retain(tx, Bound::Excluded(&Key(82)), 7, |_, _| panic!("past end"))
        })
        .unwrap();
    assert_eq!(
        (
            finished.scanned,
            finished.removed,
            finished.last_key,
            finished.has_more
        ),
        (0, 0, None, false)
    );
}

#[test]
fn copied_map_is_independent_and_retains_shared_handle_payloads() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (child, source, copy) = store
        .write(OWNER, |tx| {
            let child = Cell::new(tx, 7u64)?;
            let source = Map::from_iter(tx, [(1u64, child), (2, child)])?;
            let copy = source.copied(tx)?;
            assert_ne!(source.id(), copy.id());
            Ok((child, source, copy))
        })
        .unwrap();
    assert_eq!(
        store
            .read(OWNER, |r| r.inbound_refs(child.resource()))
            .unwrap(),
        4
    );
    store
        .write(OWNER, |tx| {
            assert_eq!(source.clear(tx, 0)?, 0);
            assert_eq!(source.clear(tx, 1)?, 1);
            assert_eq!(source.len(tx)?, 1);
            assert_eq!(copy.len(tx)?, 2);
            assert_eq!(tx.inbound_refs(child.resource())?, 3);
            assert_eq!(source.clear(tx, 100)?, 1);
            assert_eq!(tx.inbound_refs(child.resource())?, 2);
            child.set(tx, 99)?;
            assert_eq!(copy.get(tx, &1)?.unwrap().get(tx)?, 99);
            assert_eq!(copy.clear(tx, 100)?, 2);
            assert_eq!(tx.inbound_refs(child.resource())?, 0);
            // Clearing preserves map identity and allows ordinary reuse.
            source.put(tx, 5, child)?;
            assert_eq!(source.len(tx)?, 1);
            Ok(())
        })
        .unwrap();
}

#[test]
fn retained_pages_advance_even_when_no_entry_is_removed() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let map = store
        .write(OWNER, |tx| {
            Map::from_iter(tx, (0..10u64).map(|key| (key, ())))
        })
        .unwrap();
    let first = store
        .write(OWNER, |tx| {
            map.retain(tx, Bound::Unbounded, 4, |_, _| Ok(true))
        })
        .unwrap();
    assert_eq!(
        (first.scanned, first.removed, first.last_key, first.has_more),
        (4, 0, Some(3), true)
    );
    let second = store
        .write(OWNER, |tx| {
            map.retain(tx, Bound::Excluded(&3), 6, |_, _| Ok(true))
        })
        .unwrap();
    assert_eq!(
        (
            second.scanned,
            second.removed,
            second.last_key,
            second.has_more
        ),
        (6, 0, Some(9), false)
    );
    assert_eq!(store.read(OWNER, |r| map.len(r)).unwrap(), 10);
}

#[test]
fn retain_predicate_rejection_leaves_map_and_revision_unchanged() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let map = store
        .write(OWNER, |tx| {
            Map::from_iter(tx, (0..30u64).map(|key| (key, key * 2)))
        })
        .unwrap();
    let before = store.read(OWNER, |r| r.meta(map.id())).unwrap();
    let mut cursor = store
        .read(OWNER, |r| map.cursor(r, Bound::Unbounded))
        .unwrap();
    store
        .write(OWNER, |tx| {
            let result = map.retain(tx, Bound::Unbounded, 10, |key, _| {
                if *key == 7 {
                    Err(Error::InvalidInput("rejected"))
                } else {
                    Ok(false)
                }
            });
            assert_eq!(result, Err(Error::InvalidInput("rejected")));
            Ok(())
        })
        .unwrap();
    store
        .read(OWNER, |r| {
            assert_eq!(r.meta(map.id())?.revision, before.revision);
            assert_eq!(map.len(r)?, 30);
            assert_eq!(cursor.next(r)?, Some((0, 0)));
            assert_eq!(
                map.range(r, Bound::Unbounded, Bound::Unbounded, 100)?,
                (0..30).map(|key| (key, key * 2)).collect::<Vec<_>>()
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn predicates_and_folds_short_circuit_and_preserve_order() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let map = store
        .write(OWNER, |tx| {
            Map::from_iter(tx, (0..100u64).rev().map(|key| (key, key * 2)))
        })
        .unwrap();
    store
        .read(OWNER, |r| {
            let mut visits = 0;
            assert_eq!(
                map.find(r, |key, value| {
                    visits += 1;
                    Ok(*key == 3 && *value == 6)
                })?,
                Some((3, 6))
            );
            assert_eq!(visits, 4);
            visits = 0;
            assert!(map.any(r, |key, _| {
                visits += 1;
                Ok(*key == 0)
            })?);
            assert_eq!(visits, 1);
            visits = 0;
            assert!(!map.all(r, |key, _| {
                visits += 1;
                Ok(*key < 2)
            })?);
            assert_eq!(visits, 3);
            let mut ordered = Vec::new();
            map.for_each(r, |key, value| {
                ordered.push((key, value));
                Ok(())
            })?;
            assert_eq!(
                ordered,
                (0..100).map(|key| (key, key * 2)).collect::<Vec<_>>()
            );
            assert_eq!(
                map.fold(r, 0u64, |sum, key, value| Ok(sum + key + value))?,
                14850
            );
            assert_eq!(
                map.find(r, |_, _| Err(Error::InvalidInput("predicate"))),
                Err(Error::InvalidInput("predicate"))
            );
            assert_eq!(
                map.fold(r, 0, |_, _, _| Err::<u64, _>(Error::InvalidInput("fold"))),
                Err(Error::InvalidInput("fold"))
            );
            Ok(())
        })
        .unwrap();
    store
        .write(OWNER, |tx| {
            map.clear(tx, 100)?;
            Ok(())
        })
        .unwrap();
    store
        .read(OWNER, |r| {
            assert!(!map.any(r, |_, _| panic!("empty any"))?);
            assert!(map.all(r, |_, _| panic!("empty all"))?);
            assert_eq!(map.fold(r, 7u64, |_, _, _| panic!("empty fold"))?, 7);
            Ok(())
        })
        .unwrap();
}

#[test]
fn set_builders_and_algebra_match_independent_ordered_model() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    for (left, right) in [
        (vec![], vec![]),
        (vec![], vec![1, 2, 3]),
        (vec![1, 2, 3], vec![]),
        (vec![1, 2, 3], vec![1, 2, 3]),
        (
            (0..200).filter(|n| n % 3 != 0).collect(),
            (0..250).filter(|n| n % 5 != 0).collect(),
        ),
    ] {
        store
            .write(OWNER, |tx| {
                let a = Set::from_iter(tx, left.iter().copied().map(Key))?;
                let b = Set::from_iter(tx, right.iter().copied().map(Key))?;
                let expected_a: BTreeSet<_> = left.iter().copied().collect();
                let expected_b: BTreeSet<_> = right.iter().copied().collect();
                let union = a.union(tx, &b)?;
                let intersection = a.intersection(tx, &b)?;
                let difference = a.difference(tx, &b)?;
                let alias_union = a.union(tx, &a)?;
                let alias_intersection = a.intersection(tx, &a)?;
                let alias_difference = a.difference(tx, &a)?;
                for (set, expected) in [
                    (
                        union,
                        expected_a.union(&expected_b).copied().collect::<Vec<_>>(),
                    ),
                    (
                        intersection,
                        expected_a.intersection(&expected_b).copied().collect(),
                    ),
                    (
                        difference,
                        expected_a.difference(&expected_b).copied().collect(),
                    ),
                    (alias_union, expected_a.iter().copied().collect()),
                    (alias_intersection, expected_a.iter().copied().collect()),
                    (alias_difference, vec![]),
                ] {
                    assert_eq!(
                        set.range(tx, Bound::Unbounded, Bound::Unbounded, 1000)?,
                        expected.into_iter().map(Key).collect::<Vec<_>>()
                    );
                }
                assert_eq!(
                    a.range(tx, Bound::Unbounded, Bound::Unbounded, 1000)?,
                    expected_a.into_iter().map(Key).collect::<Vec<_>>()
                );
                let copy = a.copied(tx)?;
                assert_ne!(a.id(), copy.id());
                assert_eq!(copy.extend(tx, [Key(1000), Key(1000)])?, 1);
                assert!(!a.contains(tx, &Key(1000))?);
                let retained = copy.retain(tx, Bound::Included(&Key(1000)), 1, |_| Ok(false))?;
                assert_eq!(
                    (
                        retained.scanned,
                        retained.removed,
                        retained.last_key,
                        retained.has_more
                    ),
                    (1, 1, Some(Key(1000)), false)
                );
                assert_eq!(copy.clear(tx, 2)?, left.len().min(2));
                Ok(())
            })
            .unwrap();
    }
}

#[test]
fn bounded_transform_resumes_by_source_key_without_clone_or_page_snapshot() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (source, target) = store
        .write(OWNER, |tx| {
            Ok((
                Map::from_iter(tx, (0..83u64).map(|key| (Key(key), key * 3)))?,
                Map::from_iter(tx, [(Key(1000), 123u64)])?,
            ))
        })
        .unwrap();
    store
        .write(OWNER, |tx| {
            let before = tx.meta(source.id())?.revision;
            assert_eq!(
                source.copy_into(tx, source, Bound::Unbounded, 1),
                Err(Error::InvalidInput("source and target maps must differ"))
            );
            assert_eq!(tx.meta(source.id())?.revision, before);
            let zero = source.copy_into(tx, target, Bound::Unbounded, 0)?;
            assert_eq!(
                (zero.scanned, zero.written, zero.last_key, zero.has_more),
                (0, 0, None, true)
            );
            assert_eq!(target.len(tx)?, 1);
            Ok(())
        })
        .unwrap();
    let mut last = None;
    let mut scanned = 0;
    let mut written = 0;
    loop {
        let progress = store
            .write(OWNER, |tx| {
                source.filter_map_into(
                    tx,
                    target,
                    last.as_ref().map_or(Bound::Unbounded, Bound::Excluded),
                    7,
                    |key, value| {
                        Ok((key.0 >= 10 && key.0 % 2 == 0).then_some((Key(key.0 % 7), value)))
                    },
                )
            })
            .unwrap();
        if scanned == 0 {
            assert_eq!(progress.written, 0);
            assert_eq!(progress.last_key, Some(Key(6)));
            assert!(progress.has_more);
        }
        assert!(progress.scanned <= 7);
        scanned += progress.scanned;
        written += progress.written;
        last = progress.last_key;
        store = Store::open(store.into_memory()).unwrap();
        if !progress.has_more {
            break;
        }
    }
    assert_eq!((scanned, written, last), (83, 37, Some(Key(82))));
    let mut expected = BTreeMap::from([(1000, 123)]);
    for key in (10..83).filter(|key| key % 2 == 0) {
        expected.insert(key % 7, key * 3);
    }
    store
        .read(OWNER, |r| {
            assert_eq!(source.len(r)?, 83);
            assert_eq!(
                target.range(r, Bound::Unbounded, Bound::Unbounded, 100)?,
                expected
                    .into_iter()
                    .map(|(key, value)| (Key(key), value))
                    .collect::<Vec<_>>()
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn bounded_set_algebra_resumes_and_rejects_target_aliases() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (a, b, union, intersection, difference) = store
        .write(OWNER, |tx| {
            Ok((
                Set::from_iter(tx, (0..101u64).filter(|key| key % 2 == 0).map(Key))?,
                Set::from_iter(tx, (0..115u64).filter(|key| key % 3 == 0).map(Key))?,
                Set::new(tx)?,
                Set::new(tx)?,
                Set::new(tx)?,
            ))
        })
        .unwrap();
    store
        .write(OWNER, |tx| {
            assert_eq!(
                a.intersection_into(tx, &b, b, Bound::Unbounded, 1),
                Err(Error::InvalidInput(
                    "set target must differ from both sources"
                ))
            );
            assert_eq!(
                a.difference_into(tx, &b, a, Bound::Unbounded, 1),
                Err(Error::InvalidInput("source and target maps must differ"))
            );
            Ok(())
        })
        .unwrap();
    for phase in 0..4 {
        let mut last = None;
        loop {
            let progress = store
                .write(OWNER, |tx| {
                    let lower = last.as_ref().map_or(Bound::Unbounded, Bound::Excluded);
                    match phase {
                        0 => a.copy_into(tx, union, lower, 9),
                        1 => b.copy_into(tx, union, lower, 9),
                        2 => a.intersection_into(tx, &b, intersection, lower, 9),
                        _ => a.difference_into(tx, &b, difference, lower, 9),
                    }
                })
                .unwrap();
            assert!(progress.scanned <= 9);
            last = progress.last_key;
            store = Store::open(store.into_memory()).unwrap();
            if !progress.has_more {
                break;
            }
        }
    }
    let left: BTreeSet<_> = (0..101).filter(|key| key % 2 == 0).collect();
    let right: BTreeSet<_> = (0..115).filter(|key| key % 3 == 0).collect();
    store
        .read(OWNER, |r| {
            for (set, expected) in [
                (union, left.union(&right).copied().collect::<Vec<_>>()),
                (intersection, left.intersection(&right).copied().collect()),
                (difference, left.difference(&right).copied().collect()),
            ] {
                assert_eq!(
                    set.range(r, Bound::Unbounded, Bound::Unbounded, 500)?,
                    expected.into_iter().map(Key).collect::<Vec<_>>()
                );
            }
            Ok(())
        })
        .unwrap();
}

#[test]
fn bounded_copy_retain_clear_account_for_nested_references_in_both_placements() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store =
            Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap();
        let (source, target, child) = store
            .write(OWNER, |tx| {
                tx.with_storage(placement, |tx| {
                    let child = Cell::new(tx, 17u64)?;
                    Ok((
                        Map::from_iter(tx, (0..11u64).map(|key| (Key(key), child)))?,
                        Map::new(tx)?,
                        child,
                    ))
                })
            })
            .unwrap();
        let mut last = None;
        loop {
            let progress = store
                .write(OWNER, |tx| {
                    source.copy_into(
                        tx,
                        target,
                        last.as_ref().map_or(Bound::Unbounded, Bound::Excluded),
                        3,
                    )
                })
                .unwrap();
            last = progress.last_key;
            store = Store::open(store.into_memory()).unwrap();
            if !progress.has_more {
                break;
            }
        }
        assert_eq!(
            store
                .read(OWNER, |r| r.inbound_refs(child.resource()))
                .unwrap(),
            22
        );
        let mut last = None;
        loop {
            let progress = store
                .write(OWNER, |tx| {
                    target.retain(
                        tx,
                        last.as_ref().map_or(Bound::Unbounded, Bound::Excluded),
                        4,
                        |key, handle| {
                            assert_eq!(handle.resource(), child.resource());
                            Ok(key.0 % 2 == 1)
                        },
                    )
                })
                .unwrap();
            last = progress.last_key;
            store = Store::open(store.into_memory()).unwrap();
            if !progress.has_more {
                break;
            }
        }
        store
            .read(OWNER, |r| {
                assert_eq!(r.inbound_refs(child.resource())?, 16);
                assert_eq!(r.storage(source.id())?, placement);
                assert_eq!(r.storage(target.id())?, placement);
                assert_eq!(target.get(r, &Key(1))?.unwrap().get(r)?, 17);
                Ok(())
            })
            .unwrap();
        store
            .write(OWNER, |tx| {
                assert_eq!(source.clear(tx, 5)?, 5);
                assert_eq!(source.clear(tx, 5)?, 5);
                assert_eq!(source.clear(tx, 5)?, 1);
                assert_eq!(tx.inbound_refs(child.resource())?, 5);
                assert_eq!(target.clear(tx, 3)?, 3);
                assert_eq!(target.clear(tx, 3)?, 2);
                assert_eq!(tx.inbound_refs(child.resource())?, 0);
                Ok(())
            })
            .unwrap();
        store = Store::open(store.into_memory()).unwrap();
        store
            .read(OWNER, |r| {
                assert!(source.is_empty(r)?);
                assert!(target.is_empty(r)?);
                Ok(())
            })
            .unwrap();
    }
}

#[derive(Debug)]
struct ReferencedKey {
    rank: u64,
    child: Cell<u64>,
}
impl PartialEq for ReferencedKey {
    fn eq(&self, other: &Self) -> bool {
        self.rank == other.rank
    }
}
impl Eq for ReferencedKey {}
impl PartialOrd for ReferencedKey {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for ReferencedKey {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.rank.cmp(&other.rank)
    }
}
impl Codec for ReferencedKey {
    const SCHEMA: u64 = 0xa17b_0105;
    const MAX_SIZE: usize = 8 + Cell::<u64>::MAX_SIZE;
    const FIXED_SIZE: Option<usize> = Some(Self::MAX_SIZE);
    const REFERENCE_DEPTH: Option<u32> = Cell::<u64>::REFERENCE_DEPTH;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.rank.encode(out)?;
        self.child.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self {
            rank: u64::decode(&bytes[..8])?,
            child: Cell::decode(&bytes[8..])?,
        })
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(cdk_rsx_store::ResourceId)) {
        self.child.visit_references(visitor);
    }
}
struct WriteOnlyReference(Cell<u64>);
impl Codec for WriteOnlyReference {
    const SCHEMA: u64 = 0xa17b_0106;
    const MAX_SIZE: usize = Cell::<u64>::MAX_SIZE;
    const FIXED_SIZE: Option<usize> = Cell::<u64>::FIXED_SIZE;
    const REFERENCE_DEPTH: Option<u32> = Cell::<u64>::REFERENCE_DEPTH;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(_: &[u8]) -> Result<Self> {
        Err(Error::Codec(
            "value decoder must not run during reference clear",
        ))
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(cdk_rsx_store::ResourceId)) {
        self.0.visit_references(visitor);
    }
}

#[test]
fn prefix_clear_releases_key_and_value_references_without_value_decode() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let (map, child) = store.write(OWNER, |write| {
            write.with_storage(placement, |write| {
                let child = Cell::new(write, 42u64)?;
                let map = Map::from_iter(
                    write,
                    (0..513).map(|rank| (ReferencedKey { rank, child }, WriteOnlyReference(child))),
                )?;
                Ok((map, child))
            })
        })?;
        let mut remaining = 513;
        for limit in [0, 1, 17, 32, 127, 336] {
            let count = remaining.min(limit);
            store.write(OWNER, |write| {
                assert_eq!(map.clear(write, limit)?, count);
                remaining -= count;
                assert_eq!(
                    write.inbound_refs(child.resource())?,
                    (remaining * 2) as u64
                );
                assert_eq!(map.len(write)?, remaining as u64);
                if remaining == 0 {
                    // Reattach after the final reference was released in this scope.
                    // Prefix deletion must not eagerly retire a movable child.
                    map.put(
                        write,
                        ReferencedKey { rank: 900, child },
                        WriteOnlyReference(child),
                    )?;
                    assert_eq!(write.inbound_refs(child.resource())?, 2);
                }
                assert_eq!(child.get(write)?, 42);
                Ok(())
            })?;
            store = Store::open(store.into_memory())?;
        }
        assert_eq!(remaining, 0);
        store.read(OWNER, |read| {
            assert_eq!(child.get(read)?, 42);
            assert_eq!(map.len(read)?, 1);
            assert!(map.contains_key(read, &ReferencedKey { rank: 900, child })?);
            Ok(())
        })?;
    }
    Ok(())
}

struct VariableReferences {
    child: Cell<u64>,
    padding: usize,
}
impl Codec for VariableReferences {
    const SCHEMA: u64 = 0xa17b_0107;
    const MAX_SIZE: usize = 2 * Cell::<u64>::MAX_SIZE + 512;
    const REFERENCE_DEPTH: Option<u32> = Cell::<u64>::REFERENCE_DEPTH;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.child.encode(out)?;
        self.child.encode(out)?;
        out.resize(out.len() + self.padding, 0xab);
        Ok(())
    }
    fn decode(_: &[u8]) -> Result<Self> {
        Err(Error::Codec(
            "clear must not decode variable reference values",
        ))
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(cdk_rsx_store::ResourceId)) {
        self.child.visit_references(visitor);
        self.child.visit_references(visitor);
    }
}

#[test]
fn prefix_clear_moves_variable_payloads_without_changing_reference_multiplicity() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let (map, child, anchor) = store.write(OWNER, |write| {
            write.with_storage(placement, |write| {
                let child = Cell::new(write, 42u64)?;
                let anchor = Cell::new(write, child)?;
                let map = Map::from_iter(
                    write,
                    (0..48).map(|rank| {
                        (
                            ReferencedKey { rank, child },
                            VariableReferences {
                                child,
                                padding: rank as usize * 37 % 513,
                            },
                        )
                    }),
                )?;
                Ok((map, child, anchor))
            })
        })?;
        let mut first = 0;
        for limit in [0, 8, 1, 17, 2, usize::MAX] {
            let removed = limit.min(48 - first);
            let mut cursor = store.read(OWNER, |read| map.cursor(read, Bound::Unbounded))?;
            store.write(OWNER, |write| {
                assert_eq!(map.clear(write, limit)?, removed);
                first += removed;
                assert_eq!(
                    write.inbound_refs(child.resource())?,
                    1 + 3 * (48 - first) as u64
                );
                if removed > 0 {
                    assert!(matches!(cursor.next_key(write), Err(Error::StaleCursor)));
                }
                Ok(())
            })?;
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |read| {
                assert_eq!(anchor.get(read)?.resource(), child.resource());
                assert_eq!(child.get(read)?, 42);
                let keys = map.keys(read, Bound::Unbounded, Bound::Unbounded, usize::MAX)?;
                assert_eq!(
                    keys.iter().map(|key| key.rank).collect::<Vec<_>>(),
                    (first as u64..48).collect::<Vec<_>>()
                );
                Ok(())
            })?;
        }
        store.write(OWNER, |write| {
            map.put(
                write,
                ReferencedKey { rank: 90, child },
                VariableReferences {
                    child,
                    padding: 512,
                },
            )?;
            assert_eq!(write.inbound_refs(child.resource())?, 4);
            assert_eq!(map.clear(write, 1)?, 1);
            assert_eq!(write.inbound_refs(child.resource())?, 1);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn prefix_clear_preserves_variable_survivor_bytes() -> Result<()> {
    use cdk_rsx_store::codec::BoundedString;
    fn value(key: u64) -> BoundedString<512> {
        BoundedString::new(format!(
            "{key}:{}",
            char::from(b'a' + key as u8 % 26)
                .to_string()
                .repeat(key as usize * 37 % 500)
        ))
        .unwrap()
    }
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let map = store.write(OWNER, |write| {
            write.with_storage(placement, |write| {
                Map::from_iter(write, (0..48).map(|key| (key, value(key))))
            })
        })?;
        let mut first = 0;
        for limit in [8, 1, 17, 2, usize::MAX] {
            let removed = limit.min(48 - first);
            store.write(OWNER, |write| {
                assert_eq!(map.clear(write, limit)?, removed);
                Ok(())
            })?;
            first += removed;
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |read| {
                assert_eq!(
                    map.range(read, Bound::Unbounded, Bound::Unbounded, usize::MAX)?,
                    (first as u64..48)
                        .map(|key| (key, value(key)))
                        .collect::<Vec<_>>()
                );
                Ok(())
            })?;
        }
    }
    Ok(())
}
