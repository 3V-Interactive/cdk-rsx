//! Public behavior across encoded leaf edits, collision fallback and splitting.
use cdk_rsx_collections::{hash_map::HashMap, hashing::StableHash};
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, Result, Storage, Store, StoreWrite, VecMemory,
    codec::BoundedString,
};
use std::{cell::RefCell, collections::BTreeMap, fmt::Debug};

const OWNER: OwnerId = OwnerId(0x5041_434b);
type Image = HybridMemory<VecMemory, VecMemory>;
type Text = BoundedString<8>;
fn fresh() -> Result<Store<Image>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}

#[derive(Clone, Copy, Debug)]
struct Key {
    rank: u8,
    identity: u8,
    decoration: u8,
}
impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        (self.rank, self.identity) == (other.rank, other.identity)
    }
}
impl Eq for Key {}
impl Codec for Key {
    const SCHEMA: u64 = 0x5041_434b_4b45_0001;
    const MAX_SIZE: usize = 3;
    const FIXED_SIZE: Option<usize> = Some(3);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        out.extend_from_slice(&[self.rank, self.identity, self.decoration]);
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let [rank, identity, decoration] = bytes else {
            return Err(Error::Codec("packed test key length"));
        };
        Ok(Self {
            rank: *rank,
            identity: *identity,
            decoration: *decoration,
        })
    }
}
impl StableHash for Key {
    const HASH_SCHEMA: u64 = 0x5041_434b_4841_0001;
    fn stable_hash(&self) -> Result<u64> {
        Ok(u64::from(self.rank) << 56)
    }
}
fn key(rank: u8, identity: u8) -> Key {
    Key {
        rank,
        identity,
        decoration: rank ^ 0xa5,
    }
}
fn rows<K: StableHash + Eq, V: Codec>(
    store: &Store<Image>,
    map: HashMap<K, V>,
) -> Result<Vec<(K, V)>> {
    store.read(OWNER, |read| {
        let mut cursor = map.cursor(read)?;
        let mut result = Vec::new();
        while let Some(row) = cursor.next(read)? {
            result.push(row);
        }
        Ok(result)
    })
}
fn check<V: Codec + Eq + Debug>(
    store: &Store<Image>,
    map: HashMap<Key, V>,
    expected: &BTreeMap<(u8, u8), V>,
) -> Result<()> {
    let actual = rows(store, map)?;
    assert_eq!(actual.len(), expected.len());
    assert_eq!(
        &actual
            .into_iter()
            .map(|(key, value)| ((key.rank, key.identity), value))
            .collect::<BTreeMap<_, _>>(),
        expected
    );
    store.read(OWNER, |read| {
        assert_eq!(map.len(read)?, expected.len() as u64);
        for (&(rank, identity), value) in expected {
            assert_eq!(map.get(read, &key(rank, identity))?.as_ref(), Some(value));
        }
        Ok(())
    })
}

#[test]
fn full_leaf_hits_holes_collision_groups_and_the_next_split_preserve_values() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, HashMap::<Key, u64>::new)
        })?;
        let mut expected = BTreeMap::new();
        store.write(OWNER, |tx| {
            for rank in 0..32 {
                map.put(tx, key(rank, 0), u64::from(rank))?;
                expected.insert((rank, 0), u64::from(rank));
            }
            // Existing-key edits at a full leaf must not perform an insertion.
            map.put(tx, key(31, 0), 3_100)?;
            expected.insert((31, 0), 3_100);
            assert!(!map.insert(tx, key(0, 0), 100)?);
            expected.insert((0, 0), 100);
            assert_eq!(
                map.swap(tx, key(15, 0), 1_500)?,
                expected.insert((15, 0), 1_500)
            );
            assert_eq!(
                map.replace(tx, key(30, 0), 3_000)?,
                expected.insert((30, 0), 3_000)
            );
            assert_eq!(
                map.edit(tx, &key(1, 0), |value| {
                    let old = *value;
                    *value += 10;
                    Ok(old)
                })?,
                Some(1)
            );
            expected.insert((1, 0), 11);
            assert!(!map.upsert(tx, key(2, 0), |old| Ok(old.unwrap() * 2))?);
            expected.insert((2, 0), 4);
            assert_eq!(map.replace(tx, key(255, 0), 1)?, None);
            for rank in [0, 31, 16] {
                assert_eq!(map.take(tx, &key(rank, 0))?, expected.remove(&(rank, 0)));
                assert!(map.insert(tx, key(rank, 0), 8_000 + u64::from(rank))?);
                expected.insert((rank, 0), 8_000 + u64::from(rank));
            }
            // Unequal keys with the same full hash coexist with inline groups.
            map.put(tx, key(5, 1), 501)?;
            expected.insert((5, 1), 501);
            assert_eq!(map.swap(tx, key(5, 0), 500)?, expected.insert((5, 0), 500));
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        check(&store, map, &expected)?;
        let mut stale = store.read(OWNER, |read| map.cursor(read))?;
        assert!(store.write(OWNER, |tx| map.upsert(tx, key(32, 0), |old| {
            assert_eq!(old, None);
            Ok(320)
        }))?);
        expected.insert((32, 0), 320);
        assert_eq!(
            store.read(OWNER, |read| stale.next(read)),
            Err(Error::StaleCursor)
        );
        store = Store::open(store.into_memory())?;
        check(&store, map, &expected)?;
        let before = rows(&store, map)?;
        let mut removed = 0;
        for budget in [0, 1, 5, 8, 100] {
            let count = store.write(OWNER, |tx| map.clear_step(tx, budget))? as usize;
            assert_eq!(count, budget.min(before.len() - removed));
            removed += count;
            store = Store::open(store.into_memory())?;
            assert_eq!(rows(&store, map)?, before[removed..]);
        }
        assert_eq!(removed, before.len());
    }
    Ok(())
}

#[cfg(feature = "derive")]
mod derived {
    use super::*;
    #[derive(Clone, Copy, Debug, cdk_rsx_store::Persistent)]
    struct AppKey {
        tenant: u8,
        identity: u8,
        decoration: u8,
    }
    impl PartialEq for AppKey {
        fn eq(&self, other: &Self) -> bool {
            (self.tenant, self.identity) == (other.tenant, other.identity)
        }
    }
    impl Eq for AppKey {}
    impl StableHash for AppKey {
        const HASH_SCHEMA: u64 = 0x5041_434b_4150_0001;
        fn stable_hash(&self) -> Result<u64> {
            Ok(u64::from(self.tenant))
        }
    }
    #[test]
    fn object_pair_patches_keep_stored_keys_and_other_groups_intact() -> Result<()> {
        for placement in [Storage::Retained, Storage::Stable] {
            let mut store = fresh()?;
            let map = store.write(OWNER, |tx| {
                tx.with_storage(placement, HashMap::<AppKey, Text>::new)
            })?;
            let mut expected = BTreeMap::new();
            store.write(OWNER, |tx| {
                for tenant in 0..8 {
                    let value = Text::new(format!("{tenant}"))?;
                    map.put(
                        tx,
                        AppKey {
                            tenant,
                            identity: 0,
                            decoration: 17,
                        },
                        value.clone(),
                    )?;
                    expected.insert((tenant, 0), value);
                }
                Ok(())
            })?;
            for replacement in ["", "éééé", "x", "abcdefgh", ""] {
                let value = Text::new(replacement)?;
                let old = store.write(OWNER, |tx| {
                    map.replace(
                        tx,
                        AppKey {
                            tenant: 3,
                            identity: 0,
                            decoration: 99,
                        },
                        value.clone(),
                    )
                })?;
                assert_eq!(old, expected.insert((3, 0), value));
                store = Store::open(store.into_memory())?;
                let actual = rows(&store, map)?;
                assert_eq!(actual.len(), expected.len());
                for (key, value) in actual {
                    assert_eq!(key.decoration, 17);
                    assert_eq!(Some(&value), expected.get(&(key.tenant, key.identity)));
                }
            }
            store.write(OWNER, |tx| {
                map.put(
                    tx,
                    AppKey {
                        tenant: 3,
                        identity: 1,
                        decoration: 44,
                    },
                    Text::new("child")?,
                )?;
                map.put(
                    tx,
                    AppKey {
                        tenant: 3,
                        identity: 0,
                        decoration: 99,
                    },
                    Text::new("parent")?,
                )
            })?;
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |read| {
                for (identity, decoration, value) in [(0, 17, "parent"), (1, 44, "child")] {
                    let (stored, saved) = map
                        .get_key_value(
                            read,
                            &AppKey {
                                tenant: 3,
                                identity,
                                decoration: 0,
                            },
                        )?
                        .unwrap();
                    assert_eq!(stored.decoration, decoration);
                    assert_eq!(saved.as_str(), value);
                }
                Ok(())
            })?;
        }
        Ok(())
    }
}

thread_local! { static EVENTS: RefCell<Vec<(char, u64)>> = const { RefCell::new(Vec::new()) }; }
fn events() -> Vec<(char, u64)> {
    EVENTS.with(|events| std::mem::take(&mut *events.borrow_mut()))
}
#[derive(Debug, PartialEq, Eq)]
struct Observed(u64);
impl Codec for Observed {
    const SCHEMA: u64 = 0x5041_434b_4f42_0001;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(_: &[u8]) -> Result<Self> {
        Err(Error::Codec("unexpected canonical decoder"))
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        EVENTS.with(|events| events.borrow_mut().push(('e', self.0)));
        self.0.encode_fixed(out)
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        let value = u64::decode(bytes)?;
        EVENTS.with(|events| events.borrow_mut().push(('d', value)));
        if value == u64::MAX {
            return Err(Error::Codec("old value decoder unavailable"));
        }
        Ok(Self(value))
    }
}

#[test]
fn returned_values_are_decoded_before_writeback_and_discard_paths_skip_decoding() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        events();
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, HashMap::<Key, Observed>::new)
        })?;
        store.write(OWNER, |tx| map.put(tx, key(0, 0), Observed(10)))?;
        assert_eq!(events(), vec![('e', 10)]);
        assert_eq!(
            store.write(OWNER, |tx| map.swap(tx, key(0, 0), Observed(20)))?,
            Some(Observed(10))
        );
        assert_eq!(events(), vec![('d', 10), ('e', 20)]);
        assert!(!store.write(OWNER, |tx| map.insert(tx, key(0, 0), Observed(30)))?);
        assert_eq!(events(), vec![('e', 30)]);
        assert_eq!(
            store.write(OWNER, |tx| map.replace(tx, key(0, 0), Observed(40)))?,
            Some(Observed(30))
        );
        assert_eq!(events(), vec![('d', 30), ('e', 40)]);
        assert_eq!(
            store.write(OWNER, |tx| map.edit(tx, &key(0, 0), |value| {
                let old = value.0;
                value.0 += 2;
                Ok(old)
            }))?,
            Some(40)
        );
        assert_eq!(events(), vec![('d', 40), ('e', 42)]);
        assert!(!store.write(OWNER, |tx| {
            map.upsert(tx, key(0, 0), |old| Ok(Observed(old.unwrap().0 + 1)))
        })?);
        assert_eq!(events(), vec![('d', 42), ('e', 43)]);
        let mut cursor = store.read(OWNER, |read| map.cursor(read))?;
        let rejected = Error::InvalidInput("rejected edit");
        assert_eq!(
            store.write(OWNER, |tx| map.edit(
                tx,
                &key(0, 0),
                |value| -> Result<()> {
                    value.0 = 999;
                    Err(rejected.clone())
                }
            )),
            Err(rejected)
        );
        assert_eq!(events(), vec![('d', 43)]);
        assert_eq!(
            store.read(OWNER, |read| cursor.next(read))?,
            Some((key(0, 0), Observed(43)))
        );
        events();
        // An unavailable old decoder must not obstruct overwrite or promotion.
        store.write(OWNER, |tx| map.put(tx, key(0, 0), Observed(u64::MAX)))?;
        assert_eq!(events(), vec![('e', u64::MAX)]);
        store.write(OWNER, |tx| map.put(tx, key(0, 1), Observed(7)))?;
        assert_eq!(events(), vec![('e', 7)]);
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            assert!(map.contains_key(read, &key(0, 0))?);
            let mut cursor = map.cursor(read)?;
            let mut count = 0;
            while cursor.next_key(read)?.is_some() {
                count += 1;
            }
            assert_eq!(count, 2);
            Ok(())
        })?;
        assert!(store.write(OWNER, |tx| map.remove(tx, &key(0, 0)))?);
        assert_eq!(store.write(OWNER, |tx| map.clear_step(tx, 10))?, 1);
        assert!(events().is_empty());
    }
    Ok(())
}

#[test]
fn repeated_edits_across_split_leaves_match_an_independent_model() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, HashMap::<Key, Text>::new)
        })?;
        let mut expected = BTreeMap::new();
        store.write(OWNER, |tx| {
            for rank in 0..80 {
                let value = Text::new(format!("{rank}"))?;
                map.put(tx, key(rank, 0), value.clone())?;
                expected.insert((rank, 0), value);
            }
            Ok(())
        })?;
        let mut random = 0x243f_6a88_85a3_08d3u64;
        for step in 0..400 {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            let rank = (random % 80) as u8;
            let identity = ((random >> 10) % 3) as u8;
            let key = key(rank, identity);
            let value = Text::new("x".repeat(((random >> 20) % 9) as usize))?;
            match (random >> 30) % 4 {
                0 => assert_eq!(
                    store.write(OWNER, |tx| map.take(tx, &key))?,
                    expected.remove(&(rank, identity))
                ),
                1 => assert_eq!(
                    store.write(OWNER, |tx| map.remove(tx, &key))?,
                    expected.remove(&(rank, identity)).is_some()
                ),
                2 => assert_eq!(
                    store.write(OWNER, |tx| map.swap(tx, key, value.clone()))?,
                    expected.insert((rank, identity), value)
                ),
                _ => {
                    store.write(OWNER, |tx| map.put(tx, key, value.clone()))?;
                    expected.insert((rank, identity), value);
                }
            }
            if step % 41 == 0 {
                store = Store::open(store.into_memory())?;
                check(&store, map, &expected)?;
            }
        }
        check(&store, map, &expected)?;
    }
    Ok(())
}
