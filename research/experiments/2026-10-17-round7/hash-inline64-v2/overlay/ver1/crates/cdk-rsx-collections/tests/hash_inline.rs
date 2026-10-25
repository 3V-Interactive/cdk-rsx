//! Inline hash groups preserve ordinary map semantics and codec boundaries.
use cdk_rsx_collections::{hash_map::HashMap, hashing::StableHash};
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, Result, Storage, Store, StoreWrite, VecMemory,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Debug,
};

const OWNER: OwnerId = OwnerId(0x4849_4e4c);
type Image = HybridMemory<VecMemory, VecMemory>;

fn fresh() -> Result<Store<Image>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}

fn rows<K: StableHash + Eq, V: Codec>(
    store: &Store<Image>,
    map: HashMap<K, V>,
) -> Result<Vec<(K, V)>> {
    store.read(OWNER, |read| {
        let mut cursor = map.cursor(read)?;
        let mut rows = Vec::new();
        while let Some(row) = cursor.next(read)? {
            rows.push(row);
        }
        Ok(rows)
    })
}

#[test]
fn fixed_map_matches_model_through_growth_edits_and_bounded_clear() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, HashMap::<u64, u64>::new)
        })?;
        let mut model = BTreeMap::new();
        store.write(OWNER, |tx| {
            for index in 0..513 {
                let key = (index * 73) % 521;
                assert!(map.insert(tx, key, key * 11)?);
                model.insert(key, key * 11);
            }
            Ok(())
        })?;
        for key in 0..521 {
            match key % 5 {
                0 => assert_eq!(
                    store.write(OWNER, |tx| map.take(tx, &key))?,
                    model.remove(&key)
                ),
                1 => assert_eq!(
                    store.write(OWNER, |tx| map.swap(tx, key, 99))?,
                    model.insert(key, 99)
                ),
                2 => {
                    let old = model
                        .get_mut(&key)
                        .map(|value| std::mem::replace(value, 88));
                    assert_eq!(store.write(OWNER, |tx| map.replace(tx, key, 88))?, old);
                }
                3 => {
                    let old = model.get_mut(&key).map(|value| {
                        let old = *value;
                        *value += 7;
                        old
                    });
                    assert_eq!(
                        store.write(OWNER, |tx| map.edit(tx, &key, |value| {
                            let old = *value;
                            *value += 7;
                            Ok(old)
                        }))?,
                        old
                    );
                }
                _ => {
                    let inserted = !model.contains_key(&key);
                    *model.entry(key).or_default() += 1;
                    assert_eq!(
                        store.write(OWNER, |tx| map
                            .upsert(tx, key, |old| Ok(old.unwrap_or(0) + 1)))?,
                        inserted
                    );
                }
            }
            if key % 47 == 0 {
                store = Store::open(store.into_memory())?;
                let actual = rows(&store, map)?;
                assert_eq!(actual.len(), model.len());
                assert_eq!(actual.into_iter().collect::<BTreeMap<_, _>>(), model);
            }
        }
        let expected = rows(&store, map)?;
        assert_eq!(expected.iter().copied().collect::<BTreeMap<_, _>>(), model);
        let mut cursor = store.read(OWNER, |read| map.cursor(read))?;
        assert_eq!(store.write(OWNER, |tx| map.clear_step(tx, 0))?, 0);
        assert_eq!(
            store.read(OWNER, |read| cursor.next(read))?,
            expected.first().copied()
        );
        let mut removed = 0;
        for budget in [1, 17, 64].into_iter().cycle() {
            let mut stale = store.read(OWNER, |read| map.cursor(read))?;
            let count = store.write(OWNER, |tx| map.clear_step(tx, budget))? as usize;
            assert_eq!(count, budget.min(expected.len() - removed));
            removed += count;
            assert_eq!(
                store.read(OWNER, |read| stale.next(read)),
                Err(Error::StaleCursor)
            );
            store = Store::open(store.into_memory())?;
            assert_eq!(rows(&store, map)?, expected[removed..]);
            if removed == expected.len() {
                break;
            }
        }
        assert!(store.read(OWNER, |read| map.is_empty(read))?);
        store.write(OWNER, |tx| map.put(tx, 0, 0))?;
        assert_eq!(rows(&store, map)?, vec![(0, 0)]);
    }
    Ok(())
}

// All profiles have identical canonical bytes and equality, but only the
// fixed, statically reference-free profile may occupy an inline group.
#[derive(Clone, Copy, Debug)]
struct Key<const FIXED: bool, const LEAF: bool> {
    identity: u8,
    decoration: u8,
}
impl<const F: bool, const L: bool> PartialEq for Key<F, L> {
    fn eq(&self, other: &Self) -> bool {
        self.identity == other.identity
    }
}
impl<const F: bool, const L: bool> Eq for Key<F, L> {}
impl<const F: bool, const L: bool> Codec for Key<F, L> {
    const SCHEMA: u64 = 0x4849_4e4c_4b45_0001;
    const MAX_SIZE: usize = 2;
    const FIXED_SIZE: Option<usize> = if F { Some(2) } else { None };
    const REFERENCE_DEPTH: Option<u32> = if L { Some(0) } else { None };
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        out.extend_from_slice(&[self.identity, self.decoration]);
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let [identity, decoration] = bytes else {
            return Err(Error::Codec("inline test key length"));
        };
        Ok(Self {
            identity: *identity,
            decoration: *decoration,
        })
    }
}
impl<const F: bool, const L: bool> StableHash for Key<F, L> {
    const HASH_SCHEMA: u64 = 0x4849_4e4c_4841_0001;
    fn stable_hash(&self) -> Result<u64> {
        Ok(0)
    }
}
type InlineKey = Key<true, true>;
type ExternalKey = Key<false, true>;
type UnknownEdgesKey = Key<true, false>;
fn key<const F: bool, const L: bool>(identity: u8, decoration: u8) -> Key<F, L> {
    Key {
        identity,
        decoration,
    }
}
fn projected<const F: bool, const L: bool>(
    store: &Store<Image>,
    map: HashMap<Key<F, L>, u64>,
) -> Result<Vec<(u8, u8, u64)>> {
    Ok(rows(store, map)?
        .into_iter()
        .map(|(key, value)| (key.identity, key.decoration, value))
        .collect())
}

#[test]
fn exact_hash_promotion_preserves_representatives_and_cursor_order() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let (inline, external) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                Ok((
                    HashMap::<InlineKey, u64>::new(tx)?,
                    HashMap::<ExternalKey, u64>::new(tx)?,
                ))
            })
        })?;
        for identity in 0..33 {
            store.write(OWNER, |tx| {
                inline.put(tx, key(identity, identity ^ 0xa5), u64::from(identity))?;
                external.put(tx, key(identity, identity ^ 0xa5), u64::from(identity))
            })?;
            assert_eq!(projected(&store, inline)?, projected(&store, external)?);
        }
        for identity in [0, 17, 32] {
            let mut stale = store.read(OWNER, |read| inline.cursor(read))?;
            store.write(OWNER, |tx| {
                assert_eq!(
                    inline.replace(tx, key(identity, 0xff), 900)?,
                    Some(u64::from(identity))
                );
                assert_eq!(
                    external.replace(tx, key(identity, 0xff), 900)?,
                    Some(u64::from(identity))
                );
                Ok(())
            })?;
            assert_eq!(
                store.read(OWNER, |read| stale.next(read)),
                Err(Error::StaleCursor)
            );
            store = Store::open(store.into_memory())?;
            let (saved, value) = store
                .read(OWNER, |read| inline.get_key_value(read, &key(identity, 0)))?
                .unwrap();
            assert_eq!((saved.decoration, value), (identity ^ 0xa5, 900));
            assert_eq!(projected(&store, inline)?, projected(&store, external)?);
        }
        for identity in 0..32 {
            store.write(OWNER, |tx| {
                assert_eq!(
                    inline.take(tx, &key(identity, 0))?,
                    external.take(tx, &key(identity, 0))?
                );
                Ok(())
            })?;
        }
        store = Store::open(store.into_memory())?;
        assert_eq!(projected(&store, inline)?, vec![(32, 32 ^ 0xa5, 900)]);
        store.write(OWNER, |tx| {
            inline.put(tx, key(32, 0), 901)?;
            external.put(tx, key(32, 0), 901)
        })?;
        assert_eq!(projected(&store, inline)?, projected(&store, external)?);
        store.write(OWNER, |tx| {
            for identity in 0..9 {
                inline.put(tx, key(identity, identity), u64::from(identity))?;
                external.put(tx, key(identity, identity), u64::from(identity))?;
            }
            Ok(())
        })?;
        let expected = projected(&store, inline)?;
        let mut removed = 0;
        for budget in [4, 1, 20] {
            let count = store.write(OWNER, |tx| {
                let count = inline.clear_step(tx, budget)?;
                assert_eq!(external.clear_step(tx, budget)?, count);
                Ok(count)
            })? as usize;
            assert_eq!(count, budget.min(expected.len() - removed));
            removed += count;
            store = Store::open(store.into_memory())?;
            assert_eq!(projected(&store, inline)?, expected[removed..]);
            assert_eq!(projected(&store, inline)?, projected(&store, external)?);
        }
        assert_eq!(removed, expected.len());
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
struct EncodeOnly(u64);
impl Codec for EncodeOnly {
    const SCHEMA: u64 = 0x4849_4e4c_5641_0001;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(_: &[u8]) -> Result<Self> {
        Err(Error::Codec("value decode must not be needed"))
    }
}

#[test]
fn overwrite_promotion_key_scan_and_discard_do_not_decode_values() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, HashMap::<InlineKey, EncodeOnly>::new)
        })?;
        store.write(OWNER, |tx| {
            map.put(tx, key(0, 0), EncodeOnly(0))?;
            map.put(tx, key(0, 99), EncodeOnly(1))?;
            // Promoting the first singleton must copy its encoded value.
            assert!(map.insert(tx, key(1, 1), EncodeOnly(2))?);
            assert!(map.insert(tx, key(2, 2), EncodeOnly(3))?);
            assert!(!map.insert(tx, key(1, 99), EncodeOnly(4))?);
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            for identity in 0..3 {
                assert!(map.contains_key(read, &key(identity, 0))?);
            }
            assert_eq!(
                map.get(read, &key(0, 0)),
                Err(Error::Codec("value decode must not be needed"))
            );
            let mut cursor = map.cursor(read)?;
            let mut actual = BTreeSet::new();
            while let Some(key) = cursor.next_key(read)? {
                actual.insert((key.identity, key.decoration));
            }
            assert_eq!(actual, BTreeSet::from([(0, 0), (1, 1), (2, 2)]));
            Ok(())
        })?;
        assert!(store.write(OWNER, |tx| map.remove(tx, &key(0, 0)))?);
        assert_eq!(store.write(OWNER, |tx| map.clear_step(tx, 1))?, 1);
        assert_eq!(store.write(OWNER, |tx| map.clear_step(tx, 10))?, 1);
        store.write(OWNER, |tx| map.put(tx, key(9, 9), EncodeOnly(5)))?;
        assert_eq!(store.write(OWNER, |tx| map.clear_step(tx, 1))?, 1);
        assert!(store.read(OWNER, |read| map.is_empty(read))?);
    }
    Ok(())
}

fn zero_profile<K, V>(placement: Storage, key: K, value: V, inline: bool) -> Result<()>
where
    K: StableHash + Eq + Clone + Debug,
    V: Codec + Eq + Clone + Debug,
{
    let mut store = fresh()?;
    let map = store.write(OWNER, |tx| tx.with_storage(placement, HashMap::<K, V>::new))?;
    let slots_before = store.stats()?.private_slots;
    assert!(store.write(OWNER, |tx| map.insert(tx, key.clone(), value.clone()))?);
    let slots_after = store.stats()?.private_slots;
    // A singleton needs its bucket, but an inline profile needs no payload slot.
    if inline {
        assert_eq!(slots_after, slots_before);
    } else {
        assert!(slots_after > slots_before);
    }
    store = Store::open(store.into_memory())?;
    assert_eq!(rows(&store, map)?, vec![(key.clone(), value.clone())]);
    assert_eq!(
        store.write(OWNER, |tx| map.swap(tx, key.clone(), value.clone()))?,
        Some(value.clone())
    );
    assert_eq!(store.write(OWNER, |tx| map.take(tx, &key))?, Some(value));
    assert!(store.read(OWNER, |read| map.is_empty(read))?);
    Ok(())
}

#[test]
fn zero_width_zero_bytes_and_sixteen_byte_boundary_are_unambiguous() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        zero_profile(placement, (), (), true)?;
        zero_profile(placement, 0u8, 0u8, true)?;
        zero_profile(placement, 0u16, [0u8; 14], true)?;
        zero_profile(placement, 0u64, 0u64, true)?;
        zero_profile(placement, [0u8; 16], (), true)?;
        zero_profile(placement, (), [0u8; 16], true)?;
        zero_profile(placement, 0u8, [0u8; 16], false)?;
        zero_profile(placement, key::<false, true>(0, 0), 0u8, false)?;
        zero_profile(placement, key::<true, false>(0, 0), 0u8, false)?;
    }
    Ok(())
}

#[test]
fn layout_profile_is_part_of_the_saved_hash_map_schema() -> Result<()> {
    type Inline = HashMap<InlineKey, u64>;
    type Variable = HashMap<ExternalKey, u64>;
    type UnknownEdges = HashMap<UnknownEdgesKey, u64>;
    assert_eq!(InlineKey::SCHEMA, ExternalKey::SCHEMA);
    assert_eq!(InlineKey::SCHEMA, UnknownEdgesKey::SCHEMA);
    assert_eq!(InlineKey::HASH_SCHEMA, ExternalKey::HASH_SCHEMA);
    assert_ne!(Inline::SCHEMA, Variable::SCHEMA);
    assert_ne!(Inline::SCHEMA, UnknownEdges::SCHEMA);
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| tx.with_storage(placement, Inline::new))?;
        store.write(OWNER, |tx| map.put(tx, key(0, 0), 0))?;
        let store = Store::open(store.into_memory())?;
        assert_eq!(
            store.read(OWNER, |read| Variable::from_id(map.id()).len(read)),
            Err(Error::SchemaMismatch)
        );
        assert_eq!(
            store.read(OWNER, |read| UnknownEdges::from_id(map.id()).len(read)),
            Err(Error::SchemaMismatch)
        );
        assert_eq!(rows(&store, map)?, vec![(key(0, 0), 0)]);
    }
    Ok(())
}

// Shared low hash bits exercise deep growth independently of leaf geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RankedKey {
    rank: u8,
    identity: u8,
}
impl Codec for RankedKey {
    const SCHEMA: u64 = 0x4849_4e4c_524b_0001;
    const MAX_SIZE: usize = 2;
    const FIXED_SIZE: Option<usize> = Some(2);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        out.extend_from_slice(&[self.rank, self.identity]);
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let [rank, identity] = bytes else {
            return Err(Error::Codec("ranked key length"));
        };
        Ok(Self {
            rank: *rank,
            identity: *identity,
        })
    }
}
impl StableHash for RankedKey {
    const HASH_SCHEMA: u64 = 0x4849_4e4c_5248_0001;
    fn stable_hash(&self) -> Result<u64> {
        Ok(u64::from(self.rank) << 56)
    }
}

#[test]
fn sixty_four_hash_groups_survive_high_entry_edits_collision_and_deep_growth() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, HashMap::<RankedKey, u64>::new)
        })?;
        let mut expected = BTreeMap::new();
        store.write(OWNER, |tx| {
            for rank in 0..64 {
                let value = u64::from(rank) * 11;
                assert!(map.insert(tx, RankedKey { rank, identity: 0 }, value)?);
                expected.insert((rank, 0), value);
            }
            Ok(())
        })?;
        assert_eq!(
            store.read(OWNER, |r| map.get(
                r,
                &RankedKey {
                    rank: 0,
                    identity: 0
                }
            ))?,
            Some(0)
        );
        for rank in [63, 0] {
            let key = RankedKey { rank, identity: 0 };
            let replacement = 9_000 + u64::from(rank);
            assert_eq!(
                store.write(OWNER, |tx| map.replace(tx, key, replacement))?,
                expected.insert((rank, 0), replacement)
            );
            assert!(store.write(OWNER, |tx| map.remove(tx, &key))?);
            expected.remove(&(rank, 0));
            assert!(store.write(OWNER, |tx| map.insert(tx, key, replacement + 1))?);
            expected.insert((rank, 0), replacement + 1);
        }
        // The group remains one full hash even though it now holds two unequal
        // keys. Other groups retain their inline representation.
        store.write(OWNER, |tx| {
            map.put(
                tx,
                RankedKey {
                    rank: 0,
                    identity: 1,
                },
                42,
            )
        })?;
        expected.insert((0, 1), 42);
        for grow in [false, true] {
            if grow {
                let mut stale = store.read(OWNER, |r| map.cursor(r))?;
                assert!(store.write(OWNER, |tx| map.insert(
                    tx,
                    RankedKey {
                        rank: 64,
                        identity: 0
                    },
                    704
                ))?);
                expected.insert((64, 0), 704);
                assert_eq!(
                    store.read(OWNER, |r| stale.next(r)),
                    Err(Error::StaleCursor)
                );
            }
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |r| {
                assert_eq!(map.len(r)?, expected.len() as u64);
                for (&(rank, identity), &value) in &expected {
                    assert_eq!(map.get(r, &RankedKey { rank, identity })?, Some(value));
                }
                assert_eq!(
                    map.get(
                        r,
                        &RankedKey {
                            rank: 65,
                            identity: 0
                        }
                    )?,
                    None
                );
                Ok(())
            })?;
            let actual = rows(&store, map)?;
            assert_eq!(actual.len(), expected.len());
            assert_eq!(
                actual
                    .into_iter()
                    .map(|(key, value)| ((key.rank, key.identity), value))
                    .collect::<BTreeMap<_, _>>(),
                expected
            );
        }
    }
    Ok(())
}
