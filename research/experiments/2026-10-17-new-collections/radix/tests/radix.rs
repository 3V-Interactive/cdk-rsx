//! Byte ordering, compressed paths, mutation, and ownership are checked against
//! independent fixtures and the standard library's ordered map.
mod support;

use cdk_rsx_collections::{Cell, RadixMap};
use cdk_rsx_store::codec::{BoundedBytes, to_bytes};
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, Storage, Store, StoreRead, StoreWrite, VecMemory,
};
use core::ops::Bound::{self, Excluded, Included, Unbounded};
use std::collections::BTreeMap;

const OWNER: OwnerId = OwnerId(799);
type Backing = HybridMemory<VecMemory, VecMemory>;

fn store() -> Store<Backing> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap()
}

fn entries(model: &BTreeMap<Vec<u8>, u64>) -> Vec<(Vec<u8>, u64)> {
    model
        .iter()
        .map(|(key, &value)| (key.clone(), value))
        .collect()
}

fn check(store: &Store<Backing>, map: RadixMap<u64>, model: &BTreeMap<Vec<u8>, u64>) {
    store
        .read(OWNER, |read| {
            assert_eq!(map.len(read)?, model.len() as u64);
            assert_eq!(map.is_empty(read)?, model.is_empty());
            assert_eq!(map.page(read, None, usize::MAX)?, entries(model));
            assert_eq!(
                map.first(read)?,
                model.first_key_value().map(|(k, &v)| (k.clone(), v))
            );
            assert_eq!(
                map.last(read)?,
                model.last_key_value().map(|(k, &v)| (k.clone(), v))
            );
            for (key, &value) in model {
                assert_eq!(map.get(read, key)?, Some(value), "key {key:?}");
            }
            Ok(())
        })
        .unwrap();
}

#[test]
fn empty_keys_nul_and_ff_keep_byte_order_and_exact_prefixes() {
    let keys: &[&[u8]] = &[
        b"",
        b"\0",
        b"\0\0",
        b"\0\xff",
        b"a",
        b"aa",
        b"aaa",
        b"ab",
        b"aba",
        b"ab\0",
        b"ab\xff",
        b"abc",
        b"abd",
        b"b",
        b"\xff",
        b"\xff\0",
        b"\xff\xff",
    ];
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let map = store
            .write(OWNER, |tx| tx.with_storage(placement, RadixMap::<u64>::new))
            .unwrap();
        check(&store, map, &BTreeMap::new());
        assert_eq!(
            store.read(OWNER, |r| map.longest_prefix(r, b"any")),
            Ok(None)
        );
        let mut model = BTreeMap::new();
        store
            .write(OWNER, |tx| {
                // Descendants arrive before their shorter prefixes.
                for (rank, key) in keys.iter().enumerate().rev() {
                    assert!(map.insert(tx, key, rank as u64)?);
                    model.insert(key.to_vec(), rank as u64);
                }
                Ok(())
            })
            .unwrap();
        store = Store::open(store.into_memory()).unwrap();
        check(&store, map, &model);
        store
            .read(OWNER, |read| {
                for query in [
                    b"".as_slice(),
                    b"ab",
                    b"abcZ",
                    b"abe",
                    b"a\0",
                    b"z",
                    b"\xff\0z",
                ] {
                    let expected = model
                        .iter()
                        .filter(|(key, _)| query.starts_with(key))
                        .max_by_key(|(key, _)| key.len())
                        .map(|(key, &value)| (key.clone(), value));
                    assert_eq!(
                        map.longest_prefix(read, query)?,
                        expected,
                        "query {query:?}"
                    );
                }
                for prefix in [
                    b"".as_slice(),
                    b"a",
                    b"ab",
                    b"abc",
                    b"ac",
                    b"\xff",
                    b"\xff\xff",
                    b"\0",
                ] {
                    for after in [
                        None,
                        Some(b"".as_slice()),
                        Some(b"ab".as_slice()),
                        Some(b"\xff".as_slice()),
                    ] {
                        for limit in [0, 1, 3, usize::MAX] {
                            let expected = model
                                .iter()
                                .filter(|(key, _)| {
                                    key.starts_with(prefix)
                                        && after.is_none_or(|after| key.as_slice() > after)
                                })
                                .take(limit)
                                .map(|(key, &value)| (key.clone(), value))
                                .collect::<Vec<_>>();
                            assert_eq!(map.prefix(read, prefix, after, limit)?, expected);
                        }
                    }
                }
                Ok(())
            })
            .unwrap();
        store.write(OWNER, |tx| map.remove(tx, b"")).unwrap();
        assert_eq!(store.read(OWNER, |r| map.longest_prefix(r, b"z")), Ok(None));
    }
}

#[test]
fn all_fanouts_grow_shrink_and_reuse_without_losing_terminal_values() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let map = store
            .write(OWNER, |tx| tx.with_storage(placement, RadixMap::<u64>::new))
            .unwrap();
        let mut model = BTreeMap::new();
        let prefix = b"a compressed path with its own terminal\0";
        store.write(OWNER, |tx| map.put(tx, prefix, 900)).unwrap();
        model.insert(prefix.to_vec(), 900);
        // A coprime permutation forces every child position to move as compact
        // fanouts expand, and also makes promotion independent of insertion order.
        for rank in 0..256u64 {
            let byte = rank.wrapping_mul(157) as u8;
            let mut key = prefix.to_vec();
            key.extend_from_slice(&[byte, 0xff, 0, byte]);
            store.write(OWNER, |tx| map.put(tx, &key, rank)).unwrap();
            model.insert(key, rank);
            if [3, 4, 15, 16, 63, 64, 255].contains(&rank) {
                store = Store::open(store.into_memory()).unwrap();
                check(&store, map, &model);
            }
        }
        for rank in (1..256u64).rev() {
            let byte = rank.wrapping_mul(157) as u8;
            let mut key = prefix.to_vec();
            key.extend_from_slice(&[byte, 0xff, 0, byte]);
            assert_eq!(
                store.write(OWNER, |tx| map.take(tx, &key)).unwrap(),
                model.remove(&key)
            );
            if [1, 3, 4, 15, 16, 63, 64, 255].contains(&rank) {
                store = Store::open(store.into_memory()).unwrap();
                check(&store, map, &model);
            }
        }
        assert_eq!(
            store.write(OWNER, |tx| map.take(tx, prefix)).unwrap(),
            Some(900)
        );
        model.remove(prefix.as_slice());
        check(&store, map, &model);
        let last = model.first_key_value().unwrap().0.clone();
        assert_eq!(
            store.write(OWNER, |tx| map.take(tx, &last)).unwrap(),
            model.remove(&last)
        );
        check(&store, map, &model);
        // Reuse the empty tree after all branch sizes and a unary path collapse.
        store
            .write(OWNER, |tx| map.put(tx, b"replacement", 7))
            .unwrap();
        model.insert(b"replacement".to_vec(), 7);
        check(&store, map, &model);
    }
}

fn allowed(key: &[u8], lower: Bound<&[u8]>, upper: Bound<&[u8]>) -> bool {
    let after = match lower {
        Included(k) => key >= k,
        Excluded(k) => key > k,
        Unbounded => true,
    };
    let before = match upper {
        Included(k) => key <= k,
        Excluded(k) => key < k,
        Unbounded => true,
    };
    after && before
}

#[test]
fn pages_and_ranges_obey_limits_and_resume_in_the_middle_of_compressed_paths() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let model: BTreeMap<_, _> = (0..513u64)
            .map(|rank| (format!("common-prefix/{rank:04}/tail").into_bytes(), rank))
            .collect();
        let map = store
            .write(OWNER, |tx| {
                tx.with_storage(placement, |tx| {
                    let map = RadixMap::<u64>::new(tx)?;
                    for (key, &value) in model.iter().rev() {
                        map.put(tx, key, value)?;
                    }
                    Ok(map)
                })
            })
            .unwrap();
        store = Store::open(store.into_memory()).unwrap();
        let mut seen = Vec::new();
        let mut after: Option<Vec<u8>> = None;
        loop {
            let page = store
                .read(OWNER, |read| map.page(read, after.as_deref(), 17))
                .unwrap();
            if page.is_empty() {
                break;
            }
            after = Some(page.last().unwrap().0.clone());
            seen.extend(page);
        }
        assert_eq!(seen, entries(&model));
        let bounds: [Bound<&[u8]>; 9] = [
            Unbounded,
            Included(b""),
            Excluded(b"common-prefix/0000/tail"),
            Included(b"common-prefix/0010/tail"),
            Excluded(b"common-prefix/0010/tail"),
            Included(b"common-prefix/01"),
            Excluded(b"common-prefix/0200"),
            Included(b"common-prefix/0512/tail"),
            Included(b"z"),
        ];
        store
            .read(OWNER, |read| {
                for &lower in &bounds {
                    for &upper in &bounds {
                        for limit in [0, 1, 19, usize::MAX] {
                            let expected = model
                                .iter()
                                .filter(|(key, _)| allowed(key, lower, upper))
                                .take(limit)
                                .map(|(key, &value)| (key.clone(), value))
                                .collect::<Vec<_>>();
                            assert_eq!(map.range(read, lower, upper, limit)?, expected);
                        }
                    }
                }
                Ok(())
            })
            .unwrap();
    }
}

fn random_key(seed: u64) -> Vec<u8> {
    let rank = (seed >> 9) % 700;
    match seed % 5 {
        0 => rank.to_be_bytes().to_vec(),
        1 => format!("shared/long/prefix/{rank:03}").into_bytes(),
        2 => vec![(rank / 32) as u8, (rank % 32) as u8],
        3 => vec![0xff; rank as usize % 32],
        _ => vec![0; rank as usize % 32],
    }
}

#[test]
fn deterministic_mixed_mutations_match_an_independent_model() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let map = store
            .write(OWNER, |tx| tx.with_storage(placement, RadixMap::<u64>::new))
            .unwrap();
        let mut model = BTreeMap::new();
        let mut seed = 0x03df_b815_7a67_d2c9u64;
        for turn in 0..2_400u64 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let key = random_key(seed);
            store
                .write(OWNER, |tx| {
                    match seed % 6 {
                        0 => {
                            map.put(tx, &key, turn)?;
                            model.insert(key.clone(), turn);
                        }
                        1 => assert_eq!(
                            map.insert(tx, &key, turn)?,
                            model.insert(key.clone(), turn).is_none()
                        ),
                        2 => assert_eq!(map.swap(tx, &key, turn)?, model.insert(key.clone(), turn)),
                        3 => assert_eq!(map.take(tx, &key)?, model.remove(&key)),
                        4 => assert_eq!(map.remove(tx, &key)?, model.remove(&key).is_some()),
                        _ => assert_eq!(map.get(tx, &key)?, model.get(&key).copied()),
                    }
                    Ok(())
                })
                .unwrap();
            if turn % 113 == 0 {
                store = Store::open(store.into_memory()).unwrap();
                check(&store, map, &model);
            }
        }
        check(&store, map, &model);
    }
}

#[test]
fn variable_values_grow_shrink_and_long_paths_split_at_every_edge() {
    type Bytes = BoundedBytes<8192>;
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let map = store
            .write(OWNER, |tx| {
                tx.with_storage(placement, RadixMap::<Bytes>::new)
            })
            .unwrap();
        let mut keys = Vec::new();
        for length in [0, 1, 7, 8, 15, 16, 63, 64, 255, 256, 511, 1024] {
            keys.push(vec![b'x'; length]);
        }
        for split in [0, 1, 7, 8, 15, 16, 63, 64, 255, 256, 511, 1023] {
            let mut key = vec![b'x'; 1024];
            key[split] = b'y';
            keys.push(key);
        }
        store
            .write(OWNER, |tx| {
                for (index, key) in keys.iter().enumerate().rev() {
                    map.put(tx, key, Bytes::new([index as u8])?)?;
                }
                Ok(())
            })
            .unwrap();
        for length in [8192, 0, 257, 8191, 1] {
            store
                .write(OWNER, |tx| {
                    for (index, key) in keys.iter().enumerate() {
                        map.put(tx, key, Bytes::new(vec![index as u8; length])?)?;
                    }
                    Ok(())
                })
                .unwrap();
            store = Store::open(store.into_memory()).unwrap();
            store
                .read(OWNER, |read| {
                    assert_eq!(map.len(read)?, keys.len() as u64);
                    for (index, key) in keys.iter().enumerate() {
                        assert_eq!(
                            map.get(read, key)?,
                            Some(Bytes::new(vec![index as u8; length])?)
                        );
                    }
                    Ok(())
                })
                .unwrap();
        }
    }
}

#[test]
fn handles_enforce_schema_owner_and_key_bound() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let map = store
            .write(OWNER, |tx| {
                tx.with_storage(placement, RadixMap::<u64, 8>::new)
            })
            .unwrap();
        store
            .write(OWNER, |tx| map.put(tx, b"12345678", 7))
            .unwrap();
        assert_ne!(RadixMap::<u64, 8>::SCHEMA, RadixMap::<u64, 9>::SCHEMA);
        assert_ne!(RadixMap::<u64, 8>::SCHEMA, RadixMap::<u32, 8>::SCHEMA);
        assert_eq!(
            store.read(OwnerId(800), |r| map.get(r, b"12345678")),
            Err(Error::WrongOwner)
        );
        let wrong_value = RadixMap::<u32, 8>::from_id(map.id());
        let wrong_bound = RadixMap::<u64, 9>::from_id(map.id());
        assert_eq!(
            store.read(OWNER, |r| wrong_value.get(r, b"12345678")),
            Err(Error::SchemaMismatch)
        );
        assert_eq!(
            store.read(OWNER, |r| wrong_bound.get(r, b"12345678")),
            Err(Error::SchemaMismatch)
        );
        let encoded = to_bytes(&map).unwrap();
        let restored = RadixMap::<u64, 8>::decode(&encoded).unwrap();
        assert_eq!(restored.id(), map.id());
        let before = store.read(OWNER, |r| r.meta(map.id())).unwrap();
        // Native test-host snapshot models IC trap rollback; production Store
        // does not need a collection-local undo mechanism.
        assert!(support::write(&mut store, OWNER, |tx| map.put(tx, b"123456789", 8)).is_err());
        assert_eq!(store.read(OWNER, |r| map.len(r)), Ok(1));
        assert_eq!(store.read(OWNER, |r| map.get(r, b"12345678")), Ok(Some(7)));
        assert_eq!(store.read(OWNER, |r| r.meta(map.id())).unwrap(), before);
    }
}

#[test]
fn value_reference_multiplicity_is_released_by_replace_take_and_clear() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        store
            .write(OWNER, |tx| {
                tx.with_storage(placement, |tx| {
                    let a = Cell::new(tx, 11u64)?;
                    let b = Cell::new(tx, 22u64)?;
                    let map = RadixMap::<(Cell<u64>, Cell<u64>)>::new(tx)?;
                    map.put(tx, b"first", (a, a))?;
                    map.put(tx, b"second", (a, b))?;
                    assert_eq!(
                        (
                            tx.inbound_refs(a.resource())?,
                            tx.inbound_refs(b.resource())?
                        ),
                        (3, 1)
                    );
                    map.put(tx, b"first", (a, a))?;
                    assert_eq!(tx.inbound_refs(a.resource())?, 3);
                    let old = map.swap(tx, b"first", (b, b))?.unwrap();
                    assert_eq!(
                        (old.0.resource(), old.1.resource()),
                        (a.resource(), a.resource())
                    );
                    assert_eq!(
                        (
                            tx.inbound_refs(a.resource())?,
                            tx.inbound_refs(b.resource())?
                        ),
                        (1, 3)
                    );
                    let old = map.take(tx, b"second")?.unwrap();
                    assert_eq!(
                        (old.0.resource(), old.1.resource()),
                        (a.resource(), b.resource())
                    );
                    assert_eq!(
                        (
                            tx.inbound_refs(a.resource())?,
                            tx.inbound_refs(b.resource())?
                        ),
                        (0, 2)
                    );
                    assert_eq!(map.clear(tx, 0)?, 0);
                    assert_eq!(tx.inbound_refs(b.resource())?, 2);
                    assert_eq!(map.clear(tx, 1)?, 1);
                    assert_eq!(
                        (
                            tx.inbound_refs(a.resource())?,
                            tx.inbound_refs(b.resource())?
                        ),
                        (0, 0)
                    );
                    Ok(())
                })
            })
            .unwrap();
    }
}

#[test]
fn bounded_clear_survives_reopen_and_dispose_reclaims_every_private_block() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let map = store
            .write(OWNER, |tx| tx.with_storage(placement, RadixMap::<u64>::new))
            .unwrap();
        // Store's descriptor and owner directories are reusable global metadata;
        // the collection is responsible for releasing its own private blocks.
        let before = store.stats().unwrap();
        store
            .write(OWNER, |tx| {
                for rank in 0..513u64 {
                    map.put(tx, &rank.to_be_bytes(), rank)?;
                }
                Ok(())
            })
            .unwrap();
        assert_eq!(store.write(OWNER, |tx| map.clear(tx, 0)).unwrap(), 0);
        let mut remaining = 513usize;
        while remaining != 0 {
            let limit = [1, 3, 17, 64][remaining % 4];
            assert_eq!(
                store.write(OWNER, |tx| map.clear(tx, limit)).unwrap(),
                limit.min(remaining)
            );
            remaining -= limit.min(remaining);
            store = Store::open(store.into_memory()).unwrap();
            assert_eq!(store.read(OWNER, |r| map.len(r)).unwrap(), remaining as u64);
            let retained = store
                .read(OWNER, |r| map.page(r, None, usize::MAX))
                .unwrap();
            assert_eq!(retained.len(), remaining);
            assert!(retained.windows(2).all(|pair| pair[0].0 < pair[1].0));
            for (key, value) in retained {
                assert_eq!(key, value.to_be_bytes());
            }
        }
        assert_eq!(store.write(OWNER, |tx| map.clear(tx, 5)).unwrap(), 0);
        store
            .write(OWNER, |tx| {
                for rank in 0..257u64 {
                    map.put(tx, &rank.to_be_bytes(), rank)?;
                }
                map.dispose(tx)
            })
            .unwrap();
        let mut drained = false;
        for _ in 0..10_000 {
            let work = store.write(OWNER, |tx| tx.reclaim_step(7)).unwrap();
            assert!(work <= 7);
            if work == 0 {
                drained = true;
                break;
            }
        }
        assert!(drained, "bounded reclamation did not finish");
        assert!(store.read(OWNER, |r| map.len(r)).is_err());
        let after = store.stats().unwrap();
        assert_eq!(after.allocated_blocks, before.allocated_blocks);
        assert_eq!(after.allocated_bytes, before.allocated_bytes);
    }
}

#[test]
fn cursor_resumes_after_reopen_and_fuses_after_mutation_or_identity_failure() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let map = store
            .write(OWNER, |tx| {
                tx.with_storage(placement, |tx| {
                    let map = RadixMap::<u64>::new(tx)?;
                    for rank in 0..257u64 {
                        map.put(tx, &rank.to_be_bytes(), rank)?;
                    }
                    Ok(map)
                })
            })
            .unwrap();
        let mut cursor = store
            .read(OWNER, |r| {
                map.cursor(
                    r,
                    Included(&11u64.to_be_bytes()),
                    Excluded(&101u64.to_be_bytes()),
                )
            })
            .unwrap();
        for rank in 11..101u64 {
            if rank % 17 == 0 {
                store = Store::open(store.into_memory()).unwrap();
            }
            if rank % 2 == 0 {
                assert_eq!(
                    store.read(OWNER, |r| cursor.next_key(r)),
                    Ok(Some(rank.to_be_bytes().to_vec()))
                );
            } else {
                assert_eq!(
                    store.read(OWNER, |r| cursor.next(r)),
                    Ok(Some((rank.to_be_bytes().to_vec(), rank)))
                );
            }
        }
        assert_eq!(store.read(OWNER, |r| cursor.next(r)), Ok(None));
        assert_eq!(store.read(OWNER, |r| cursor.next_key(r)), Ok(None));

        // Both value-only replacement and topology changes invalidate private
        // traversal state, even when an already-seen key changed.
        for mutation in 0..4 {
            let mut cursor = store
                .read(OWNER, |r| map.cursor(r, Unbounded, Unbounded))
                .unwrap();
            assert!(store.read(OWNER, |r| cursor.next(r)).unwrap().is_some());
            store
                .write(OWNER, |tx| {
                    match mutation {
                        0 => map.put(tx, &0u64.to_be_bytes(), 999)?,
                        1 => map.put(tx, b"new topology", 999)?,
                        2 => {
                            assert!(map.remove(tx, &3u64.to_be_bytes())?);
                        }
                        _ => {
                            assert_eq!(map.clear(tx, 1)?, 1);
                        }
                    }
                    Ok(())
                })
                .unwrap();
            assert_eq!(
                store.read(OWNER, |r| cursor.next(r)),
                Err(Error::StaleCursor)
            );
            assert_eq!(store.read(OWNER, |r| cursor.next_key(r)), Ok(None));
        }

        let other = self::store();
        let mut cursor = store
            .read(OWNER, |r| map.cursor(r, Unbounded, Unbounded))
            .unwrap();
        assert_eq!(
            other.read(OWNER, |r| cursor.next(r)),
            Err(Error::WrongStore)
        );
        assert_eq!(store.read(OWNER, |r| cursor.next(r)), Ok(None));

        let mut cursor = store
            .read(OWNER, |r| map.cursor(r, Unbounded, Unbounded))
            .unwrap();
        assert_eq!(
            store.read(OwnerId(800), |r| cursor.next_key(r)),
            Err(Error::WrongOwner)
        );
        assert_eq!(store.read(OWNER, |r| cursor.next(r)), Ok(None));

        let mut cursor = store
            .read(OWNER, |r| map.cursor(r, Unbounded, Unbounded))
            .unwrap();
        store.write(OWNER, |tx| map.dispose(tx)).unwrap();
        assert!(store.read(OWNER, |r| cursor.next(r)).is_err());
        assert_eq!(store.read(OWNER, |r| cursor.next_key(r)), Ok(None));
    }
}

#[test]
fn prefix_cursor_handles_ff_successor_and_empty_prefix() {
    let mut store = store();
    let model: BTreeMap<_, _> = [
        (vec![], 0u64),
        (vec![254, 255], 1),
        (vec![255], 2),
        (vec![255, 0], 3),
        (vec![255, 255], 4),
        (vec![255, 255, 0], 5),
    ]
    .into_iter()
    .collect();
    let map = store
        .write(OWNER, |tx| {
            let map = RadixMap::<u64>::new(tx)?;
            for (key, &value) in &model {
                map.put(tx, key, value)?;
            }
            Ok(map)
        })
        .unwrap();
    for prefix in [
        b"".as_slice(),
        &[254, 255],
        &[255],
        &[255, 255],
        &[255, 255, 255],
    ] {
        let mut cursor = store.read(OWNER, |r| map.prefix_cursor(r, prefix)).unwrap();
        let mut found = Vec::new();
        while let Some(value) = store.read(OWNER, |r| cursor.next(r)).unwrap() {
            found.push(value);
        }
        let expected: Vec<_> = model
            .iter()
            .filter(|(key, _)| key.starts_with(prefix))
            .map(|(key, &value)| (key.clone(), value))
            .collect();
        assert_eq!(found, expected);
    }
}

#[test]
fn zero_and_maximum_key_bounds_are_real_supported_contracts() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let (empty, long) = store
            .write(OWNER, |tx| {
                tx.with_storage(placement, |tx| {
                    Ok((
                        RadixMap::<u64, 0>::new(tx)?,
                        RadixMap::<u64, 4096>::new(tx)?,
                    ))
                })
            })
            .unwrap();
        store.write(OWNER, |tx| empty.put(tx, b"", 31)).unwrap();
        assert_eq!(store.read(OWNER, |r| empty.get(r, b"")), Ok(Some(31)));
        assert_eq!(
            store.read(OWNER, |r| empty
                .longest_prefix(r, b"arbitrarily longer query")),
            Ok(Some((vec![], 31)))
        );
        assert!(support::write(&mut store, OWNER, |tx| empty.put(tx, b"x", 32)).is_err());
        let key = vec![0; 4096];
        let mut sibling = key.clone();
        sibling[4095] = 255;
        store
            .write(OWNER, |tx| {
                long.put(tx, &key, 4096)?;
                long.put(tx, &sibling, 5000)?;
                long.put(tx, &key[..4095], 4095)
            })
            .unwrap();
        store = Store::open(store.into_memory()).unwrap();
        store
            .read(OWNER, |r| {
                assert_eq!(long.get(r, &key)?, Some(4096));
                assert_eq!(long.get(r, &sibling)?, Some(5000));
                assert_eq!(long.get(r, &key[..4095])?, Some(4095));
                let mut query = key.clone();
                query.push(17);
                assert_eq!(long.longest_prefix(r, &query)?, Some((key.clone(), 4096)));
                assert_eq!(long.get(r, &query)?, None);
                assert!(!long.contains_key(r, &query)?);
                assert!(long.prefix(r, &query, None, 10)?.is_empty());
                assert_eq!(
                    long.range(r, Included(key.as_slice()), Excluded(query.as_slice()), 10)?,
                    vec![(key.clone(), 4096)]
                );
                assert_eq!(
                    long.page(r, None, usize::MAX)?,
                    vec![
                        (key[..4095].to_vec(), 4095),
                        (key.clone(), 4096),
                        (sibling.clone(), 5000)
                    ]
                );
                Ok(())
            })
            .unwrap();
        store
            .write(OWNER, |tx| {
                let overlong = vec![0; 4097];
                assert!(!long.remove(tx, &overlong)?);
                assert_eq!(long.take(tx, &overlong)?, None);
                Ok(())
            })
            .unwrap();
        assert!(support::write(&mut store, OWNER, |tx| long.put(tx, &vec![0; 4097], 1)).is_err());
        assert_eq!(store.read(OWNER, |r| long.len(r)), Ok(3));
    }
}

#[test]
fn maximum_depth_prefix_ladder_does_not_use_the_native_call_stack() {
    const DEPTH: usize = 4096;
    let mut store = store();
    let key = vec![0x7f; DEPTH];
    let map = store
        .write(OWNER, |tx| {
            let map = RadixMap::<u64, DEPTH>::new(tx)?;
            // Insert shorter prefixes from the root end. The final trie has the
            // same maximum depth without quadratic private-node setup visits.
            for length in (0..=DEPTH).rev() {
                map.put(tx, &key[..length], length as u64)?;
            }
            Ok(map)
        })
        .unwrap();
    store = Store::open(store.into_memory()).unwrap();
    assert_eq!(store.read(OWNER, |r| map.len(r)), Ok((DEPTH + 1) as u64));
    assert_eq!(
        store.read(OWNER, |r| map.get(r, &key)),
        Ok(Some(DEPTH as u64))
    );
    let mut cursor = store
        .read(OWNER, |r| map.cursor(r, Unbounded, Unbounded))
        .unwrap();
    for length in 0..=DEPTH {
        assert_eq!(
            store.read(OWNER, |r| cursor.next_key(r)),
            Ok(Some(key[..length].to_vec()))
        );
    }
    assert_eq!(store.read(OWNER, |r| cursor.next(r)), Ok(None));
    // Collapse an internal value and the deepest leaf, then follow the rebuilt path.
    assert_eq!(
        store
            .write(OWNER, |tx| map.take(tx, &key[..DEPTH / 2]))
            .unwrap(),
        Some((DEPTH / 2) as u64)
    );
    assert_eq!(
        store.write(OWNER, |tx| map.take(tx, &key)).unwrap(),
        Some(DEPTH as u64)
    );
    store = Store::open(store.into_memory()).unwrap();
    assert_eq!(
        store.read(OWNER, |r| map.longest_prefix(r, &key)),
        Ok(Some((key[..DEPTH - 1].to_vec(), (DEPTH - 1) as u64)))
    );
    assert_eq!(
        store.read(OWNER, |r| map.get(r, &key[..DEPTH / 2])),
        Ok(None)
    );
}
