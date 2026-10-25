#![cfg(feature = "derive")]

use cdk_rsx_collections::UpgradeCollections;
mod support;
use cdk_rsx_collections::{cell::Cell, map::Map};
use cdk_rsx_store::module::{
    MigrationPhase, Module, ModuleRef, UpgradeContext, UpgradePlan, WorkBudget,
};
use cdk_rsx_store::{
    Error, HybridMemory, MemoryContract, OwnerId, Persistent, ResourceId, Result, Storage, Store,
    StoreRead, StoreWrite, VecMemory,
};
use std::sync::atomic::{AtomicUsize, Ordering};

type Backing = HybridMemory<VecMemory, VecMemory>;

#[derive(Persistent)]
struct Leaf1 {
    count: Cell<u32>,
    values: Map<u64, u32>,
}
impl cdk_rsx_store::MemoryContract for Leaf1 {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct Leaf2 {
    count: Cell<u64>,
    values: Map<u64, u64>,
}
impl cdk_rsx_store::MemoryContract for Leaf2 {
    const VERSION: u32 = 2;
}
#[derive(Persistent)]
struct Child1 {
    values: Map<u64, u32>,
    leaf: ModuleRef<Leaf1>,
    omitted: Cell<u64>,
}
impl cdk_rsx_store::MemoryContract for Child1 {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct Child2 {
    values: Map<u64, u64>,
    leaf: ModuleRef<Leaf2>,
    added: Cell<u64>,
}
impl cdk_rsx_store::MemoryContract for Child2 {
    const VERSION: u32 = 2;
}
#[derive(Persistent)]
struct Omitted {
    values: Map<u64, Cell<u64>>,
}
impl cdk_rsx_store::MemoryContract for Omitted {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct Root1 {
    children: Map<u64, ModuleRef<Child1>>,
    marker: Cell<u32>,
    omitted: ModuleRef<Omitted>,
}
impl cdk_rsx_store::MemoryContract for Root1 {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct Root2 {
    children: Map<u64, ModuleRef<Child2>>,
    marker: Cell<u64>,
    added: Map<u64, Cell<u64>>,
}
impl cdk_rsx_store::MemoryContract for Root2 {
    const VERSION: u32 = 2;
}

fn fresh() -> Store<Backing> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap()
}

fn initial(count: u64) -> (Store<Backing>, Module<Root1>, Vec<ResourceId>) {
    let mut store = fresh();
    let root = Module::create(&mut store, |write| {
        Ok(Root1 {
            children: Map::new(write)?,
            marker: Cell::new(write, 7)?,
            omitted: ModuleRef::new_in(write, Storage::Stable, |write| {
                let values = Map::new(write)?;
                let value = Cell::new(write, 999)?;
                values.put(write, 0, value)?;
                Ok(Omitted { values })
            })?,
        })
    })
    .unwrap();
    let mut obsolete = Vec::new();
    root.read(&store, |read, root| {
        let omitted = root.omitted.get(read)?;
        obsolete.extend([
            root.children.id(),
            root.marker.resource(),
            root.omitted.resource(),
            omitted.values.id(),
            omitted.values.get(read, &0)?.unwrap().resource(),
        ]);
        Ok(())
    })
    .unwrap();
    for index in 0..count {
        root.update(&mut store, |write, root| {
            let child = ModuleRef::new_in(write, Storage::Stable, |write| {
                let values = Map::new(write)?;
                for key in 0..3 {
                    values.put(write, key, (index * 10 + key) as u32)?;
                }
                Ok(Child1 {
                    values,
                    leaf: ModuleRef::new_in(write, Storage::Retained, |write| {
                        let values = Map::new(write)?;
                        for key in 0..2 {
                            values.put(write, key, (index * 100 + key) as u32)?;
                        }
                        Ok(Leaf1 {
                            count: Cell::new(write, index as u32)?,
                            values,
                        })
                    })?,
                    omitted: Cell::new(write, index)?,
                })
            })?;
            let child_value = child.get(write)?;
            let leaf = child_value.leaf.get(write)?;
            obsolete.extend([
                child.resource(),
                child_value.values.id(),
                child_value.leaf.resource(),
                child_value.omitted.resource(),
                leaf.values.id(),
                leaf.count.resource(),
            ]);
            root.children.put(write, index, child)?;
            Ok(())
        })
        .unwrap();
    }
    if count > 0 {
        root.update(&mut store, |write, root| {
            // These aliases occur after every unique child, beyond the old
            // bounded declaration table and after each first copy completed.
            let first = root.children.get(write, &0)?.unwrap();
            root.children.put(write, 10_000, first)?;
            root.children.put(write, 10_001, first)?;
            Ok(())
        })
        .unwrap();
    }
    (store, root, obsolete)
}

fn convert_leaf(cx: &mut UpgradeContext<'_>, previous: &Leaf1) -> Result<Leaf2> {
    Ok(Leaf2 {
        count: cx.convert_cell(previous.count, |_, value| Ok(u64::from(*value) + 1000))?,
        values: cx.rebuild_map(previous.values, |value| Ok(u64::from(value) + 2000))?,
    })
}
fn convert_child(cx: &mut UpgradeContext<'_>, previous: &Child1) -> Result<Child2> {
    // Reading the source is permitted; mutating it through create is not.
    let added = previous.omitted.get(cx.read())? + 3000;
    Ok(Child2 {
        values: cx.rebuild_map(previous.values, |value| Ok(u64::from(value) + 100))?,
        leaf: cx.upgrade_module(previous.leaf, convert_leaf)?,
        added: cx.create(|write| Cell::new(write, added))?,
    })
}
fn convert_root(cx: &mut UpgradeContext<'_>, previous: &Root1) -> Result<Root2> {
    Ok(Root2 {
        children: cx.rebuild_map_with(previous.children, |cx, child| {
            cx.upgrade_module(child, convert_child)
        })?,
        marker: cx.convert_cell(previous.marker, |_, value| Ok(u64::from(*value) + 10))?,
        added: cx.create_in(Storage::Stable, |write| {
            let added = Map::new(write)?;
            let value = Cell::new(write, 1234)?;
            added.put(write, 0, value)?;
            Ok(added)
        })?,
    })
}
const PLAN: UpgradePlan<Root1, Root2> = UpgradePlan::new([177; 32], convert_root);

fn drain(store: &mut Store<Backing>, owner: OwnerId) {
    for _ in 0..20_000 {
        if store.write(owner, |write| write.reclaim_step(8)).unwrap() == 0 {
            assert_eq!(store.stats().unwrap().retired_resources, 0);
            return;
        }
    }
    panic!("reclamation did not finish");
}

fn finish<S: MemoryContract, T: MemoryContract>(
    mut store: Store<Backing>,
    plan: UpgradePlan<S, T>,
) -> (Store<Backing>, usize) {
    let mut copying_turns = 0;
    for _ in 1..30_000 {
        // No Rust continuation, closure, cached descriptor or handle lives
        // across turns: every step reconstructs its durable continuation.
        store = Store::open(store.into_memory()).unwrap();
        let job = plan.open(&store).unwrap();
        let owner = job.owner();
        let before = job.progress(&store).unwrap();
        let after = job.step(&mut store, WorkBudget::new(1, 64 * 1024)).unwrap();
        if before.phase == MigrationPhase::Copying {
            copying_turns += 1;
            assert!(after.items - before.items <= 1);
            assert!(after.bytes - before.bytes <= 64 * 1024);
        }
        if after.phase == MigrationPhase::Complete {
            drain(&mut store, owner);
            return (store, copying_turns);
        }
    }
    panic!("upgrade did not finish");
}

#[test]
fn dynamic_children_exceed_old_registry_limit_preserve_late_aliases_and_dispose_old_graph() {
    let count = 130;
    let (mut store, source, obsolete) = initial(count);
    let before = store.stats().unwrap();
    PLAN.begin(&source, &mut store).unwrap();
    let (store, turns) = finish(store, PLAN);
    assert!(
        turns > count as usize * 6,
        "nested entries must share the item allowance"
    );
    let target = Module::<Root2>::open(&store).unwrap();
    target
        .read(&store, |read, root| {
            assert_eq!(root.children.len(read)?, count + 2);
            assert_eq!(root.marker.get(read)?, 17);
            assert_eq!(read.storage(root.added.id())?, Storage::Stable);
            assert_eq!(root.added.get(read, &0)?.unwrap().get(read)?, 1234);
            let first = root.children.get(read, &0)?.unwrap();
            assert_eq!(root.children.get(read, &10_000)?, Some(first));
            assert_eq!(root.children.get(read, &10_001)?, Some(first));
            for index in 0..count {
                let child = root.children.get(read, &index)?.unwrap();
                assert_eq!(child.storage(read)?, Storage::Stable);
                let child = child.get(read)?;
                assert_eq!(read.storage(child.values.id())?, Storage::Stable);
                assert_eq!(read.storage(child.added.resource())?, Storage::Stable);
                assert_eq!(child.added.get(read)?, index + 3000);
                for key in 0..3 {
                    assert_eq!(child.values.get(read, &key)?, Some(index * 10 + key + 100));
                }
                assert_eq!(child.leaf.storage(read)?, Storage::Retained);
                let leaf = child.leaf.get(read)?;
                assert_eq!(read.storage(leaf.count.resource())?, Storage::Retained);
                assert_eq!(leaf.count.get(read)?, index + 1000);
                for key in 0..2 {
                    assert_eq!(leaf.values.get(read, &key)?, Some(index * 100 + key + 2000));
                }
            }
            for resource in &obsolete {
                assert_eq!(read.meta(*resource), Err(Error::StaleHandle));
            }
            Ok(())
        })
        .unwrap();
    // Every child replaced one omitted cell with one new cell. The root
    // omitted a three-resource subtree and added a two-resource subtree.
    assert_eq!(
        store.stats().unwrap().live_resources,
        before.live_resources - 1
    );
}

#[test]
fn abort_in_the_middle_of_nested_entry_restores_original_graph_and_allocation_baseline() {
    let (mut store, source, _) = initial(6);
    let cold = store.stats().unwrap();
    PLAN.begin(&source, &mut store)
        .unwrap()
        .abort(&mut store)
        .unwrap();
    let (warmed, _) = finish(store, PLAN);
    store = warmed;
    let source = Module::<Root1>::open(&store).unwrap();
    let before = store.stats().unwrap();
    // First use adds two owner/kind index keys (migration job and engine).
    // Their leaf/branch metadata is retained for reuse: four 256-byte blocks.
    // This capacity survives a committed multi-message abort; target payloads
    // do not. A subsequent abort must restore the exact warmed baseline.
    assert_eq!(before.live_resources, cold.live_resources);
    assert_eq!(before.allocated_blocks, cold.allocated_blocks + 4);
    assert_eq!(before.allocated_bytes, cold.allocated_bytes + 1024);
    PLAN.begin(&source, &mut store).unwrap();
    for _ in 0..3 {
        store = Store::open(store.into_memory()).unwrap();
        PLAN.open(&store)
            .unwrap()
            .step(&mut store, WorkBudget::new(1, 4096))
            .unwrap();
    }
    PLAN.open(&store).unwrap().abort(&mut store).unwrap();
    let (mut store, _) = finish(store, PLAN);
    let reopened = Module::<Root1>::open(&store).unwrap();
    reopened
        .update(&mut store, |write, root| {
            assert_eq!(root.children.len(write)?, 8);
            assert_eq!(root.marker.get(write)?, 7);
            for index in 0..6 {
                let child = root.children.get(write, &index)?.unwrap().get(write)?;
                assert_eq!(child.values.get(write, &2)?, Some((index * 10 + 2) as u32));
                assert_eq!(child.leaf.get(write)?.count.get(write)?, index as u32);
            }
            root.marker.set(write, 8)
        })
        .unwrap();
    let after = store.stats().unwrap();
    assert_eq!(after.live_resources, before.live_resources);
    assert_eq!(after.allocated_blocks, before.allocated_blocks);
    assert_eq!(after.allocated_bytes, before.allocated_bytes);
}

static CONSTRUCTIONS: AtomicUsize = AtomicUsize::new(0);
#[derive(Persistent)]
struct OnceRoot {
    children: Map<u64, ModuleRef<Child2>>,
    created: Map<u64, Cell<u64>>,
}
impl cdk_rsx_store::MemoryContract for OnceRoot {
    const VERSION: u32 = 2;
}
fn convert_once(cx: &mut UpgradeContext<'_>, previous: &Root1) -> Result<OnceRoot> {
    Ok(OnceRoot {
        children: cx.rebuild_map_with(previous.children, |cx, child| {
            cx.upgrade_module(child, convert_child)
        })?,
        created: cx.create(|write| {
            CONSTRUCTIONS.fetch_add(1, Ordering::SeqCst);
            let created = Map::new(write)?;
            let cell = Cell::new(write, 42)?;
            created.put(write, 0, cell)?;
            created.put(write, 1, cell)?;
            Ok(created)
        })?,
    })
}

#[test]
fn constructors_execute_once_and_nested_new_graphs_keep_their_handles_across_replay() {
    CONSTRUCTIONS.store(0, Ordering::SeqCst);
    let plan = UpgradePlan::new([178; 32], convert_once);
    let (mut store, source, _) = initial(3);
    plan.begin(&source, &mut store).unwrap();
    assert_eq!(CONSTRUCTIONS.load(Ordering::SeqCst), 1);
    let (store, turns) = finish(store, plan);
    assert_eq!(turns, 20, "three nested copies plus two late aliases");
    assert_eq!(CONSTRUCTIONS.load(Ordering::SeqCst), 1);
    Module::<OnceRoot>::open(&store)
        .unwrap()
        .read(&store, |read, root| {
            let first = root.created.get(read, &0)?.unwrap();
            assert_eq!(root.created.get(read, &1)?, Some(first));
            assert_eq!(first.get(read)?, 42);
            Ok(())
        })
        .unwrap();
}

#[derive(Persistent)]
struct Empty2 {
    marker: u64,
}
impl cdk_rsx_store::MemoryContract for Empty2 {
    const VERSION: u32 = 2;
}

#[test]
fn constructor_cannot_mutate_frozen_source_even_if_the_error_is_caught() {
    fn convert(cx: &mut UpgradeContext<'_>, old: &Root1) -> Result<Empty2> {
        let result = cx.create(|write| {
            let _ = old.marker.set(write, 999);
            Ok(())
        });
        // Catching either error must not authorize committing this migration.
        let _ = result;
        Ok(Empty2 { marker: 1 })
    }
    let (mut store, root, _) = initial(1);
    let baseline = store.stats().unwrap();
    let plan = UpgradePlan::new([179; 32], convert);
    assert!(matches!(
        support::call(&mut store, |store| plan.begin(&root, store)),
        Err(Error::InvalidInput(
            "upgrade constructor cannot mutate existing resources"
        ))
    ));
    assert!(!root.migration_pending(&store).unwrap());
    assert_eq!(
        store.stats().unwrap().live_resources,
        baseline.live_resources
    );
    root.read(&store, |read, root| {
        assert_eq!(root.marker.get(read)?, 7);
        Ok(())
    })
    .unwrap();
}

#[test]
fn constructor_and_root_cannot_drop_new_allocations_silently() {
    fn constructor_orphan(cx: &mut UpgradeContext<'_>, _: &Root1) -> Result<Empty2> {
        cx.create(|write| {
            let _ = Cell::new(write, 99_u64)?;
            Ok(())
        })?;
        Ok(Empty2 { marker: 1 })
    }
    fn root_orphan(cx: &mut UpgradeContext<'_>, _: &Root1) -> Result<Empty2> {
        let _ = cx.create(|write| Cell::new(write, 99_u64))?;
        Ok(Empty2 { marker: 1 })
    }
    let (mut store, root, _) = initial(1);
    let baseline = store.stats().unwrap();
    for convert in [
        constructor_orphan as fn(&mut UpgradeContext<'_>, &Root1) -> Result<Empty2>,
        root_orphan,
    ] {
        let plan = UpgradePlan::new([180; 32], convert);
        assert!(matches!(
            support::call(&mut store, |store| plan.begin(&root, store)),
            Err(Error::InvalidInput(_))
        ));
        assert!(!root.migration_pending(&store).unwrap());
        let after = store.stats().unwrap();
        assert_eq!(after.live_resources, baseline.live_resources);
        assert_eq!(after.allocated_bytes, baseline.allocated_bytes);
    }
}

#[derive(Persistent)]
struct IncompatibleRoot {
    first: Cell<u64>,
    incompatible: Cell<u128>,
}
impl cdk_rsx_store::MemoryContract for IncompatibleRoot {
    const VERSION: u32 = 2;
}

#[test]
fn incompatible_conversions_of_the_same_cell_alias_roll_back_the_entire_declaration() {
    fn convert(cx: &mut UpgradeContext<'_>, old: &Root1) -> Result<IncompatibleRoot> {
        Ok(IncompatibleRoot {
            first: cx.convert_cell(old.marker, |_, value| Ok(u64::from(*value)))?,
            incompatible: cx.convert_cell(old.marker, |_, value| Ok(u128::from(*value)))?,
        })
    }
    let (mut store, root, _) = initial(1);
    let before = store.stats().unwrap();
    let plan = UpgradePlan::new([181; 32], convert);
    assert!(matches!(
        support::call(&mut store, |store| plan.begin(&root, store)),
        Err(Error::InvalidInput(
            "shared upgrade source has incompatible target"
        ))
    ));
    assert_eq!(store.stats().unwrap().live_resources, before.live_resources);
    assert_eq!(
        store.stats().unwrap().allocated_bytes,
        before.allocated_bytes
    );
    assert!(!root.migration_pending(&store).unwrap());
}

#[derive(Persistent)]
struct Entry2 {
    child: ModuleRef<Child2>,
    marker: u64,
}
#[derive(Persistent)]
struct EntryRoot2 {
    children: Map<u64, Entry2>,
}
impl cdk_rsx_store::MemoryContract for EntryRoot2 {
    const VERSION: u32 = 2;
}
fn entries(cx: &mut UpgradeContext<'_>, old: &Root1, marker: u64) -> Result<EntryRoot2> {
    Ok(EntryRoot2 {
        children: cx.rebuild_map_with(old.children, move |cx, previous| {
            Ok(Entry2 {
                child: cx.upgrade_module(previous, convert_child)?,
                marker,
            })
        })?,
    })
}

#[test]
fn active_entry_scalar_replay_drift_is_rejected_without_advancing_or_allocating() {
    let correct = UpgradePlan::new([182; 32], |cx, old| entries(cx, old, 11));
    let changed = UpgradePlan::new([182; 32], |cx, old| entries(cx, old, 12));
    let (mut store, root, _) = initial(2);
    correct.begin(&root, &mut store).unwrap();
    correct
        .open(&store)
        .unwrap()
        .step(&mut store, WorkBudget::new(1, 4096))
        .unwrap();
    store = Store::open(store.into_memory()).unwrap();
    let job = changed.open(&store).unwrap();
    let progress = job.progress(&store).unwrap();
    let stats = store.stats().unwrap();
    assert_eq!(
        support::call(&mut store, |store| job
            .step(store, WorkBudget::new(1, 4096))),
        Err(Error::InvalidInput("upgrade target entry changed"))
    );
    assert_eq!(job.progress(&store).unwrap(), progress);
    assert_eq!(
        store.stats().unwrap().allocated_bytes,
        stats.allocated_bytes
    );
    let (store, _) = finish(store, correct);
    Module::<EntryRoot2>::open(&store)
        .unwrap()
        .read(&store, |read, root| {
            assert_eq!(root.children.get(read, &0)?.unwrap().marker, 11);
            Ok(())
        })
        .unwrap();
}

#[derive(Persistent)]
struct OneCellRoot2 {
    value: Cell<u64>,
}
impl cdk_rsx_store::MemoryContract for OneCellRoot2 {
    const VERSION: u32 = 2;
}

#[test]
fn each_constructor_is_isolated_from_resources_created_by_earlier_invocations() {
    fn convert(cx: &mut UpgradeContext<'_>, _: &Root1) -> Result<OneCellRoot2> {
        let first = cx.create(|write| Cell::new(write, 1_u64))?;
        let _ = cx.create(|write| {
            let _ = first.set(write, 2);
            Ok(())
        });
        Ok(OneCellRoot2 { value: first })
    }
    let (mut store, source, _) = initial(1);
    let before = store.stats().unwrap();
    let plan = UpgradePlan::new([183; 32], convert);
    assert!(matches!(
        support::call(&mut store, |store| plan.begin(&source, store)),
        Err(Error::InvalidInput(
            "upgrade constructor cannot mutate existing resources"
        ))
    ));
    assert_eq!(
        store.stats().unwrap().allocated_bytes,
        before.allocated_bytes
    );
    assert_eq!(store.stats().unwrap().live_resources, before.live_resources);
    assert!(!source.migration_pending(&store).unwrap());
}

#[derive(Persistent)]
struct AliasRoot2 {
    first: Cell<u64>,
    second: Cell<u64>,
    adopted: Map<u64, Cell<u64>>,
}
impl cdk_rsx_store::MemoryContract for AliasRoot2 {
    const VERSION: u32 = 2;
}

#[test]
fn matching_cell_aliases_convert_once_and_constructors_can_adopt_frozen_handles() {
    fn convert(cx: &mut UpgradeContext<'_>, old: &Root1) -> Result<AliasRoot2> {
        let existing = old
            .omitted
            .get(cx.read())?
            .values
            .get(cx.read(), &0)?
            .unwrap();
        Ok(AliasRoot2 {
            first: cx.convert_cell(old.marker, |_, value| Ok(u64::from(*value) + 100))?,
            second: cx.convert_cell(old.marker, |_, _| {
                panic!("a matching alias must reuse its first conversion")
            })?,
            adopted: cx.create(|write| {
                assert_eq!(existing.get(write)?, 999);
                let map = Map::new(write)?;
                map.put(write, 0, existing)?;
                Ok(map)
            })?,
        })
    }
    let (mut store, source, _) = initial(2);
    let adopted = source
        .read(&store, |read, root| {
            Ok(root.omitted.get(read)?.values.get(read, &0)?.unwrap())
        })
        .unwrap();
    let plan = UpgradePlan::new([184; 32], convert);
    plan.begin(&source, &mut store).unwrap();
    let (store, _) = finish(store, plan);
    Module::<AliasRoot2>::open(&store)
        .unwrap()
        .read(&store, |read, root| {
            assert_eq!(root.first, root.second);
            assert_eq!(root.first.get(read)?, 107);
            assert_eq!(root.adopted.get(read, &0)?, Some(adopted));
            assert_eq!(adopted.get(read)?, 999);
            Ok(())
        })
        .unwrap();
}

#[test]
fn distinct_child_modules_share_one_rebuilt_map() {
    let (mut store, source, _) = initial(2);
    let shared = source
        .update(&mut store, |write, root| {
            let first = root.children.get(write, &0)?.unwrap().get(write)?.values;
            let second = root.children.get(write, &1)?.unwrap();
            let replaced = second.update(write, |_, child| {
                let previous = child.values;
                child.values = first;
                Ok(previous)
            })?;
            write.dispose(replaced.id())?;
            Ok(first)
        })
        .unwrap();
    drain(&mut store, source.owner());
    PLAN.begin(&source, &mut store).unwrap();
    let (store, _) = finish(store, PLAN);
    Module::<Root2>::open(&store)
        .unwrap()
        .read(&store, |read, root| {
            let first = root.children.get(read, &0)?.unwrap();
            let second = root.children.get(read, &1)?.unwrap();
            assert_ne!(first, second, "only their map is aliased");
            let first_values = first.get(read)?.values;
            let second_values = second.get(read)?.values;
            assert_eq!(first_values.id(), second_values.id());
            for key in 0..3 {
                assert_eq!(second_values.get(read, &key)?, Some(key + 100));
            }
            assert_eq!(shared.len(read), Err(Error::StaleHandle));
            Ok(())
        })
        .unwrap();
}
