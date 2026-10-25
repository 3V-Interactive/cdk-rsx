#![cfg(feature = "derive")]

use cdk_rsx_collections::UpgradeCollections;
mod support;
use cdk_rsx_collections::map::Map;
use cdk_rsx_store::module::{
    MigrationPhase, Module, ModuleRef, UpgradeContext, UpgradePlan, WorkBudget,
};
use cdk_rsx_store::{
    Codec, Error, HybridMemory, Persistent, Result, Storage, Store, StoreRead, StoreWrite,
    VecMemory,
};

#[derive(Persistent)]
struct Leaf1 {
    count: u64,
}
impl cdk_rsx_store::MemoryContract for Leaf1 {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct Leaf2 {
    count: u64,
}
impl cdk_rsx_store::MemoryContract for Leaf2 {
    const VERSION: u32 = 2;
}

#[derive(Persistent)]
struct Child1 {
    values: Map<u64, u32>,
    leaf: ModuleRef<Leaf1>,
}
impl cdk_rsx_store::MemoryContract for Child1 {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct Child2 {
    values: Map<u64, u64>,
    leaf: ModuleRef<Leaf2>,
}
impl cdk_rsx_store::MemoryContract for Child2 {
    const VERSION: u32 = 2;
}
#[derive(Persistent)]
struct Root1 {
    child: ModuleRef<Child1>,
}
impl cdk_rsx_store::MemoryContract for Root1 {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct Root2 {
    child: ModuleRef<Child2>,
}
impl cdk_rsx_store::MemoryContract for Root2 {
    const VERSION: u32 = 2;
}

type Backing = HybridMemory<VecMemory, VecMemory>;
fn initial() -> (Store<Backing>, Module<Root1>) {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap();
    let root = Module::create_in(&mut store, Storage::Stable, |tx| {
        Ok(Root1 {
            child: ModuleRef::new_in(tx, Storage::Retained, |tx| {
                Ok(Child1 {
                    values: tx.with_storage(Storage::Stable, |tx| {
                        let map = Map::new(tx)?;
                        for index in 0..5 {
                            map.put(tx, index, index as u32)?;
                        }
                        Ok(map)
                    })?,
                    leaf: ModuleRef::new_in(tx, Storage::Stable, |_| Ok(Leaf1 { count: 9 }))?,
                })
            })?,
        })
    })
    .unwrap();
    (store, root)
}

fn upgrade_child(cx: &mut UpgradeContext<'_>, old: &Child1) -> Result<Child2> {
    Ok(Child2 {
        values: cx.rebuild_map(old.values, |value| Ok(u64::from(value) + 100))?,
        leaf: cx.upgrade_module(old.leaf, |_, old| {
            Ok(Leaf2 {
                count: old.count + 10,
            })
        })?,
    })
}
fn upgrade_root(cx: &mut UpgradeContext<'_>, old: &Root1) -> Result<Root2> {
    Ok(Root2 {
        child: cx.upgrade_module(old.child, upgrade_child)?,
    })
}
const PLAN: UpgradePlan<Root1, Root2> = UpgradePlan::new([137; 32], upgrade_root);

fn finish(mut store: Store<Backing>) -> Store<Backing> {
    for _ in 0..200 {
        store = Store::open(store.into_memory()).unwrap();
        let job = PLAN.open(&store).unwrap();
        if job
            .step(&mut store, WorkBudget::new(2, 4096))
            .unwrap()
            .phase
            == MigrationPhase::Complete
        {
            for _ in 0..200 {
                if store.write(job.owner(), |tx| tx.reclaim_step(4)).unwrap() == 0 {
                    return store;
                }
            }
            panic!("reclamation did not finish");
        }
    }
    panic!("upgrade did not finish");
}

#[test]
fn multilevel_upgrade_reopens_and_preserves_each_module_and_map_placement() {
    let (mut store, old) = initial();
    let baseline = store.stats().unwrap().live_resources;
    PLAN.begin(&old, &mut store).unwrap();
    store = finish(store);
    let new = Module::<Root2>::open(&store).unwrap();
    new.update(&mut store, |tx, root| {
        assert_eq!(tx.current_storage(), Storage::Stable);
        assert_eq!(root.child.storage(tx)?, Storage::Retained);
        root.child.update(tx, |tx, child| {
            assert_eq!(tx.current_storage(), Storage::Retained);
            assert_eq!(tx.storage(child.values.id())?, Storage::Stable);
            assert_eq!(child.leaf.storage(tx)?, Storage::Stable);
            child.leaf.update(tx, |tx, leaf| {
                assert_eq!(tx.current_storage(), Storage::Stable);
                assert_eq!(leaf.count, 19);
                leaf.count += 1;
                Ok(())
            })?;
            assert_eq!(tx.current_storage(), Storage::Retained);
            for index in 0..5 {
                assert_eq!(child.values.get(tx, &index)?, Some(index + 100));
            }
            Ok(())
        })?;
        assert_eq!(tx.current_storage(), Storage::Stable);
        Ok(())
    })
    .unwrap();
    assert_eq!(store.stats().unwrap().live_resources, baseline);
    assert_eq!(store.stats().unwrap().retired_resources, 0);
}

#[test]
fn replay_checks_child_scalar_contents_behind_unchanged_target_handle() {
    fn changed(cx: &mut UpgradeContext<'_>, old: &Root1) -> Result<Root2> {
        Ok(Root2 {
            child: cx.upgrade_module(old.child, |cx, old| {
                Ok(Child2 {
                    values: cx.rebuild_map(old.values, |value| Ok(u64::from(value) + 100))?,
                    leaf: cx.upgrade_module(old.leaf, |_, old| {
                        Ok(Leaf2 {
                            count: old.count + 11,
                        })
                    })?,
                })
            })?,
        })
    }
    let (mut store, old) = initial();
    PLAN.begin(&old, &mut store).unwrap();
    let before = PLAN.open(&store).unwrap().progress(&store).unwrap();
    let changed = UpgradePlan::new([137; 32], changed);
    let job = changed.open(&store).unwrap();
    assert_eq!(
        support::call(&mut store, |store| job
            .step(store, WorkBudget::new(2, 4096))),
        Err(Error::InvalidInput("upgrade target module changed"))
    );
    assert_eq!(job.progress(&store).unwrap(), before);
    let _ = finish(store);
}

#[test]
fn abort_reclaims_new_multilevel_modules_without_retiring_the_source() {
    let (mut store, old) = initial();
    let baseline = store.stats().unwrap().live_resources;
    let original = old.read(&store, |_, root| Ok(root.child)).unwrap();
    let job = PLAN.begin(&old, &mut store).unwrap();
    job.step(&mut store, WorkBudget::new(2, 4096)).unwrap();
    job.abort(&mut store).unwrap();
    store = finish(store);
    let reopened = Module::<Root1>::open(&store).unwrap();
    reopened
        .read(&store, |read, root| {
            assert_eq!(root.child, original);
            root.child.read(read, |read, child| {
                assert_eq!(child.values.get(read, &4)?, Some(4));
                assert_eq!(child.leaf.get(read)?.count, 9);
                Ok(())
            })
        })
        .unwrap();
    assert_eq!(store.stats().unwrap().live_resources, baseline);
    assert_eq!(store.stats().unwrap().retired_resources, 0);
}

#[test]
fn child_revision_is_checked_even_when_its_record_shape_is_unchanged() {
    assert_eq!(Leaf1::SCHEMA, Leaf2::SCHEMA);
    let (store, root) = initial();
    root.read(&store, |read, root| {
        let child = root.child.get(read)?;
        let wrong = ModuleRef::<Leaf2>::from_resource(child.leaf.resource());
        assert!(matches!(wrong.get(read), Err(Error::SchemaMismatch)));
        Ok(())
    })
    .unwrap();
}

#[test]
fn discarded_replacement_child_is_rejected_and_allocations_roll_back() {
    #[derive(Persistent)]
    struct Empty {
        marker: u64,
    }
    impl cdk_rsx_store::MemoryContract for Empty {
        const VERSION: u32 = 2;
    }
    fn orphan(cx: &mut UpgradeContext<'_>, old: &Root1) -> Result<Empty> {
        let _ = cx.upgrade_module(old.child, upgrade_child)?;
        Ok(Empty { marker: 0 })
    }
    let (mut store, root) = initial();
    let baseline = store.stats().unwrap();
    let plan = UpgradePlan::new([138; 32], orphan);
    assert!(matches!(
        support::call(&mut store, |store| plan.begin(&root, store)),
        Err(Error::InvalidInput(_))
    ));
    assert_eq!(
        store.stats().unwrap().live_resources,
        baseline.live_resources
    );
    assert_eq!(
        store.stats().unwrap().allocated_bytes,
        baseline.allocated_bytes
    );
    assert!(!root.migration_pending(&store).unwrap());
}

#[test]
fn atomic_nested_upgrade_rolls_back_budget_failure_then_publishes_both_tiers() {
    let (mut store, old) = initial();
    let baseline = store.stats().unwrap();
    let original = old.read(&store, |_, root| Ok(root.child)).unwrap();
    assert!(matches!(
        support::call(&mut store, |store| PLAN.apply(
            &old,
            store,
            WorkBudget::new(2, 4096)
        )),
        Err(Error::BudgetExceeded)
    ));
    assert!(!old.migration_pending(&store).unwrap());
    old.update(&mut store, |tx, root| {
        assert_eq!(root.child, original);
        root.child.read(tx, |read, child| {
            assert_eq!(child.values.get(read, &4)?, Some(4));
            assert_eq!(child.leaf.get(read)?.count, 9);
            Ok(())
        })
    })
    .unwrap();
    let after = store.stats().unwrap();
    assert_eq!(after.live_resources, baseline.live_resources);
    assert_eq!(after.allocated_blocks, baseline.allocated_blocks);
    assert_eq!(after.allocated_bytes, baseline.allocated_bytes);

    let (new, job) = PLAN
        .apply(&old, &mut store, WorkBudget::new(5, 4096))
        .unwrap();
    assert_eq!(job.progress(&store).unwrap().phase, MigrationPhase::Cleanup);
    new.update(&mut store, |tx, root| {
        assert_eq!(tx.current_storage(), Storage::Stable);
        assert_eq!(root.child.storage(tx)?, Storage::Retained);
        root.child.read(tx, |read, child| {
            assert_eq!(read.storage(child.values.id())?, Storage::Stable);
            assert_eq!(child.values.get(read, &4)?, Some(104));
            assert_eq!(child.leaf.storage(read)?, Storage::Stable);
            assert_eq!(child.leaf.get(read)?.count, 19);
            Ok(())
        })
    })
    .unwrap();
    store = finish(store);
    assert_eq!(
        store.stats().unwrap().live_resources,
        baseline.live_resources
    );
    assert_eq!(store.stats().unwrap().retired_resources, 0);
}
