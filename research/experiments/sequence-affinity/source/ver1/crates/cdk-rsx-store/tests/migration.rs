#![cfg(feature = "derive")]

mod support;
use cdk_rsx_store::collections::map::Map;
use cdk_rsx_store::module::{Migration, MigrationPhase, Module, Step, WorkBudget};
use cdk_rsx_store::{Error, OwnerId, Persistent, Result, Store, StoreWrite, VecMemory};

const PLAN: [u8; 32] = [17; 32];
#[derive(Persistent)]
struct V1 {
    accounts: Map<u64, u64>,
}
impl cdk_rsx_store::MemoryContract for V1 {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct V2 {
    accounts: Map<u64, u128>,
    count: u64,
}
impl cdk_rsx_store::MemoryContract for V2 {
    const VERSION: u32 = 2;
}
#[derive(Persistent)]
struct Adopted {
    accounts: Map<u64, u64>,
    enabled: bool,
}
impl cdk_rsx_store::MemoryContract for Adopted {
    const VERSION: u32 = 3;
}
#[derive(Persistent)]
struct Other {
    count: u64,
}
impl cdk_rsx_store::MemoryContract for Other {
    const VERSION: u32 = 1;
}

fn initial(n: u64) -> (Store<VecMemory>, Module<V1>) {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let module = Module::create(&mut store, |write| {
        let accounts = Map::new(write)?;
        for i in 0..n {
            accounts.put(write, i, i * 11)?;
        }
        Ok(V1 { accounts })
    })
    .unwrap();
    (store, module)
}
fn begin(store: &mut Store<VecMemory>, source: &Module<V1>) -> Migration<V1, V2> {
    Migration::begin(source, store, PLAN, |write, source| {
        write.retire_after_cutover(source.accounts.id())?;
        Ok(V2 {
            accounts: Map::new(write)?,
            count: 0,
        })
    })
    .unwrap()
}
fn batch(job: &Migration<V1, V2>, store: &mut Store<VecMemory>) -> Result<MigrationPhase> {
    Ok(job
        .step(
            store,
            WorkBudget::new(3, 128),
            |write, source, target, cursor, budget| {
                let mut key = if cursor.is_empty() {
                    0
                } else {
                    u64::from_le_bytes(cursor[..].try_into().unwrap())
                };
                let len = source.accounts.len(write)?;
                while key < len && budget.remaining_items() > 0 {
                    budget.charge(24)?;
                    target.accounts.put(
                        write,
                        key,
                        u128::from(source.accounts.get(write, &key)?.unwrap()),
                    )?;
                    target.count += 1;
                    key += 1;
                }
                *cursor = key.to_le_bytes().to_vec();
                Ok(if key == len {
                    Step::Done
                } else {
                    Step::Continue
                })
            },
        )?
        .phase)
}
fn validate(job: &Migration<V1, V2>, store: &mut Store<VecMemory>) {
    job.validate_step(
        store,
        WorkBudget::new(1, 8),
        |read, source, target, _, budget| {
            budget.charge(8)?;
            if source.accounts.len(read)? != target.accounts.len(read)?
                || target.count != target.accounts.len(read)?
            {
                return Err(Error::InvalidInput("count validation failed"));
            }
            Ok(Step::Done)
        },
    )
    .unwrap();
}
fn drain_reclaimer(store: &mut Store<VecMemory>, owner: OwnerId) {
    for _ in 0..1000 {
        if store.write(owner, |write| write.reclaim_step(8)).unwrap() == 0 {
            return;
        }
    }
    panic!("cleanup failed to drain")
}
fn cleanup<S: cdk_rsx_store::MemoryContract, T: cdk_rsx_store::MemoryContract>(
    job: &Migration<S, T>,
    store: &mut Store<VecMemory>,
) {
    for _ in 0..1000 {
        let progress = job.cleanup_step(store, 2).unwrap();
        *store = Store::open(
            core::mem::replace(store, Store::format(VecMemory::new()).unwrap()).into_memory(),
        )
        .unwrap();
        if progress.phase == MigrationPhase::Complete {
            drain_reclaimer(store, job.owner());
            return;
        }
    }
    panic!("migration cleanup failed to drain")
}

#[test]
fn independent_migration_reopens_each_batch_and_atomically_activates() {
    let (mut store, old) = initial(17);
    let other = Module::create_named(&mut store, "other", |_| Ok(Other { count: 0 })).unwrap();
    let job = begin(&mut store, &old);
    assert_eq!(
        support::call(&mut store, |store| old.update(store, |_, _| Ok(()))),
        Err(Error::Busy)
    );
    assert!(matches!(
        Module::<V2>::open(&store),
        Err(Error::SchemaMismatch)
    ));
    assert!(matches!(
        Migration::<V1, V2>::open(&store, [18; 32]),
        Err(Error::InvalidInput(_))
    ));
    assert_eq!(
        support::call(&mut store, |store| job.activate(store)).unwrap_err(),
        Error::Busy
    );
    let mut batches = 0;
    loop {
        let phase = batch(&job, &mut store).unwrap();
        batches += 1;
        other
            .update(&mut store, |_, root| {
                root.count += 1;
                Ok(())
            })
            .unwrap();
        store = Store::open(store.into_memory()).unwrap();
        let resumed = Migration::<V1, V2>::open(&store, PLAN).unwrap();
        assert_eq!(resumed.progress(&store).unwrap().phase, phase);
        if phase == MigrationPhase::Validating {
            break;
        }
    }
    validate(&job, &mut store);
    let new = job.activate(&mut store).unwrap();
    assert_eq!(old.read(&store, |_, _| Ok(())), Err(Error::StaleHandle));
    assert_eq!(
        support::call(&mut store, |store| old.update(store, |_, _| Ok(()))),
        Err(Error::StaleHandle)
    );
    assert_eq!(
        other.read(&store, |_, root| Ok(root.count)).unwrap(),
        batches
    );
    new.read(&store, |read, root| {
        assert_eq!(root.count, 17);
        for key in 0..17 {
            assert_eq!(root.accounts.get(read, &key)?, Some(u128::from(key * 11)));
        }
        Ok(())
    })
    .unwrap();
    // Target serves writes while old storage cleanup progresses.
    new.update(&mut store, |write, root| {
        root.accounts.put(write, 100, 1000)
    })
    .unwrap();
    cleanup(&job, &mut store);
    let new = Module::<V2>::open(&store).unwrap();
    assert!(!new.migration_pending(&store).unwrap());
    assert_eq!(
        new.read(&store, |r, root| root.accounts.get(r, &100))
            .unwrap(),
        Some(1000)
    );
    assert_eq!(store.stats().unwrap().live_resources, 5); // two catalogs, two root cells, one map
}

#[test]
fn failed_copy_batch_rolls_back_data_cursor_and_allocation() {
    let (mut store, old) = initial(9);
    let job = begin(&mut store, &old);
    let before = job.progress(&store).unwrap();
    let live = store.stats().unwrap().live_resources;
    let result = support::call(&mut store, |store| {
        job.step(
            store,
            WorkBudget::new(1, 100),
            |write, _, target, cursor, budget| {
                budget.charge(20)?;
                target.accounts.put(write, 99, 123)?;
                let _orphan = Map::<u64, u64>::new(write)?;
                target.count = 900;
                *cursor = vec![99];
                Err(Error::InvalidInput("conversion rejected"))
            },
        )
    });
    assert_eq!(result, Err(Error::InvalidInput("conversion rejected")));
    assert_eq!(job.progress(&store).unwrap(), before);
    assert_eq!(store.stats().unwrap().live_resources, live);
    while batch(&job, &mut store).unwrap() == MigrationPhase::Copying {}
    validate(&job, &mut store);
    let new = job.activate(&mut store).unwrap();
    assert_eq!(
        new.read(&store, |read, root| root.accounts.get(read, &99))
            .unwrap(),
        None
    );
    assert_eq!(new.read(&store, |_, root| Ok(root.count)).unwrap(), 9);
}

#[test]
fn abort_reclaims_all_provisional_resources_and_preserves_source() {
    let (mut store, old) = initial(10);
    let before = store.stats().unwrap().live_resources;
    let job = begin(&mut store, &old);
    batch(&job, &mut store).unwrap();
    store = Store::open(store.into_memory()).unwrap();
    let job = Migration::<V1, V2>::open(&store, PLAN).unwrap();
    job.abort(&mut store).unwrap();
    assert_eq!(
        support::call(&mut store, |store| old.update(store, |_, _| Ok(()))),
        Err(Error::Busy)
    );
    cleanup(&job, &mut store);
    assert_eq!(
        support::call(&mut store, |store| old.update(store, |_, _| Ok(()))),
        Err(Error::StaleHandle)
    );
    let old = Module::<V1>::open(&store).unwrap();
    old.update(&mut store, |write, root| root.accounts.put(write, 11, 121))
        .unwrap();
    assert_eq!(
        old.read(&store, |read, root| root.accounts.len(read))
            .unwrap(),
        11
    );
    assert_eq!(store.stats().unwrap().live_resources, before);
    assert_eq!(store.stats().unwrap().retired_resources, 0);
}

#[test]
fn unchanged_child_is_adopted_without_rewriting_or_retiring_it() {
    let (mut store, old) = initial(30);
    let old_id = old.read(&store, |_, root| Ok(root.accounts.id())).unwrap();
    let job = Migration::<V1, Adopted>::begin(&old, &mut store, [22; 32], |_, source| {
        Ok(Adopted {
            accounts: source.accounts,
            enabled: true,
        })
    })
    .unwrap();
    job.step(&mut store, WorkBudget::new(1, 0), |_, _, _, _, _| {
        Ok(Step::Done)
    })
    .unwrap();
    job.validate_step(&mut store, WorkBudget::new(1, 0), |_, _, _, _, _| {
        Ok(Step::Done)
    })
    .unwrap();
    let new = job.activate(&mut store).unwrap();
    cleanup(&job, &mut store);
    assert_eq!(
        new.read(&store, |_, root| Ok(root.accounts.id())).unwrap(),
        old_id
    );
    assert_eq!(
        new.read(&store, |read, root| root.accounts.get(read, &29))
            .unwrap(),
        Some(319)
    );
    assert_eq!(store.stats().unwrap().live_resources, 3);
}

#[test]
fn budget_and_cursor_failures_commit_no_progress() {
    let (mut store, old) = initial(2);
    let job = begin(&mut store, &old);
    let before = job.progress(&store).unwrap();
    assert_eq!(
        support::call(&mut store, |store| job.step(
            store,
            WorkBudget::new(1, 1),
            |_, _, _, _, budget| {
                budget.charge(2)?;
                Ok(Step::Continue)
            }
        )),
        Err(Error::BudgetExceeded)
    );
    assert!(matches!(
        support::call(&mut store, |store| job.step(
            store,
            WorkBudget::new(1, 1),
            |_, _, _, cursor, budget| {
                budget.charge(1)?;
                *cursor = vec![0; 1025];
                Ok(Step::Continue)
            }
        )),
        Err(Error::InvalidInput(_))
    ));
    assert_eq!(job.progress(&store).unwrap(), before);
}

#[test]
fn successful_migration_explicitly_disposes_of_unreferenced_staging_resources() {
    use cdk_rsx_store::collections::cell::Cell;
    let (mut store, old) = initial(3);
    let job = Migration::<V1, Adopted>::begin(&old, &mut store, [23; 32], |write, source| {
        let staging = Cell::new(write, 99u64)?;
        write.retire_after_cutover(staging.resource())?;
        Ok(Adopted {
            accounts: source.accounts,
            enabled: true,
        })
    })
    .unwrap();
    job.step(&mut store, WorkBudget::new(1, 0), |_, _, _, _, _| {
        Ok(Step::Done)
    })
    .unwrap();
    job.validate_step(&mut store, WorkBudget::new(1, 0), |_, _, _, _, _| {
        Ok(Step::Done)
    })
    .unwrap();
    let new = job.activate(&mut store).unwrap();
    cleanup(&job, &mut store);
    assert_eq!(
        new.read(&store, |read, root| root.accounts.len(read))
            .unwrap(),
        3
    );
    assert_eq!(store.stats().unwrap().live_resources, 3);
    assert_eq!(store.stats().unwrap().retired_resources, 0);
}

#[derive(Persistent)]
struct Many1 {
    items: Map<u64, cdk_rsx_store::collections::cell::Cell<u64>>,
}
impl cdk_rsx_store::MemoryContract for Many1 {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct Many2 {
    items: Map<u64, cdk_rsx_store::collections::cell::Cell<u64>>,
    enabled: bool,
}
impl cdk_rsx_store::MemoryContract for Many2 {
    const VERSION: u32 = 2;
}

#[test]
fn module_publication_and_adoption_accept_graphs_larger_than_cycle_scan_budget() {
    use cdk_rsx_store::collections::cell::Cell;
    let mut store = Store::format(VecMemory::new()).unwrap();
    // This regression deliberately builds a large graph in one command to
    // exercise publication, not the normal bounded app admission profile.
    let old = Module::create(&mut store, |write| {
        let items = Map::new(write)?;
        for i in 0..1100 {
            let child = Cell::new(write, i * 2)?;
            items.put(write, i, child)?;
        }
        Ok(Many1 { items })
    })
    .unwrap();
    let old_map = old.read(&store, |_, root| Ok(root.items.id())).unwrap();
    let job = Migration::<Many1, Many2>::begin(&old, &mut store, [24; 32], |_, source| {
        Ok(Many2 {
            items: source.items,
            enabled: true,
        })
    })
    .unwrap();
    job.step(&mut store, WorkBudget::new(1, 0), |_, _, _, _, _| {
        Ok(Step::Done)
    })
    .unwrap();
    job.validate_step(&mut store, WorkBudget::new(1, 0), |_, _, _, _, _| {
        Ok(Step::Done)
    })
    .unwrap();
    let new = job.activate(&mut store).unwrap();
    cleanup(&job, &mut store);
    new.read(&store, |read, root| {
        assert_eq!(root.items.id(), old_map);
        assert_eq!(root.items.get(read, &1099)?.unwrap().get(read)?, 2198);
        Ok(())
    })
    .unwrap();
    assert_eq!(store.stats().unwrap().live_resources, 1103);
}

#[test]
fn named_module_migration_reopens_without_numeric_owner_assignment() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let source = Module::create_named(&mut store, "west", |write| {
        Ok(V1 {
            accounts: Map::new(write)?,
        })
    })
    .unwrap();
    let east = Module::create_named(&mut store, "east", |write| {
        Ok(V1 {
            accounts: Map::new(write)?,
        })
    })
    .unwrap();
    let job = Migration::<V1, Adopted>::begin(&source, &mut store, PLAN, |_, source| {
        Ok(Adopted {
            accounts: source.accounts,
            enabled: true,
        })
    })
    .unwrap();
    let mut store = Store::open(store.into_memory()).unwrap();
    let reopened = Migration::<V1, Adopted>::open_named(&store, "west", PLAN).unwrap();
    assert_eq!(reopened.owner(), job.owner());
    assert!(matches!(
        Migration::<V1, Adopted>::open_named(&store, "east", PLAN),
        Err(Error::NotFound)
    ));
    reopened
        .step(&mut store, WorkBudget::new(1, 0), |_, _, _, _, _| {
            Ok(Step::Done)
        })
        .unwrap();
    reopened
        .validate_step(&mut store, WorkBudget::new(1, 0), |_, _, _, _, _| {
            Ok(Step::Done)
        })
        .unwrap();
    reopened.activate(&mut store).unwrap();
    assert!(
        Module::<Adopted>::open_named(&store, "west")
            .unwrap()
            .read(&store, |_, root| Ok(root.enabled))
            .unwrap()
    );
    east.update(&mut store, |write, root| root.accounts.put(write, 1, 2))
        .unwrap();
    cleanup(&reopened, &mut store);
    assert_eq!(
        east.read(&store, |read, root| root.accounts.get(read, &1)),
        Ok(Some(2))
    );
}

#[test]
fn migration_binding_rejects_other_store_without_changing_it() {
    let (mut first, source) = initial(1);
    let (mut other, _) = initial(1);
    let before = other.memory().as_bytes().to_vec();
    assert!(matches!(
        support::call(&mut other, |other| Migration::<V1, Adopted>::begin(
            &source,
            other,
            PLAN,
            |_, _| panic!("must not initialize")
        )),
        Err(Error::WrongStore)
    ));
    let job = begin(&mut first, &source);
    assert_eq!(job.progress(&other), Err(Error::WrongStore));
    assert_eq!(
        support::call(&mut other, |other| job.step(
            other,
            WorkBudget::new(1, 0),
            |_, _, _, _, _| panic!("must not convert")
        )),
        Err(Error::WrongStore)
    );
    assert_eq!(
        support::call(&mut other, |other| job.activate(other)).unwrap_err(),
        Error::WrongStore
    );
    assert_eq!(
        support::call(&mut other, |other| job.abort(other)),
        Err(Error::WrongStore)
    );
    assert_eq!(other.memory().as_bytes(), before);
}
