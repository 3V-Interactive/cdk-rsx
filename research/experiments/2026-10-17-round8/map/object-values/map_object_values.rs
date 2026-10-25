//! Map values select their fixed object ABI; keys retain wire encoding and Ord.
#![cfg(feature = "derive")]
use cdk_rsx_collections::{Cell, Map, NodeStore, UpgradeCollections};
use cdk_rsx_store::codec::{ContractId, object};
use cdk_rsx_store::module::{MigrationPhase, Module, UpgradeContext, UpgradePlan, WorkBudget};
use cdk_rsx_store::{
    Codec, Error, HybridMemory, MemoryContract, OwnerId, Persistent, Result, Storage, Store,
    StoreRead, StoreWrite, VecMemory,
};
use std::{collections::BTreeMap, fmt::Debug, ops::Bound::Unbounded};
const OWNER: OwnerId = OwnerId(833);
type Backing = HybridMemory<VecMemory, VecMemory>;
fn store() -> Result<Store<Backing>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}

#[derive(Clone, Debug, PartialEq, Persistent)]
struct Record {
    amount: u64,
    flag: u8,
}
#[derive(Clone, Debug, PartialEq)]
struct Padded(u8, u64);
impl Codec for Padded {
    const SCHEMA: u64 = 0x524f554e44384d50;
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
            return Err(Error::Codec("wire width"));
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
struct ObjectOnly<const REV: u64>(u64);
impl<const REV: u64> Codec for ObjectOnly<REV> {
    const SCHEMA: u64 = 0x524f554e44384f42;
    const MAX_SIZE: usize = 8;
    const OBJECT_SIZE: Option<usize> = Some(8);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    const OBJECT_CONTRACT: ContractId =
        object::hash("round8-map-value", Self::OBJECT_SIZE, Self::OBJECT_ALIGN)
            .u64(REV)
            .finish();
    fn encode(&self, _: &mut Vec<u8>) -> Result<()> {
        Err(Error::Codec("value wire encoder called"))
    }
    fn decode(_: &[u8]) -> Result<Self> {
        Err(Error::Codec("value wire decoder called"))
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        (self.0 ^ REV).encode_object(out)
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        Ok(Self(u64::decode_object(bytes)? ^ REV))
    }
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct WireKey<const REV: u64>(u64);
impl<const REV: u64> Codec for WireKey<REV> {
    const SCHEMA: u64 = 0x524f554e44384b45;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    const OBJECT_CONTRACT: ContractId = object::hash(
        "unused-map-key-object",
        Self::OBJECT_SIZE,
        Self::OBJECT_ALIGN,
    )
    .u64(REV)
    .finish();
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(u64::decode(bytes)?))
    }
    fn encode_object(&self, _: &mut [u8]) -> Result<()> {
        Err(Error::Codec("key object encoder called"))
    }
    fn decode_object(_: &[u8]) -> Result<Self> {
        Err(Error::Codec("key object decoder called"))
    }
}

fn exercise<V: Codec + Clone + PartialEq + Debug>(make: impl Fn(u64) -> V) -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, Map::<WireKey<1>, V>::new)
        })?;
        let mut expected = BTreeMap::new();
        store.write(OWNER, |tx| {
            for n in 0..513 {
                let key = n * 37 % 513;
                map.put(tx, WireKey(key), make(key))?;
                expected.insert(key, make(key));
            }
            for key in (0..513).step_by(3) {
                assert_eq!(map.take(tx, &WireKey(key))?, expected.remove(&key));
            }
            for key in (0..513).step_by(5) {
                assert_eq!(
                    map.swap(tx, WireKey(key), make(key + 1_000))?,
                    expected.insert(key, make(key + 1_000))
                );
            }
            for key in (0..513).step_by(7) {
                let actual = map.edit(tx, &WireKey(key), |value| {
                    *value = make(key + 2_000);
                    Ok(())
                })?;
                assert_eq!(actual.is_some(), expected.contains_key(&key));
                if expected.contains_key(&key) {
                    expected.insert(key, make(key + 2_000));
                }
            }
            assert_eq!(
                map.replace(tx, WireKey(1), make(9_001))?,
                expected.insert(1, make(9_001))
            );
            assert!(map.upsert(tx, WireKey(999), |old| {
                assert!(old.is_none());
                Ok(make(999))
            })?);
            expected.insert(999, make(999));
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            let mut forward = map.cursor(r, Unbounded)?;
            for (&key, value) in &expected {
                assert_eq!(map.get(r, &WireKey(key))?, Some(value.clone()));
                assert_eq!(forward.next(r)?, Some((WireKey(key), value.clone())));
            }
            assert_eq!(forward.next(r)?, None);
            let mut backward = map.reverse_cursor(r, Unbounded)?;
            for (&key, value) in expected.iter().rev() {
                assert_eq!(backward.next(r)?, Some((WireKey(key), value.clone())));
            }
            assert_eq!(backward.next(r)?, None);
            Ok(())
        })?;
        store.write(OWNER, |tx| {
            while !map.is_empty(tx)? {
                assert!(map.clear(tx, 23)? <= 23);
            }
            map.put(tx, WireKey(11), make(42))
        })?;
        store = Store::open(store.into_memory())?;
        assert_eq!(
            store.read(OWNER, |r| map.get(r, &WireKey(11)))?,
            Some(make(42))
        );
    }
    Ok(())
}
#[test]
fn derived_padded_and_object_only_values_survive_mutations_splits_merges_and_cursors() -> Result<()>
{
    assert_eq!(Record::FIXED_SIZE, None);
    assert_eq!(Record::OBJECT_SIZE, Some(16));
    assert!(Padded::OBJECT_MAX_SIZE > Padded::MAX_SIZE);
    exercise(|n| Record {
        amount: n,
        flag: n as u8,
    })?;
    exercise(|n| Padded(n as u8, n))?;
    exercise(ObjectOnly::<1>)
}

#[derive(Debug, PartialEq)]
struct Fallback<const MODE: u8, const REV: u64>(u64);
impl<const MODE: u8, const REV: u64> Codec for Fallback<MODE, REV> {
    const SCHEMA: u64 = 0x524f554e44384642;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const OBJECT_SIZE: Option<usize> = match MODE {
        0 => Some(8),
        1 => None,
        _ => Some(4097),
    };
    const REFERENCE_DEPTH: Option<u32> = if MODE == 0 { None } else { Some(0) };
    const OBJECT_CONTRACT: ContractId = object::hash(
        "unused-map-value-object",
        Self::OBJECT_SIZE,
        Self::OBJECT_ALIGN,
    )
    .u64(REV)
    .finish();
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(u64::decode(bytes)?))
    }
    fn encode_object(&self, _: &mut [u8]) -> Result<()> {
        Err(Error::Codec("fallback object encoder called"))
    }
    fn decode_object(_: &[u8]) -> Result<Self> {
        Err(Error::Codec("fallback object decoder called"))
    }
}
fn fallback<const MODE: u8>() -> Result<()> {
    assert_eq!(
        Map::<u64, Fallback<MODE, 1>>::SCHEMA,
        Map::<u64, Fallback<MODE, 2>>::SCHEMA
    );
    assert_eq!(
        Map::<u64, Fallback<MODE, 1>>::CONTRACT,
        Map::<u64, Fallback<MODE, 2>>::CONTRACT
    );
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                Map::from_iter(tx, [(1u64, Fallback::<MODE, 1>(7))])
            })
        })?;
        store = Store::open(store.into_memory())?;
        assert_eq!(
            store.read(OWNER, |r| Map::<u64, Fallback<MODE, 2>>::from_id(map.id())
                .get(r, &1))?,
            Some(Fallback(7))
        );
    }
    Ok(())
}
#[test]
fn selected_value_contract_changes_identity_but_unused_key_and_fallback_objects_do_not()
-> Result<()> {
    assert_ne!(
        Map::<u64, ObjectOnly<1>>::SCHEMA,
        Map::<u64, ObjectOnly<2>>::SCHEMA
    );
    assert_ne!(
        Map::<u64, ObjectOnly<1>>::CONTRACT,
        Map::<u64, ObjectOnly<2>>::CONTRACT
    );
    assert_eq!(
        Map::<WireKey<1>, Record>::CONTRACT,
        Map::<WireKey<2>, Record>::CONTRACT
    );
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                Map::from_iter(tx, [(1u64, ObjectOnly::<1>(7))])
            })
        })?;
        store = Store::open(store.into_memory())?;
        assert_eq!(
            store.read(OWNER, |r| Map::<u64, ObjectOnly<2>>::from_id(map.id())
                .get(r, &1)),
            Err(Error::SchemaMismatch)
        );
    }
    fallback::<0>()?;
    fallback::<1>()?;
    fallback::<2>()
}
#[derive(Persistent)]
struct ReferenceValue {
    child: Cell<u64>,
}
#[test]
fn reference_values_keep_their_ledger_and_node_stores_use_selected_values() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (map, child, nodes, id) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let child = Cell::new(tx, 99u64)?;
                let map = Map::from_iter(tx, [(1u64, ReferenceValue { child })])?;
                let nodes = NodeStore::<Record>::new(tx)?;
                let id = nodes.insert(tx, Record { amount: 7, flag: 8 })?;
                Ok((map, child, nodes, id))
            })
        })?;
        store.write(OWNER, |tx| {
            nodes.edit(tx, id, |v| {
                v.amount += 5;
                Ok(())
            })
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            assert_eq!(map.get(r, &1)?.unwrap().child.resource(), child.resource());
            assert_eq!(child.get(r)?, 99);
            assert_eq!(
                nodes.get(r, id)?,
                Some(Record {
                    amount: 12,
                    flag: 8
                })
            );
            Ok(())
        })?;
        store.write(OWNER, |tx| {
            assert!(map.remove(tx, &1)?);
            Ok(())
        })?;
    }
    Ok(())
}
#[derive(Persistent)]
struct Root1 {
    entries: Map<u64, Record>,
}
impl MemoryContract for Root1 {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct Root2 {
    entries: Map<u64, Padded>,
}
impl MemoryContract for Root2 {
    const VERSION: u32 = 2;
}
#[test]
fn rooted_conversion_rebuilds_object_values_with_the_existing_adapter() -> Result<()> {
    fn convert(cx: &mut UpgradeContext<'_>, old: &Root1) -> Result<Root2> {
        Ok(Root2 {
            entries: cx.rebuild_map(old.entries, |v| Ok(Padded(v.flag, v.amount + 10)))?,
        })
    }
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let root = Module::create(&mut store, |tx| {
            let entries = tx.with_storage(placement, |tx| {
                Map::from_iter(
                    tx,
                    (0..65).map(|n| {
                        (
                            n,
                            Record {
                                amount: n,
                                flag: n as u8,
                            },
                        )
                    }),
                )
            })?;
            Ok(Root1 { entries })
        })?;
        let plan = UpgradePlan::new([218; 32], convert);
        plan.begin(&root, &mut store)?;
        let mut complete = false;
        for _ in 0..200 {
            store = Store::open(store.into_memory())?;
            let job = plan.open(&store)?;
            if job.step(&mut store, WorkBudget::new(3, 64 * 1024))?.phase
                == MigrationPhase::Complete
            {
                complete = true;
                break;
            }
        }
        assert!(complete);
        store = Store::open(store.into_memory())?;
        Module::<Root2>::open(&store)?.read(&store, |r, root| {
            assert_eq!(r.storage(root.entries.id())?, placement);
            for n in 0..65 {
                assert_eq!(root.entries.get(r, &n)?, Some(Padded(n as u8, n + 10)));
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[derive(Debug, PartialEq, Persistent)]
struct Empty {}
#[test]
fn variable_keys_and_zero_width_object_values_keep_selected_encoding() -> Result<()> {
    use cdk_rsx_store::codec::BoundedString;
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (map, empty) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = Map::<BoundedString<64>, ObjectOnly<1>>::new(tx)?;
                for n in 0..65 {
                    map.put(
                        tx,
                        BoundedString::new(format!("key-{n:03}"))?,
                        ObjectOnly(n),
                    )?;
                }
                let empty = Map::from_iter(tx, [(1u64, Empty {})])?;
                Ok((map, empty))
            })
        })?;
        store = Store::open(store.into_memory())?;
        store.write(OWNER, |tx| {
            assert_eq!(
                map.edit(tx, &BoundedString::new("key-032")?, |v| {
                    v.0 += 5;
                    Ok(())
                })?,
                Some(())
            );
            assert_eq!(empty.edit(tx, &1, |_| Ok(7))?, Some(7));
            Ok(())
        })?;
        store.read(OWNER, |r| {
            assert_eq!(
                map.get(r, &BoundedString::new("key-032")?)?,
                Some(ObjectOnly(37))
            );
            assert_eq!(
                map.reverse_range(r, Unbounded, Unbounded, 1)?[0].1,
                ObjectOnly(64)
            );
            assert_eq!(empty.get(r, &1)?, Some(Empty {}));
            Ok(())
        })?;
    }
    Ok(())
}
