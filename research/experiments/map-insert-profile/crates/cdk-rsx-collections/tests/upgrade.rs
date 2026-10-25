#![cfg(feature = "derive")]

use cdk_rsx_collections::UpgradeCollections;
mod support;
use cdk_rsx_collections::{cell::Cell, map::Map};
use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_store::module::{MigrationPhase, Module, UpgradeContext, UpgradePlan, WorkBudget};
use cdk_rsx_store::{
    Error, MemoryContract, OwnerId, Persistent, Result, Store, StoreRead, StoreWrite, VecMemory,
};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Persistent)]
struct Item1 {
    number: u32,
    control: Cell<u64>,
}

#[derive(Persistent)]
struct Item2 {
    number: u64,
    control: Cell<u64>,
    enabled: bool,
}

#[derive(Persistent)]
struct Child1 {
    items: Map<u64, Item1>,
    names: Map<BoundedString<512>, u64>,
}

#[derive(Persistent)]
struct Child2 {
    items: Map<u64, Item2>,
    names: Map<BoundedString<512>, u128>,
}

#[derive(Persistent)]
struct Root1 {
    child: Child1,
    settings: Cell<u64>,
    title: BoundedString<64>,
}
impl cdk_rsx_store::MemoryContract for Root1 {
    const VERSION: u32 = 1;
}

#[derive(Persistent)]
struct Root2 {
    child: Child2,
    settings: Cell<u64>,
    title: BoundedString<64>,
}
impl cdk_rsx_store::MemoryContract for Root2 {
    const VERSION: u32 = 2;
}

#[derive(Persistent)]
struct AdoptedRoot {
    child: Child1,
    settings: Cell<u64>,
    enabled: bool,
}
impl cdk_rsx_store::MemoryContract for AdoptedRoot {
    const VERSION: u32 = 3;
}

#[derive(Persistent)]
struct SettingsOnly {
    settings: Cell<u64>,
}
impl cdk_rsx_store::MemoryContract for SettingsOnly {
    const VERSION: u32 = 4;
}

#[derive(Persistent)]
struct AliasedRoot {
    original: Child1,
    replacement: Map<u64, Item2>,
    settings: Cell<u64>,
}
impl cdk_rsx_store::MemoryContract for AliasedRoot {
    const VERSION: u32 = 5;
}

fn key(index: u64) -> BoundedString<512> {
    BoundedString::new(match index {
        0 => String::new(),
        1 => "a".to_owned(),
        2 => "b".repeat(512),
        _ => format!("row-{index:08}"),
    })
    .unwrap()
}

fn initial(n: u64) -> (Store<VecMemory>, Module<Root1>) {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let root = Module::create(&mut store, |write| new_root(write, n)).unwrap();
    (store, root)
}

fn new_root(write: &mut impl StoreWrite, n: u64) -> Result<Root1> {
    let items = Map::new(write)?;
    let names = Map::new(write)?;
    for index in 0..n {
        let control = Cell::new(write, index * 11)?;
        items.put(
            write,
            index,
            Item1 {
                number: index as u32,
                control,
            },
        )?;
        names.put(write, key(index), index * 7)?;
    }
    Ok(Root1 {
        child: Child1 { items, names },
        settings: Cell::new(write, 99)?,
        title: BoundedString::new("the original root")?,
    })
}

fn convert_item(old: Item1) -> Result<Item2> {
    Ok(Item2 {
        number: u64::from(old.number) + 100,
        control: old.control,
        enabled: true,
    })
}

fn upgrade_child(cx: &mut UpgradeContext<'_>, old: &Child1) -> Result<Child2> {
    Ok(Child2 {
        items: cx.rebuild_map(old.items, convert_item)?,
        names: cx.rebuild_map(old.names, |value| Ok(u128::from(value) + 10))?,
    })
}

fn upgrade_root(cx: &mut UpgradeContext<'_>, old: &Root1) -> Result<Root2> {
    Ok(Root2 {
        child: upgrade_child(cx, &old.child)?,
        settings: old.settings,
        title: old.title.clone(),
    })
}

const PLAN: UpgradePlan<Root1, Root2> = UpgradePlan::new([43; 32], upgrade_root);
const GENERATED_PLAN: UpgradePlan<Root1, Root2> = cdk_rsx_store::upgrade_plan!(
    Root1 => Root2,
    upgrade_root,
    sources = ["tests/upgrade.rs"],
    revision = "test.generated.v1"
);

fn drain(store: &mut Store<VecMemory>, owner: OwnerId) {
    for _ in 0..1000 {
        if store.write(owner, |write| write.reclaim_step(8)).unwrap() == 0 {
            return;
        }
    }
    panic!("reclamation did not finish");
}

fn reopen(store: &mut Store<VecMemory>) {
    let old = core::mem::replace(store, Store::format(VecMemory::new()).unwrap());
    *store = Store::open(old.into_memory()).unwrap();
}

fn finish<S: MemoryContract, T: MemoryContract>(
    plan: &UpgradePlan<S, T>,
    store: &mut Store<VecMemory>,
) {
    for _ in 0..1000 {
        let job = plan.open(store).unwrap();
        let owner = job.owner();
        let progress = job.step(store, WorkBudget::new(2, 8192)).unwrap();
        reopen(store);
        if progress.phase == MigrationPhase::Complete {
            drain(store, owner);
            return;
        }
    }
    panic!("upgrade did not finish");
}

fn assert_converted(store: &Store<VecMemory>, root: &Module<Root2>, n: u64) {
    root.read(store, |read, root| {
        assert_eq!(root.child.items.len(read)?, n);
        assert_eq!(root.child.names.len(read)?, n);
        assert_eq!(root.title.as_str(), "the original root");
        for index in 0..n {
            let item = root.child.items.get(read, &index)?.unwrap();
            assert_eq!(item.number, index + 100);
            assert!(item.enabled);
            assert_eq!(item.control.get(read)?, index * 11);
            assert_eq!(
                root.child.names.get(read, &key(index))?,
                Some(u128::from(index * 7) + 10)
            );
        }
        Ok(())
    })
    .unwrap();
}

#[test]
fn nested_conversion_reopens_each_batch_and_preserves_adopted_children() {
    let (mut store, old) = initial(9);
    let baseline = store.stats().unwrap().live_resources;
    let (old_items, old_names, settings, controls) = old
        .read(&store, |read, root| {
            Ok((
                root.child.items.id(),
                root.child.names.id(),
                root.settings.resource(),
                (0..9)
                    .map(|index| {
                        Ok(root
                            .child
                            .items
                            .get(read, &index)?
                            .unwrap()
                            .control
                            .resource())
                    })
                    .collect::<Result<Vec<_>>>()?,
            ))
        })
        .unwrap();
    let mut job = PLAN.begin(&old, &mut store).unwrap();
    let mut copy_turns = 0;
    loop {
        assert_eq!(
            support::call(&mut store, |store| old
                .update(store, |write, root| root.settings.set(write, 0))),
            Err(Error::Busy)
        );
        assert!(matches!(
            Module::<Root2>::open(&store),
            Err(Error::SchemaMismatch)
        ));
        assert_eq!(
            old.read(&store, |read, root| root.settings.get(read)),
            Ok(99)
        );
        let progress = job.step(&mut store, WorkBudget::new(2, 8192)).unwrap();
        copy_turns += 1;
        reopen(&mut store);
        job = PLAN.open(&store).unwrap();
        if progress.phase == MigrationPhase::Ready {
            break;
        }
        assert_eq!(progress.phase, MigrationPhase::Copying);
        assert!(copy_turns < 100);
    }
    assert!(copy_turns > 1);
    assert_eq!(
        job.step(&mut store, WorkBudget::new(2, 8192))
            .unwrap()
            .phase,
        MigrationPhase::Cleanup
    );
    assert_eq!(old.read(&store, |_, _| Ok(())), Err(Error::StaleHandle));
    let new = Module::<Root2>::open(&store).unwrap();
    assert_converted(&store, &new, 9);
    new.read(&store, |read, root| {
        assert_eq!(root.settings.resource(), settings);
        assert_ne!(root.child.items.id(), old_items);
        assert_ne!(root.child.names.id(), old_names);
        for (index, id) in controls.iter().enumerate() {
            assert_eq!(
                root.child
                    .items
                    .get(read, &(index as u64))?
                    .unwrap()
                    .control
                    .resource(),
                *id
            );
        }
        Ok(())
    })
    .unwrap();
    // Activation reopens the whole parent for writes before old storage cleanup.
    new.update(&mut store, |write, root| root.settings.set(write, 101))
        .unwrap();
    finish(&PLAN, &mut store);
    assert_eq!(store.stats().unwrap().live_resources, baseline);
    assert_eq!(store.stats().unwrap().retired_resources, 0);
    assert_eq!(
        new.read(&store, |read, root| root.settings.get(read)),
        Ok(101)
    );
    assert!(!new.migration_pending(&store).unwrap());
    store
        .read(new.owner(), |read| {
            for id in [old_items, old_names] {
                assert!(matches!(
                    read.meta(id),
                    Err(Error::Retired | Error::StaleHandle)
                ));
            }
            Ok(())
        })
        .unwrap();
}

static FAIL_SECOND_ITEM: AtomicBool = AtomicBool::new(false);

fn fallible_upgrade(cx: &mut UpgradeContext<'_>, old: &Root1) -> Result<Root2> {
    Ok(Root2 {
        child: Child2 {
            items: cx.rebuild_map(old.child.items, |value| {
                if value.number == 1 && FAIL_SECOND_ITEM.load(Ordering::SeqCst) {
                    return Err(Error::InvalidInput("injected mapper failure"));
                }
                convert_item(value)
            })?,
            names: cx.rebuild_map(old.child.names, |value| Ok(u128::from(value) + 10))?,
        },
        settings: old.settings,
        title: old.title.clone(),
    })
}

#[test]
fn mapper_failure_rolls_back_written_entries_and_progress_then_retries() {
    let (mut store, old) = initial(5);
    let baseline = store.stats().unwrap().live_resources;
    let plan = UpgradePlan::new([44; 32], fallible_upgrade);
    let job = plan.begin(&old, &mut store).unwrap();
    let progress = job.progress(&store).unwrap();
    let stats = store.stats().unwrap();
    FAIL_SECOND_ITEM.store(true, Ordering::SeqCst);
    assert_eq!(
        support::call(&mut store, |store| job
            .step(store, WorkBudget::new(3, 8192))),
        Err(Error::InvalidInput("injected mapper failure"))
    );
    FAIL_SECOND_ITEM.store(false, Ordering::SeqCst);
    assert_eq!(job.progress(&store).unwrap(), progress);
    let after = store.stats().unwrap();
    assert_eq!(after.live_resources, stats.live_resources);
    assert_eq!(after.allocated_blocks, stats.allocated_blocks);
    assert_eq!(after.allocated_bytes, stats.allocated_bytes);
    reopen(&mut store);
    finish(&plan, &mut store);
    let new = Module::<Root2>::open(&store).unwrap();
    assert_converted(&store, &new, 5);
    assert_eq!(store.stats().unwrap().live_resources, baseline);
}

#[test]
fn abort_after_first_map_completes_preserves_source_graph_and_adopted_cells() {
    let (mut store, old) = initial(5);
    let baseline = store.stats().unwrap().live_resources;
    let handles = old
        .read(&store, |_, root| {
            Ok((
                root.child.items.id(),
                root.child.names.id(),
                root.settings.resource(),
            ))
        })
        .unwrap();
    let job = PLAN.begin(&old, &mut store).unwrap();
    // Cross the boundary from the first map into the next map before aborting.
    for _ in 0..20 {
        let progress = job.step(&mut store, WorkBudget::new(2, 8192)).unwrap();
        if progress.items >= 6 {
            break;
        }
    }
    let copied = job.progress(&store).unwrap();
    assert!(copied.items >= 6);
    assert_eq!(copied.phase, MigrationPhase::Copying);
    reopen(&mut store);
    let job = PLAN.open(&store).unwrap();
    job.abort(&mut store).unwrap();
    finish(&PLAN, &mut store);
    let restored = Module::<Root1>::open(&store).unwrap();
    restored
        .read(&store, |read, root| {
            assert_eq!(
                (
                    root.child.items.id(),
                    root.child.names.id(),
                    root.settings.resource()
                ),
                handles
            );
            for index in 0..5 {
                let item = root.child.items.get(read, &index)?.unwrap();
                assert_eq!(item.number, index as u32);
                assert_eq!(item.control.get(read)?, index * 11);
                assert_eq!(root.child.names.get(read, &key(index))?, Some(index * 7));
            }
            Ok(())
        })
        .unwrap();
    restored
        .update(&mut store, |write, root| root.settings.set(write, 123))
        .unwrap();
    assert_eq!(store.stats().unwrap().live_resources, baseline);
    assert_eq!(store.stats().unwrap().retired_resources, 0);
}

fn reversed_declarations(cx: &mut UpgradeContext<'_>, old: &Root1) -> Result<Root2> {
    let names = cx.rebuild_map(old.child.names, |value| Ok(u128::from(value) + 10))?;
    let items = cx.rebuild_map(old.child.items, convert_item)?;
    Ok(Root2 {
        child: Child2 { items, names },
        settings: old.settings,
        title: old.title.clone(),
    })
}

#[test]
fn converter_identity_and_replayed_declaration_order_are_checked() {
    let (mut store, old) = initial(5);
    let job = PLAN.begin(&old, &mut store).unwrap();
    job.step(&mut store, WorkBudget::new(2, 8192)).unwrap();
    reopen(&mut store);
    let before = store.memory().as_bytes().to_vec();
    let wrong_identity = UpgradePlan::new([45; 32], upgrade_root);
    assert!(matches!(
        wrong_identity.open(&store),
        Err(Error::InvalidInput(_))
    ));
    let reordered = UpgradePlan::new([43; 32], reversed_declarations);
    match reordered.open(&store) {
        Ok(changed) => assert!(matches!(
            support::call(&mut store, |store| changed
                .step(store, WorkBudget::new(2, 8192))),
            Err(Error::InvalidInput(_))
        )),
        Err(Error::InvalidInput(_)) => {}
        Err(error) => panic!("unexpected declaration error: {error}"),
    }
    assert_eq!(store.memory().as_bytes(), before);
    finish(&PLAN, &mut store);
    assert_converted(&store, &Module::<Root2>::open(&store).unwrap(), 5);
}

#[test]
fn empty_maps_exact_batches_and_variable_length_keys_finish_without_leaks() {
    for n in [0, 1, 2, 4] {
        let (mut store, old) = initial(n);
        let baseline = store.stats().unwrap().live_resources;
        GENERATED_PLAN.begin(&old, &mut store).unwrap();
        finish(&GENERATED_PLAN, &mut store);
        assert_converted(&store, &Module::<Root2>::open(&store).unwrap(), n);
        assert_eq!(store.stats().unwrap().live_resources, baseline);
        assert_eq!(store.stats().unwrap().retired_resources, 0);
    }
}

#[test]
fn insufficient_budget_commits_no_progress_and_can_resume_with_more_budget() {
    let (mut store, old) = initial(3);
    let job = PLAN.begin(&old, &mut store).unwrap();
    let before = job.progress(&store).unwrap();
    let stats = store.stats().unwrap();
    for budget in [WorkBudget::new(0, 8192), WorkBudget::new(1, 0)] {
        assert_eq!(
            support::call(&mut store, |store| job.step(store, budget)),
            Err(Error::BudgetExceeded)
        );
        assert_eq!(job.progress(&store).unwrap(), before);
        assert_eq!(store.stats().unwrap(), stats);
    }
    reopen(&mut store);
    finish(&PLAN, &mut store);
    assert_converted(&store, &Module::<Root2>::open(&store).unwrap(), 3);
}

#[test]
fn wrong_store_rejects_begin_and_existing_job_before_mutation() {
    let (mut store, old) = initial(3);
    let (mut other, _) = initial(3);
    let before = other.memory().as_bytes().to_vec();
    assert!(matches!(
        support::call(&mut other, |other| PLAN.begin(&old, other)),
        Err(Error::WrongStore)
    ));
    assert!(matches!(
        support::call(&mut other, |other| PLAN.apply(
            &old,
            other,
            WorkBudget::new(10, 8192)
        )),
        Err(Error::WrongStore)
    ));
    let job = PLAN.begin(&old, &mut store).unwrap();
    assert_eq!(job.progress(&other), Err(Error::WrongStore));
    assert_eq!(
        support::call(&mut other, |other| job
            .step(other, WorkBudget::new(2, 8192))),
        Err(Error::WrongStore)
    );
    assert_eq!(
        support::call(&mut other, |other| job.abort(other)),
        Err(Error::WrongStore)
    );
    assert_eq!(other.memory().as_bytes(), before);
}

#[test]
fn scalar_conversion_without_rebuilds_adopts_the_entire_child_memory() {
    fn adopt(_: &mut UpgradeContext<'_>, old: &Root1) -> Result<AdoptedRoot> {
        Ok(AdoptedRoot {
            child: Child1 {
                items: old.child.items,
                names: old.child.names,
            },
            settings: old.settings,
            enabled: true,
        })
    }
    let (mut store, old) = initial(4);
    let before = store.stats().unwrap().live_resources;
    let old_maps = old
        .read(&store, |_, root| {
            Ok((root.child.items.id(), root.child.names.id()))
        })
        .unwrap();
    let plan = UpgradePlan::new([47; 32], adopt);
    plan.begin(&old, &mut store).unwrap();
    finish(&plan, &mut store);
    let new = Module::<AdoptedRoot>::open(&store).unwrap();
    new.read(&store, |read, root| {
        assert!(root.enabled);
        assert_eq!((root.child.items.id(), root.child.names.id()), old_maps);
        assert_eq!(root.child.items.get(read, &3)?.unwrap().number, 3);
        assert_eq!(root.settings.get(read)?, 99);
        Ok(())
    })
    .unwrap();
    assert_eq!(store.stats().unwrap().live_resources, before);
}

#[test]
fn repeated_map_conversion_reuses_the_first_replacement() {
    fn duplicate(cx: &mut UpgradeContext<'_>, old: &Root1) -> Result<Root2> {
        let first = cx.rebuild_map(old.child.items, convert_item)?;
        let result = upgrade_root(cx, old)?;
        assert_eq!(first.id(), result.child.items.id());
        Ok(result)
    }
    let (mut store, old) = initial(4);
    let before = store.stats().unwrap().live_resources;
    let plan = UpgradePlan::new([48; 32], duplicate);
    plan.begin(&old, &mut store).unwrap();
    finish(&plan, &mut store);
    let new = Module::<Root2>::open(&store).unwrap();
    new.read(&store, |read, root| {
        assert_eq!(root.child.items.len(read)?, 4);
        Ok(())
    })
    .unwrap();
    assert_eq!(store.stats().unwrap().live_resources, before);
}

#[test]
fn atomic_conversion_failures_leave_source_writable_without_a_pending_job() {
    fn fail_in_second_map(cx: &mut UpgradeContext<'_>, old: &Root1) -> Result<Root2> {
        Ok(Root2 {
            child: Child2 {
                items: cx.rebuild_map(old.child.items, convert_item)?,
                names: cx.rebuild_map(old.child.names, |value| {
                    if value == 14 {
                        return Err(Error::InvalidInput("atomic mapper rejected value"));
                    }
                    Ok(u128::from(value) + 10)
                })?,
            },
            settings: old.settings,
            title: old.title.clone(),
        })
    }
    let (mut store, old) = initial(5);
    let before = store.stats().unwrap();
    for budget in [WorkBudget::new(3, 8192), WorkBudget::new(20, 0)] {
        assert!(matches!(
            support::call(&mut store, |store| PLAN.apply(&old, store, budget)),
            Err(Error::BudgetExceeded)
        ));
        assert!(!old.migration_pending(&store).unwrap());
        old.update(&mut store, |_, _| Ok(())).unwrap();
    }
    let failing = UpgradePlan::new([49; 32], fail_in_second_map);
    assert!(matches!(
        support::call(&mut store, |store| failing.apply(
            &old,
            store,
            WorkBudget::new(20, 8192)
        )),
        Err(Error::InvalidInput("atomic mapper rejected value"))
    ));
    assert!(!old.migration_pending(&store).unwrap());
    old.update(&mut store, |_, _| Ok(())).unwrap();
    let after = store.stats().unwrap();
    assert_eq!(after.live_resources, before.live_resources);
    assert_eq!(after.retired_resources, before.retired_resources);
    assert_eq!(after.allocated_blocks, before.allocated_blocks);
    assert_eq!(after.allocated_bytes, before.allocated_bytes);
    old.read(&store, |read, root| {
        for index in 0..5 {
            let item = root.child.items.get(read, &index)?.unwrap();
            assert_eq!(item.number, index as u32);
            assert_eq!(item.control.get(read)?, index * 11);
            assert_eq!(root.child.names.get(read, &key(index))?, Some(index * 7));
        }
        Ok(())
    })
    .unwrap();
    // The same live source can immediately retry through the ordinary plan.
    PLAN.apply(&old, &mut store, WorkBudget::new(10, 8192))
        .unwrap();
    finish(&PLAN, &mut store);
    assert_converted(&store, &Module::<Root2>::open(&store).unwrap(), 5);
    assert_eq!(store.stats().unwrap().live_resources, before.live_resources);
}

#[test]
fn atomic_named_root_publishes_once_and_reopens_cleanup_without_affecting_other_root() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let west = Module::create_named(&mut store, "west", |write| new_root(write, 4)).unwrap();
    let east = Module::create_named(&mut store, "east", |write| new_root(write, 1)).unwrap();
    let before = store.stats().unwrap().live_resources;
    let settings = west
        .read(&store, |_, root| Ok(root.settings.resource()))
        .unwrap();
    let (new, cleanup) = PLAN
        .apply(&west, &mut store, WorkBudget::new(8, 8192))
        .unwrap();
    assert_eq!(
        cleanup.progress(&store).unwrap().phase,
        MigrationPhase::Cleanup
    );
    assert_eq!(west.read(&store, |_, _| Ok(())), Err(Error::StaleHandle));
    assert_eq!(new.owner(), west.owner());
    assert_converted(&store, &new, 4);
    assert_eq!(
        new.read(&store, |_, root| Ok(root.settings.resource()))
            .unwrap(),
        settings
    );
    new.update(&mut store, |write, root| root.settings.set(write, 321))
        .unwrap();
    east.update(&mut store, |write, root| root.settings.set(write, 456))
        .unwrap();
    assert!(matches!(
        PLAN.open_named(&store, "east"),
        Err(Error::NotFound)
    ));
    let owner = cleanup.owner();
    let mut completed = false;
    for _ in 0..100 {
        reopen(&mut store);
        let cleanup = PLAN.open_named(&store, "west").unwrap();
        if cleanup
            .step(&mut store, WorkBudget::new(2, 8192))
            .unwrap()
            .phase
            == MigrationPhase::Complete
        {
            completed = true;
            break;
        }
    }
    assert!(completed);
    drain(&mut store, owner);
    assert_eq!(store.stats().unwrap().live_resources, before);
    assert_eq!(store.stats().unwrap().retired_resources, 0);
    assert_eq!(
        new.read(&store, |read, root| root.settings.get(read)),
        Ok(321)
    );
    assert_eq!(
        east.read(&store, |read, root| root.settings.get(read)),
        Ok(456)
    );
}

#[test]
fn unused_rebuild_output_is_rejected_without_leaking_a_target_map() {
    fn unused(cx: &mut UpgradeContext<'_>, old: &Root1) -> Result<SettingsOnly> {
        let _unused = cx.rebuild_map(old.child.items, convert_item)?;
        Ok(SettingsOnly {
            settings: old.settings,
        })
    }
    let (mut store, old) = initial(4);
    let before = store.stats().unwrap();
    let plan = UpgradePlan::new([50; 32], unused);
    assert!(matches!(
        support::call(&mut store, |store| plan.begin(&old, store)),
        Err(Error::InvalidInput(_))
    ));
    assert!(matches!(
        support::call(&mut store, |store| plan.apply(
            &old,
            store,
            WorkBudget::new(10, 8192)
        )),
        Err(Error::InvalidInput(_))
    ));
    assert!(!old.migration_pending(&store).unwrap());
    old.update(&mut store, |_, _| Ok(())).unwrap();
    let after = store.stats().unwrap();
    assert_eq!(after.live_resources, before.live_resources);
    assert_eq!(after.allocated_blocks, before.allocated_blocks);
    assert_eq!(after.allocated_bytes, before.allocated_bytes);
}

#[test]
fn rebuilding_a_map_while_retaining_its_source_alias_is_rejected() {
    fn alias(cx: &mut UpgradeContext<'_>, old: &Root1) -> Result<AliasedRoot> {
        Ok(AliasedRoot {
            original: Child1 {
                items: old.child.items,
                names: old.child.names,
            },
            replacement: cx.rebuild_map(old.child.items, convert_item)?,
            settings: old.settings,
        })
    }
    let (mut store, old) = initial(4);
    let before = store.stats().unwrap();
    let plan = UpgradePlan::new([51; 32], alias);
    assert!(matches!(
        support::call(&mut store, |store| plan.begin(&old, store)),
        Err(Error::InvalidInput(_))
    ));
    assert!(matches!(
        support::call(&mut store, |store| plan.apply(
            &old,
            store,
            WorkBudget::new(10, 8192)
        )),
        Err(Error::InvalidInput(_))
    ));
    assert!(!old.migration_pending(&store).unwrap());
    old.update(&mut store, |_, _| Ok(())).unwrap();
    let after = store.stats().unwrap();
    assert_eq!(after.live_resources, before.live_resources);
    assert_eq!(after.allocated_blocks, before.allocated_blocks);
    assert_eq!(after.allocated_bytes, before.allocated_bytes);
}
