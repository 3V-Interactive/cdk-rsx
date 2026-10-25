//! Inline value semantics, profile boundaries, and mutation failure behavior.
mod support;

use cdk_rsx_collections::RadixMap;
use cdk_rsx_store::codec::{BoundedBytes, combine_schema};
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, ResourceId, Result, Storage, Store, StoreRead, StoreWrite,
    VecMemory,
};
use core::fmt::Debug;
use core::ops::Bound::Unbounded;
use std::collections::BTreeMap;

const OWNER: OwnerId = OwnerId(843);
type Backing = HybridMemory<VecMemory, VecMemory>;

fn store() -> Result<Store<Backing>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}

// All modes share wire bytes and the same leaf schema. Only the declared fixed
// width/reference capability changes, exercising the collection's profile ID.
#[derive(Clone, Debug, PartialEq)]
struct Profile<const N: usize, const MODE: u8>([u8; N]);
impl<const N: usize, const MODE: u8> Codec for Profile<N, MODE> {
    const SCHEMA: u64 = 0x5241_4458_494e_0000 | N as u64;
    const MAX_SIZE: usize = N;
    const FIXED_SIZE: Option<usize> = if MODE == 1 { None } else { Some(N) };
    const REFERENCE_DEPTH: Option<u32> = if MODE == 2 { None } else { Some(0) };
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        out.extend_from_slice(&self.0);
        Ok(())
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        if out.len() != N {
            return Err(Error::Codec("profile width"));
        }
        out.copy_from_slice(&self.0);
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(
            bytes
                .try_into()
                .map_err(|_| Error::Codec("profile width"))?,
        ))
    }
}

fn allocation_delta<V: Codec + Clone + PartialEq + Debug>(
    placement: Storage,
    value: V,
) -> Result<(u64, u64)> {
    let mut store = store()?;
    let map = store.write(OWNER, |tx| tx.with_storage(placement, RadixMap::<V>::new))?;
    let before = store.stats()?;
    store.write(OWNER, |tx| map.put(tx, b"key", value.clone()))?;
    let after = store.stats()?;
    store = Store::open(store.into_memory())?;
    assert_eq!(store.read(OWNER, |r| map.get(r, b"key"))?, Some(value));
    Ok((
        after.private_slots - before.private_slots,
        after.private_slot_bytes - before.private_slot_bytes,
    ))
}

#[test]
fn fixed_width_profile_eliminates_value_slots_and_fallbacks_keep_them() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let unit = allocation_delta(placement, ())?;
        for observed in [
            allocation_delta(placement, 0u8)?,
            allocation_delta(placement, 0u64)?,
            allocation_delta(placement, u64::MAX)?,
            allocation_delta(placement, [0u8; 16])?,
            allocation_delta(placement, [0xffu8; 16])?,
            allocation_delta(placement, Profile::<0, 0>([]))?,
            allocation_delta(placement, Profile::<8, 0>([0; 8]))?,
        ] {
            assert_eq!(
                observed, unit,
                "inline widths share the same structural node allocation"
            );
        }
        for fallback in [
            allocation_delta(placement, [0xffu8; 17])?,
            allocation_delta(placement, BoundedBytes::<16>::new([])?)?,
            allocation_delta(placement, Profile::<8, 1>([0; 8]))?,
            allocation_delta(placement, Profile::<8, 2>([0; 8]))?,
        ] {
            assert_eq!(
                fallback.0,
                unit.0 + 1,
                "fallback owns a separate value slot"
            );
            assert!(fallback.1 > unit.1);
        }
    }
    Ok(())
}

fn check_model<V: Codec + PartialEq + Debug>(
    store: &Store<Backing>,
    map: RadixMap<V>,
    model: &BTreeMap<Vec<u8>, u64>,
    value: &impl Fn(u64) -> V,
) -> Result<()> {
    store.read(OWNER, |r| {
        assert_eq!(map.len(r)?, model.len() as u64);
        assert_eq!(
            map.page(r, None, usize::MAX)?,
            model
                .iter()
                .map(|(key, rank)| (key.clone(), value(*rank)))
                .collect::<Vec<_>>()
        );
        for (key, rank) in model {
            assert_eq!(map.get(r, key)?, Some(value(*rank)));
        }
        assert!(!map.contains_key(r, b"absent")?);
        Ok(())
    })
}

fn fanouts<V: Codec + PartialEq + Debug>(value: impl Fn(u64) -> V) -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let map = store.write(OWNER, |tx| tx.with_storage(placement, RadixMap::<V>::new))?;
        let prefix = [0xff, 0, 0xff];
        let mut model = BTreeMap::new();
        store.write(OWNER, |tx| {
            map.put(tx, b"", value(0))?;
            map.put(tx, &prefix, value(0))?;
            Ok(())
        })?;
        model.insert(vec![], 0);
        model.insert(prefix.to_vec(), 0);
        for rank in 0..256u64 {
            let byte = rank.wrapping_mul(157) as u8;
            let key = vec![0xff, 0, 0xff, byte, 0, 0xff];
            store.write(OWNER, |tx| map.put(tx, &key, value(rank)))?;
            model.insert(key, rank);
            if [3, 4, 15, 16, 63, 64, 255].contains(&rank) {
                store = Store::open(store.into_memory())?;
                check_model(&store, map, &model, &value)?;
            }
        }
        for rank in (0..256u64).rev() {
            let byte = rank.wrapping_mul(157) as u8;
            let key = vec![0xff, 0, 0xff, byte, 0, 0xff];
            assert_eq!(
                store.write(OWNER, |tx| map.take(tx, &key))?,
                Some(value(rank))
            );
            model.remove(&key);
            if [0, 1, 3, 4, 15, 16, 63, 64, 255].contains(&rank) {
                store = Store::open(store.into_memory())?;
                check_model(&store, map, &model, &value)?;
            }
        }
        store.write(OWNER, |tx| {
            assert_eq!(map.take(tx, &prefix)?, Some(value(0)));
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            assert_eq!(map.len(r)?, 1);
            assert_eq!(map.get(r, b"")?, Some(value(0)));
            Ok(())
        })?;
        store.write(OWNER, |tx| {
            assert_eq!(map.get(tx, b"")?, Some(value(0)));
            assert_eq!(map.take(tx, b"")?, Some(value(0)));
            assert!(map.is_empty(tx)?);
            map.put(tx, &[0], value(0))?;
            assert_eq!(map.get(tx, &[0])?, Some(value(0)));
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        assert_eq!(store.read(OWNER, |r| map.get(r, &[0]))?, Some(value(0)));
    }
    Ok(())
}

#[test]
fn zero_width_zero_bits_and_high_bits_survive_node_growth_and_path_merging() -> Result<()> {
    fanouts(|_| ())?;
    fanouts(|rank| match rank % 5 {
        0 => 0,
        1 => 1,
        2 => u64::MAX,
        3 => 1u64 << 63,
        _ => rank,
    })?;
    fanouts(|rank| match rank % 3 {
        0 => [0u8; 16],
        1 => [0xffu8; 16],
        _ => {
            let mut bytes = [0u8; 16];
            bytes[8..].copy_from_slice(&(rank | (1u64 << 63)).to_le_bytes());
            bytes
        }
    })
}

#[derive(Debug)]
struct Unreadable(u64);
impl Codec for Unreadable {
    const SCHEMA: u64 = 0x5241_4458_494e_4552;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        self.0.encode_fixed(out)
    }
    fn decode(_: &[u8]) -> Result<Self> {
        Err(Error::Codec("intentional inline decode error"))
    }
}

#[test]
fn key_only_operations_skip_decoder_and_value_cursor_errors_fuse() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = RadixMap::<Unreadable>::new(tx)?;
                for key in 0..20u64 {
                    map.put(tx, &key.to_be_bytes(), Unreadable(key))?;
                }
                Ok(map)
            })
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            let mut keys = map.cursor(r, Unbounded, Unbounded)?;
            for key in 0..20u64 {
                assert!(map.contains_key(r, &key.to_be_bytes())?);
                assert_eq!(keys.next_key(r)?, Some(key.to_be_bytes().to_vec()));
            }
            assert_eq!(keys.next_key(r)?, None);
            assert!(matches!(
                map.get(r, &0u64.to_be_bytes()),
                Err(Error::Codec("intentional inline decode error"))
            ));
            let mut values = map.cursor(r, Unbounded, Unbounded)?;
            assert!(matches!(
                values.next(r),
                Err(Error::Codec("intentional inline decode error"))
            ));
            assert!(values.next(r)?.is_none());
            assert_eq!(values.next_key(r)?, None);
            Ok(())
        })?;
        let mut stale = store.read(OWNER, |r| map.cursor(r, Unbounded, Unbounded))?;
        store.write(OWNER, |tx| {
            map.put(tx, &0u64.to_be_bytes(), Unreadable(u64::MAX))?;
            assert!(map.remove(tx, &1u64.to_be_bytes())?);
            assert_eq!(map.clear(tx, 3)?, 3);
            Ok(())
        })?;
        assert_eq!(
            store.read(OWNER, |r| stale.next_key(r)),
            Err(Error::StaleCursor)
        );
        assert_eq!(store.read(OWNER, |r| stale.next_key(r))?, None);
        assert_eq!(store.read(OWNER, |r| map.len(r))?, 16);
    }
    Ok(())
}

#[derive(Debug)]
struct Encoding(u64, bool);
impl Codec for Encoding {
    const SCHEMA: u64 = 0x5241_4458_494e_4641;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        self.0.encode_fixed(out)?;
        if self.1 {
            return Err(Error::Codec("rejected fixed encoding"));
        }
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(u64::decode(bytes)?, false))
    }
}

#[test]
fn failed_fixed_encoding_performs_no_persistent_writes_before_trapping() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = RadixMap::<Encoding>::new(tx)?;
                map.put(tx, b"existing", Encoding(7, false))?;
                Ok(map)
            })
        })?;
        for key in [b"new".as_slice(), b"existing"] {
            let before = store.stats()?;
            let metadata = store.read(OWNER, |r| r.meta(map.id()))?;
            let retained = store.memory().retained().as_bytes().to_vec();
            let stable = store.memory().stable().as_bytes().to_vec();
            // No snapshot restore here: the failure itself must precede mutation.
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                store.write(OWNER, |tx| map.put(tx, key, Encoding(99, true)))
            }));
            let error = match result {
                Ok(Err(error)) => error,
                Err(payload) => *payload.downcast::<Error>().expect("typed Store abort"),
                Ok(Ok(())) => panic!("fixed encoder was not used"),
            };
            assert_eq!(error, Error::Codec("rejected fixed encoding"));
            assert_eq!(store.stats()?, before);
            assert_eq!(store.memory().retained().as_bytes(), retained);
            assert_eq!(store.memory().stable().as_bytes(), stable);
            assert_eq!(store.read(OWNER, |r| r.meta(map.id()))?, metadata);
            store = Store::open(store.into_memory())?;
            assert_eq!(
                store.read(OWNER, |r| Ok(map.get(r, b"existing")?.unwrap().0))?,
                7
            );
            assert!(!store.read(OWNER, |r| map.contains_key(r, b"new"))?);
        }
    }
    Ok(())
}

#[test]
fn host_rollback_restores_inline_overwrites_and_new_structural_nodes() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = RadixMap::<u64>::new(tx)?;
                map.put(tx, b"shared-prefix/old", 0)?;
                Ok(map)
            })
        })?;
        let before = store.stats()?;
        let retained = store.memory().retained().as_bytes().to_vec();
        let stable = store.memory().stable().as_bytes().to_vec();
        let outcome: Result<()> = support::write(&mut store, OWNER, |tx| {
            map.put(tx, b"shared-prefix/old", u64::MAX)?;
            map.put(tx, b"shared-prefix/new", 1u64 << 63)?;
            assert_eq!(map.get(tx, b"shared-prefix/new")?, Some(1u64 << 63));
            Err(Error::InvalidInput("reject after inline mutations"))
        });
        assert_eq!(
            outcome,
            Err(Error::InvalidInput("reject after inline mutations"))
        );
        assert_eq!(store.stats()?, before);
        assert_eq!(store.memory().retained().as_bytes(), retained);
        assert_eq!(store.memory().stable().as_bytes(), stable);
        store = Store::open(store.into_memory())?;
        assert_eq!(
            store.read(OWNER, |r| map.get(r, b"shared-prefix/old"))?,
            Some(0)
        );
        assert_eq!(
            store.read(OWNER, |r| map.get(r, b"shared-prefix/new"))?,
            None
        );
    }
    Ok(())
}

#[test]
fn profile_changes_and_previous_format_are_rejected_before_value_access() -> Result<()> {
    type Inline = Profile<8, 0>;
    type Variable = Profile<8, 1>;
    type Unknown = Profile<8, 2>;
    assert_eq!(Inline::SCHEMA, Variable::SCHEMA);
    assert_eq!(Inline::SCHEMA, Unknown::SCHEMA);
    assert_ne!(RadixMap::<Inline>::SCHEMA, RadixMap::<Variable>::SCHEMA);
    assert_ne!(RadixMap::<Inline>::SCHEMA, RadixMap::<Unknown>::SCHEMA);
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = RadixMap::<Inline>::new(tx)?;
                map.put(tx, b"key", Profile::<8, 0>([0; 8]))?;
                Ok(map)
            })
        })?;
        let variable = RadixMap::<Variable>::from_id(map.id());
        let unknown = RadixMap::<Unknown>::from_id(map.id());
        assert!(matches!(
            store.read(OWNER, |r| variable.get(r, b"key")),
            Err(Error::SchemaMismatch)
        ));
        assert!(matches!(
            store.read(OWNER, |r| unknown.get(r, b"key")),
            Err(Error::SchemaMismatch)
        ));
        // This is the exact previous prototype's descriptor schema, not an
        // adapter or migration path. A saved empty resource with that schema
        // must be rejected too; Store forbids changing a live resource's schema.
        let previous = combine_schema(
            combine_schema(0x5241_4449_5800_0003, 1024),
            combine_schema(combine_schema(ResourceId::SCHEMA, Inline::SCHEMA), 9),
        );
        assert_ne!(previous, RadixMap::<Inline>::SCHEMA);
        let previous_id = store.write(OWNER, |tx| {
            let kind = tx.meta(map.id())?.kind;
            tx.create(kind, previous)
        })?;
        let old = RadixMap::<Inline>::from_id(previous_id);
        store = Store::open(store.into_memory())?;
        assert!(matches!(
            store.read(OWNER, |r| old.get(r, b"key")),
            Err(Error::SchemaMismatch)
        ));
    }
    Ok(())
}
