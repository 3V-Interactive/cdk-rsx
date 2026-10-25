use super::*;
use crate::module::{UpgradeContext, UpgradePlan};
use crate::{Persistent, VecMemory};

#[derive(Persistent)]
struct Source {
    removed: Object<Object<u64>>,
    kept: Object<u64>,
}
impl cdk_rsx_store::MemoryContract for Source {
    const VERSION: u32 = 1;
}

#[derive(Persistent)]
struct Target {
    kept: Option<Object<u64>>,
}
impl cdk_rsx_store::MemoryContract for Target {
    const VERSION: u32 = 2;
}

fn initial() -> (Store<VecMemory>, Module<Source>) {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let source = Module::create(&mut store, |tx| {
        let removed = Object::new(tx, 20u64)?;
        Ok(Source {
            removed: Object::new(tx, removed)?,
            kept: Object::new(tx, 10u64)?,
        })
    })
    .unwrap();
    (store, source)
}

fn drain_reclamation(store: &mut Store<VecMemory>, owner: OwnerId) {
    for _ in 0..1000 {
        if store.write(owner, |tx| tx.reclaim_step(8)).unwrap() == 0 {
            return;
        }
    }
    panic!("reclamation did not complete");
}

fn finish_cleanup(store: &mut Store<VecMemory>, job: &Migration<Source, Target>) {
    for _ in 0..1000 {
        if job.cleanup_step(store, 8).unwrap().phase == MigrationPhase::Complete {
            drain_reclamation(store, job.owner());
            return;
        }
    }
    panic!("migration cleanup did not complete");
}

fn activate(store: &mut Store<VecMemory>, job: &Migration<Source, Target>) -> Module<Target> {
    job.step(store, WorkBudget::new(1, 1), |_, _, _, _, budget| {
        budget.charge(1)?;
        Ok(Step::Done)
    })
    .unwrap();
    job.validate_step(store, WorkBudget::new(1, 1), |_, _, _, _, budget| {
        budget.charge(1)?;
        Ok(Step::Done)
    })
    .unwrap();
    job.activate(store).unwrap()
}

#[test]
fn old_root_disposal_reclaims_removed_descendants_and_preserves_adopted_alias() {
    let (mut store, source) = initial();
    let (removed, leaf, kept) = source
        .read(&store, |read, root| {
            Ok((root.removed, root.removed.get(read)?, root.kept))
        })
        .unwrap();
    let job = Migration::<Source, Target>::begin(&source, &mut store, [9; 32], |_, old| {
        Ok(Target {
            kept: Some(old.kept),
        })
    })
    .unwrap();
    let target = activate(&mut store, &job);
    finish_cleanup(&mut store, &job);
    target
        .update(&mut store, |tx, root| {
            assert_eq!(root.kept, Some(kept));
            kept.set(tx, 11)
        })
        .unwrap();
    store
        .read(source.owner(), |read| {
            assert_eq!(removed.get(read), Err(Error::StaleHandle));
            assert_eq!(leaf.get(read), Err(Error::StaleHandle));
            assert_eq!(kept.get(read)?, 11);
            Ok(())
        })
        .unwrap();
    assert_eq!(store.stats().unwrap().live_resources, 3);
}

#[test]
fn explicit_disposal_of_adopted_handle_finishes_then_waits_for_last_alias() {
    let (mut store, source) = initial();
    let kept = source.read(&store, |_, root| Ok(root.kept)).unwrap();
    let job = Migration::<Source, Target>::begin(&source, &mut store, [10; 32], |tx, old| {
        tx.dispose_after_cutover(old.kept.resource())?;
        Ok(Target {
            kept: Some(old.kept),
        })
    })
    .unwrap();
    let target = activate(&mut store, &job);
    finish_cleanup(&mut store, &job);
    assert_eq!(
        store.read(source.owner(), |read| kept.get(read)).unwrap(),
        10
    );
    target
        .update(&mut store, |_, root| {
            root.kept = None;
            Ok(())
        })
        .unwrap();
    drain_reclamation(&mut store, source.owner());
    assert_eq!(
        store.read(source.owner(), |read| kept.get(read)),
        Err(Error::StaleHandle)
    );
    assert_eq!(store.stats().unwrap().live_resources, 2);
}

#[test]
fn abort_preserves_source_until_its_last_root_reference_is_removed() {
    let (mut store, source) = initial();
    let kept = source.read(&store, |_, root| Ok(root.kept)).unwrap();
    let job = Migration::<Source, Target>::begin(&source, &mut store, [11; 32], |tx, old| {
        tx.dispose_after_cutover(old.kept.resource())?;
        Ok(Target {
            kept: Some(old.kept),
        })
    })
    .unwrap();
    job.abort(&mut store).unwrap();
    finish_cleanup(&mut store, &job);
    let source = Module::<Source>::open(&store).unwrap();
    assert_eq!(source.read(&store, |read, _| kept.get(read)), Ok(10));
    source
        .update(&mut store, |tx, root| {
            root.kept = Object::new(tx, 99)?;
            Ok(())
        })
        .unwrap();
    drain_reclamation(&mut store, source.owner());
    assert_eq!(
        source.read(&store, |read, _| kept.get(read)),
        Err(Error::StaleHandle)
    );
}

#[derive(Persistent)]
struct SharedSource {
    old_container: Object<Option<Object<u32>>>,
    cell: Object<u32>,
}
impl cdk_rsx_store::MemoryContract for SharedSource {
    const VERSION: u32 = 1;
}

#[derive(Persistent)]
struct SharedTarget {
    old_container: Object<Option<Object<u32>>>,
    cell: Object<u64>,
}
impl cdk_rsx_store::MemoryContract for SharedTarget {
    const VERSION: u32 = 2;
}

#[derive(Persistent)]
struct SharedNext {
    old_container: Object<Option<Object<u32>>>,
    cell: Object<u64>,
}
impl cdk_rsx_store::MemoryContract for SharedNext {
    const VERSION: u32 = 3;
}

fn convert_shared(cx: &mut UpgradeContext<'_>, source: &SharedSource) -> Result<SharedTarget> {
    Ok(SharedTarget {
        old_container: source.old_container,
        cell: cx.convert_object(source.cell, |_, value| Ok(u64::from(*value) * 10))?,
    })
}

#[test]
fn converted_object_still_aliased_inside_adopted_container_does_not_block_upgrade_cleanup() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let source = Module::create(&mut store, |tx| {
        let cell = Object::new(tx, 42u32)?;
        let old_container = Object::new(tx, Some(cell))?;
        Ok(SharedSource {
            old_container,
            cell,
        })
    })
    .unwrap();
    let old_cell = source.read(&store, |_, root| Ok(root.cell)).unwrap();
    let plan = UpgradePlan::new([12; 32], convert_shared);
    let job = plan.begin(&source, &mut store).unwrap();
    let mut complete = false;
    for _ in 0..1000 {
        if job
            .step(&mut store, WorkBudget::new(8, 4096))
            .unwrap()
            .phase
            == MigrationPhase::Complete
        {
            complete = true;
            break;
        }
    }
    assert!(
        complete,
        "adopted alias must not hold migration cleanup open"
    );
    drain_reclamation(&mut store, source.owner());
    let target = Module::<SharedTarget>::open(&store).unwrap();
    target
        .read(&store, |read, root| {
            assert_eq!(root.cell.get(read)?, 420);
            assert_eq!(root.old_container.get(read)?, Some(old_cell));
            assert_eq!(old_cell.get(read)?, 42);
            assert_eq!(read.inbound_refs(old_cell.resource())?, 1);
            Ok(())
        })
        .unwrap();
    // The completed cleanup must release the catalog's job attachment even
    // though an old resource remains aliased through the adopted container.
    let next =
        Migration::<SharedTarget, SharedNext>::begin(&target, &mut store, [13; 32], |_, old| {
            Ok(SharedNext {
                old_container: old.old_container,
                cell: old.cell,
            })
        })
        .unwrap();
    next.abort(&mut store).unwrap();
    let mut complete = false;
    for _ in 0..1000 {
        if next.cleanup_step(&mut store, 8).unwrap().phase == MigrationPhase::Complete {
            complete = true;
            break;
        }
    }
    assert!(complete);
    drain_reclamation(&mut store, target.owner());
    let target = Module::<SharedTarget>::open(&store).unwrap();
    target
        .update(&mut store, |tx, root| {
            assert_eq!(root.old_container.get(tx)?, Some(old_cell));
            root.old_container.set(tx, None)
        })
        .unwrap();
    drain_reclamation(&mut store, target.owner());
    assert_eq!(
        store.read(target.owner(), |read| old_cell.get(read)),
        Err(Error::StaleHandle)
    );
    assert_eq!(store.stats().unwrap().live_resources, 4);
}
