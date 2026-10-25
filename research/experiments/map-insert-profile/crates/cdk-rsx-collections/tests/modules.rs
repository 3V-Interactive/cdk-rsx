#![cfg(feature = "derive")]

mod support;
use cdk_rsx_collections::cell::Cell;
use cdk_rsx_store::module::Module;
use cdk_rsx_store::{Error, Persistent, Store, StoreRead, VecMemory};

const ALICE: &str = "alice";
const BOB: &str = "bob";

#[derive(Persistent)]
struct CounterRoot {
    total: u64,
}
impl cdk_rsx_store::MemoryContract for CounterRoot {
    const VERSION: u32 = 1;
}

#[derive(Persistent)]
struct CounterRootV2 {
    total: u64,
    paused: bool,
}
impl cdk_rsx_store::MemoryContract for CounterRootV2 {
    const VERSION: u32 = 2;
}

#[derive(Persistent)]
struct SameShape {
    total: u64,
}
impl cdk_rsx_store::MemoryContract for SameShape {
    const VERSION: u32 = 1;
}

#[derive(Persistent)]
struct NestedRoot {
    total: u64,
    child: Cell<u64>,
}
impl cdk_rsx_store::MemoryContract for NestedRoot {
    const VERSION: u32 = 1;
}

#[test]
fn creating_opening_and_reopening_runs_initializer_exactly_once() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let mut initialized = 0;
    let module = Module::<CounterRoot>::create(&mut store, |_| {
        initialized += 1;
        Ok(CounterRoot { total: 17 })
    })
    .unwrap();
    assert_eq!(initialized, 1);
    assert_eq!(module.generation(), 1);
    assert!(!module.migration_pending(&store).unwrap());
    assert_eq!(module.read(&store, |_, root| Ok(root.total)), Ok(17));

    let duplicate = support::call(&mut store, |store| {
        Module::<CounterRoot>::create(store, |_| {
            initialized += 1;
            Ok(CounterRoot { total: 0 })
        })
    });
    assert_eq!(duplicate.unwrap_err(), Error::AlreadyExists);
    assert_eq!(initialized, 1);
    let opened = Module::<CounterRoot>::open(&store).unwrap();
    assert_eq!(opened.read(&store, |_, root| Ok(root.total)), Ok(17));

    let store = Store::open(store.into_memory()).unwrap();
    let reopened = Module::<CounterRoot>::open(&store).unwrap();
    assert_eq!(reopened.read(&store, |_, root| Ok(root.total)), Ok(17));
    assert_eq!(initialized, 1);
    // Previously copied logical bindings remain valid after reopening bytes.
    assert_eq!(module.read(&store, |_, root| Ok(root.total)), Ok(17));
}

#[test]
fn independent_owners_keep_independent_roots_of_the_same_schema() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let alice =
        Module::<CounterRoot>::create_named(&mut store, ALICE, |_| Ok(CounterRoot { total: 10 }))
            .unwrap();
    let bob =
        Module::<CounterRoot>::create_named(&mut store, BOB, |_| Ok(CounterRoot { total: 30 }))
            .unwrap();
    let returned = alice
        .update(&mut store, |_, root| {
            root.total += 5;
            Ok(root.total)
        })
        .unwrap();
    assert_eq!(returned, 15);
    let mut store = Store::open(store.into_memory()).unwrap();
    assert_eq!(alice.read(&store, |_, root| Ok(root.total)), Ok(15));
    assert_eq!(bob.read(&store, |_, root| Ok(root.total)), Ok(30));
    bob.update(&mut store, |_, root| {
        root.total += 2;
        Ok(())
    })
    .unwrap();
    assert_eq!(alice.read(&store, |_, root| Ok(root.total)), Ok(15));
    assert_eq!(bob.read(&store, |_, root| Ok(root.total)), Ok(32));
}

#[test]
fn named_root_labels_are_shared_by_all_types_without_running_a_second_initializer() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let original =
        Module::create_named(&mut store, ALICE, |_| Ok(CounterRoot { total: 31 })).unwrap();
    let before = store.memory().as_bytes().to_vec();
    assert_eq!(
        support::call(&mut store, |store| Module::<SameShape>::create_named(
            store,
            ALICE,
            |_| panic!("already attached")
        ))
        .unwrap_err(),
        Error::AlreadyExists
    );
    assert_eq!(
        support::call(&mut store, |store| Module::<CounterRootV2>::create_named(
            store,
            ALICE,
            |_| panic!("already attached")
        ))
        .unwrap_err(),
        Error::AlreadyExists
    );
    assert_eq!(store.memory().as_bytes(), before);
    assert_eq!(
        Module::<SameShape>::open_named(&store, ALICE)
            .unwrap()
            .owner(),
        original.owner()
    );
    assert_eq!(original.read(&store, |_, root| Ok(root.total)), Ok(31));
}

#[test]
fn schema_mismatch_and_absence_never_reset_or_create_state() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let module =
        Module::<CounterRoot>::create_named(&mut store, ALICE, |_| Ok(CounterRoot { total: 81 }))
            .unwrap();
    let before = store.memory().as_bytes().to_vec();
    assert_eq!(
        Module::<CounterRootV2>::open_named(&store, ALICE).unwrap_err(),
        Error::SchemaMismatch
    );
    assert_eq!(
        Module::<SameShape>::open_named(&store, ALICE)
            .unwrap()
            .read(&store, |_, root| Ok(root.total)),
        Ok(81)
    );
    assert_eq!(
        Module::<CounterRoot>::open_named(&store, BOB).unwrap_err(),
        Error::NotFound
    );
    assert_eq!(store.memory().as_bytes(), before.as_slice());
    assert_eq!(module.read(&store, |_, root| Ok(root.total)), Ok(81));
    let store = Store::open(store.into_memory()).unwrap();
    assert_eq!(
        Module::<CounterRoot>::open_named(&store, ALICE)
            .unwrap()
            .read(&store, |_, root| Ok(root.total)),
        Ok(81)
    );
}

#[test]
fn failed_update_rolls_back_root_and_independently_mutable_child() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let module = Module::<NestedRoot>::create_named(&mut store, ALICE, |commit| {
        Ok(NestedRoot {
            total: 4,
            child: Cell::new(commit, 9)?,
        })
    })
    .unwrap();
    let result: cdk_rsx_store::Result<()> = support::call(&mut store, |store| {
        module.update(store, |commit, root| {
            root.total = 40;
            root.child.set(commit, 90)?;
            Err(Error::InvalidInput("reject the whole domain operation"))
        })
    });
    assert_eq!(
        result,
        Err(Error::InvalidInput("reject the whole domain operation"))
    );
    let mut store = Store::open(store.into_memory()).unwrap();
    assert_eq!(
        module.read(&store, |read, root| Ok((root.total, root.child.get(read)?))),
        Ok((4, 9))
    );
    module
        .update(&mut store, |commit, root| {
            root.total = 5;
            root.child.edit(commit, |child| {
                *child += 1;
                Ok(())
            })
        })
        .unwrap();
    assert_eq!(
        module.read(&store, |read, root| Ok((root.total, root.child.get(read)?))),
        Ok((5, 10))
    );
}

#[test]
fn failed_initializer_does_not_publish_module_or_leak_child_resource() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let before = store.stats().unwrap();
    let mut escaped = None;
    let mut attempted_owner = None;
    let result = support::call(&mut store, |store| {
        Module::<CounterRoot>::create_named(store, ALICE, |commit| {
            attempted_owner = Some(commit.owner());
            escaped = Some(Cell::new(commit, 99u64)?.resource());
            Err(Error::InvalidInput("initializer failed"))
        })
    });
    assert_eq!(
        result.unwrap_err(),
        Error::InvalidInput("initializer failed")
    );
    assert_eq!(store.stats().unwrap().live_resources, before.live_resources);
    assert_eq!(
        store.stats().unwrap().allocated_blocks,
        before.allocated_blocks
    );
    assert_eq!(
        Module::<CounterRoot>::open_named(&store, ALICE).unwrap_err(),
        Error::NotFound
    );
    assert!(
        store
            .read(attempted_owner.unwrap(), |read| read.meta(escaped.unwrap()))
            .is_err()
    );
    let module =
        Module::<CounterRoot>::create_named(&mut store, ALICE, |_| Ok(CounterRoot { total: 7 }))
            .unwrap();
    let store = Store::open(store.into_memory()).unwrap();
    assert_eq!(module.read(&store, |_, root| Ok(root.total)), Ok(7));
}

#[test]
fn foreign_owner_child_is_rejected_without_publishing_partial_module() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let alice = Module::<NestedRoot>::create_named(&mut store, ALICE, |commit| {
        Ok(NestedRoot {
            total: 1,
            child: Cell::new(commit, 77)?,
        })
    })
    .unwrap();
    let child = alice.read(&store, |_, root| Ok(root.child)).unwrap();
    let before = store.stats().unwrap();
    let rejected = support::call(&mut store, |store| {
        Module::<NestedRoot>::create_named(store, BOB, |_| Ok(NestedRoot { total: 2, child }))
    });
    assert_eq!(rejected.unwrap_err(), Error::WrongOwner);
    assert_eq!(store.stats().unwrap().live_resources, before.live_resources);
    assert_eq!(
        store.stats().unwrap().allocated_blocks,
        before.allocated_blocks
    );
    assert_eq!(
        Module::<NestedRoot>::open_named(&store, BOB).unwrap_err(),
        Error::NotFound
    );
    assert_eq!(
        alice.read(&store, |read, root| root.child.get(read)),
        Ok(77)
    );
}

#[test]
fn named_instances_are_not_limited_to_255_slots() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    for total in 0..300 {
        Module::create_named(&mut store, &format!("account-{total}"), |_| {
            Ok(CounterRoot { total })
        })
        .unwrap();
    }
    let store = Store::open(store.into_memory()).unwrap();
    for total in 0..300 {
        let bound = Module::<CounterRoot>::open_named(&store, &format!("account-{total}")).unwrap();
        assert_eq!(bound.read(&store, |_, root| Ok(root.total)), Ok(total));
    }
}

#[test]
fn invalid_names_cannot_run_initializer_or_publish_state() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let before = store.memory().as_bytes().to_vec();
    let oversized = "é".repeat(129);
    assert!(matches!(
        support::call(&mut store, |store| Module::<CounterRoot>::create_named(
            store,
            &oversized,
            |_| panic!("must not initialize")
        )),
        Err(Error::InvalidInput(_))
    ));
    assert!(matches!(
        Module::<CounterRoot>::open_named(&store, &oversized),
        Err(Error::InvalidInput(_))
    ));
    assert_eq!(store.memory().as_bytes(), before);
}

#[test]
fn module_binding_rejects_another_store_before_running_callbacks() {
    let mut retained = Store::format(VecMemory::new()).unwrap();
    let mut stable = Store::format(VecMemory::new()).unwrap();
    let a = Module::create(&mut retained, |_| Ok(CounterRoot { total: 11 })).unwrap();
    let b = Module::create(&mut stable, |_| Ok(CounterRoot { total: 22 })).unwrap();
    let before = stable.memory().as_bytes().to_vec();
    assert_eq!(a.read(&stable, |_, _| Ok(())), Err(Error::WrongStore));
    assert_eq!(
        support::call(&mut stable, |stable| a
            .update(stable, |_, _| -> cdk_rsx_store::Result<()> {
                panic!("must not run")
            })),
        Err(Error::WrongStore)
    );
    assert_eq!(a.migration_pending(&stable), Err(Error::WrongStore));
    assert_eq!(stable.memory().as_bytes(), before);
    assert_eq!(b.read(&stable, |_, root| Ok(root.total)), Ok(22));
    assert_eq!(a.read(&retained, |_, root| Ok(root.total)), Ok(11));
}

#[test]
fn rust_refactor_and_reordered_binding_preserve_nested_handles() {
    use cdk_rsx_collections::map::Map;
    use cdk_rsx_store::Codec;

    mod original_path {
        use cdk_rsx_collections::map::Map;
        use cdk_rsx_store::Persistent;
        #[derive(Persistent)]
        pub struct OriginalRoot {
            pub accounts: Map<u64, Map<u64, u64>>,
        }
        impl cdk_rsx_store::MemoryContract for OriginalRoot {
            const VERSION: u32 = 1;
        }
    }
    mod reorganized_path {
        use cdk_rsx_collections::map::Map;
        use cdk_rsx_store::Persistent;
        #[derive(Persistent)]
        pub struct RenamedRoot {
            pub accounts: Map<u64, Map<u64, u64>>,
        }
        impl cdk_rsx_store::MemoryContract for RenamedRoot {
            const VERSION: u32 = 1;
        }
    }
    #[derive(Persistent)]
    struct AddedRoot {
        unrelated: Map<u64, u64>,
    }
    impl cdk_rsx_store::MemoryContract for AddedRoot {
        const VERSION: u32 = 1;
    }

    assert_eq!(
        original_path::OriginalRoot::SCHEMA,
        reorganized_path::RenamedRoot::SCHEMA
    );
    let mut store = Store::format(VecMemory::new()).unwrap();
    let first = Module::create(&mut store, |write| {
        let accounts = Map::new(write)?;
        let balances = Map::new(write)?;
        balances.put(write, 19, 111)?;
        balances.put(write, 20, 222)?;
        accounts.put(write, 7, balances)?;
        Ok(original_path::OriginalRoot { accounts })
    })
    .unwrap();
    let second =
        Module::create_named(&mut store, "second", |_| Ok(CounterRoot { total: 81 })).unwrap();
    let (outer_id, inner_id) = first
        .read(&store, |read, root| {
            Ok((
                root.accounts.id(),
                root.accounts.get(read, &7)?.unwrap().id(),
            ))
        })
        .unwrap();
    let first_owner = first.owner();
    let second_owner = second.owner();

    // A new binary may add modules before binding existing modules. Their
    // resources consume fresh descriptors without renumbering existing handles.
    let mut store = Store::open(store.into_memory()).unwrap();
    let added = Module::create_named(&mut store, "added", |write| {
        let unrelated = Map::new(write)?;
        unrelated.put(write, 7, 999)?;
        Ok(AddedRoot { unrelated })
    })
    .unwrap();
    // Reverse the original binding order and use a renamed/moved Rust type.
    // The fixed anchor, unchanged structural schema and memory revision preserve the contract.
    let second = Module::<CounterRoot>::open_named(&store, "second").unwrap();
    let first = Module::<reorganized_path::RenamedRoot>::open(&store).unwrap();
    assert_eq!(first.owner(), first_owner);
    assert_eq!(second.owner(), second_owner);
    assert_eq!(second.read(&store, |_, root| Ok(root.total)), Ok(81));
    first
        .read(&store, |read, root| {
            assert_eq!(root.accounts.id(), outer_id);
            let balances = root.accounts.get(read, &7)?.unwrap();
            assert_eq!(balances.id(), inner_id);
            assert_eq!(balances.get(read, &19)?, Some(111));
            assert_eq!(balances.get(read, &20)?, Some(222));
            Ok(())
        })
        .unwrap();
    assert_eq!(
        added.read(&store, |read, root| root.unrelated.get(read, &7)),
        Ok(Some(999))
    );
}

#[test]
fn field_rename_requires_migration_even_when_memory_revision_is_unchanged() {
    #[derive(Persistent)]
    struct RenamedField {
        count: u64,
    }
    impl cdk_rsx_store::MemoryContract for RenamedField {
        const VERSION: u32 = 1;
    }

    let mut store = Store::format(VecMemory::new()).unwrap();
    Module::create(&mut store, |_| Ok(CounterRoot { total: 81 })).unwrap();
    let store = Store::open(store.into_memory()).unwrap();
    let before = store.memory().as_bytes().to_vec();
    assert_eq!(
        Module::<RenamedField>::open(&store).unwrap_err(),
        Error::SchemaMismatch
    );
    assert_eq!(store.memory().as_bytes(), before);
    assert_eq!(
        Module::<CounterRoot>::open(&store)
            .unwrap()
            .read(&store, |_, root| Ok(root.total)),
        Ok(81)
    );
}
