//! Payload slot order is independent of key order, including after reuse.
use cdk_rsx_collections::Map;
use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_store::{Codec, Error, HybridMemory, OwnerId, Storage, Store, StoreWrite, VecMemory};
use std::{
    collections::BTreeMap,
    fmt::Debug,
    ops::Bound::{Excluded, Included, Unbounded},
};

const OWNER: OwnerId = OwnerId(746);
const COUNT: u32 = 2_048;
type Backing = HybridMemory<VecMemory, VecMemory>;
type Value = [u8; 13];

fn value(key: u32, revision: u8) -> Value {
    std::array::from_fn(|byte| key.to_le_bytes()[byte % 4].wrapping_add(byte as u8) ^ revision)
}

fn shuffled() -> Vec<u32> {
    let mut keys: Vec<_> = (0..COUNT).collect();
    let mut random = 0xa076_1d64_78bd_642fu64;
    for index in (1..keys.len()).rev() {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        keys.swap(index, random as usize % (index + 1));
    }
    keys
}

fn check<K: Codec + Ord + Clone + Debug>(
    store: &Store<Backing>,
    map: Map<K, Value>,
    expected: &BTreeMap<K, Value>,
    lower: &K,
    upper: &K,
) {
    store
        .read(OWNER, |read| {
            assert_eq!(map.len(read)?, expected.len() as u64);
            let mut forward = map.cursor(read, Unbounded)?;
            for (key, value) in expected {
                assert_eq!(forward.next(read)?, Some((key.clone(), *value)));
                assert_eq!(map.get(read, key)?, Some(*value));
            }
            assert_eq!(forward.next(read)?, None);
            let mut reverse = map.reverse_cursor(read, Unbounded)?;
            for (key, value) in expected.iter().rev() {
                assert_eq!(reverse.next(read)?, Some((key.clone(), *value)));
            }
            assert_eq!(reverse.next(read)?, None);
            let bounded = expected.range((Included(lower), Excluded(upper)));
            assert_eq!(
                map.range(read, Included(lower), Excluded(upper), 37)?,
                bounded
                    .clone()
                    .take(37)
                    .map(|(k, v)| (k.clone(), *v))
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                map.reverse_range(read, Included(lower), Excluded(upper), 29)?,
                bounded
                    .rev()
                    .take(29)
                    .map(|(k, v)| (k.clone(), *v))
                    .collect::<Vec<_>>()
            );
            Ok(())
        })
        .unwrap();
}

fn exercise<K: Codec + Ord + Clone + Debug>(key: impl Fn(u32) -> K) {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store =
            Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap();
        let map = store
            .write(OWNER, |tx| tx.with_storage(placement, Map::<K, Value>::new))
            .unwrap();
        let mut expected = BTreeMap::new();
        let order = shuffled();
        store
            .write(OWNER, |tx| {
                for &rank in &order {
                    let value = value(rank, 0);
                    map.put(tx, key(rank), value)?;
                    expected.insert(key(rank), value);
                }
                Ok(())
            })
            .unwrap();
        store = Store::open(store.into_memory()).unwrap();
        check(&store, map, &expected, &key(317), &key(1_013));

        let mut cursor = store
            .read(OWNER, |read| map.cursor(read, Unbounded))
            .unwrap();
        let mut reverse = store
            .read(OWNER, |read| map.reverse_cursor(read, Unbounded))
            .unwrap();
        store
            .write(OWNER, |tx| {
                for rank in (0..COUNT).step_by(7) {
                    let updated = value(rank, 91);
                    assert_eq!(
                        map.swap(tx, key(rank), updated)?,
                        expected.insert(key(rank), updated)
                    );
                }
                Ok(())
            })
            .unwrap();
        assert_eq!(
            store.read(OWNER, |read| cursor.next(read)),
            Err(Error::StaleCursor)
        );
        assert_eq!(
            store.read(OWNER, |read| reverse.next(read)),
            Err(Error::StaleCursor)
        );
        store = Store::open(store.into_memory()).unwrap();
        check(&store, map, &expected, &key(317), &key(1_013));

        store
            .write(OWNER, |tx| {
                for &rank in order.iter().filter(|rank| **rank % 4 != 0) {
                    assert_eq!(map.take(tx, &key(rank))?, expected.remove(&key(rank)));
                }
                Ok(())
            })
            .unwrap();
        store = Store::open(store.into_memory()).unwrap();
        check(&store, map, &expected, &key(317), &key(1_013));
        store
            .write(OWNER, |tx| {
                for &rank in order.iter().rev().filter(|rank| **rank % 2 != 0) {
                    let updated = value(rank, 173);
                    assert!(map.insert(tx, key(rank), updated)?);
                    expected.insert(key(rank), updated);
                }
                Ok(())
            })
            .unwrap();
        store = Store::open(store.into_memory()).unwrap();
        check(&store, map, &expected, &key(317), &key(1_013));

        store
            .write(OWNER, |tx| {
                assert_eq!(map.clear(tx, 97)?, 97);
                for _ in 0..97 {
                    expected.pop_first();
                }
                Ok(())
            })
            .unwrap();
        check(&store, map, &expected, &key(317), &key(1_013));
        store
            .write(OWNER, |tx| {
                assert_eq!(map.clear(tx, usize::MAX)?, expected.len());
                expected.clear();
                assert!(map.is_empty(tx)?);
                for &rank in order.iter().take(40) {
                    map.put(tx, key(rank), value(rank, 255))?;
                    expected.insert(key(rank), value(rank, 255));
                }
                Ok(())
            })
            .unwrap();
        store = Store::open(store.into_memory()).unwrap();
        check(&store, map, &expected, &key(317), &key(1_013));
    }
}

#[test]
fn odd_width_slots_survive_shuffled_insert_rebalance_and_reuse() {
    exercise(|rank| rank);
}

#[test]
fn variable_keys_preserve_independent_fixed_value_slots() {
    exercise(|rank| {
        BoundedString::<32>::new(format!("{rank:04}:{}", "x".repeat(rank as usize % 11))).unwrap()
    });
}

#[test]
fn split_scalar_leaf_reserves_payload_space_until_its_next_split() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store =
            Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap();
        let map = store
            .write(OWNER, |tx| {
                tx.with_storage(placement, |tx| {
                    Map::from_iter(tx, (0..33u64).map(|key| (key, key * 11)))
                })
            })
            .unwrap();
        store = Store::open(store.into_memory()).unwrap();
        let before = store.stats().unwrap();
        // The split left 16 and 17 entries. These inserts fill the right leaf.
        for key in 33..48 {
            store.write(OWNER, |tx| map.put(tx, key, key * 11)).unwrap();
            let after = store.stats().unwrap();
            assert_eq!(
                (after.allocated_bytes, after.allocated_blocks),
                (before.allocated_bytes, before.allocated_blocks),
                "unexpected payload growth for key {key} in {placement:?}"
            );
        }
        store = Store::open(store.into_memory()).unwrap();
        store
            .read(OWNER, |read| {
                assert_eq!(map.len(read)?, 48);
                assert_eq!(
                    map.range(read, Unbounded, Unbounded, usize::MAX)?,
                    (0..48).map(|key| (key, key * 11)).collect::<Vec<_>>()
                );
                Ok(())
            })
            .unwrap();
    }
}
