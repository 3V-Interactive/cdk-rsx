//! Inline objects use their compiled ABI, independently of canonical wire bytes.
#![cfg(feature = "derive")]

use cdk_rsx_collections::{Cell, RadixMap, UpgradeCollections};
use cdk_rsx_store::codec::{BoundedBytes, ContractId, object};
use cdk_rsx_store::module::{MigrationPhase, Module, UpgradeContext, UpgradePlan, WorkBudget};
use cdk_rsx_store::{
    Codec, Error, HybridMemory, MemoryContract, OwnerId, Persistent, Result, Storage, Store,
    StoreRead, StoreWrite, VecMemory,
};
use core::{fmt::Debug, ops::Bound::Unbounded};

const OWNER: OwnerId = OwnerId(929);
type Backing = HybridMemory<VecMemory, VecMemory>;

fn store() -> Result<Store<Backing>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}

#[derive(Clone, Debug, PartialEq, Persistent)]
struct Entry {
    quantity: u64,
    flag: u8,
}

// A truthful compact wire tuple and a padded, independently specified object.
#[derive(Clone, Debug, PartialEq)]
struct Padded(u8, u64);
impl Codec for Padded {
    const SCHEMA: u64 = 0x5241_444f_5041_4431;
    const MAX_SIZE: usize = 9;
    const FIXED_SIZE: Option<usize> = Some(9);
    const OBJECT_SIZE: Option<usize> = Some(16);
    const OBJECT_ALIGN: usize = 8;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)?;
        self.1.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != 9 {
            return Err(Error::Codec("padded wire length"));
        }
        Ok(Self(bytes[0], u64::decode(&bytes[1..])?))
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        object::check_size(out, Self::OBJECT_SIZE)?;
        out.fill(0);
        out[0] = self.0;
        self.1.encode_object(&mut out[8..])
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        object::check_size(bytes, Self::OBJECT_SIZE)?;
        Ok(Self(bytes[0], u64::decode_object(&bytes[8..])?))
    }
}

#[derive(Clone, Debug, PartialEq)]
struct External<const PROFILE: u8, const REVISION: u64 = 1>(u64);
impl<const PROFILE: u8, const REVISION: u64> Codec for External<PROFILE, REVISION> {
    const SCHEMA: u64 = 0x5241_444f_554e_4b31;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const OBJECT_SIZE: Option<usize> = match PROFILE {
        0 => Some(8),
        1 => None,
        _ => Some(17),
    };
    const REFERENCE_DEPTH: Option<u32> = if PROFILE == 0 { None } else { Some(0) };
    const OBJECT_CONTRACT: ContractId = object::hash(
        "test-external-object",
        Self::OBJECT_SIZE,
        Self::OBJECT_ALIGN,
    )
    .u64(REVISION)
    .finish();
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(u64::decode(bytes)?))
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        object::check_size(out, Self::OBJECT_SIZE)?;
        out.fill(0);
        (self.0 ^ REVISION).encode_object(&mut out[..8])
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        if Self::OBJECT_SIZE.is_none() {
            return Self::decode(bytes);
        }
        object::check_size(bytes, Self::OBJECT_SIZE)?;
        Ok(Self(u64::decode_object(&bytes[..8])? ^ REVISION))
    }
}

#[derive(Clone, Debug, PartialEq)]
struct ObjectOnly<const REVISION: u64>(u64);
impl<const REVISION: u64> Codec for ObjectOnly<REVISION> {
    const SCHEMA: u64 = 0x5241_444f_4f4e_4c31;
    const MAX_SIZE: usize = 8;
    const OBJECT_SIZE: Option<usize> = Some(8);
    const OBJECT_ALIGN: usize = 8;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    const OBJECT_CONTRACT: ContractId =
        object::hash("test-radix-object", Self::OBJECT_SIZE, Self::OBJECT_ALIGN)
            .u64(REVISION)
            .finish();
    fn encode(&self, _: &mut Vec<u8>) -> Result<()> {
        Err(Error::Codec("wire encoder must not run"))
    }
    fn decode(_: &[u8]) -> Result<Self> {
        Err(Error::Codec("wire decoder must not run"))
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        object::check_size(out, Self::OBJECT_SIZE)?;
        if self.0 == u64::MAX - 1 {
            out.fill(0xcc);
            return Err(Error::Codec("rejected object encoding"));
        }
        self.0.encode_object(out)
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        let value = u64::decode_object(bytes)?;
        if value == u64::MAX {
            return Err(Error::Codec("rejected object decoding"));
        }
        Ok(Self(value))
    }
}

fn value_slots<V: Codec + Clone + Debug + PartialEq>(placement: Storage, value: V) -> Result<u64> {
    let mut store = store()?;
    let map = store.write(OWNER, |tx| tx.with_storage(placement, RadixMap::<V>::new))?;
    let empty = store.stats()?;
    store.write(OWNER, |tx| map.put(tx, b"", value.clone()))?;
    let slots = store.stats()?.private_slots - empty.private_slots;
    store = Store::open(store.into_memory())?;
    assert_eq!(store.read(OWNER, |read| map.get(read, b""))?, Some(value));
    Ok(slots)
}

#[test]
fn object_width_selects_inline_records_padding_and_fallbacks() -> Result<()> {
    assert_eq!(Entry::FIXED_SIZE, None);
    assert_eq!(Entry::OBJECT_SIZE, Some(16));
    assert_eq!(Padded::MAX_SIZE, 9);
    assert_eq!(Padded::OBJECT_MAX_SIZE, 16);
    assert_eq!(BoundedBytes::<16>::OBJECT_SIZE, Some(20));
    assert_eq!(External::<1>::FIXED_SIZE, Some(8));
    assert_eq!(External::<1>::OBJECT_SIZE, None);
    for placement in [Storage::Retained, Storage::Stable] {
        let unit = value_slots(placement, ())?;
        for inline in [
            value_slots(
                placement,
                Entry {
                    quantity: u64::MAX,
                    flag: 7,
                },
            )?,
            value_slots(placement, Padded(0, 1 << 63))?,
            value_slots(placement, ObjectOnly::<1>(42))?,
            value_slots(placement, BoundedBytes::<8>::new([0, 0xff])?)?,
        ] {
            assert_eq!(inline, unit, "the terminal node owns the complete value");
        }
        for external in [
            value_slots(placement, [0xffu8; 17])?,
            value_slots(placement, External::<0>(42))?,
            value_slots(placement, External::<1>(42))?,
            value_slots(placement, External::<2>(42))?,
            value_slots(placement, BoundedBytes::<16>::new([0, 0xff])?)?,
        ] {
            assert_eq!(
                external,
                unit + 1,
                "external values retain a separate payload"
            );
        }
        let mut store = store()?;
        let (map, cell) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                Ok((RadixMap::<Cell<u64>>::new(tx)?, Cell::new(tx, 11)?))
            })
        })?;
        let empty = store.stats()?;
        store.write(OWNER, |tx| {
            map.put(tx, b"", cell)?;
            assert_eq!(tx.inbound_refs(cell.resource())?, 1);
            cell.dispose(tx)
        })?;
        assert_eq!(store.stats()?.private_slots - empty.private_slots, unit + 1);
        store = Store::open(store.into_memory())?;
        assert_eq!(store.read(OWNER, |read| map.get(read, b""))?, Some(cell));
        store.write(OWNER, |tx| map.remove(tx, b""))?;
        assert!(store.read(OWNER, |read| cell.get(read)).is_err());
    }
    Ok(())
}

#[test]
fn object_reads_are_selective_and_cursors_reopen_invalidate_and_fuse() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = RadixMap::<ObjectOnly<1>>::new(tx)?;
                map.put(tx, b"a", ObjectOnly(u64::MAX))?;
                map.put(tx, b"b", ObjectOnly(42))?;
                Ok(map)
            })
        })?;
        let mut keys = store.read(OWNER, |read| map.cursor(read, Unbounded, Unbounded))?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            assert!(map.contains_key(read, b"a")?);
            assert_eq!(map.get(read, b"absent")?, None);
            assert_eq!(map.get(read, b"b")?, Some(ObjectOnly(42)));
            assert_eq!(keys.next_key(read)?, Some(b"a".to_vec()));
            assert_eq!(keys.next(read)?, Some((b"b".to_vec(), ObjectOnly(42))));
            assert_eq!(keys.next(read)?, None);
            let mut values = map.cursor(read, Unbounded, Unbounded)?;
            assert_eq!(
                values.next(read),
                Err(Error::Codec("rejected object decoding"))
            );
            assert_eq!(values.next_key(read)?, None);
            Ok(())
        })?;
        let mut stale = store.read(OWNER, |read| map.cursor(read, Unbounded, Unbounded))?;
        // Neither replacement nor removal needs the former object's decoder.
        store.write(OWNER, |tx| map.put(tx, b"a", ObjectOnly(7)))?;
        assert_eq!(
            store.read(OWNER, |read| stale.next(read)),
            Err(Error::StaleCursor)
        );
        assert_eq!(store.read(OWNER, |read| stale.next_key(read))?, None);
        store.write(OWNER, |tx| {
            map.put(tx, b"a", ObjectOnly(u64::MAX))?;
            assert!(map.remove(tx, b"a")?);
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        assert_eq!(
            store.read(OWNER, |read| map.page(read, None, 10))?,
            vec![(b"b".to_vec(), ObjectOnly(42))]
        );
    }
    Ok(())
}

#[test]
fn rejected_object_encoding_precedes_every_persistent_write() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = RadixMap::<ObjectOnly<1>>::new(tx)?;
                map.put(tx, b"existing", ObjectOnly(7))?;
                Ok(map)
            })
        })?;
        for key in [b"new".as_slice(), b"existing"] {
            let before = store.stats()?;
            let metadata = store.read(OWNER, |read| read.meta(map.id()))?;
            let retained = store.memory().retained().as_bytes().to_vec();
            let stable = store.memory().stable().as_bytes().to_vec();
            // Deliberately do not use the test host's snapshot restoration.
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                store.write(OWNER, |tx| map.put(tx, key, ObjectOnly(u64::MAX - 1)))
            }));
            let error = match result {
                Ok(Err(error)) => error,
                Err(payload) => *payload.downcast::<Error>().expect("typed Store abort"),
                Ok(Ok(())) => panic!("object encoder did not reject its sentinel"),
            };
            assert_eq!(error, Error::Codec("rejected object encoding"));
            assert_eq!(store.stats()?, before);
            assert_eq!(store.memory().retained().as_bytes(), retained);
            assert_eq!(store.memory().stable().as_bytes(), stable);
            assert_eq!(store.read(OWNER, |read| read.meta(map.id()))?, metadata);
            store = Store::open(store.into_memory())?;
            assert_eq!(
                store.read(OWNER, |read| map.get(read, b"existing"))?,
                Some(ObjectOnly(7))
            );
            assert!(!store.read(OWNER, |read| map.contains_key(read, b"new"))?);
        }
    }
    Ok(())
}

#[test]
fn object_contract_distinguishes_equal_wire_contracts_and_widths() -> Result<()> {
    type A = ObjectOnly<1>;
    type B = ObjectOnly<2>;
    assert_eq!(A::SCHEMA, B::SCHEMA);
    assert_eq!(A::CONTRACT, B::CONTRACT);
    assert_eq!(A::OBJECT_SIZE, B::OBJECT_SIZE);
    assert_ne!(A::OBJECT_CONTRACT, B::OBJECT_CONTRACT);
    assert_ne!(RadixMap::<A>::SCHEMA, RadixMap::<B>::SCHEMA);
    assert_ne!(RadixMap::<A>::CONTRACT, RadixMap::<B>::CONTRACT);
    assert_ne!(
        RadixMap::<A>::OBJECT_CONTRACT,
        RadixMap::<B>::OBJECT_CONTRACT
    );
    type WideA = External<2, 1>;
    type WideB = External<2, 2>;
    assert_ne!(WideA::OBJECT_CONTRACT, WideB::OBJECT_CONTRACT);
    assert_eq!(WideA::CONTRACT, WideB::CONTRACT);
    assert_eq!(RadixMap::<WideA>::SCHEMA, RadixMap::<WideB>::SCHEMA);
    assert_eq!(RadixMap::<WideA>::CONTRACT, RadixMap::<WideB>::CONTRACT);
    assert_eq!(
        RadixMap::<WideA>::OBJECT_CONTRACT,
        RadixMap::<WideB>::OBJECT_CONTRACT
    );
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = RadixMap::<A>::new(tx)?;
                map.put(tx, b"key", ObjectOnly(42))?;
                Ok(map)
            })
        })?;
        store = Store::open(store.into_memory())?;
        let wrong = RadixMap::<B>::from_id(map.id());
        assert_eq!(
            store.read(OWNER, |read| wrong.get(read, b"key")),
            Err(Error::SchemaMismatch)
        );
        assert_eq!(
            store.read(OWNER, |read| wrong.contains_key(read, b"missing")),
            Err(Error::SchemaMismatch)
        );
        assert_eq!(
            store.read(OWNER, |read| map.get(read, b"key"))?,
            Some(ObjectOnly(42))
        );
        // An unused external object's layout does not change its wire payload.
        let external = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = RadixMap::<WideA>::new(tx)?;
                map.put(tx, b"key", External(42))?;
                Ok(map)
            })
        })?;
        store = Store::open(store.into_memory())?;
        let same_wire = RadixMap::<WideB>::from_id(external.id());
        assert_eq!(
            store.read(OWNER, |read| same_wire.get(read, b"key"))?,
            Some(External(42))
        );
    }
    Ok(())
}

#[derive(Debug, PartialEq, Persistent)]
struct RevisedEntry {
    total: u64,
    enabled: bool,
}
#[derive(Persistent)]
struct Root1 {
    entries: RadixMap<Entry>,
}
impl MemoryContract for Root1 {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct Root2 {
    entries: RadixMap<RevisedEntry>,
}
impl MemoryContract for Root2 {
    const VERSION: u32 = 2;
}

#[test]
fn rooted_conversion_rebuilds_inline_records_with_the_existing_adapter() -> Result<()> {
    fn convert(cx: &mut UpgradeContext<'_>, old: &Root1) -> Result<Root2> {
        Ok(Root2 {
            entries: cx.rebuild_radix_map(old.entries, |entry| {
                Ok(RevisedEntry {
                    total: entry.quantity + 10,
                    enabled: entry.flag != 0,
                })
            })?,
        })
    }
    let keys = [b"".as_slice(), b"a", b"ab", b"\xff"];
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let root = Module::create(&mut store, |tx| {
            let entries = tx.with_storage(placement, RadixMap::new)?;
            for (rank, key) in keys.iter().enumerate() {
                entries.put(
                    tx,
                    key,
                    Entry {
                        quantity: rank as u64,
                        flag: rank as u8,
                    },
                )?;
            }
            Ok(Root1 { entries })
        })?;
        let plan = UpgradePlan::new([213; 32], convert);
        plan.begin(&root, &mut store)?;
        let mut complete = false;
        for _ in 0..100 {
            store = Store::open(store.into_memory())?;
            let job = plan.open(&store)?;
            if job.step(&mut store, WorkBudget::new(1, 64 * 1024))?.phase
                == MigrationPhase::Complete
            {
                complete = true;
                break;
            }
        }
        assert!(complete, "bounded object conversion did not finish");
        store = Store::open(store.into_memory())?;
        Module::<Root2>::open(&store)?.read(&store, |read, root| {
            assert_eq!(read.storage(root.entries.id())?, placement);
            assert_eq!(root.entries.len(read)?, keys.len() as u64);
            for (rank, key) in keys.iter().enumerate() {
                assert_eq!(
                    root.entries.get(read, key)?,
                    Some(RevisedEntry {
                        total: rank as u64 + 10,
                        enabled: rank != 0,
                    })
                );
            }
            Ok(())
        })?;
    }
    Ok(())
}
