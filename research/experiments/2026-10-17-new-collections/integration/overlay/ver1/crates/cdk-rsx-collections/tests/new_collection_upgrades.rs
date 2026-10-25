#![cfg(feature = "derive")]

use cdk_rsx_collections::{HashMap, RadixMap, UpgradeCollections, cell::Cell};
use cdk_rsx_store::module::{
    MigrationPhase, Module, ModuleRef, UpgradeContext, UpgradePlan, WorkBudget,
};
use cdk_rsx_store::{
    Error, HybridMemory, MemoryContract, Persistent, ResourceId, Result, Storage, Store, StoreRead,
    StoreWrite, VecMemory,
};
use core::ops::Bound::Unbounded;

type Backing = HybridMemory<VecMemory, VecMemory>;

const KEYS: &[&[u8]] = &[
    b"",
    b"\0",
    b"\0\0",
    b"\0a",
    b"a",
    b"ab",
    b"abc",
    b"ab\0",
    b"b",
    b"\x80",
    b"\xff",
    b"\xff\0",
    b"\xff\xff",
];

#[derive(Persistent)]
struct Leaf1 {
    value: Cell<u32>,
    values: RadixMap<HashMap<u64, u32>>,
    wide_values: RadixMap<HashMap<u64, u32>, 4096>,
}
impl MemoryContract for Leaf1 {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct Leaf2 {
    value: Cell<u64>,
    values: RadixMap<HashMap<u64, u64>>,
    wide_values: RadixMap<HashMap<u64, u64>, 4096>,
}
impl MemoryContract for Leaf2 {
    const VERSION: u32 = 2;
}
#[derive(Persistent)]
struct Child1 {
    index: u32,
    leaf: ModuleRef<Leaf1>,
}
impl MemoryContract for Child1 {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct Child2 {
    index: u64,
    leaf: ModuleRef<Leaf2>,
}
impl MemoryContract for Child2 {
    const VERSION: u32 = 2;
}
#[derive(Persistent)]
struct Root1 {
    hash: HashMap<u64, ModuleRef<Child1>>,
    radix: RadixMap<ModuleRef<Child1>, 32>,
}
impl MemoryContract for Root1 {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct Root2 {
    hash: HashMap<u64, ModuleRef<Child2>>,
    radix: RadixMap<ModuleRef<Child2>, 32>,
}
impl MemoryContract for Root2 {
    const VERSION: u32 = 2;
}

fn other(storage: Storage) -> Storage {
    match storage {
        Storage::Retained => Storage::Stable,
        Storage::Stable => Storage::Retained,
    }
}

fn fresh() -> Store<Backing> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap()
}

fn long_key(length: usize, suffix: u8) -> Vec<u8> {
    let mut key = vec![0x80; length];
    key[length - 1] = suffix;
    key
}

fn long_values<const N: usize>(
    write: &mut impl StoreWrite,
    base: u32,
    obsolete: &mut Vec<ResourceId>,
) -> Result<RadixMap<HashMap<u64, u32>, N>> {
    let values = RadixMap::new(write)?;
    for suffix in [2, 0, 1] {
        // Two nested entries force the full-length radix key into the active
        // frame across steps, then into its completed cursor before the next.
        let nested = HashMap::new(write)?;
        for key in [1, 0] {
            nested.put(write, key, base + u32::from(suffix) + key as u32 * 100)?;
        }
        obsolete.push(nested.id());
        values.put(write, &long_key(N, suffix), nested)?;
    }
    Ok(values)
}

fn convert_child(cx: &mut UpgradeContext<'_>, old: &Child1) -> Result<Child2> {
    Ok(Child2 {
        index: u64::from(old.index) + 100,
        leaf: cx.upgrade_module(old.leaf, |cx, old| {
            Ok(Leaf2 {
                value: cx.convert_cell(old.value, |_, value| Ok(u64::from(*value) + 1000))?,
                values: cx.rebuild_radix_map_with(old.values, |cx, values| {
                    cx.rebuild_hash_map(values, |value| Ok(u64::from(value) + 2000))
                })?,
                wide_values: cx.rebuild_radix_map_with(old.wide_values, |cx, values| {
                    cx.rebuild_hash_map(values, |value| Ok(u64::from(value) + 3000))
                })?,
            })
        })?,
    })
}

fn convert_root(cx: &mut UpgradeContext<'_>, old: &Root1) -> Result<Root2> {
    Ok(Root2 {
        hash: cx.rebuild_hash_map_with(old.hash, |cx, child| {
            cx.upgrade_module(child, convert_child)
        })?,
        radix: cx.rebuild_radix_map_with(old.radix, |cx, child| {
            cx.upgrade_module(child, convert_child)
        })?,
    })
}

const PLAN: UpgradePlan<Root1, Root2> = UpgradePlan::new([203; 32], convert_root);

fn finish<S: MemoryContract, T: MemoryContract>(
    mut store: Store<Backing>,
    plan: UpgradePlan<S, T>,
) -> (Store<Backing>, usize) {
    let mut copying_steps = 0;
    for _ in 0..10_000 {
        // Every step must recover its position from persisted logical keys;
        // no transient hash-trie or radix traversal survives this reopen.
        store = Store::open(store.into_memory()).unwrap();
        let job = plan.open(&store).unwrap();
        let before = job.progress(&store).unwrap();
        let after = job.step(&mut store, WorkBudget::new(1, 64 * 1024)).unwrap();
        if before.phase == MigrationPhase::Copying {
            copying_steps += 1;
            assert!(after.items - before.items <= 1);
            assert!(after.bytes - before.bytes <= 64 * 1024);
        }
        if after.phase == MigrationPhase::Complete {
            for _ in 0..10_000 {
                if store
                    .write(job.owner(), |write| write.reclaim_step(8))
                    .unwrap()
                    == 0
                {
                    assert_eq!(store.stats().unwrap().retired_resources, 0);
                    return (store, copying_steps);
                }
            }
            panic!("reclamation did not finish");
        }
    }
    panic!("upgrade did not finish");
}

#[test]
fn bounded_hash_and_radix_upgrade_preserves_nested_aliases_and_each_placement() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh();
        let mut obsolete: Vec<ResourceId> = Vec::new();
        let source = Module::create_in(&mut store, placement, |write| {
            let hash = HashMap::new(write)?;
            let radix = write.with_storage(other(placement), RadixMap::new)?;
            obsolete.extend([hash.id(), radix.id()]);
            let mut children = Vec::new();
            for index in 0..3u32 {
                let child_storage = if index == 1 {
                    other(placement)
                } else {
                    placement
                };
                let child = ModuleRef::new_in(write, child_storage, |write| {
                    let leaf = ModuleRef::new_in(write, other(child_storage), |write| {
                        let value = Cell::new(write, index * 10)?;
                        let values = long_values(write, index * 10, &mut obsolete)?;
                        let wide_values = long_values(write, index * 10, &mut obsolete)?;
                        obsolete.extend([value.resource(), values.id(), wide_values.id()]);
                        Ok(Leaf1 {
                            value,
                            values,
                            wide_values,
                        })
                    })?;
                    obsolete.push(leaf.resource());
                    Ok(Child1 { index, leaf })
                })?;
                obsolete.push(child.resource());
                children.push(child);
            }
            // Split the hash trie, populate in a non-key order, and revisit
            // all three children long after their first conversion completes.
            for index in 0..97u64 {
                hash.put(write, index * 37 % 97, children[index as usize % 3])?;
            }
            for (index, key) in KEYS.iter().enumerate().rev() {
                radix.put(write, key, children[index % 3])?;
            }
            Ok(Root1 { hash, radix })
        })
        .unwrap();
        let before = store.stats().unwrap().live_resources;
        PLAN.begin(&source, &mut store).unwrap();
        let (store, copying_steps) = finish(store, PLAN);
        assert!(copying_steps > 97 + KEYS.len());
        assert_eq!(source.read(&store, |_, _| Ok(())), Err(Error::StaleHandle));

        Module::<Root2>::open(&store)
            .unwrap()
            .read(&store, |read, root| {
                assert_eq!(read.storage(root.hash.id())?, placement);
                assert_eq!(read.storage(root.radix.id())?, other(placement));
                assert_eq!(root.hash.len(read)?, 97);
                assert_eq!(root.radix.len(read)?, KEYS.len() as u64);
                let children = [
                    root.hash.get(read, &0)?.unwrap(),
                    root.hash.get(read, &37)?.unwrap(),
                    root.hash.get(read, &74)?.unwrap(),
                ];
                assert_ne!(children[0], children[1]);
                assert_ne!(children[0], children[2]);
                assert_ne!(children[1], children[2]);
                for index in 0..97u64 {
                    assert_eq!(
                        root.hash.get(read, &(index * 37 % 97))?,
                        Some(children[index as usize % 3])
                    );
                }
                for (index, key) in KEYS.iter().enumerate() {
                    assert_eq!(root.radix.get(read, key)?, Some(children[index % 3]));
                }
                for (index, child) in children.into_iter().enumerate() {
                    let child_storage = if index == 1 {
                        other(placement)
                    } else {
                        placement
                    };
                    assert_eq!(child.storage(read)?, child_storage);
                    let child = child.get(read)?;
                    assert_eq!(child.index, index as u64 + 100);
                    assert_eq!(child.leaf.storage(read)?, other(child_storage));
                    let leaf = child.leaf.get(read)?;
                    assert_eq!(read.storage(leaf.value.resource())?, other(child_storage));
                    assert_eq!(leaf.value.get(read)?, index as u64 * 10 + 1000);
                    assert_eq!(read.storage(leaf.values.id())?, other(child_storage));
                    assert_eq!(read.storage(leaf.wide_values.id())?, other(child_storage));
                    assert_eq!(leaf.values.len(read)?, 3);
                    assert_eq!(leaf.wide_values.len(read)?, 3);
                    for suffix in 0..3u8 {
                        let value = index as u64 * 10 + u64::from(suffix);
                        let values = leaf.values.get(read, &long_key(1024, suffix))?.unwrap();
                        let wide_values = leaf
                            .wide_values
                            .get(read, &long_key(4096, suffix))?
                            .unwrap();
                        for (map, delta) in [(values, 2000), (wide_values, 3000)] {
                            assert_eq!(read.storage(map.id())?, other(child_storage));
                            assert_eq!(map.len(read)?, 2);
                            for key in 0..2 {
                                assert_eq!(map.get(read, &key)?, Some(value + key * 100 + delta));
                            }
                        }
                    }
                }
                let mut cursor = root.radix.cursor(read, Unbounded, Unbounded)?;
                let mut actual = Vec::new();
                while let Some(key) = cursor.next_key(read)? {
                    actual.push(key);
                }
                let mut expected: Vec<_> = KEYS.iter().map(|key| key.to_vec()).collect();
                expected.sort();
                assert_eq!(actual, expected);
                for resource in &obsolete {
                    assert_eq!(read.meta(*resource), Err(Error::StaleHandle));
                }
                Ok(())
            })
            .unwrap();
        assert_eq!(store.stats().unwrap().live_resources, before);
    }
}

#[derive(Persistent)]
struct Scalars1 {
    hash: HashMap<u64, u32>,
    radix: RadixMap<u32, 32>,
    empty_hash: HashMap<u64, u32>,
    empty_radix: RadixMap<u32, 32>,
}
impl MemoryContract for Scalars1 {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct Scalars2 {
    hash: HashMap<u64, u64>,
    radix: RadixMap<u64, 32>,
    empty_hash: HashMap<u64, u64>,
    empty_radix: RadixMap<u64, 32>,
}
impl MemoryContract for Scalars2 {
    const VERSION: u32 = 2;
}

#[test]
fn pure_rebuild_helpers_convert_values_and_empty_maps() {
    fn convert(cx: &mut UpgradeContext<'_>, old: &Scalars1) -> Result<Scalars2> {
        Ok(Scalars2 {
            hash: cx.rebuild_hash_map(old.hash, |value| Ok(u64::from(value) + 7))?,
            radix: cx.rebuild_radix_map(old.radix, |value| Ok(u64::from(value) + 9))?,
            empty_hash: cx.rebuild_hash_map(old.empty_hash, |value| Ok(u64::from(value)))?,
            empty_radix: cx.rebuild_radix_map(old.empty_radix, |value| Ok(u64::from(value)))?,
        })
    }
    let mut store = fresh();
    let source = Module::create(&mut store, |write| {
        let hash = write.with_storage(Storage::Stable, HashMap::new)?;
        let radix = RadixMap::new(write)?;
        for (index, key) in KEYS.iter().enumerate().rev() {
            hash.put(write, index as u64, index as u32)?;
            radix.put(write, key, index as u32)?;
        }
        Ok(Scalars1 {
            hash,
            radix,
            empty_hash: HashMap::new(write)?,
            empty_radix: RadixMap::new(write)?,
        })
    })
    .unwrap();
    let plan = UpgradePlan::new([204; 32], convert);
    plan.begin(&source, &mut store).unwrap();
    let (store, _) = finish(store, plan);
    Module::<Scalars2>::open(&store)
        .unwrap()
        .read(&store, |read, root| {
            assert_eq!(read.storage(root.hash.id())?, Storage::Stable);
            assert_eq!(read.storage(root.radix.id())?, Storage::Retained);
            assert_eq!(root.hash.len(read)?, KEYS.len() as u64);
            assert_eq!(root.radix.len(read)?, KEYS.len() as u64);
            for (index, key) in KEYS.iter().enumerate() {
                assert_eq!(
                    root.hash.get(read, &(index as u64))?,
                    Some(index as u64 + 7)
                );
                assert_eq!(root.radix.get(read, key)?, Some(index as u64 + 9));
            }
            assert!(root.empty_hash.is_empty(read)?);
            assert!(root.empty_radix.is_empty(read)?);
            Ok(())
        })
        .unwrap();
}
