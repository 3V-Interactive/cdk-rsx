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

#[cfg(feature = "derive")]
mod derived_objects {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq, cdk_rsx_store::Persistent)]
    struct TinyKey {
        bucket: u8,
        identity: u8,
    }
    impl StableHash for TinyKey {
        const HASH_SCHEMA: u64 = 0x4849_4e4c_4452_0001;
        fn stable_hash(&self) -> Result<u64> {
            Ok(u64::from(self.bucket))
        }
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq, cdk_rsx_store::Persistent)]
    struct TinyValue {
        stock: u32,
        enabled: bool,
    }

    #[test]
    fn derived_objects_stay_typed_through_inline_and_collision_entries() -> Result<()> {
        assert!(TinyKey::OBJECT_SIZE.unwrap() + TinyValue::OBJECT_SIZE.unwrap() <= 16);
        assert!(TinyKey::MAX_SIZE + TinyValue::MAX_SIZE > 16);
        for placement in [Storage::Retained, Storage::Stable] {
            let mut store = fresh()?;
            let map = store.write(OWNER, |tx| {
                tx.with_storage(placement, HashMap::<TinyKey, TinyValue>::new)
            })?;
            let before = store.stats()?.private_slots;
            let zero = TinyKey {
                bucket: 0,
                identity: 0,
            };
            let initial = TinyValue {
                stock: 0,
                enabled: false,
            };
            store.write(OWNER, |tx| map.put(tx, zero, initial))?;
            assert_eq!(store.stats()?.private_slots, before);
            let mut expected = BTreeMap::from([(0, initial)]);
            store.write(OWNER, |tx| {
                for identity in 1..13 {
                    let value = TinyValue {
                        stock: u32::from(identity),
                        enabled: identity % 2 == 0,
                    };
                    map.put(
                        tx,
                        TinyKey {
                            bucket: 0,
                            identity,
                        },
                        value,
                    )?;
                    expected.insert(identity, value);
                }
                let replacement = TinyValue {
                    stock: 77,
                    enabled: false,
                };
                assert_eq!(
                    map.replace(
                        tx,
                        TinyKey {
                            bucket: 0,
                            identity: 6
                        },
                        replacement
                    )?,
                    expected.insert(6, replacement)
                );
                assert_eq!(map.take(tx, &zero)?, expected.remove(&0));
                assert!(map.remove(
                    tx,
                    &TinyKey {
                        bucket: 0,
                        identity: 12
                    }
                )?);
                expected.remove(&12);
                Ok(())
            })?;
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |read| {
                for (&identity, value) in &expected {
                    assert_eq!(
                        map.get(
                            read,
                            &TinyKey {
                                bucket: 0,
                                identity
                            }
                        )?
                        .as_ref(),
                        Some(value)
                    );
                }
                Ok(())
            })?;
            let actual = rows(&store, map)?;
            assert_eq!(actual.len(), expected.len());
            assert_eq!(
                actual
                    .into_iter()
                    .map(|(key, value)| (key.identity, value))
                    .collect::<BTreeMap<_, _>>(),
                expected
            );
        }
        Ok(())
    }
}

// Identical wire bytes, distinct persistent object byte positions. Padding is
// part of the object extent, not part of the canonical codec's maximum size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PaddedByte<const LAST: bool>(u8);
impl<const LAST: bool> Codec for PaddedByte<LAST> {
    const SCHEMA: u64 = 0x4849_4e4c_5042_0001;
    const MAX_SIZE: usize = 1;
    const FIXED_SIZE: Option<usize> = Some(1);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    const OBJECT_SIZE: Option<usize> = Some(8);
    const OBJECT_ALIGN: usize = 8;
    const OBJECT_CONTRACT: cdk_rsx_store::codec::ContractId = cdk_rsx_store::codec::object::hash(
        "test-padded-byte",
        Self::OBJECT_SIZE,
        Self::OBJECT_ALIGN,
    )
    .u64(LAST as u64)
    .child(Self::CONTRACT)
    .finish();
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        u8::decode(bytes).map(Self)
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        if out.len() != 8 {
            return Err(Error::Codec("padded byte object width"));
        }
        out.fill(0);
        out[if LAST { 7 } else { 0 }] = self.0;
        Ok(())
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != 8 {
            return Err(Error::Codec("padded byte object width"));
        }
        Ok(Self(bytes[if LAST { 7 } else { 0 }]))
    }
}

#[test]
fn padded_tuple_objects_can_exceed_wire_bound_inside_promoted_entries() -> Result<()> {
    type Value = (PaddedByte<false>,);
    assert!(Value::OBJECT_SIZE.unwrap() > Value::MAX_SIZE);
    assert!(InlineKey::OBJECT_SIZE.unwrap() + Value::OBJECT_SIZE.unwrap() <= 16);
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, HashMap::<InlineKey, Value>::new)
        })?;
        store.write(OWNER, |tx| {
            map.put(tx, key(0, 0), (PaddedByte(0),))?;
            map.put(tx, key(1, 1), (PaddedByte(255),))?;
            assert_eq!(
                map.replace(tx, key(0, 9), (PaddedByte(7),))?,
                Some((PaddedByte(0),))
            );
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            assert_eq!(map.get(read, &key(0, 0))?, Some((PaddedByte(7),)));
            assert_eq!(map.get(read, &key(1, 0))?, Some((PaddedByte(255),)));
            Ok(())
        })?;
        let actual = rows(&store, map)?;
        assert_eq!(actual.len(), 2);
        assert_eq!(
            actual
                .into_iter()
                .map(|(key, value)| (key.identity, value.0.0))
                .collect::<BTreeMap<_, _>>(),
            BTreeMap::from([(0, 7), (1, 255)])
        );
        assert_eq!(
            store.write(OWNER, |tx| map.take(tx, &key(1, 0)))?,
            Some((PaddedByte(255),))
        );
        assert_eq!(store.write(OWNER, |tx| map.clear_step(tx, 1))?, 1);

        // A larger ordinary tuple remains on the canonical external profile.
        type Large = (u8, u64, u8);
        assert!(Large::OBJECT_SIZE.unwrap() > Large::MAX_SIZE);
        zero_profile(placement, 0u8, (1u8, u64::MAX, 2u8), false)?;
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct GuardedObject(u32);
impl Codec for GuardedObject {
    const SCHEMA: u64 = 0x4849_4e4c_4756_0001;
    const MAX_SIZE: usize = 4;
    const FIXED_SIZE: Option<usize> = Some(4);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    const OBJECT_CONTRACT: cdk_rsx_store::codec::ContractId = cdk_rsx_store::codec::object::hash(
        "test-guarded-object",
        Self::OBJECT_SIZE,
        Self::OBJECT_ALIGN,
    )
    .child(Self::CONTRACT)
    .finish();
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(_: &[u8]) -> Result<Self> {
        Err(Error::Codec("canonical value decoder unavailable"))
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        (self.0 ^ 0x5a5a_a5a5).encode_fixed(out)
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        let value = u32::decode(bytes)? ^ 0x5a5a_a5a5;
        if value == u32::MAX {
            return Err(Error::Codec("old object value must not be decoded"));
        }
        Ok(Self(value))
    }
}

#[test]
fn promotion_copies_object_bytes_without_decoding_the_old_value() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, HashMap::<InlineKey, GuardedObject>::new)
        })?;
        store.write(OWNER, |tx| {
            map.put(tx, key(0, 0), GuardedObject(u32::MAX))?;
            map.put(tx, key(1, 1), GuardedObject(7))
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            assert!(map.contains_key(read, &key(0, 0))?);
            assert_eq!(map.get(read, &key(1, 0))?, Some(GuardedObject(7)));
            assert_eq!(
                map.get(read, &key(0, 0)),
                Err(Error::Codec("old object value must not be decoded"))
            );
            Ok(())
        })?;
        store.write(OWNER, |tx| map.put(tx, key(0, 99), GuardedObject(9)))?;
        assert_eq!(
            rows(&store, map)?
                .into_iter()
                .map(|(key, value)| (key.identity, value.0))
                .collect::<BTreeMap<_, _>>(),
            BTreeMap::from([(0, 9), (1, 7)])
        );
        store.write(OWNER, |tx| map.put(tx, key(2, 2), GuardedObject(u32::MAX)))?;
        assert!(store.write(OWNER, |tx| map.remove(tx, &key(2, 0)))?);
        assert_eq!(store.write(OWNER, |tx| map.clear_step(tx, 10))?, 2);
        store.write(OWNER, |tx| map.put(tx, key(8, 8), GuardedObject(u32::MAX)))?;
        assert_eq!(store.write(OWNER, |tx| map.clear_step(tx, 1))?, 1);
    }
    Ok(())
}

#[test]
fn equal_wire_contracts_do_not_hide_different_inline_object_layouts() -> Result<()> {
    type First = HashMap<InlineKey, (PaddedByte<false>,)>;
    type Last = HashMap<InlineKey, (PaddedByte<true>,)>;
    assert_eq!(PaddedByte::<false>::SCHEMA, PaddedByte::<true>::SCHEMA);
    assert_eq!(PaddedByte::<false>::CONTRACT, PaddedByte::<true>::CONTRACT);
    assert_ne!(
        PaddedByte::<false>::OBJECT_CONTRACT,
        PaddedByte::<true>::OBJECT_CONTRACT
    );
    assert_ne!(First::SCHEMA, Last::SCHEMA);
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let (first, last) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| Ok((First::new(tx)?, Last::new(tx)?)))
        })?;
        store.write(OWNER, |tx| {
            first.put(tx, key(0, 0), (PaddedByte(19),))?;
            last.put(tx, key(0, 0), (PaddedByte(23),))
        })?;
        let store = Store::open(store.into_memory())?;
        assert_eq!(
            store.read(OWNER, |read| Last::from_id(first.id())
                .get(read, &key(0, 0))),
            Err(Error::SchemaMismatch)
        );
        assert_eq!(
            store.read(OWNER, |read| First::from_id(last.id())
                .get(read, &key(0, 0))),
            Err(Error::SchemaMismatch)
        );
        assert_eq!(
            store.read(OWNER, |read| first.get(read, &key(0, 0)))?,
            Some((PaddedByte(19),))
        );
        assert_eq!(
            store.read(OWNER, |read| last.get(read, &key(0, 0)))?,
            Some((PaddedByte(23),))
        );
    }
    Ok(())
}

#[test]
fn bounded_bytes_and_strings_use_their_fixed_object_profiles() -> Result<()> {
    use cdk_rsx_store::codec::{BoundedBytes, BoundedString};
    type Bytes = BoundedBytes<4>;
    type Text = BoundedString<8>;
    assert_eq!(Bytes::FIXED_SIZE, None);
    assert_eq!(Text::FIXED_SIZE, None);
    assert_eq!(Bytes::OBJECT_SIZE.unwrap() + u64::OBJECT_SIZE.unwrap(), 16);
    assert_eq!(
        InlineKey::OBJECT_SIZE.unwrap() + Text::OBJECT_SIZE.unwrap(),
        14
    );
    let keys: [&[u8]; 4] = [&[], &[0], &[0, 1, 2, 3], &[255]];
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let (bytes, strings) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let bytes = HashMap::<Bytes, u64>::new(tx)?;
                let strings = HashMap::<InlineKey, Text>::new(tx)?;
                for (index, key) in keys.iter().enumerate() {
                    bytes.put(tx, Bytes::new(key)?, index as u64)?;
                }
                strings.put(tx, key(0, 0), Text::new("")?)?;
                strings.put(tx, key(1, 1), Text::new("12345678")?)?;
                Ok((bytes, strings))
            })
        })?;
        store = Store::open(store.into_memory())?;
        for (identity, replacement, previous) in [
            (0, "a", ""),
            (0, "abcdefgh", "a"),
            (1, "", "12345678"),
            (0, "xy", "abcdefgh"),
        ] {
            assert_eq!(
                store.write(OWNER, |tx| strings.replace(
                    tx,
                    key(identity, 99),
                    Text::new(replacement)?
                ))?,
                Some(Text::new(previous)?)
            );
        }
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            for (index, key) in keys.iter().enumerate() {
                assert_eq!(bytes.get(read, &Bytes::new(key)?)?, Some(index as u64));
            }
            assert_eq!(bytes.get(read, &Bytes::new([0, 1])?)?, None);
            assert_eq!(strings.get(read, &key(0, 0))?, Some(Text::new("xy")?));
            assert_eq!(strings.get(read, &key(1, 0))?, Some(Text::new("")?));
            Ok(())
        })?;
        let actual_bytes = rows(&store, bytes)?;
        assert_eq!(actual_bytes.len(), keys.len());
        assert_eq!(
            actual_bytes
                .into_iter()
                .map(|(key, value)| (key.as_slice().to_vec(), value))
                .collect::<BTreeMap<_, _>>(),
            keys.iter()
                .enumerate()
                .map(|(index, key)| (key.to_vec(), index as u64))
                .collect()
        );
        let actual_strings = rows(&store, strings)?;
        assert_eq!(actual_strings.len(), 2);
        assert_eq!(
            actual_strings
                .into_iter()
                .map(|(key, value)| {
                    assert_eq!(key.decoration, key.identity);
                    (key.identity, value.into_string())
                })
                .collect::<BTreeMap<_, _>>(),
            BTreeMap::from([(0, "xy".into()), (1, "".into())])
        );
    }
    Ok(())
}
