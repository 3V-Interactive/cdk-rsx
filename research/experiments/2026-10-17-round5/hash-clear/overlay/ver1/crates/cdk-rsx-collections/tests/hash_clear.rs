//! Bounded structural clearing against existing cursor order and ownership.
mod support;

use cdk_rsx_collections::{Cell, HashMap, HashSet, hashing::StableHash};
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, Result, Storage, Store, StoreRead, StoreWrite, VecMemory,
};

const OWNER: OwnerId = OwnerId(855);
type Backing = HybridMemory<VecMemory, VecMemory>;

fn store() -> Result<Store<Backing>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}

#[derive(Debug, PartialEq, Eq)]
struct Key<const MODE: u8>(u64);
impl<const MODE: u8> Codec for Key<MODE> {
    const SCHEMA: u64 = 0x4841_5348_434c_0000 | MODE as u64;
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
impl<const MODE: u8> StableHash for Key<MODE> {
    const HASH_SCHEMA: u64 = Self::SCHEMA;
    fn stable_hash(&self) -> Result<u64> {
        match MODE {
            1 => Ok(0),
            2 => Ok(self.0 << 56),
            _ => self.0.stable_hash(),
        }
    }
}

fn map_order<const MODE: u8>(
    store: &Store<Backing>,
    map: HashMap<Key<MODE>, u64>,
) -> Result<Vec<u64>> {
    store.read(OWNER, |read| {
        let mut out = Vec::new();
        let mut cursor = map.cursor(read)?;
        while let Some((key, value)) = cursor.next(read)? {
            assert_eq!(value, key.0 * 17);
            out.push(key.0);
        }
        assert_eq!(out.len() as u64, map.len(read)?);
        Ok(out)
    })
}

fn set_order<const MODE: u8>(store: &Store<Backing>, set: HashSet<Key<MODE>>) -> Result<Vec<u64>> {
    store.read(OWNER, |read| {
        let mut out = Vec::new();
        let mut cursor = set.cursor(read)?;
        while let Some(key) = cursor.next(read)? {
            out.push(key.0);
        }
        assert_eq!(out.len() as u64, set.len(read)?);
        Ok(out)
    })
}

fn order_trace<const MODE: u8>(count: u64) -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (map, set) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = HashMap::<Key<MODE>, u64>::new(tx)?;
                let set = HashSet::<Key<MODE>>::new(tx)?;
                for key in (0..count).rev() {
                    map.put(tx, Key(key), key * 17)?;
                    set.insert(tx, Key(key))?;
                }
                Ok((map, set))
            })
        })?;
        let map_id = map.id();
        let set_id = set.id();
        for budget in [0, 1, 2, 15, 16, 17, 31, 67, usize::MAX] {
            let before_map = map_order(&store, map)?;
            let before_set = set_order(&store, set)?;
            let removed = before_map.len().min(budget);
            assert_eq!(
                store.write(OWNER, |tx| map.clear_step(tx, budget))?,
                removed as u64
            );
            assert_eq!(
                store.write(OWNER, |tx| set.clear_step(tx, budget))?,
                before_set.len().min(budget) as u64
            );
            store = Store::open(store.into_memory())?;
            assert_eq!(map_order(&store, map)?, before_map[removed..]);
            assert_eq!(
                set_order(&store, set)?,
                before_set[before_set.len().min(budget)..]
            );
            assert_eq!(map.id(), map_id);
            assert_eq!(set.id(), set_id);
        }
        store.write(OWNER, |tx| {
            assert!(map.is_empty(tx)?);
            assert!(set.is_empty(tx)?);
            assert!(tx.meta(map_id)?.root.is_none());
            assert!(tx.meta(set_id)?.root.is_none());
            map.put(tx, Key(7), 119)?;
            set.insert(tx, Key(7))?;
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        assert_eq!(store.read(OWNER, |r| map.get(r, &Key(7)))?, Some(119));
        assert!(store.read(OWNER, |r| set.contains(r, &Key(7)))?);
    }
    Ok(())
}

#[test]
fn clear_preserves_cursor_suffix_across_leaves_collision_heads_and_deep_paths() -> Result<()> {
    order_trace::<0>(1537)?;
    order_trace::<1>(97)?;
    // 56 shared low hash bits force16 node levels including the root. At most
    //16 distinct hashes can share60 bits, so another split is unnecessary.
    order_trace::<2>(65)
}

#[test]
fn nonempty_clear_stales_cursors_and_zero_or_empty_clear_preserves_revision() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (map, set) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = HashMap::<u64, u64>::new(tx)?;
                let set = HashSet::<u64>::new(tx)?;
                for key in 0..40 {
                    map.put(tx, key, key)?;
                    set.insert(tx, key)?;
                }
                Ok((map, set))
            })
        })?;
        let mut map_cursor = store.read(OWNER, |r| map.cursor(r))?;
        let mut set_cursor = store.read(OWNER, |r| set.cursor(r))?;
        let before = store.read(OWNER, |r| Ok((r.meta(map.id())?, r.meta(set.id())?)))?;
        store.write(OWNER, |tx| {
            assert_eq!(map.clear_step(tx, 0)?, 0);
            assert_eq!(set.clear_step(tx, 0)?, 0);
            Ok(())
        })?;
        assert_eq!(
            store.read(OWNER, |r| Ok((r.meta(map.id())?, r.meta(set.id())?)))?,
            before
        );
        assert!(store.read(OWNER, |r| map_cursor.next(r))?.is_some());
        assert!(store.read(OWNER, |r| set_cursor.next(r))?.is_some());
        store.write(OWNER, |tx| {
            assert_eq!(map.clear_step(tx, 7)?, 7);
            assert_eq!(set.clear_step(tx, 7)?, 7);
            Ok(())
        })?;
        assert_eq!(
            store.read(OWNER, |r| map_cursor.next(r)),
            Err(Error::StaleCursor)
        );
        assert_eq!(
            store.read(OWNER, |r| set_cursor.next(r)),
            Err(Error::StaleCursor)
        );
        assert_eq!(store.read(OWNER, |r| map_cursor.next(r))?, None);
        assert_eq!(store.read(OWNER, |r| set_cursor.next(r))?, None);
        store.write(OWNER, |tx| {
            assert_eq!(map.clear_step(tx, usize::MAX)?, 33);
            assert_eq!(set.clear_step(tx, usize::MAX)?, 33);
            Ok(())
        })?;
        let mut map_cursor = store.read(OWNER, |r| map.cursor(r))?;
        let mut set_cursor = store.read(OWNER, |r| set.cursor(r))?;
        let before = store.read(OWNER, |r| Ok((r.meta(map.id())?, r.meta(set.id())?)))?;
        store.write(OWNER, |tx| {
            assert_eq!(map.clear_step(tx, 5)?, 0);
            assert_eq!(set.clear_step(tx, 5)?, 0);
            Ok(())
        })?;
        assert_eq!(
            store.read(OWNER, |r| Ok((r.meta(map.id())?, r.meta(set.id())?)))?,
            before
        );
        assert_eq!(store.read(OWNER, |r| map_cursor.next(r))?, None);
        assert_eq!(store.read(OWNER, |r| set_cursor.next(r))?, None);
    }
    Ok(())
}

thread_local! { static CODECS_DISABLED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
struct Disabled;
impl Disabled {
    fn enter() -> Self {
        CODECS_DISABLED.set(true);
        Self
    }
}
impl Drop for Disabled {
    fn drop(&mut self) {
        CODECS_DISABLED.set(false);
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Guarded(u64);
impl Codec for Guarded {
    const SCHEMA: u64 = 0x4841_5348_434c_4641;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if CODECS_DISABLED.get() {
            return Err(Error::Codec("clear decoded a key or value"));
        }
        u64::decode(bytes).map(Self)
    }
}
impl StableHash for Guarded {
    const HASH_SCHEMA: u64 = 0x4841_5348_434c_4642;
    fn stable_hash(&self) -> Result<u64> {
        if CODECS_DISABLED.get() {
            return Err(Error::Codec("clear rehashed a key"));
        }
        Ok(0)
    }
}

#[test]
fn clear_requires_neither_key_hashing_nor_key_or_value_decoding() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (map, set) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = HashMap::<Guarded, Guarded>::new(tx)?;
                let set = HashSet::<Guarded>::new(tx)?;
                for key in 0..40 {
                    map.put(tx, Guarded(key), Guarded(key))?;
                    set.insert(tx, Guarded(key))?;
                }
                Ok((map, set))
            })
        })?;
        let guard = Disabled::enter();
        store.write(OWNER, |tx| {
            assert_eq!(map.clear_step(tx, 7)?, 7);
            assert_eq!(set.clear_step(tx, 7)?, 7);
            assert_eq!(map.clear_step(tx, usize::MAX)?, 33);
            assert_eq!(set.clear_step(tx, usize::MAX)?, 33);
            Ok(())
        })?;
        drop(guard);
        assert!(store.read(OWNER, |r| map.is_empty(r))?);
        assert!(store.read(OWNER, |r| set.is_empty(r))?);
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
struct ReferencedKey {
    rank: u64,
    a: Cell<u64>,
    b: Cell<u64>,
}
impl Codec for ReferencedKey {
    const SCHEMA: u64 = 0x4841_5348_434c_5246;
    const MAX_SIZE: usize = 8 + 2 * Cell::<u64>::MAX_SIZE;
    const FIXED_SIZE: Option<usize> = Some(Self::MAX_SIZE);
    const REFERENCE_DEPTH: Option<u32> = Cell::<u64>::REFERENCE_DEPTH;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.rank.encode(out)?;
        self.a.encode(out)?;
        self.b.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::MAX_SIZE {
            return Err(Error::Codec("reference key width"));
        }
        Ok(Self {
            rank: u64::decode(&bytes[..8])?,
            a: Cell::decode(&bytes[8..40])?,
            b: Cell::decode(&bytes[40..])?,
        })
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(cdk_rsx_store::ResourceId)) {
        self.a.visit_references(visitor);
        self.b.visit_references(visitor);
    }
}
impl StableHash for ReferencedKey {
    const HASH_SCHEMA: u64 = 0x4841_5348_434c_5247;
    fn stable_hash(&self) -> Result<u64> {
        self.rank.stable_hash()
    }
}

#[test]
fn hash_set_clear_releases_duplicate_references_owned_by_keys() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (set, child) = store.write(OWNER, |tx| {
            let set = tx.with_storage(placement, HashSet::<ReferencedKey>::new)?;
            let child = Cell::new(tx, 11u64)?;
            for rank in 0..32 {
                set.insert(
                    tx,
                    ReferencedKey {
                        rank,
                        a: child,
                        b: child,
                    },
                )?;
            }
            child.dispose(tx)?;
            Ok((set, child))
        })?;
        let mut remaining = 32u64;
        for budget in [1, 7, 24] {
            remaining -= budget as u64;
            store.write(OWNER, |tx| {
                assert_eq!(set.clear_step(tx, budget)?, budget as u64);
                assert_eq!(tx.inbound_refs(child.resource())?, remaining * 2);
                Ok(())
            })?;
            store = Store::open(store.into_memory())?;
            assert_eq!(store.read(OWNER, |r| set.len(r))?, remaining);
            if remaining != 0 {
                assert_eq!(store.read(OWNER, |r| child.get(r))?, 11);
            }
        }
        assert!(store.read(OWNER, |r| child.get(r)).is_err());
    }
    Ok(())
}

#[cfg(feature = "derive")]
#[test]
fn root_attachment_and_duplicate_reference_pins_survive_mixed_payload_clear() -> Result<()> {
    use cdk_rsx_store::{MemoryContract, Persistent, codec::BoundedBytes, module::Module};
    type Payload = (Cell<u64>, Cell<u64>, BoundedBytes<3500>);
    #[derive(Persistent)]
    struct Root {
        map: HashMap<ReferencedKey, Payload>,
        alias: HashMap<ReferencedKey, Payload>,
        anchor: Cell<u64>,
    }
    impl MemoryContract for Root {
        const VERSION: u32 = 1;
    }
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let opposite = if placement == Storage::Retained {
            Storage::Stable
        } else {
            Storage::Retained
        };
        let mut a_handle = None;
        let root = Module::<Root>::create(&mut store, |tx| {
            let map = tx.with_storage(placement, HashMap::new)?;
            let a = tx.with_storage(opposite, |tx| Cell::new(tx, 11u64))?;
            let b = tx.with_storage(opposite, |tx| Cell::new(tx, 22u64))?;
            a_handle = Some(a);
            for key in 0..40 {
                let size = if key % 2 == 0 { 8 } else { 3000 };
                map.put(
                    tx,
                    ReferencedKey { rank: key, a, b: a },
                    (
                        a,
                        if key % 2 == 0 { a } else { b },
                        BoundedBytes::new(vec![key as u8; size])?,
                    ),
                )?;
            }
            a.dispose(tx)?;
            Ok(Root {
                map,
                alias: map,
                anchor: b,
            })
        })?;
        let a = a_handle.unwrap();
        let (map_id, b) = root.read(&store, |read, saved| {
            assert_eq!(read.inbound_refs(saved.map.id())?, 2);
            assert_eq!(read.inbound_refs(a.resource())?, 140);
            assert_eq!(read.inbound_refs(saved.anchor.resource())?, 21);
            Ok((saved.map.id(), saved.anchor))
        })?;
        let mut remaining: Vec<u64> = (0..40).collect();
        for budget in [1, 3, 9, 7, 20] {
            let order = root.read(&store, |read, saved| {
                let mut cursor = saved.map.cursor(read)?;
                let mut keys = Vec::new();
                while let Some(key) = cursor.next_key(read)? {
                    keys.push(key.rank);
                }
                Ok(keys)
            })?;
            let removed = order.len().min(budget);
            remaining.retain(|key| !order[..removed].contains(key));
            root.update(&mut store, |tx, saved| {
                assert_eq!(saved.map.id(), saved.alias.id());
                assert_eq!(saved.map.clear_step(tx, budget)?, removed as u64);
                assert_eq!(tx.inbound_refs(map_id)?, 2);
                assert_eq!(
                    tx.inbound_refs(a.resource())?,
                    remaining
                        .iter()
                        .map(|key| if key % 2 == 0 { 4 } else { 3 })
                        .sum::<u64>()
                );
                assert_eq!(
                    tx.inbound_refs(b.resource())?,
                    1 + remaining.iter().filter(|key| **key % 2 != 0).count() as u64
                );
                Ok(())
            })?;
            store = Store::open(store.into_memory())?;
            root.read(&store, |read, saved| {
                assert_eq!(saved.map.id(), map_id);
                assert_eq!(saved.alias.id(), map_id);
                assert_eq!(saved.map.len(read)?, remaining.len() as u64);
                assert_eq!(saved.anchor.get(read)?, 22);
                for &key in &remaining {
                    let value = saved
                        .map
                        .get(read, &ReferencedKey { rank: key, a, b: a })?
                        .unwrap();
                    assert_eq!(value.0.resource(), a.resource());
                    assert_eq!(
                        value.2.as_slice(),
                        vec![key as u8; if key % 2 == 0 { 8 } else { 3000 }]
                    );
                }
                Ok(())
            })?;
        }
        assert!(remaining.is_empty());
        assert!(store.read(root.owner(), |r| a.get(r)).is_err());
        root.update(&mut store, |tx, saved| {
            assert!(tx.meta(map_id)?.root.is_none());
            saved.map.put(
                tx,
                ReferencedKey { rank: 99, a: b, b },
                (b, b, BoundedBytes::new([])?),
            )?;
            assert_eq!(tx.inbound_refs(b.resource())?, 5);
            Ok(())
        })?;
        assert_eq!(root.read(&store, |r, saved| saved.alias.len(r))?, 1);
    }
    Ok(())
}

#[test]
fn trap_rolls_back_partial_clears_and_restores_preexisting_cursors() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (map, set) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = HashMap::<u64, u64>::new(tx)?;
                let set = HashSet::<u64>::new(tx)?;
                for key in 0..129 {
                    map.put(tx, key, key)?;
                    set.insert(tx, key)?;
                }
                Ok((map, set))
            })
        })?;
        let before = store.stats()?;
        let retained = store.memory().retained().as_bytes().to_vec();
        let stable = store.memory().stable().as_bytes().to_vec();
        let mut map_cursor = store.read(OWNER, |r| map.cursor(r))?;
        let mut set_cursor = store.read(OWNER, |r| set.cursor(r))?;
        let outcome: Result<()> = support::write(&mut store, OWNER, |tx| {
            assert_eq!(map.clear_step(tx, 17)?, 17);
            assert_eq!(set.clear_step(tx, 3)?, 3);
            assert_eq!(map.len(tx)?, 112);
            assert_eq!(set.len(tx)?, 126);
            Err(Error::InvalidInput("trap after partial hash clears"))
        });
        assert_eq!(
            outcome,
            Err(Error::InvalidInput("trap after partial hash clears"))
        );
        assert_eq!(store.stats()?, before);
        assert_eq!(store.memory().retained().as_bytes(), retained);
        assert_eq!(store.memory().stable().as_bytes(), stable);
        let mut map_keys = Vec::new();
        let mut set_keys = Vec::new();
        store.read(OWNER, |r| {
            while let Some((key, value)) = map_cursor.next(r)? {
                assert_eq!(key, value);
                map_keys.push(key);
            }
            while let Some(key) = set_cursor.next(r)? {
                set_keys.push(key);
            }
            Ok(())
        })?;
        map_keys.sort_unstable();
        set_keys.sort_unstable();
        assert_eq!(map_keys, (0..129).collect::<Vec<_>>());
        assert_eq!(set_keys, map_keys);
    }
    Ok(())
}
