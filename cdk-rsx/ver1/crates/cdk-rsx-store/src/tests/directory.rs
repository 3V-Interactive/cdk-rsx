use super::*;
use std::collections::BTreeMap;

fn empty_actor(store: &Store) -> Actor<Root1> {
    store.install(&R1, |cx| cx.create(&R1, 10)).unwrap()
}

#[test]
fn root_publication_preserves_a_nonfirst_identity_and_empty_root_is_canonical() {
    let store = Store::default();
    assert_eq!(store.root(), Identity::NONE);
    assert_eq!(store.root_contract(), Err(Error::NotInstalled));
    assert!(matches!(store.open(&R1), Err(Error::NotInstalled)));
    let mut published = None;
    let actor = store
        .install(&R1, |cx| {
            let before = cx.create(&LEAF, 21)?;
            let root = cx.create(&R1, 10)?;
            let after = cx.create(&LEAF, 22)?;
            published = Some(root.reference().identity());
            let children = root.reference().children(cx, &R1)?;
            children.entries.attach(cx, 1, before)?;
            children.entries.attach(cx, 2, after)?;
            Ok(root)
        })
        .unwrap();
    let identity = published.unwrap();
    assert_eq!((identity.slot, identity.generation), (1, 2));
    assert_eq!(store.root(), identity);
    assert_eq!(actor.root().identity(), identity);
    assert_eq!(store.open(&R1).unwrap().root().identity(), identity);
    actor
        .read(|cx, root| {
            assert_eq!(*root.read(cx, &R1)?, 10);
            let children = root.children(cx, &R1)?;
            for (key, value) in [(1, 21), (2, 22)] {
                let child = children.entries.reference(cx, &key)?.unwrap();
                assert_eq!(*child.read(cx, &LEAF)?, value);
            }
            Ok(())
        })
        .unwrap();
}

#[test]
fn foreign_root_rejection_keeps_roots_separate_and_retires_the_candidate() {
    let foreign_store = Store::default();
    let foreign_actor = empty_actor(&foreign_store);
    let foreign = foreign_actor.root();
    let store = Store::default();
    let mut candidate = None;
    let result = store.install(&R1, |cx| {
        let mut ticket = cx.create(&R1, 99)?;
        candidate = Some(ticket.reference());
        // Internal fault injection retains the local frame brand but supplies
        // a live foreign identity. Resolution must reject before publication.
        ticket.reference = foreign;
        Ok(ticket)
    });
    assert!(matches!(result, Err(Error::WrongNamespace)));
    assert_eq!(store.root(), Identity::NONE);
    assert_eq!(store.root_contract(), Err(Error::NotInstalled));
    assert_eq!(foreign_store.root(), foreign.identity());
    store
        .read(|cx| {
            assert!(matches!(
                candidate.unwrap().read(cx, &R1),
                Err(Error::Stale)
            ));
            Ok(())
        })
        .unwrap();
    let actor = empty_actor(&store);
    assert_eq!(store.root(), actor.root().identity());
    assert_ne!(store.root().namespace, foreign.identity.namespace);
    actor
        .read(|cx, root| {
            assert_eq!(*root.read(cx, &R1)?, 10);
            assert!(matches!(foreign.read(cx, &R1), Err(Error::WrongNamespace)));
            Ok(())
        })
        .unwrap();
    foreign_actor
        .read(|cx, root| {
            assert_eq!(*root.read(cx, &R1)?, 10);
            Ok(())
        })
        .unwrap();
}

#[test]
fn retired_slots_reuse_in_lifo_order_and_revoke_even_rebound_stale_references() {
    let store = Store::default();
    let actor = empty_actor(&store);
    let originals = actor
        .with(|cx, root| {
            let children = root.children(cx, &R1)?;
            let mut references = Vec::new();
            for key in 0..4 {
                let child = cx.create(&LEAF, key + 100)?;
                references.push(child.reference());
                children.entries.attach(cx, key, child)?;
            }
            Ok(references)
        })
        .unwrap();
    // Separate frames fix actual retirement order independently of the
    // pending-ticket drain's order within any individual frame.
    for key in [1, 3, 0] {
        actor
            .with(|cx, root| {
                root.children(cx, &R1)?.entries.take(cx, &key)?.unwrap();
                Ok(())
            })
            .unwrap();
    }
    let foreign_store = Store::default();
    let foreign_actor = empty_actor(&foreign_store);
    let before = store.directory_snapshot();
    for (invalid, error) in [
        (originals[0].identity, Error::Stale),
        (foreign_actor.root().identity, Error::WrongNamespace),
        (
            Identity {
                slot: u64::MAX,
                ..originals[2].identity
            },
            Error::Stale,
        ),
        (
            Identity {
                generation: u64::MAX,
                ..originals[2].identity
            },
            Error::Stale,
        ),
    ] {
        assert_eq!(store.remove(invalid), Err(error));
        assert_eq!(store.directory_snapshot(), before);
    }
    for (key, retired) in [originals[0], originals[3], originals[1]]
        .into_iter()
        .enumerate()
    {
        let key = key as u64 + 10;
        let replacement = actor
            .with(|cx, root| {
                let child = cx.create(&LEAF, key + 1000)?;
                let reference = child.reference();
                root.children(cx, &R1)?.entries.attach(cx, key, child)?;
                Ok(reference)
            })
            .unwrap();
        assert_eq!(replacement.identity.slot, retired.identity.slot);
        assert!(replacement.identity.generation > retired.identity.generation);
        // Give a stale identity the new cell's exact address and epoch. The
        // generation check must still reject it before exposing the cell.
        let rebound_stale = ModuleRef::<Leaf> {
            pointer: replacement.pointer,
            binding_epoch: replacement.binding_epoch,
            ..retired
        };
        actor
            .read(|cx, root| {
                assert!(matches!(retired.read(cx, &LEAF), Err(Error::Stale)));
                assert!(matches!(rebound_stale.read(cx, &LEAF), Err(Error::Stale)));
                assert_eq!(*replacement.read(cx, &LEAF)?, key + 1000);
                assert_eq!(*originals[2].read(cx, &LEAF)?, 102);
                assert_eq!(*root.read(cx, &R1)?, 10);
                Ok(())
            })
            .unwrap();
    }
    assert_eq!(store.slots_len(), 5);
    drop(actor);
    store
        .open(&R1)
        .unwrap()
        .read(|cx, root| {
            assert_eq!(root.children(cx, &R1)?.entries.keys()?, [2, 10, 11, 12]);
            Ok(())
        })
        .unwrap();
}

#[test]
fn reused_slots_replace_other_contracts_and_conversion_epochs() {
    let store = Store::default();
    let actor = install(&store);
    let leaf = actor
        .with(|cx, root| {
            let ticket = root.children(cx, &R1)?.entries.take(cx, &7)?.unwrap();
            Ok(ticket.reference())
        })
        .unwrap();
    let node = actor
        .with(|cx, root| {
            let node = cx.create(&NODE, 90)?;
            let reference = node.reference();
            root.children(cx, &R1)?.tree.attach(cx, node)?;
            Ok(reference)
        })
        .unwrap();
    assert_eq!(node.identity.slot, leaf.identity.slot);
    assert!(matches!(
        store.bind::<Leaf>(node.identity),
        Err(Error::WrongContract)
    ));
    let actor = actor
        .upgrade(
            &R1,
            &R2,
            |_, value| Ok(value),
            |up, old, new| {
                let ticket = old.tree.take(up.scope())?.unwrap();
                let node = up.convert(
                    ticket,
                    &NODE,
                    &NODE,
                    |_, value| Ok(value + 1),
                    |up, old, new| new.nodes.adopt_from(up.scope(), &old.nodes),
                )?;
                new.tree.attach(up.scope(), node)?;
                Ok(())
            },
        )
        .unwrap();
    let converted = actor
        .with(|cx, root| {
            let ticket = root.children(cx, &R2)?.tree.take(cx)?.unwrap();
            let reference = ticket.reference();
            assert_eq!(*reference.read(cx, &NODE)?, 91);
            assert!(matches!(node.read(cx, &NODE), Err(Error::Stale)));
            Ok(reference)
        })
        .unwrap();
    assert!(converted.binding_epoch > node.binding_epoch);
    let replacement = actor
        .with(|cx, root| {
            let child = cx.create(&LEAF, 123)?;
            let reference = child.reference();
            root.children(cx, &R2)?.entries.attach(cx, 8, child)?;
            Ok(reference)
        })
        .unwrap();
    assert_eq!(replacement.identity.slot, converted.identity.slot);
    assert_eq!(replacement.binding_epoch, 1);
    assert!(matches!(
        store.bind::<Node>(replacement.identity),
        Err(Error::WrongContract)
    ));
    actor
        .read(|cx, root| {
            assert_eq!(*replacement.read(cx, &LEAF)?, 123);
            assert!(matches!(leaf.read(cx, &LEAF), Err(Error::Stale)));
            assert!(matches!(converted.read(cx, &NODE), Err(Error::Stale)));
            assert!(root.children(cx, &R2)?.tree.reference(cx)?.is_none());
            Ok(())
        })
        .unwrap();
    assert_eq!(store.slots_len(), 2);
}

#[test]
fn tail_churn_preserves_a_large_live_prefix_without_directory_growth() {
    for prefix in [0, 256, 4096] {
        let store = Store::default();
        let actor = empty_actor(&store);
        let mut tail = actor
            .with(|cx, root| {
                let children = root.children(cx, &R1)?;
                for key in 0..prefix {
                    let child = cx.create(&LEAF, key)?;
                    children.entries.attach(cx, key, child)?;
                }
                let child = cx.create(&LEAF, prefix)?;
                let reference = child.reference();
                children.entries.attach(cx, prefix, child)?;
                Ok(reference)
            })
            .unwrap();
        let slots = store.slots_len();
        for turn in 0..256 {
            let retired = tail;
            actor
                .with(|cx, root| {
                    root.children(cx, &R1)?.entries.take(cx, &prefix)?.unwrap();
                    Ok(())
                })
                .unwrap();
            tail = actor
                .with(|cx, root| {
                    let child = cx.create(&LEAF, prefix + turn + 1)?;
                    let reference = child.reference();
                    root.children(cx, &R1)?.entries.attach(cx, prefix, child)?;
                    assert!(matches!(retired.read(cx, &LEAF), Err(Error::Stale)));
                    Ok(reference)
                })
                .unwrap();
            assert_eq!(tail.identity.slot, retired.identity.slot);
            assert!(tail.identity.generation > retired.identity.generation);
            assert_eq!(store.slots_len(), slots);
        }
        actor
            .read(|cx, root| {
                let children = root.children(cx, &R1)?;
                assert_eq!(children.entries.len(), prefix as usize + 1);
                for key in 0..prefix {
                    let child = children.entries.reference(cx, &key)?.unwrap();
                    assert_eq!(*child.read(cx, &LEAF)?, key);
                }
                assert_eq!(*tail.read(cx, &LEAF)?, prefix + 256);
                Ok(())
            })
            .unwrap();
    }
}

#[test]
fn mixed_module_churn_matches_an_independent_attachment_and_value_model() {
    let store = Store::default();
    let actor = empty_actor(&store);
    let mut model = BTreeMap::<u64, (ModuleRef<Leaf>, u64)>::new();
    let mut retired = Vec::new();
    let mut random = 0x6a09_e667_f3bc_c909_u64;
    for step in 0..2048 {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        let key = random % 64;
        match step % 5 {
            0 | 1 => {
                let reference = actor
                    .with(|cx, root| {
                        let child = cx.create(&LEAF, step)?;
                        let reference = child.reference();
                        root.children(cx, &R1)?.entries.attach(cx, key, child)?;
                        Ok(reference)
                    })
                    .unwrap();
                if let Some((old, _)) = model.insert(key, (reference, step)) {
                    retired.push(old);
                }
            }
            2 => {
                actor
                    .with(|cx, root| {
                        if let Some(ticket) = root.children(cx, &R1)?.entries.take(cx, &key)? {
                            std::mem::forget(ticket);
                        }
                        Ok(())
                    })
                    .unwrap();
                if let Some((old, _)) = model.remove(&key) {
                    retired.push(old);
                }
            }
            3 => {
                actor
                    .with(|cx, root| {
                        if let Some(child) = root.children(cx, &R1)?.entries.reference(cx, &key)? {
                            *child.write(cx, &LEAF)? += 1;
                        }
                        Ok(())
                    })
                    .unwrap();
                if let Some((_, value)) = model.get_mut(&key) {
                    *value += 1;
                }
            }
            _ => {
                retired.push(
                    actor
                        .with(|cx, _| {
                            let child = cx.create(&LEAF, step)?;
                            let reference = child.reference();
                            std::mem::forget(child);
                            Ok(reference)
                        })
                        .unwrap(),
                );
            }
        }
        actor
            .read(|cx, root| {
                let children = root.children(cx, &R1)?;
                assert_eq!(
                    children.entries.keys()?,
                    model.keys().copied().collect::<Vec<_>>()
                );
                for (&key, &(reference, value)) in &model {
                    let child = children.entries.reference(cx, &key)?.unwrap();
                    assert_eq!(child.identity(), reference.identity());
                    assert_eq!(*child.read(cx, &LEAF)?, value);
                    assert_eq!(*reference.read(cx, &LEAF)?, value);
                }
                if let Some(stale) = retired.last() {
                    assert!(matches!(stale.read(cx, &LEAF), Err(Error::Stale)));
                }
                Ok(())
            })
            .unwrap();
        // At most 64 attached leaves, one root and one in-frame replacement
        // or orphan can coexist. Historical churn must not grow this bound.
        assert!(store.slots_len() <= 66);
    }
    actor
        .read(|cx, _| {
            for stale in retired {
                assert!(matches!(stale.read(cx, &LEAF), Err(Error::Stale)));
            }
            Ok(())
        })
        .unwrap();
}
