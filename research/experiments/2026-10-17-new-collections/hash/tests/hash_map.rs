//! Persistent hash collections against independent models, on both backings.
use cdk_rsx_collections::{
    blob::Blob,
    hash_map::{HashMap, HashSet},
    hashing::StableHash,
};
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, Result, Storage, Store, StoreRead, StoreWrite, VecMemory,
    codec::{BoundedString, BoundedVec},
};
use std::collections::{BTreeMap, BTreeSet};

const OWNER: OwnerId = OwnerId(181);
type Image = HybridMemory<VecMemory, VecMemory>;
type Text = BoundedString<1024>;

fn fresh() -> Result<Store<Image>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}
fn text(value: impl Into<String>) -> Text {
    Text::new(value.into()).unwrap()
}
fn entries<V: Codec>(store: &Store<Image>, map: HashMap<u64, V>) -> Result<BTreeMap<u64, V>> {
    store.read(OWNER, |read| {
        let mut cursor = map.cursor(read)?;
        let mut rows = BTreeMap::new();
        while let Some((key, value)) = cursor.next(read)? {
            assert!(rows.insert(key, value).is_none(), "cursor duplicated a key");
        }
        assert_eq!(rows.len() as u64, map.len(read)?);
        Ok(rows)
    })
}

#[test]
fn model_trace_survives_growth_deletion_and_reopen() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, HashMap::<u64, Text>::new)
        })?;
        let mut model = BTreeMap::new();
        // More than one thousand live keys forces growth; subsequent churn
        // exercises old and newly created buckets without assuming geometry.
        store.write(OWNER, |tx| {
            for key in 0..1_537 {
                let value = text(format!("initial:{key}"));
                assert_eq!(map.swap(tx, key, value.clone())?, None);
                model.insert(key, value);
            }
            Ok(())
        })?;
        assert_eq!(entries(&store, map)?, model);
        let mut random = 0x9e37_79b9_7f4a_7c15u64;
        for step in 0..2_000u64 {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            let key = random % 2_049;
            let value = text(format!(
                "{step}:{}",
                "x".repeat((random >> 32) as usize % 900)
            ));
            match (random >> 24) % 5 {
                0 => assert_eq!(
                    store.write(OWNER, |tx| map.take(tx, &key))?,
                    model.remove(&key)
                ),
                1 => assert_eq!(
                    store.write(OWNER, |tx| map.remove(tx, &key))?,
                    model.remove(&key).is_some()
                ),
                2 => assert_eq!(
                    store.write(OWNER, |tx| map.swap(tx, key, value.clone()))?,
                    model.insert(key, value)
                ),
                _ => {
                    store.write(OWNER, |tx| map.put(tx, key, value.clone()))?;
                    model.insert(key, value);
                }
            }
            if step % 173 == 0 {
                store = Store::open(store.into_memory())?;
                assert_eq!(entries(&store, map)?, model);
                assert_eq!(
                    store.read(OWNER, |r| map.get(r, &key))?,
                    model.get(&key).cloned()
                );
            }
        }
        assert_eq!(entries(&store, map)?, model);
        assert_eq!(store.read(OWNER, |r| r.storage(map.id()))?, placement);
    }
    Ok(())
}

// No Ord implementation: identity and hashing are independent of key encoding.
#[derive(Clone, Debug)]
struct CollisionKey {
    identity: u64,
    decoration: u64,
}
impl PartialEq for CollisionKey {
    fn eq(&self, other: &Self) -> bool {
        self.identity == other.identity
    }
}
impl Eq for CollisionKey {}
impl Codec for CollisionKey {
    const SCHEMA: u64 = 0x1810_0000_0000_0001;
    const MAX_SIZE: usize = 16;
    const FIXED_SIZE: Option<usize> = Some(16);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.identity.encode(out)?;
        self.decoration.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != 16 {
            return Err(Error::Codec("collision key length"));
        }
        Ok(Self {
            identity: u64::decode(&bytes[..8])?,
            decoration: u64::decode(&bytes[8..])?,
        })
    }
}
impl StableHash for CollisionKey {
    const HASH_SCHEMA: u64 = 0x1810_0000_0000_0002;
    fn stable_hash(&self) -> Result<u64> {
        Ok(0x1234)
    }
}
fn collision(identity: u64, decoration: u64) -> CollisionKey {
    CollisionKey {
        identity,
        decoration,
    }
}

#[derive(Debug, PartialEq, Eq)]
struct ClusterKey(u64);
impl Codec for ClusterKey {
    const SCHEMA: u64 = u64::SCHEMA;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        u64::decode(bytes).map(Self)
    }
}
impl StableHash for ClusterKey {
    const HASH_SCHEMA: u64 = 0x1810_0000_0000_0003;
    fn stable_hash(&self) -> Result<u64> {
        Ok(self.0 << 56)
    }
}

#[test]
fn long_shared_hash_prefix_grows_locally_and_hash_contract_is_persisted() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, HashMap::<ClusterKey, u64>::new)
        })?;
        store.write(OWNER, |tx| {
            // 65 distinct hashes share 56 low bits, exercising near-maximum
            // depth rather than only broad, evenly distributed growth.
            for key in 0..65 {
                map.put(tx, ClusterKey(key), key * 3)?;
            }
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            for key in 0..65 {
                assert_eq!(map.get(r, &ClusterKey(key))?, Some(key * 3));
            }
            // Same key codec bytes, different hash algorithm: never reopen a
            // persisted index under a changed routing contract.
            assert_eq!(
                HashMap::<u64, u64>::from_id(map.id()).get(r, &1),
                Err(Error::SchemaMismatch)
            );
            Ok(())
        })?;
        store.write(OWNER, |tx| {
            for key in 0..65 {
                assert_eq!(map.take(tx, &ClusterKey(key))?, Some(key * 3));
            }
            assert!(map.is_empty(tx)?);
            map.put(tx, ClusterKey(64), 9)
        })?;
        assert_eq!(store.read(OWNER, |r| map.get(r, &ClusterKey(64)))?, Some(9));
    }
    Ok(())
}

#[test]
fn exact_hash_collisions_use_equality_without_ordering() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, HashMap::<CollisionKey, u64>::new)
        })?;
        store.write(OWNER, |tx| {
            for key in 0..257 {
                assert_eq!(map.swap(tx, collision(key, key + 10), key * 7)?, None);
            }
            // Equal keys may have distinct canonical encodings. Equality still
            // selects one entry, and replacement preserves its original key.
            assert_eq!(map.swap(tx, collision(128, 9_999), 42)?, Some(896));
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            assert_eq!(map.len(r)?, 257);
            for key in 0..257 {
                assert_eq!(
                    map.get(r, &collision(key, 0))?,
                    Some(if key == 128 { 42 } else { key * 7 })
                );
            }
            let (saved, value) = map.get_key_value(r, &collision(128, 1))?.unwrap();
            assert_eq!((saved.decoration, value), (138, 42));
            assert!(!map.contains_key(r, &collision(999, 0))?);
            Ok(())
        })?;
        for key in (0..257).step_by(2) {
            assert!(store.write(OWNER, |tx| map.remove(tx, &collision(key, 0)))?);
        }
        store.read(OWNER, |r| {
            for key in 0..257 {
                assert_eq!(map.contains_key(r, &collision(key, 0))?, key % 2 == 1);
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn replace_edit_and_upsert_have_distinct_missing_key_semantics() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, HashMap::<u64, Text>::new)
        })?;
        assert_eq!(
            store.write(OWNER, |tx| map.replace(tx, 7, text("absent")))?,
            None
        );
        assert_eq!(
            store.write(OWNER, |tx| map.edit(tx, &7, |_| -> Result<()> {
                panic!("missing entry called edit")
            }))?,
            None
        );
        assert!(store.write(OWNER, |tx| map.upsert(tx, 7, |old| {
            assert_eq!(old, None);
            Ok(text("short"))
        }))?);
        assert_eq!(
            store.write(OWNER, |tx| map.replace(tx, 7, text("r".repeat(1_024))))?,
            Some(text("short"))
        );
        assert_eq!(
            store.write(OWNER, |tx| map.edit(tx, &7, |value| {
                let old_len = value.as_str().len();
                *value = text("tiny");
                Ok(old_len)
            }))?,
            Some(1_024)
        );
        assert!(!store.write(OWNER, |tx| map.upsert(tx, 7, |old| {
            assert_eq!(old, Some(text("tiny")));
            Ok(text("finished"))
        }))?);
        store = Store::open(store.into_memory())?;
        assert_eq!(
            entries(&store, map)?,
            BTreeMap::from([(7, text("finished"))])
        );
    }
    Ok(())
}

#[test]
fn colliding_entries_cross_pool_and_ordinary_allocation_sizes() -> Result<()> {
    type Wide = BoundedString<4096>;
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, HashMap::<CollisionKey, Wide>::new)
        })?;
        let mut expected = BTreeMap::new();
        store.write(OWNER, |tx| {
            // One exact-hash chain mixes pooled and ordinary allocations.
            // Replacements below cover its head, middle and tail links.
            for key in 1..=5 {
                let value = Wide::new(if key % 2 == 0 {
                    "L".repeat(3_000)
                } else {
                    format!("small:{key}")
                })?;
                map.put(tx, collision(key, key + 10), value.clone())?;
                expected.insert(key, value);
            }
            Ok(())
        })?;
        for (key, size) in [(1, 3_001), (3, 3_003), (5, 3_005), (2, 2), (4, 4), (3, 3)] {
            let mut stale = store.read(OWNER, |r| map.cursor(r))?;
            let value = Wide::new("R".repeat(size))?;
            assert_eq!(
                store.write(OWNER, |tx| map.replace(
                    tx,
                    collision(key, 999),
                    value.clone()
                ))?,
                expected.insert(key, value)
            );
            assert_eq!(
                store.read(OWNER, |r| stale.next(r)),
                Err(Error::StaleCursor)
            );
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |r| {
                for (&key, value) in &expected {
                    assert_eq!(map.get(r, &collision(key, 0))?.as_ref(), Some(value));
                }
                let mut cursor = map.cursor(r)?;
                let mut actual = BTreeMap::new();
                while let Some((key, value)) = cursor.next(r)? {
                    assert_eq!(key.decoration, key.identity + 10);
                    assert!(actual.insert(key.identity, value).is_none());
                }
                assert_eq!(actual, expected);
                Ok(())
            })?;
        }
        for key in [3, 5, 1, 4, 2] {
            let mut stale = store.read(OWNER, |r| map.cursor(r))?;
            assert_eq!(
                store.write(OWNER, |tx| map.take(tx, &collision(key, 0)))?,
                expected.remove(&key)
            );
            assert_eq!(
                store.read(OWNER, |r| stale.next_key(r)),
                Err(Error::StaleCursor)
            );
            store = Store::open(store.into_memory())?;
            assert_eq!(store.read(OWNER, |r| map.len(r))?, expected.len() as u64);
            store.read(OWNER, |r| {
                for (&key, value) in &expected {
                    assert_eq!(map.get(r, &collision(key, 0))?.as_ref(), Some(value));
                }
                Ok(())
            })?;
        }
        assert!(store.read(OWNER, |r| map.is_empty(r))?);
        store.write(OWNER, |tx| {
            map.put(tx, collision(6, 16), Wide::new("reused")?)
        })?;
        assert_eq!(
            store.read(OWNER, |r| map.get(r, &collision(6, 0)))?,
            Some(Wide::new("reused")?)
        );
    }
    Ok(())
}

#[test]
fn bounded_clear_makes_progress_and_zero_budget_preserves_cursor() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = HashMap::<u64, u64>::new(tx)?;
                for key in 0..1_025 {
                    map.put(tx, key, key + 1)?;
                }
                Ok(map)
            })
        })?;
        let mut cursor = store.read(OWNER, |r| map.cursor(r))?;
        assert_eq!(store.write(OWNER, |tx| map.clear_step(tx, 0))?, 0);
        assert!(store.read(OWNER, |r| cursor.next(r))?.is_some());
        assert_eq!(store.write(OWNER, |tx| map.clear_step(tx, 1))?, 1);
        assert_eq!(
            store.read(OWNER, |r| cursor.next(r)),
            Err(Error::StaleCursor)
        );
        let mut remaining = 1_024;
        for budget in [1, 7, 64].into_iter().cycle().take(100) {
            let removed = store.write(OWNER, |tx| map.clear_step(tx, budget))?;
            assert!(removed <= budget as u64);
            assert!(removed > 0 || remaining == 0);
            remaining -= removed;
            assert_eq!(store.read(OWNER, |r| map.len(r))?, remaining);
            if remaining == 0 {
                break;
            }
            store = Store::open(store.into_memory())?;
        }
        assert_eq!(remaining, 0);
        assert_eq!(store.write(OWNER, |tx| map.clear_step(tx, 1))?, 0);
        store.write(OWNER, |tx| map.put(tx, 42, 84))?;
        assert_eq!(entries(&store, map)?, BTreeMap::from([(42, 84)]));
    }
    Ok(())
}

#[test]
fn cursors_reopen_without_change_but_reject_mutation_owner_and_foreign_store() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = HashMap::<u64, u64>::new(tx)?;
                for key in 0..200 {
                    map.put(tx, key, key * 2)?;
                }
                Ok(map)
            })
        })?;
        let mut cursor = store.read(OWNER, |r| map.cursor(r))?;
        let mut found = BTreeSet::new();
        let (key, value) = store.read(OWNER, |r| cursor.next(r))?.unwrap();
        assert_eq!(value, key * 2);
        found.insert(key);
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            while let Some(key) = cursor.next_key(r)? {
                assert!(found.insert(key));
            }
            Ok(())
        })?;
        assert_eq!(found, (0..200).collect());
        let mut wrong_owner = store.read(OWNER, |r| map.cursor(r))?;
        assert_eq!(
            store.read(OwnerId(999), |r| wrong_owner.next(r)),
            Err(Error::WrongOwner)
        );
        let mut foreign = store.read(OWNER, |r| map.cursor(r))?;
        let other = fresh()?;
        assert_eq!(
            other.read(OWNER, |r| foreign.next(r)),
            Err(Error::WrongStore)
        );
        let mut cursor = store.read(OWNER, |r| map.cursor(r))?;
        assert!(store.read(OWNER, |r| cursor.next(r))?.is_some());
        store.write(OWNER, |tx| map.put(tx, 17, 4_000))?;
        assert_eq!(
            store.read(OWNER, |r| cursor.next_key(r)),
            Err(Error::StaleCursor)
        );
        let mut retired_cursor = store.read(OWNER, |r| map.cursor(r))?;
        store.write(OWNER, |tx| map.dispose(tx))?;
        assert_eq!(
            store.read(OWNER, |r| retired_cursor.next(r)),
            Err(Error::Retired)
        );
    }
    Ok(())
}

#[test]
fn blob_reference_multiplicity_survives_replacement_take_clear_and_disposal() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let other = if placement == Storage::Retained {
            Storage::Stable
        } else {
            Storage::Retained
        };
        let (map, a, b) = store.write(OWNER, |tx| {
            let map = tx.with_storage(placement, HashMap::<u64, Blob>::new)?;
            let a = tx.with_storage(other, |tx| Blob::new(tx, b"first"))?;
            let b = tx.with_storage(other, |tx| Blob::new(tx, b"replacement"))?;
            for key in 0..40 {
                map.put(tx, key, a)?;
            }
            map.put(tx, 2, a)?; // Replacement by the same identity is not a new edge.
            Ok((map, a, b))
        })?;
        assert_eq!(store.read(OWNER, |r| r.inbound_refs(a.resource_id()))?, 40);
        store.write(OWNER, |tx| map.put(tx, 2, b))?;
        assert_eq!(
            store
                .write(OWNER, |tx| map.take(tx, &3))?
                .unwrap()
                .resource_id(),
            a.resource_id()
        );
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            assert_eq!(r.inbound_refs(a.resource_id())?, 38);
            assert_eq!(r.inbound_refs(b.resource_id())?, 1);
            Ok(())
        })?;
        while store.read(OWNER, |r| map.len(r))? != 0 {
            store.write(OWNER, |tx| map.clear_step(tx, 3))?;
        }
        store.read(OWNER, |r| {
            assert_eq!(r.inbound_refs(a.resource_id())?, 0);
            assert_eq!(r.inbound_refs(b.resource_id())?, 0);
            assert_eq!(a.len(r)?, 5);
            Ok(())
        })?;
        store.write(OWNER, |tx| {
            map.put(tx, 1, a)?;
            map.put(tx, 2, a)?;
            map.dispose(tx)
        })?;
        for _ in 0..1_000 {
            if store.stats()?.retired_resources == 0 {
                break;
            }
            store.write(OWNER, |tx| tx.reclaim_step(4))?;
        }
        assert_eq!(store.stats()?.retired_resources, 0);
        assert!(matches!(
            store.read(OWNER, |r| a.len(r)),
            Err(Error::Retired | Error::StaleHandle)
        ));
        assert_eq!(store.read(OWNER, |r| b.len(r))?, 11);
    }
    Ok(())
}

#[test]
fn in_place_value_resize_moves_reference_ledger_without_losing_old_edges() -> Result<()> {
    type Handles = BoundedVec<Blob, 4>;
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let (map, a, b) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = HashMap::<u64, Handles>::new(tx)?;
                let a = Blob::new(tx, b"first")?;
                let b = Blob::new(tx, b"second")?;
                map.put(tx, 7, Handles::new(vec![a, b])?)?;
                Ok((map, a, b))
            })
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            assert_eq!(r.inbound_refs(a.resource_id())?, 1);
            assert_eq!(r.inbound_refs(b.resource_id())?, 1);
            Ok(())
        })?;
        let mut previous = vec![a.resource_id(), b.resource_id()];
        // Each replacement fits the original allocation. Changing encoded
        // value width moves the ledger, so old edges must be captured before
        // writeback. The repeated b also exercises reference multiplicity.
        for (next, a_refs, b_refs) in [(vec![a], 1, 0), (vec![b, b], 0, 2), (vec![], 0, 0)] {
            let expected: Vec<_> = next.iter().map(|blob| blob.resource_id()).collect();
            let old = store
                .write(OWNER, |tx| map.replace(tx, 7, Handles::new(next)?))?
                .unwrap();
            assert_eq!(
                old.iter()
                    .map(|blob| blob.resource_id())
                    .collect::<Vec<_>>(),
                previous
            );
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |r| {
                assert_eq!(r.inbound_refs(a.resource_id())?, a_refs);
                assert_eq!(r.inbound_refs(b.resource_id())?, b_refs);
                assert_eq!(
                    map.get(r, &7)?
                        .unwrap()
                        .iter()
                        .map(|blob| blob.resource_id())
                        .collect::<Vec<_>>(),
                    expected
                );
                assert_eq!(a.len(r)?, 5);
                assert_eq!(b.len(r)?, 6);
                Ok(())
            })?;
            previous = expected;
        }
        assert!(store.write(OWNER, |tx| map.remove(tx, &7))?);
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            assert!(map.is_empty(r)?);
            assert_eq!(r.inbound_refs(a.resource_id())?, 0);
            assert_eq!(r.inbound_refs(b.resource_id())?, 0);
            assert_eq!(a.len(r)?, 5);
            assert_eq!(b.len(r)?, 6);
            Ok(())
        })?;
    }
    Ok(())
}

#[derive(Debug)]
struct RefKey {
    identity: u64,
    blob: Blob,
}
impl PartialEq for RefKey {
    fn eq(&self, other: &Self) -> bool {
        self.identity == other.identity
    }
}
impl Eq for RefKey {}
impl Codec for RefKey {
    const SCHEMA: u64 = 0x1810_0000_0000_0004;
    const MAX_SIZE: usize = 8 + Blob::MAX_SIZE;
    const FIXED_SIZE: Option<usize> = Some(Self::MAX_SIZE);
    const REFERENCE_DEPTH: Option<u32> = Blob::REFERENCE_DEPTH;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.identity.encode(out)?;
        self.blob.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::MAX_SIZE {
            return Err(Error::Codec("reference key length"));
        }
        Ok(Self {
            identity: u64::decode(&bytes[..8])?,
            blob: Blob::decode(&bytes[8..])?,
        })
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(cdk_rsx_store::ResourceId)) {
        self.blob.visit_references(visitor);
    }
}
impl StableHash for RefKey {
    const HASH_SCHEMA: u64 = 0x1810_0000_0000_0005;
    fn stable_hash(&self) -> Result<u64> {
        Ok(self.identity)
    }
}

#[test]
fn preserving_equal_key_also_preserves_its_reference_edges() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let (map, a, b) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = HashMap::<RefKey, u64>::new(tx)?;
                let a = Blob::new(tx, b"original key")?;
                let b = Blob::new(tx, b"supplied equal key")?;
                map.put(
                    tx,
                    RefKey {
                        identity: 1,
                        blob: a,
                    },
                    10,
                )?;
                assert_eq!(
                    map.swap(
                        tx,
                        RefKey {
                            identity: 1,
                            blob: b
                        },
                        20
                    )?,
                    Some(10)
                );
                assert_eq!(
                    map.replace(
                        tx,
                        RefKey {
                            identity: 1,
                            blob: b
                        },
                        30
                    )?,
                    Some(20)
                );
                Ok((map, a, b))
            })
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            assert_eq!(r.inbound_refs(a.resource_id())?, 1);
            assert_eq!(r.inbound_refs(b.resource_id())?, 0);
            let (key, value) = map
                .get_key_value(
                    r,
                    &RefKey {
                        identity: 1,
                        blob: b,
                    },
                )?
                .unwrap();
            assert_eq!(key.blob.resource_id(), a.resource_id());
            assert_eq!(value, 30);
            Ok(())
        })?;
        assert!(store.write(OWNER, |tx| map.remove(
            tx,
            &RefKey {
                identity: 1,
                blob: b
            }
        ))?);
        assert_eq!(store.read(OWNER, |r| r.inbound_refs(a.resource_id()))?, 0);
    }
    Ok(())
}

#[test]
fn duplicate_set_key_does_not_pin_supplied_representative() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let (set, a, b) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let set = HashSet::<RefKey>::new(tx)?;
                let a = Blob::new(tx, b"saved")?;
                let b = Blob::new(tx, b"not saved")?;
                assert!(set.insert(
                    tx,
                    RefKey {
                        identity: 1,
                        blob: a
                    }
                )?);
                assert!(!set.insert(
                    tx,
                    RefKey {
                        identity: 1,
                        blob: b
                    }
                )?);
                Ok((set, a, b))
            })
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            assert_eq!(r.inbound_refs(a.resource_id())?, 1);
            assert_eq!(r.inbound_refs(b.resource_id())?, 0);
            assert_eq!(
                set.get(
                    r,
                    &RefKey {
                        identity: 1,
                        blob: b
                    }
                )?
                .unwrap()
                .blob
                .resource_id(),
                a.resource_id()
            );
            Ok(())
        })?;
        assert!(store.write(OWNER, |tx| set.remove(
            tx,
            &RefKey {
                identity: 1,
                blob: b
            }
        ))?);
        assert_eq!(store.read(OWNER, |r| r.inbound_refs(a.resource_id()))?, 0);
        assert_eq!(store.read(OWNER, |r| b.len(r))?, 9);
    }
    Ok(())
}

#[test]
fn set_preserves_representatives_and_matches_membership_model() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let set = store.write(OWNER, |tx| {
            tx.with_storage(placement, HashSet::<CollisionKey>::new)
        })?;
        store.write(OWNER, |tx| {
            for key in 0..129 {
                assert!(set.insert(tx, collision(key, key + 5))?);
            }
            assert!(!set.insert(tx, collision(17, 4_000))?);
            Ok(())
        })?;
        let mut unchanged = store.read(OWNER, |r| set.cursor(r))?;
        assert!(!store.write(OWNER, |tx| set.insert(tx, collision(17, 9_999)))?);
        assert!(store.read(OWNER, |r| unchanged.next(r))?.is_some());
        assert_eq!(
            store
                .read(OWNER, |r| set.get(r, &collision(17, 0)))?
                .unwrap()
                .decoration,
            22
        );
        assert_eq!(
            store
                .write(OWNER, |tx| set.take(tx, &collision(17, 0)))?
                .unwrap()
                .decoration,
            22
        );
        assert_eq!(
            store.write(OWNER, |tx| set.take(tx, &collision(17, 0)))?,
            None
        );
        let mut expected: BTreeSet<_> = (0..129).filter(|key| *key != 17).collect();
        for key in (0..129).step_by(3) {
            assert_eq!(
                store.write(OWNER, |tx| set.remove(tx, &collision(key, 0)))?,
                expected.remove(&key)
            );
        }
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            let mut cursor = set.cursor(r)?;
            let mut actual = BTreeSet::new();
            while let Some(key) = cursor.next(r)? {
                assert!(actual.insert(key.identity));
            }
            assert_eq!(actual, expected);
            assert_eq!(set.len(r)?, expected.len() as u64);
            for key in 0..140 {
                assert_eq!(
                    set.contains(r, &collision(key, 0))?,
                    expected.contains(&key)
                );
            }
            Ok(())
        })?;
        assert_eq!(store.write(OWNER, |tx| set.clear_step(tx, 0))?, 0);
        while !store.read(OWNER, |r| set.is_empty(r))? {
            assert_eq!(store.write(OWNER, |tx| set.clear_step(tx, 1))?, 1);
        }
        assert!(store.write(OWNER, |tx| set.insert(tx, collision(1, 2)))?);
    }
    Ok(())
}

#[test]
fn handles_reject_wrong_owner_schema_and_store() -> Result<()> {
    let mut store = fresh()?;
    let map = store.write(OWNER, |tx| HashMap::<u64, u64>::new(tx))?;
    store.write(OWNER, |tx| map.put(tx, 1, 2))?;
    assert_eq!(
        store.read(OwnerId(999), |r| map.get(r, &1)),
        Err(Error::WrongOwner)
    );
    assert_eq!(
        store.read(OWNER, |r| HashMap::<u64, u32>::from_id(map.id()).get(r, &1)),
        Err(Error::SchemaMismatch)
    );
    assert_eq!(
        fresh()?.read(OWNER, |r| map.get(r, &1)),
        Err(Error::WrongStore)
    );
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CountedValue(u64);
static VALUE_DECODES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
impl Codec for CountedValue {
    const SCHEMA: u64 = 0x4841_5348_4445_434f;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        VALUE_DECODES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Ok(Self(u64::decode(bytes)?))
    }
}

#[test]
fn insert_reports_cardinality_without_decoding_old_values() -> Result<()> {
    use std::sync::atomic::Ordering::Relaxed;
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, HashMap::<u64, CountedValue>::new)
        })?;
        VALUE_DECODES.store(0, Relaxed);
        store.write(OWNER, |tx| {
            assert!(map.insert(tx, 1, CountedValue(10))?);
            assert!(!map.insert(tx, 1, CountedValue(20))?);
            map.put(tx, 1, CountedValue(30))?;
            assert_eq!(VALUE_DECODES.load(Relaxed), 0);
            assert_eq!(map.swap(tx, 1, CountedValue(40))?, Some(CountedValue(30)));
            assert_eq!(VALUE_DECODES.load(Relaxed), 1);
            assert!(!map.upsert(tx, 1, |old| {
                assert_eq!(old, Some(CountedValue(40)));
                Ok(CountedValue(50))
            })?);
            assert_eq!(VALUE_DECODES.load(Relaxed), 2);
            assert!(map.upsert(tx, 2, |old| {
                assert_eq!(old, None);
                Ok(CountedValue(60))
            })?);
            assert_eq!(VALUE_DECODES.load(Relaxed), 2);
            assert_eq!(map.len(tx)?, 2);
            Ok(())
        })?;
    }
    Ok(())
}
