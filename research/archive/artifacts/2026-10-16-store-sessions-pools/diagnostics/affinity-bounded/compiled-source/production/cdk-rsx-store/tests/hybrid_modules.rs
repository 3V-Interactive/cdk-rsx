#![cfg(feature = "derive")]
//! Real module composition across stores: typed handles, inherited placement,
//! reopen, shared references and one atomic owner command.
mod support;
use cdk_rsx_store::collections::{cell::Cell, map::Map};
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::{
    Error, HybridMemory, Persistent, Result, Storage, Store, StoreRead, StoreWrite, VecMemory,
};

type Backing = HybridMemory<VecMemory, VecMemory>;

#[derive(Persistent)]
struct Grandchild {
    counter: Cell<u64>,
}
impl cdk_rsx_store::MemoryContract for Grandchild {
    const VERSION: u32 = 1;
}

#[derive(Persistent)]
struct Child {
    records: Map<u64, Cell<u64>>,
    grandchild: ModuleRef<Grandchild>,
}
impl cdk_rsx_store::MemoryContract for Child {
    const VERSION: u32 = 1;
}

impl Child {
    fn new(tx: &mut impl StoreWrite) -> Result<Self> {
        let records = Map::new(tx)?;
        let first = Cell::new(tx, 11u64)?;
        records.put(tx, 1, first)?;
        Ok(Self {
            records,
            grandchild: ModuleRef::new(tx, |tx| {
                Ok(Grandchild {
                    counter: Cell::new(tx, 7u64)?,
                })
            })?,
        })
    }
}

#[derive(Persistent)]
struct Root {
    count: u64,
    child: ModuleRef<Child>,
    children: Map<u64, ModuleRef<Child>>,
    selected: Cell<Option<ModuleRef<Child>>>,
}
impl cdk_rsx_store::MemoryContract for Root {
    const VERSION: u32 = 1;
}

fn fixture(parent_storage: Storage) -> (Store<Backing>, Module<Root>, Storage) {
    let child_storage = if parent_storage == Storage::Retained {
        Storage::Stable
    } else {
        Storage::Retained
    };
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap();
    let root = Module::create_in(&mut store, parent_storage, |tx| {
        let child = ModuleRef::new_in(tx, child_storage, Child::new)?;
        let children = Map::new(tx)?;
        children.put(tx, 1, child)?;
        Ok(Root {
            count: 5,
            child,
            children,
            selected: Cell::new(tx, Some(child))?,
        })
    })
    .unwrap();
    (store, root, child_storage)
}

#[test]
fn module_handles_compose_in_both_directions_through_fields_cells_and_maps() {
    for parent_storage in [Storage::Retained, Storage::Stable] {
        let (store, root, child_storage) = fixture(parent_storage);
        let child_id = root
            .read(&store, |_, root| Ok(root.child.resource()))
            .unwrap();
        let (retained, stable) = store.into_memory().into_parts();
        let store = Store::open(HybridMemory::new(
            VecMemory::from_bytes(retained.into_bytes()),
            VecMemory::from_bytes(stable.into_bytes()),
        ))
        .unwrap();
        let root = Module::<Root>::open(&store).unwrap();
        root.read(&store, |read, root| {
            assert_eq!(root.child.resource(), child_id);
            assert_eq!(root.child.storage(read)?, child_storage);
            assert_eq!(read.storage(root.children.id())?, parent_storage);
            assert_eq!(read.storage(root.selected.resource())?, parent_storage);
            let from_map = root.children.get(read, &1)?.unwrap();
            let from_cell = root.selected.get(read)?.unwrap();
            assert_eq!(from_map.resource(), child_id);
            assert_eq!(from_cell.resource(), child_id);
            from_map.read(read, |read, child| {
                assert_eq!(read.storage(child.records.id())?, child_storage);
                let counter = child.records.get(read, &1)?.unwrap();
                assert_eq!(read.storage(counter.resource())?, child_storage);
                assert_eq!(counter.get(read)?, 11);
                assert_eq!(child.grandchild.storage(read)?, child_storage);
                child.grandchild.read(read, |read, grandchild| {
                    assert_eq!(read.storage(grandchild.counter.resource())?, child_storage);
                    assert_eq!(grandchild.counter.get(read)?, 7);
                    Ok(())
                })
            })
        })
        .unwrap();
    }
}

#[test]
fn existing_module_updates_inherit_saved_placement_after_constructor_defaults_change() {
    for parent_storage in [Storage::Retained, Storage::Stable] {
        let (mut store, root, child_storage) = fixture(parent_storage);
        store = Store::open(store.into_memory()).unwrap();
        root.update(&mut store, |tx, root| {
            assert_eq!(tx.current_storage(), parent_storage);
            root.child.update(tx, |tx, child| {
                assert_eq!(tx.current_storage(), child_storage);
                let added = Cell::new(tx, 99u64)?;
                child.records.put(tx, 2, added)?;
                child
                    .grandchild
                    .update(tx, |tx, grandchild| grandchild.counter.set(tx, 8))
            })?;
            assert_eq!(tx.current_storage(), parent_storage);
            // New source defaults only choose placement for the newly created module.
            let fresh = ModuleRef::new(tx, Child::new)?;
            assert_eq!(fresh.storage(tx)?, parent_storage);
            root.children.put(tx, 2, fresh)
        })
        .unwrap();
        let store = Store::open(store.into_memory()).unwrap();
        Module::<Root>::open(&store)
            .unwrap()
            .read(&store, |read, root| {
                let existing = root.child.get(read)?;
                let added = existing.records.get(read, &2)?.unwrap();
                assert_eq!(read.storage(added.resource())?, child_storage);
                assert_eq!(added.get(read)?, 99);
                assert_eq!(existing.grandchild.get(read)?.counter.get(read)?, 8);
                let fresh = root.children.get(read, &2)?.unwrap();
                assert_eq!(fresh.storage(read)?, parent_storage);
                assert_eq!(read.storage(fresh.get(read)?.records.id())?, parent_storage);
                Ok(())
            })
            .unwrap();
    }
}

#[test]
fn nested_module_failure_restores_root_children_and_new_cross_store_handles() {
    let (mut store, root, _) = fixture(Storage::Retained);
    let before = store.stats().unwrap();
    let mut escaped = None;
    let failed: Result<()> = support::call(&mut store, |store| {
        root.update(store, |tx, root| {
            root.count = 500;
            root.child.update(tx, |tx, child| {
                child.records.get(tx, &1)?.unwrap().set(tx, 100)?;
                child
                    .grandchild
                    .update(tx, |tx, grandchild| grandchild.counter.set(tx, 700))
            })?;
            let created = ModuleRef::new_in(tx, Storage::Stable, Child::new)?;
            escaped = Some(created.resource());
            root.children.put(tx, 2, created)?;
            Err(Error::InvalidInput("reject parent business operation"))
        })
    });
    assert_eq!(
        failed,
        Err(Error::InvalidInput("reject parent business operation"))
    );
    assert_eq!(store.stats().unwrap().live_resources, before.live_resources);
    assert_eq!(
        store.stats().unwrap().allocated_blocks,
        before.allocated_blocks
    );
    let store = Store::open(store.into_memory()).unwrap();
    root.read(&store, |read, root| {
        assert_eq!(root.count, 5);
        assert!(root.children.get(read, &2)?.is_none());
        assert!(read.meta(escaped.unwrap()).is_err());
        root.child.read(read, |read, child| {
            assert_eq!(child.records.get(read, &1)?.unwrap().get(read)?, 11);
            assert_eq!(child.grandchild.get(read)?.counter.get(read)?, 7);
            Ok(())
        })
    })
    .unwrap();
}

#[test]
fn child_mutation_failure_aborts_before_parent_continues() {
    let (mut store, root, _) = fixture(Storage::Retained);
    let mut continued = false;
    let failed = support::call(&mut store, |store| {
        root.update(store, |tx, root| {
            root.count = 500;
            let _ignored: Result<()> = root.child.update(tx, |tx, child| {
                assert_eq!(tx.current_storage(), Storage::Stable);
                child.records.get(tx, &1)?.unwrap().set(tx, 100)?;
                Err(Error::InvalidInput("reject child operation"))
            });
            continued = true;
            Ok(())
        })
    });
    assert_eq!(failed, Err(Error::InvalidInput("reject child operation")));
    assert!(!continued);
    let store = Store::open(store.into_memory()).unwrap();
    root.read(&store, |read, root| {
        assert_eq!(root.count, 5);
        assert_eq!(
            root.child
                .get(read)?
                .records
                .get(read, &1)?
                .unwrap()
                .get(read)?,
            11
        );
        Ok(())
    })
    .unwrap();
}

#[test]
fn repeated_cross_store_module_handles_pin_the_same_child() {
    let (mut store, root, _) = fixture(Storage::Retained);
    let child = root.read(&store, |_, root| Ok(root.child)).unwrap();
    assert_eq!(
        support::call(&mut store, |store| root
            .update(store, |tx, _| child.retire(tx))),
        Err(Error::Busy)
    );
    root.update(&mut store, |tx, root| {
        root.children.remove(tx, &1)?;
        root.selected.set(tx, None)?;
        Ok(())
    })
    .unwrap();
    store = Store::open(store.into_memory()).unwrap();
    // The direct root field is still an independent occurrence retaining the child.
    assert_eq!(
        support::call(&mut store, |store| root
            .update(store, |tx, _| child.retire(tx))),
        Err(Error::Busy)
    );
    assert_eq!(
        root.read(&store, |read, _| read.inbound_refs(child.resource())),
        Ok(1)
    );
    root.update(&mut store, |tx, root| {
        root.child = ModuleRef::new_in(tx, Storage::Retained, Child::new)?;
        Ok(())
    })
    .unwrap();
    assert!(matches!(
        support::call(&mut store, |store| root
            .update(store, |tx, _| child.retire(tx))),
        Err(Error::Retired | Error::StaleHandle)
    ));
    for _ in 0..128 {
        let work = store.write(root.owner(), |tx| tx.reclaim_step(1)).unwrap();
        assert!(work <= 1);
        if store.stats().unwrap().retired_resources == 0 {
            break;
        }
    }
    assert_eq!(store.stats().unwrap().retired_resources, 0);
    assert!(root.read(&store, |read, _| child.get(read)).is_err());
    assert_eq!(
        root.read(&store, |read, root| root.child.storage(read)),
        Ok(Storage::Retained)
    );
}

#[test]
fn foreign_module_handles_are_rejected_before_access_or_publication() {
    let (left, left_root, _) = fixture(Storage::Retained);
    let (mut right, right_root, _) = fixture(Storage::Retained);
    let foreign = left_root.read(&left, |_, root| Ok(root.child)).unwrap();
    let original = right_root
        .read(&right, |_, root| Ok(root.child.resource()))
        .unwrap();
    assert_eq!(
        right_root.read(&right, |read, _| foreign.storage(read)),
        Err(Error::WrongStore)
    );
    assert!(matches!(
        right_root.read(&right, |read, _| foreign.get(read)),
        Err(Error::WrongStore)
    ));
    assert_eq!(
        support::call(&mut right, |right| right_root.update(right, |tx, _| {
            foreign.update(tx, |_, _| -> Result<()> {
                panic!("foreign child callback must never run")
            })
        })),
        Err(Error::WrongStore)
    );
    assert_eq!(
        support::call(&mut right, |right| right_root.update(right, |tx, root| {
            root.count = 999;
            root.children.put(tx, 2, foreign)
        })),
        Err(Error::WrongStore)
    );
    let right = Store::open(right.into_memory()).unwrap();
    right_root
        .read(&right, |read, root| {
            assert_eq!(root.count, 5);
            assert_eq!(root.child.resource(), original);
            assert!(root.children.get(read, &2)?.is_none());
            Ok(())
        })
        .unwrap();
}
