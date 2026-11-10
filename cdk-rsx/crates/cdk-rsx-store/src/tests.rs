//! Unit tests isolate lifetime machinery. Their small symbolic physical tags
//! are not ABI qualification; the actual fixture uses cdk-rsx-memory-abi certificates.
use super::*;

mod directory;

struct Leaf;
struct Leaf2;
struct Node;
struct Root1;
struct Root2;
struct Root3;
const LEAF: MemoryKey<Leaf> = unsafe { MemoryKey::new() };
const LEAF2: MemoryKey<Leaf2> = unsafe { MemoryKey::new() };
const NODE: MemoryKey<Node> = unsafe { MemoryKey::new() };
const R1: MemoryKey<Root1> = unsafe { MemoryKey::new() };
const R2: MemoryKey<Root2> = unsafe { MemoryKey::new() };
const R3: MemoryKey<Root3> = unsafe { MemoryKey::new() };
module_children! { struct RootChildren { entries: ChildMap<u64, Leaf>, tree: ChildSlot<Node> } }
module_children! { struct NodeChildren { nodes: ChildMap<u64, Node> } }
macro_rules! memory {
    ($m:ty, $data:ty, $kids:ty, $tag:expr) => {
        unsafe impl ModuleMemory for $m {
            type Data = $data;
            type Children = $kids;
            const CONTRACT: [u8; 32] = [$tag; 32];
            fn physical_contract() -> [u8; 32] {
                [$tag + 32; 32]
            }
        }
    };
}
memory!(Leaf, u64, (), 1);
memory!(Leaf2, u64, (), 2);
memory!(Node, u64, NodeChildren, 3);
memory!(Root1, u64, RootChildren, 4);
memory!(Root2, u64, RootChildren, 5);
memory!(Root3, u64, RootChildren, 6);

fn install(store: &Store) -> Actor<Root1> {
    store
        .install(&R1, |cx| {
            let root = cx.create(&R1, 10)?;
            let leaf = cx.create(&LEAF, 41)?;
            root.reference()
                .children(cx, &R1)?
                .entries
                .attach(cx, 7, leaf)?;
            Ok(root)
        })
        .unwrap()
}
#[test]
fn typed_access_reopen_and_native_collections_keep_root_state() {
    let store = Store::default();
    let actor = install(&store);
    actor
        .with(|cx, root| {
            *root.write(cx, &R1)? += 1;
            let leaf = root.children(cx, &R1)?.entries.reference(cx, &7)?.unwrap();
            *leaf.write(cx, &LEAF)? += 1;
            Ok(())
        })
        .unwrap();
    drop(actor);
    let reopened = store.open(&R1).unwrap();
    reopened
        .read(|cx, root| {
            assert_eq!(*root.read(cx, &R1)?, 11);
            let leaf = root.children(cx, &R1)?.entries.reference(cx, &7)?.unwrap();
            assert_eq!(*leaf.read(cx, &LEAF)?, 42);
            Ok(())
        })
        .unwrap();
}
#[test]
fn read_only_aliases_exclude_nested_root_frames_and_keep_the_loan_fence() {
    let store = Store::default();
    let actor = install(&store);
    let other = Store::default();
    actor
        .read(|cx, root| {
            let a = root.read(cx, &R1)?;
            let b = root.read(cx, &R1)?;
            assert_eq!((*a, *b), (10, 10));
            assert_eq!(store.read(|_| Ok(())), Err(Error::ActiveScope));
            assert_eq!(store.with(|_| Ok(())), Err(Error::ActiveScope));
            assert_eq!(other.read(|_| Ok(())), Err(Error::ActiveScope));
            assert_eq!(other.with(|_| Ok(())), Err(Error::ActiveScope));
            assert!(std::panic::catch_unwind(assert_quiescent).is_err());
            assert_eq!((*a, *b), (10, 10));
            Ok(())
        })
        .unwrap();
    assert_quiescent();
    actor
        .with(|cx, root| {
            *root.write(cx, &R1)? += 1;
            Ok(())
        })
        .unwrap();
}

#[test]
fn write_frame_keeps_both_directions_of_dynamic_alias_rejection() {
    let store = Store::default();
    let actor = install(&store);
    actor
        .with(|cx, root| {
            let alias = root;
            let a = root.read(cx, &R1)?;
            let b = alias.read(cx, &R1)?;
            assert!(matches!(alias.write(cx, &R1), Err(Error::Borrowed)));
            drop(a);
            assert!(matches!(root.write(cx, &R1), Err(Error::Borrowed)));
            drop(b);
            let read_only = cx.read_only();
            let projected = root.read(&read_only, &R1)?;
            assert!(matches!(alias.write(cx, &R1), Err(Error::Borrowed)));
            drop(projected);
            let mut writer = alias.write(cx, &R1)?;
            assert!(matches!(root.read(cx, &R1), Err(Error::Borrowed)));
            assert!(matches!(root.write(cx, &R1), Err(Error::Borrowed)));
            *writer += 1;
            drop(writer);
            assert_eq!(*root.read(cx, &R1)?, 11);
            Ok(())
        })
        .unwrap();
}

#[test]
fn read_only_frame_rejects_a_preexisting_mutable_cell_loan() {
    let store = Store::default();
    let actor = install(&store);
    let root = actor.root();
    // SAFETY: the fixture owns this exact live cell and keeps its Store alive.
    // An injected RefMut models a loan left in the cell by aborted native work;
    // no Data reference may be created until this exclusive loan is released.
    let cell =
        unsafe { &*std::ptr::with_exposed_provenance::<PhysicalModule<Root1>>(root.pointer) };
    let writer = cell.data.try_borrow_mut().unwrap();
    actor
        .read(|cx, root| {
            assert!(matches!(root.read(cx, &R1), Err(Error::Borrowed)));
            Ok(())
        })
        .unwrap();
    drop(writer);
    actor
        .read(|cx, root| {
            assert_eq!(*root.read(cx, &R1)?, 10);
            Ok(())
        })
        .unwrap();
}

#[test]
fn read_only_unwind_releases_the_frame_and_forgotten_guard_rejects_completion() {
    let store = Store::default();
    let actor = install(&store);
    let trapped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _: Result<()> = actor.read(|cx, root| {
            let _guard = root.read(cx, &R1)?;
            panic!("read callback trap");
        });
    }));
    assert!(trapped.is_err());
    assert_quiescent();
    actor
        .with(|cx, root| {
            *root.write(cx, &R1)? += 1;
            Ok(())
        })
        .unwrap();
    let forgotten = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        actor
            .read(|cx, root| {
                std::mem::forget(root.read(cx, &R1)?);
                Ok(())
            })
            .unwrap();
    }));
    assert!(forgotten.is_err());
    assert_quiescent();
}
#[test]
fn scope_owns_forgotten_detached_ticket_and_stale_service_never_pins() {
    let store = Store::default();
    let actor = install(&store);
    let stale = actor
        .with(|cx, root| {
            let children = root.children(cx, &R1)?;
            let detached = children.entries.take(cx, &7)?.unwrap();
            let service = detached.reference();
            std::mem::forget(detached);
            assert_eq!(*service.read(cx, &LEAF)?, 41);
            Ok(service)
        })
        .unwrap();
    actor
        .read(|cx, _| {
            assert!(matches!(stale.read(cx, &LEAF), Err(Error::Stale)));
            Ok(())
        })
        .unwrap();
    let replacement = actor
        .with(|cx, root| {
            let new = cx.create(&LEAF, 100)?;
            let reference = new.reference();
            root.children(cx, &R1)?.entries.attach(cx, 9, new)?;
            Ok(reference)
        })
        .unwrap();
    assert_eq!(stale.identity.slot, replacement.identity.slot);
    assert_ne!(stale.identity.generation, replacement.identity.generation);
}
#[test]
fn moving_child_within_scope_preserves_identity_and_data() {
    let store = Store::default();
    let actor = install(&store);
    let (before, after) = actor
        .with(|cx, root| {
            let children = root.children(cx, &R1)?;
            let before = children.entries.reference(cx, &7)?.unwrap();
            let moved = children.entries.take(cx, &7)?.unwrap();
            children.entries.attach(cx, 8, moved)?;
            let after = children.entries.reference(cx, &8)?.unwrap();
            Ok((before.identity(), after.identity()))
        })
        .unwrap();
    assert_eq!(before, after);
}
#[test]
fn descendant_cannot_attach_its_detached_ancestor() {
    let store = Store::default();
    let actor = install(&store);
    let stale = actor
        .with(|cx, root| {
            let a = cx.create(&NODE, 1)?;
            let ar = a.reference();
            let b = cx.create(&NODE, 2)?;
            let br = b.reference();
            ar.children(cx, &NODE)?.nodes.attach(cx, 1, b)?;
            root.children(cx, &R1)?.tree.attach(cx, a)?;
            let a = root.children(cx, &R1)?.tree.take(cx)?.unwrap();
            let result = br.children(cx, &NODE)?.nodes.attach(cx, 9, a);
            assert!(matches!(result, Err(Error::Cycle)));
            Ok(br)
        })
        .unwrap();
    actor
        .read(|cx, _| {
            assert!(matches!(stale.read(cx, &NODE), Err(Error::Stale)));
            Ok(())
        })
        .unwrap();
}
#[test]
fn another_images_reference_is_rejected_before_pointer_access() {
    let a = Store::default();
    let aa = install(&a);
    let b = Store::default();
    let bb = install(&b);
    let foreign = aa.root();
    bb.read(|cx, _| {
        assert!(matches!(foreign.read(cx, &R1), Err(Error::WrongNamespace)));
        Ok(())
    })
    .unwrap();
}
#[test]
fn binding_resolution_checks_live_metadata_before_pointer_access() {
    let store = Store::default();
    let actor = install(&store);
    let root = actor.root();
    let invalid_pointer = ModuleRef::<Root1> { pointer: 0, ..root };
    let invalid_epoch = ModuleRef::<Root1> {
        binding_epoch: root.binding_epoch + 1,
        ..root
    };
    let invalid_generation = ModuleRef::<Root1> {
        identity: Identity {
            generation: root.identity.generation + 1,
            ..root.identity
        },
        ..root
    };
    let invalid_slot = ModuleRef::<Root1> {
        identity: Identity {
            slot: u64::MAX,
            ..root.identity
        },
        ..root
    };
    actor
        .read(|cx, _| {
            assert_eq!(
                store.resolve_bound(root.identity, root.pointer, root.binding_epoch),
                Ok(root.pointer)
            );
            for invalid in [
                invalid_pointer,
                invalid_epoch,
                invalid_generation,
                invalid_slot,
            ] {
                assert!(matches!(invalid.read(cx, &R1), Err(Error::Stale)));
            }
            store.update(root.identity, |slot| slot.state = backend::CONVERTING)?;
            assert!(matches!(
                invalid_pointer.read(cx, &R1),
                Err(Error::Borrowed)
            ));
            assert!(matches!(
                invalid_generation.read(cx, &R1),
                Err(Error::Stale)
            ));
            store.update(root.identity, |slot| slot.state = backend::VACANT)?;
            assert!(matches!(invalid_pointer.read(cx, &R1), Err(Error::Stale)));
            Ok(())
        })
        .unwrap();
    // A poisoned native store must be rejected before even opening its directory.
    drop(store.conversion_guard());
    assert_eq!(
        store.resolve_bound(root.identity, 0, root.binding_epoch),
        Err(Error::Poisoned)
    );
}
#[test]
fn replacing_child_is_visible_and_live_view_waits_until_scope_end() {
    let store = Store::default();
    let actor = install(&store);
    let old = actor
        .with(|cx, root| {
            let kids = root.children(cx, &R1)?;
            let old = kids.entries.reference(cx, &7)?.unwrap();
            let read = old.read(cx, &LEAF)?;
            kids.entries.clear(cx, 1)?;
            assert_eq!(*read, 41); // still physically alive for this frame
            Ok(old)
        })
        .unwrap();
    actor
        .read(|cx, _| {
            assert!(matches!(old.read(cx, &LEAF), Err(Error::Stale)));
            Ok(())
        })
        .unwrap();
}
#[test]
fn conversion_preserves_child_index_and_stable_identity_but_revokes_old_binding() {
    let store = Store::default();
    let actor = install(&store);
    let old = actor.root();
    assert_eq!(store.root(), old.identity());
    let child = actor
        .read(|cx, root| {
            Ok(root
                .children(cx, &R1)?
                .entries
                .reference(cx, &7)?
                .unwrap()
                .identity())
        })
        .unwrap();
    let actor = actor
        .upgrade(
            &R1,
            &R2,
            |_, old| Ok(old + 90),
            |up, old, new| {
                new.entries.adopt_from(up.scope(), &old.entries)?;
                if let Some(ticket) = old.tree.take(up.scope())? {
                    new.tree.attach(up.scope(), ticket)?;
                }
                Ok(())
            },
        )
        .unwrap();
    assert_eq!(old.identity(), actor.root().identity());
    assert_eq!(store.root(), old.identity());
    assert_eq!(store.root_contract(), Ok(Root2::CONTRACT));
    assert_eq!(store.open(&R2).unwrap().root().identity(), old.identity());
    actor
        .read(|cx, root| {
            assert_eq!(*root.read(cx, &R2)?, 100);
            assert_eq!(
                root.children(cx, &R2)?
                    .entries
                    .reference(cx, &7)?
                    .unwrap()
                    .identity(),
                child
            );
            assert!(matches!(old.read(cx, &R1), Err(Error::Stale)));
            Ok(())
        })
        .unwrap();
    // Consecutive same-size conversions must not rely on pointer inequality.
    let old2 = actor.root();
    let actor = actor
        .upgrade(
            &R2,
            &R3,
            |_, data| Ok(data + 1),
            |up, old, new| new.entries.adopt_from(up.scope(), &old.entries),
        )
        .unwrap();
    assert_eq!(store.root(), old.identity());
    assert_eq!(store.root_contract(), Ok(Root3::CONTRACT));
    assert_eq!(store.open(&R3).unwrap().root().identity(), old.identity());
    let simulated_reused_address = ModuleRef::<Root2> {
        pointer: actor.root().pointer,
        ..old2
    };
    actor
        .read(|cx, root| {
            assert_eq!(*root.read(cx, &R3)?, 101);
            assert!(matches!(
                simulated_reused_address.read(cx, &R2),
                Err(Error::Stale)
            ));
            Ok(())
        })
        .unwrap();
}
#[test]
fn remaining_source_children_retire_even_when_converter_forgets_child_view() {
    let store = Store::default();
    let actor = install(&store);
    let stale = actor
        .read(|cx, root| Ok(root.children(cx, &R1)?.entries.reference(cx, &7)?.unwrap()))
        .unwrap();
    let actor = actor
        .upgrade(
            &R1,
            &R2,
            |_, data| Ok(data),
            |_, old, _| {
                #[allow(forgetting_references)]
                std::mem::forget(old);
                Ok(())
            },
        )
        .unwrap();
    actor
        .read(|cx, _| {
            assert!(matches!(stale.read(cx, &LEAF), Err(Error::Stale)));
            Ok(())
        })
        .unwrap();
}
#[test]
fn native_panic_or_error_in_converter_poison_instead_of_guessing_destructors() {
    for returned_error in [false, true] {
        let store = Store::default();
        let actor = install(&store);
        let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = actor.upgrade(
                &R1,
                &R2,
                |_, _| {
                    if returned_error {
                        Err(Error::Conversion)
                    } else {
                        panic!("deliberate native converter panic")
                    }
                },
                |_, _, _| Ok(()),
            );
        }));
        assert!(failed.is_err());
        assert!(matches!(store.open(&R1), Err(Error::Poisoned)));
        assert!(matches!(store.read(|_| Ok(())), Err(Error::Poisoned)));
        drop(store); // must never Box::from_raw(null/wrong type)
    }
}
#[test]
fn failed_registration_keeps_typed_box_owned() {
    thread_local! {
        static DROPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }
    struct Data;
    // SAFETY: this native test fixture contains no pointers or owning edges.
    unsafe impl NyxusData for Data {
        const __NYXUS_POLICY: [u8; 32] = [0; 32];
    }
    impl Drop for Data {
        fn drop(&mut self) {
            DROPS.set(DROPS.get() + 1);
        }
    }
    struct Registration;
    memory!(Registration, Data, (), 7);
    const KEY: MemoryKey<Registration> = unsafe { MemoryKey::new() };

    for state in 0..3 {
        let store = Store::default();
        let actor = (state != 0).then(|| install(&store));
        if state == 2 {
            // Two orphan retirements leave a nontrivial free list beside live
            // root/child ownership; exhausted creates must not consume it.
            store
                .with(|cx| {
                    cx.create(&LEAF, 1)?;
                    cx.create(&LEAF, 2)?;
                    Ok(())
                })
                .unwrap();
        }
        store.exhaust_generation();
        let before = store.directory_snapshot();
        let drops = DROPS.get();
        for attempt in 1..=3 {
            store
                .with(|cx| {
                    assert!(matches!(
                        cx.create(&KEY, Data),
                        Err(Error::GenerationExhausted)
                    ));
                    Ok(())
                })
                .unwrap();
            assert_eq!(DROPS.get(), drops + attempt);
            assert_eq!(store.directory_snapshot(), before);
        }
        if let Some(actor) = actor {
            actor
                .read(|cx, root| {
                    assert_eq!(*root.read(cx, &R1)?, 10);
                    let leaf = root.children(cx, &R1)?.entries.reference(cx, &7)?.unwrap();
                    assert_eq!(*leaf.read(cx, &LEAF)?, 41);
                    Ok(())
                })
                .unwrap();
        }
    }
}

#[test]
fn nested_native_converter_panic_quarantines_outer_owners_without_double_panic() {
    let store = Store::default();
    let actor = install(&store);
    actor
        .with(|cx, root| {
            let extra = cx.create(&LEAF, 99)?;
            root.children(cx, &R1)?.entries.attach(cx, 8, extra)?;
            Ok(())
        })
        .unwrap();
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = actor.upgrade(
            &R1,
            &R2,
            |_, data| Ok(data),
            |up, old, _| {
                let ticket = old.entries.take(up.scope(), &7)?.unwrap();
                let _ = up.convert(
                    ticket,
                    &LEAF,
                    &LEAF2,
                    |_, _| -> Result<u64> { panic!("nested native converter panic") },
                    |_, _, _| Ok(()),
                )?;
                Ok(())
            },
        );
    }));
    assert!(failed.is_err());
    assert!(matches!(store.open(&R1), Err(Error::Poisoned)));
    drop(store);
}
