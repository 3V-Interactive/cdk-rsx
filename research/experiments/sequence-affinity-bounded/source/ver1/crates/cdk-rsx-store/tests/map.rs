//! Public-API tests against independent standard-library models.
mod support;
use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_store::collections::map::{Map, Set};
use cdk_rsx_store::{Error, OwnerId, Store, VecMemory};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound::{Excluded, Included, Unbounded};

const OWNER: OwnerId = OwnerId(71);
type Text = BoundedString<1024>;
type KeyText = BoundedString<256>;
fn text(value: impl Into<String>) -> Text {
    Text::new(value.into()).unwrap()
}
fn key_text(value: impl Into<String>) -> KeyText {
    KeyText::new(value.into()).unwrap()
}

fn all<K, V>(store: &Store<VecMemory>, map: Map<K, V>) -> Vec<(K, V)>
where
    K: cdk_rsx_store::Codec + Ord,
    V: cdk_rsx_store::Codec,
{
    store
        .read(OWNER, |read| {
            map.range(read, Unbounded, Unbounded, usize::MAX)
        })
        .unwrap()
}

#[test]
fn insert_replace_remove_and_take_have_distinct_value_semantics() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let map = store.write(OWNER, |tx| Map::<u64, Text>::new(tx)).unwrap();
    assert!(store.read(OWNER, |r| map.is_empty(r)).unwrap());
    store
        .write(OWNER, |tx| map.put(tx, 8, text("first")))
        .unwrap();
    store
        .write(OWNER, |tx| map.put(tx, 8, text("replacement")))
        .unwrap();
    assert_eq!(store.read(OWNER, |r| map.len(r)).unwrap(), 1);
    assert_eq!(
        store.read(OWNER, |r| map.get(r, &8)).unwrap(),
        Some(text("replacement"))
    );
    assert_eq!(
        store
            .write(OWNER, |tx| map.swap(tx, 8, text("third")))
            .unwrap(),
        Some(text("replacement"))
    );
    assert_eq!(
        store
            .write(OWNER, |tx| map.swap(tx, 9, text("new")))
            .unwrap(),
        None
    );
    assert_eq!(
        store.write(OWNER, |tx| map.take(tx, &8)).unwrap(),
        Some(text("third"))
    );
    assert_eq!(store.write(OWNER, |tx| map.take(tx, &8)).unwrap(), None);
    assert!(store.write(OWNER, |tx| map.remove(tx, &9)).unwrap());
    assert!(!store.write(OWNER, |tx| map.remove(tx, &9)).unwrap());
    assert!(store.read(OWNER, |r| map.is_empty(r)).unwrap());
}

#[test]
fn random_edits_match_btree_map_across_reopen() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let map = store.write(OWNER, |tx| Map::<u64, Text>::new(tx)).unwrap();
    let mut expected = BTreeMap::<u64, Text>::new();
    let mut random = 0x6a09_e667_f3bc_c909u64;
    for step in 0..3_000u64 {
        // Fixed-seed xorshift: deterministic and independent of collection code.
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        let key = (random >> 8) % 257;
        let value = text(format!("entry:{key}:revision:{step}"));
        match random % 5 {
            0 => {
                assert_eq!(
                    store.write(OWNER, |tx| map.take(tx, &key)).unwrap(),
                    expected.remove(&key)
                );
            }
            1 => {
                assert_eq!(
                    store.write(OWNER, |tx| map.remove(tx, &key)).unwrap(),
                    expected.remove(&key).is_some()
                );
            }
            2 => {
                assert_eq!(
                    store
                        .write(OWNER, |tx| map.swap(tx, key, value.clone()))
                        .unwrap(),
                    expected.insert(key, value)
                );
            }
            _ => {
                store
                    .write(OWNER, |tx| map.put(tx, key, value.clone()))
                    .unwrap();
                expected.insert(key, value);
            }
        }
        if step % 137 == 0 {
            assert_eq!(
                all(&store, map),
                expected
                    .iter()
                    .map(|(&k, v)| (k, v.clone()))
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                store.read(OWNER, |r| map.len(r)).unwrap(),
                expected.len() as u64
            );
            assert_eq!(
                store.read(OWNER, |r| map.first(r)).unwrap(),
                expected.first_key_value().map(|(&k, v)| (k, v.clone()))
            );
            assert_eq!(
                store.read(OWNER, |r| map.last(r)).unwrap(),
                expected.last_key_value().map(|(&k, v)| (k, v.clone()))
            );
            store = Store::open(store.into_memory()).unwrap();
        }
    }
    assert_eq!(all(&store, map), expected.into_iter().collect::<Vec<_>>());
}

#[test]
fn variable_length_entries_survive_splits_and_interleaved_deletion() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let map = store
        .write(OWNER, |tx| Map::<KeyText, Text>::new(tx))
        .unwrap();
    let mut expected = BTreeMap::new();
    // Alternate key/value sizes and descending insertion to exercise boundaries
    // without depending on a particular fanout or physical node size.
    for id in (0..400u64).rev() {
        let key = key_text(format!("{id:05}:{}", "k".repeat((id as usize * 17) % 200)));
        let value = text("v".repeat((id as usize * 31) % 600));
        store
            .write(OWNER, |tx| map.put(tx, key.clone(), value.clone()))
            .unwrap();
        expected.insert(key, value);
    }
    let keys: Vec<_> = expected.keys().cloned().collect();
    for parity in [0, 1] {
        for key in keys.iter().skip(parity).step_by(2) {
            assert_eq!(
                store.write(OWNER, |tx| map.take(tx, key)).unwrap(),
                expected.remove(key)
            );
        }
        store = Store::open(store.into_memory()).unwrap();
        assert_eq!(
            all(&store, map),
            expected
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<Vec<_>>()
        );
    }
    assert!(store.read(OWNER, |r| map.is_empty(r)).unwrap());
    store
        .write(OWNER, |tx| map.put(tx, key_text("reused"), text("alive")))
        .unwrap();
    assert_eq!(all(&store, map), vec![(key_text("reused"), text("alive"))]);
}

#[test]
fn ranges_obey_inclusive_exclusive_and_item_limits() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let map = store.write(OWNER, |tx| Map::<u64, u64>::new(tx)).unwrap();
    store
        .write(OWNER, |tx| {
            for key in 0..100 {
                map.put(tx, key, key * 10)?;
            }
            Ok(())
        })
        .unwrap();
    let range = |lo, hi, limit| store.read(OWNER, |r| map.range(r, lo, hi, limit)).unwrap();
    assert_eq!(
        range(Included(&20), Excluded(&25), 99),
        (20..25).map(|k| (k, k * 10)).collect::<Vec<_>>()
    );
    assert_eq!(
        range(Excluded(&20), Included(&25), 2),
        vec![(21, 210), (22, 220)]
    );
    assert_eq!(range(Included(&20), Included(&20), 5), vec![(20, 200)]);
    assert!(range(Excluded(&20), Included(&20), 5).is_empty());
    assert!(range(Unbounded, Unbounded, 0).is_empty());
    assert_eq!(range(Included(&99), Unbounded, 5), vec![(99, 990)]);
    assert!(range(Excluded(&99), Unbounded, 5).is_empty());
}

#[test]
fn cursor_is_ordered_and_rejects_mutation_instead_of_silently_skipping() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let map = store.write(OWNER, |tx| Map::<u64, u64>::new(tx)).unwrap();
    store
        .write(OWNER, |tx| {
            for key in 0..100 {
                map.put(tx, key, key * 2)?;
            }
            Ok(())
        })
        .unwrap();
    let mut cursor = store.read(OWNER, |r| map.cursor(r, Excluded(&95))).unwrap();
    for key in 96..100 {
        assert_eq!(
            store.read(OWNER, |r| cursor.next(r)).unwrap(),
            Some((key, key * 2))
        );
    }
    assert_eq!(store.read(OWNER, |r| cursor.next(r)).unwrap(), None);
    let mut cursor = store.read(OWNER, |r| map.cursor(r, Unbounded)).unwrap();
    assert_eq!(store.read(OWNER, |r| cursor.next(r)).unwrap(), Some((0, 0)));
    store.write(OWNER, |tx| map.put(tx, 10, 999)).unwrap();
    assert_eq!(
        store.read(OWNER, |r| cursor.next(r)),
        Err(Error::StaleCursor)
    );
}

#[test]
fn nested_maps_preserve_independent_identity_after_reopen() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (outer, shared) = store
        .write(OWNER, |tx| {
            let outer = Map::<u64, Map<u64, Text>>::new(tx)?;
            let shared = Map::<u64, Text>::new(tx)?;
            shared.put(tx, 11, text("original"))?;
            outer.put(tx, 1, shared)?;
            outer.put(tx, 2, shared)?;
            Ok((outer, shared))
        })
        .unwrap();
    let alias = store.read(OWNER, |r| outer.get(r, &1)).unwrap().unwrap();
    assert_eq!(alias.id(), shared.id());
    store
        .write(OWNER, |tx| alias.put(tx, 11, text("changed through alias")))
        .unwrap();
    let store = Store::open(store.into_memory()).unwrap();
    let alias = store.read(OWNER, |r| outer.get(r, &2)).unwrap().unwrap();
    assert_eq!(alias.id(), shared.id());
    assert_eq!(
        store.read(OWNER, |r| alias.get(r, &11)).unwrap(),
        Some(text("changed through alias"))
    );
    assert_eq!(store.read(OWNER, |r| outer.len(r)).unwrap(), 2);
}

#[test]
fn failed_batch_does_not_publish_partial_map_changes() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let map = store.write(OWNER, |tx| Map::<u64, Text>::new(tx)).unwrap();
    store
        .write(OWNER, |tx| map.put(tx, 1, text("before")))
        .unwrap();
    let result: cdk_rsx_store::Result<()> = support::write(&mut store, OWNER, |tx| {
        map.put(tx, 1, text("after"))?;
        for key in 2..80 {
            map.put(tx, key, text("temporary"))?;
        }
        Err(Error::InvalidInput("abort batch"))
    });
    assert_eq!(result, Err(Error::InvalidInput("abort batch")));
    let store = Store::open(store.into_memory()).unwrap();
    assert_eq!(all(&store, map), vec![(1, text("before"))]);
}

#[test]
fn independent_maps_can_share_one_store_without_key_collisions() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let maps = store
        .write(OWNER, |tx| {
            let mut maps = Vec::new();
            for id in 0..128u64 {
                let map = Map::<u64, u64>::new(tx)?;
                map.put(tx, 7, id)?;
                maps.push(map);
            }
            Ok(maps)
        })
        .unwrap();
    let store = Store::open(store.into_memory()).unwrap();
    for (id, map) in maps.into_iter().enumerate() {
        assert_eq!(
            store.read(OWNER, |r| map.get(r, &7)).unwrap(),
            Some(id as u64)
        );
        assert_eq!(store.read(OWNER, |r| map.len(r)).unwrap(), 1);
    }
}

#[test]
fn set_matches_btree_set() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let set = store.write(OWNER, |tx| Set::<u64>::new(tx)).unwrap();
    let mut expected = BTreeSet::new();
    for key in (0..100u64).chain(50..150) {
        store.write(OWNER, |tx| set.insert(tx, key)).unwrap();
        expected.insert(key);
    }
    for key in (0..150u64).step_by(3) {
        assert_eq!(
            store.write(OWNER, |tx| set.remove(tx, &key)).unwrap(),
            expected.remove(&key)
        );
    }
    assert_eq!(
        store.read(OWNER, |r| set.len(r)).unwrap(),
        expected.len() as u64
    );
    assert_eq!(
        store
            .read(OWNER, |r| set.range(r, Unbounded, Unbounded, usize::MAX))
            .unwrap(),
        expected.iter().copied().collect::<Vec<_>>()
    );
    for key in 0..160u64 {
        assert_eq!(
            store.read(OWNER, |r| set.contains(r, &key)).unwrap(),
            expected.contains(&key)
        );
    }
}

#[derive(Debug)]
struct DecodeUnavailable(u64);
impl cdk_rsx_store::Codec for DecodeUnavailable {
    const SCHEMA: u64 = 0xf929_02fb_c02d_4e71;
    const MAX_SIZE: usize = 8;
    fn encode(&self, out: &mut Vec<u8>) -> cdk_rsx_store::Result<()> {
        out.extend_from_slice(&self.0.to_le_bytes());
        Ok(())
    }
    fn decode(_: &[u8]) -> cdk_rsx_store::Result<Self> {
        Err(Error::Codec(
            "application decoder intentionally unavailable",
        ))
    }
}

#[test]
fn discard_operations_do_not_decode_application_values() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let map = store
        .write(OWNER, |tx| Map::<u64, DecodeUnavailable>::new(tx))
        .unwrap();
    store
        .write(OWNER, |tx| {
            for key in 0..50 {
                map.put(tx, key, DecodeUnavailable(key))?;
            }
            Ok(())
        })
        .unwrap();
    assert!(store.read(OWNER, |r| map.contains_key(r, &12)).unwrap());
    assert!(store.read(OWNER, |r| map.get(r, &12)).is_err());
    store
        .write(OWNER, |tx| map.put(tx, 12, DecodeUnavailable(900)))
        .unwrap();
    assert!(store.write(OWNER, |tx| map.remove(tx, &12)).unwrap());
    assert!(!store.read(OWNER, |r| map.contains_key(r, &12)).unwrap());
    assert_eq!(store.read(OWNER, |r| map.len(r)).unwrap(), 49);
}

#[test]
fn handles_check_owner_and_schema_at_access() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let map = store.write(OWNER, |tx| Map::<u64, u64>::new(tx)).unwrap();
    store.write(OWNER, |tx| map.put(tx, 1, 2)).unwrap();
    assert_eq!(
        store.read(OwnerId(99), |r| map.get(r, &1)),
        Err(Error::WrongOwner)
    );
    let wrong_schema = Map::<u64, u32>::from_id(map.id());
    assert_eq!(
        store.read(OWNER, |r| wrong_schema.get(r, &1)),
        Err(Error::SchemaMismatch)
    );
}

#[test]
fn nested_reference_multiplicity_survives_replacements_and_deletions() {
    use cdk_rsx_store::StoreWrite;
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (parent, child) = store
        .write(OWNER, |tx| {
            let parent = Map::<u64, Map<u64, u64>>::new(tx)?;
            let child = Map::<u64, u64>::new(tx)?;
            parent.put(tx, 1, child)?;
            parent.put(tx, 2, child)?;
            Ok((parent, child))
        })
        .unwrap();
    assert_eq!(
        support::write(&mut store, OWNER, |tx| tx.retire(child.id())),
        Err(Error::Busy)
    );
    // Replacing one occurrence by itself must neither leak nor release its pin.
    store.write(OWNER, |tx| parent.put(tx, 1, child)).unwrap();
    store.write(OWNER, |tx| parent.remove(tx, &1)).unwrap();
    assert_eq!(
        support::write(&mut store, OWNER, |tx| tx.retire(child.id())),
        Err(Error::Busy)
    );
    store = Store::open(store.into_memory()).unwrap();
    store.write(OWNER, |tx| parent.remove(tx, &2)).unwrap();
    // Removing the final alias releases its pin but does not retire the target.
    assert!(store.read(OWNER, |r| child.is_empty(r)).unwrap());
    store.write(OWNER, |tx| tx.retire(child.id())).unwrap();
    assert_eq!(
        store.read(OWNER, |r| child.is_empty(r)),
        Err(Error::Retired)
    );
}

#[test]
fn maximum_profiles_support_deep_splits_first_deletion_and_reinsertion() {
    type WideKey = BoundedString<512>;
    type WideValue = BoundedString<4096>;
    let key = |id: u64| WideKey::new(format!("{id:05}:{}", "k".repeat(506))).unwrap();
    let value = |id: u64| WideValue::new(format!("{id:05}:{}", "v".repeat(4090))).unwrap();
    let mut store = Store::format(VecMemory::new()).unwrap();
    let map = store
        .write(OWNER, |tx| Map::<WideKey, WideValue>::new(tx))
        .unwrap();
    for id in (0..180).rev() {
        store
            .write(OWNER, |tx| map.put(tx, key(id), value(id)))
            .unwrap();
    }
    assert_eq!(store.read(OWNER, |r| map.len(r)).unwrap(), 180);
    for id in 0..180 {
        assert_eq!(
            store.read(OWNER, |r| map.first(r)).unwrap(),
            Some((key(id), value(id)))
        );
        assert_eq!(
            store.write(OWNER, |tx| map.take(tx, &key(id))).unwrap(),
            Some(value(id))
        );
        if id < 179 {
            let remaining_middle = id + 1 + (179 - id) / 2;
            assert_eq!(
                store
                    .read(OWNER, |r| map.get(r, &key(remaining_middle)))
                    .unwrap(),
                Some(value(remaining_middle))
            );
        }
        if id % 37 == 0 {
            store = Store::open(store.into_memory()).unwrap();
        }
    }
    assert!(store.read(OWNER, |r| map.is_empty(r)).unwrap());
    for id in 1000..1040 {
        store
            .write(OWNER, |tx| map.put(tx, key(id), value(id)))
            .unwrap();
    }
    assert_eq!(
        all(&store, map),
        (1000..1040)
            .map(|id| (key(id), value(id)))
            .collect::<Vec<_>>()
    );
}

#[test]
fn leaf_borrow_preserves_the_only_nonempty_value_in_the_source_slab() {
    use cdk_rsx_store::codec::BoundedBytes;
    type Bytes = BoundedBytes<16>;
    let mut store = Store::format(VecMemory::new()).unwrap();
    let map = store.write(OWNER, |tx| Map::<u64, Bytes>::new(tx)).unwrap();
    // The first split creates a 16-entry left leaf and a 17-entry right leaf.
    for key in (0..=64).step_by(2) {
        store
            .write(OWNER, |tx| map.put(tx, key, Bytes::new(Vec::new())?))
            .unwrap();
    }
    let payload = Bytes::new(vec![41, 42, 43]).unwrap();
    store
        .write(OWNER, |tx| map.put(tx, 31, payload.clone()))
        .unwrap();
    // Right underflow borrows key 31; the left sibling then has no payload bytes.
    store.write(OWNER, |tx| map.remove(tx, &64)).unwrap();
    store.write(OWNER, |tx| map.remove(tx, &62)).unwrap();
    let store = Store::open(store.into_memory()).unwrap();
    assert_eq!(
        store.read(OWNER, |read| map.get(read, &31)).unwrap(),
        Some(payload)
    );
    assert_eq!(store.read(OWNER, |read| map.len(read)).unwrap(), 32);
    for key in (0..=60).step_by(2) {
        assert_eq!(
            store.read(OWNER, |read| map.get(read, &key)).unwrap(),
            Some(Bytes::new(Vec::new()).unwrap())
        );
    }
}

#[test]
fn nested_reference_ledgers_survive_leaf_splits_merges_and_replacements() {
    use cdk_rsx_store::StoreRead;
    let mut store = Store::format(VecMemory::new()).unwrap();
    let (parent, children) = store
        .write(OWNER, |tx| {
            let parent = Map::<u64, Map<u64, u64>>::new(tx)?;
            let children = (0..11)
                .map(|_| Map::<u64, u64>::new(tx))
                .collect::<cdk_rsx_store::Result<Vec<_>>>()?;
            Ok((parent, children))
        })
        .unwrap();
    let mut expected = BTreeMap::new();
    for key in 0..257 {
        let child = key as usize % children.len();
        store
            .write(OWNER, |tx| parent.put(tx, key, children[child]))
            .unwrap();
        expected.insert(key, child);
    }
    for key in (0..257).step_by(2) {
        store.write(OWNER, |tx| parent.remove(tx, &key)).unwrap();
        expected.remove(&key);
    }
    for key in (1..257).step_by(4) {
        let child = (key as usize + 3) % children.len();
        store
            .write(OWNER, |tx| parent.put(tx, key, children[child]))
            .unwrap();
        expected.insert(key, child);
    }
    store = Store::open(store.into_memory()).unwrap();
    for (index, child) in children.iter().enumerate() {
        let count = expected.values().filter(|&&owner| owner == index).count() as u64;
        assert_eq!(
            store
                .read(OWNER, |read| read.inbound_refs(child.id()))
                .unwrap(),
            count
        );
    }
    for (&key, &child) in &expected {
        assert_eq!(
            store
                .read(OWNER, |read| Ok(parent.get(read, &key)?.unwrap().id()))
                .unwrap(),
            children[child].id()
        );
    }
    for key in expected.keys() {
        store.write(OWNER, |tx| parent.remove(tx, key)).unwrap();
    }
    for child in children {
        assert_eq!(
            store
                .read(OWNER, |read| read.inbound_refs(child.id()))
                .unwrap(),
            0
        );
    }
}

#[test]
fn compact_maps_use_shared_blocks_until_atomic_group_promotion() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let map = store.write(OWNER, |tx| Map::<u64, u64>::new(tx)).unwrap();
    for key in 0..8 {
        store
            .write(OWNER, |tx| map.put(tx, key, key + 100))
            .unwrap();
    }
    assert_eq!(store.stats().unwrap().allocation_groups, 0);
    assert_eq!(store.stats().unwrap().group_reserved_bytes, 0);
    store.write(OWNER, |tx| map.put(tx, 4, 404)).unwrap();
    assert_eq!(store.stats().unwrap().allocation_groups, 0);
    let rejected: cdk_rsx_store::Result<()> = support::write(&mut store, OWNER, |tx| {
        map.put(tx, 8, 108)?;
        Err(Error::InvalidInput("reject promoted command"))
    });
    assert!(rejected.is_err());
    assert_eq!(store.stats().unwrap().allocation_groups, 0);
    assert_eq!(store.read(OWNER, |read| map.len(read)).unwrap(), 8);
    assert_eq!(store.read(OWNER, |read| map.get(read, &8)).unwrap(), None);
    store.write(OWNER, |tx| map.put(tx, 8, 108)).unwrap();
    assert_eq!(store.stats().unwrap().allocation_groups, 2);
    for key in 0..9 {
        assert_eq!(
            store.read(OWNER, |read| map.get(read, &key)).unwrap(),
            Some(if key == 4 { 404 } else { key + 100 })
        );
        store.write(OWNER, |tx| map.remove(tx, &key)).unwrap();
    }
    assert_eq!(store.stats().unwrap().allocation_groups, 2);
    store.write(OWNER, |tx| map.put(tx, 55, 550)).unwrap();
    assert_eq!(store.stats().unwrap().allocation_groups, 2);
    assert_eq!(
        store.read(OWNER, |read| map.get(read, &55)).unwrap(),
        Some(550)
    );
}

#[test]
fn promoted_empty_values_create_a_payload_group_only_when_needed() {
    use cdk_rsx_store::codec::BoundedBytes;
    type Bytes = BoundedBytes<16>;
    let mut store = Store::format(VecMemory::new()).unwrap();
    let map = store.write(OWNER, |tx| Map::<u64, Bytes>::new(tx)).unwrap();
    for key in 0..40 {
        store
            .write(OWNER, |tx| map.put(tx, key, Bytes::new(Vec::new())?))
            .unwrap();
    }
    assert_eq!(store.stats().unwrap().allocation_groups, 1);
    let value = Bytes::new(vec![3, 5, 8]).unwrap();
    store
        .write(OWNER, |tx| map.put(tx, 17, value.clone()))
        .unwrap();
    assert_eq!(store.stats().unwrap().allocation_groups, 2);
    assert_eq!(
        store.read(OWNER, |read| map.get(read, &17)).unwrap(),
        Some(value)
    );
    assert_eq!(
        store.read(OWNER, |read| map.get(read, &16)).unwrap(),
        Some(Bytes::new(Vec::new()).unwrap())
    );
}
