#![cfg(feature = "derive")]

use cdk_rsx_collections::{Cell, Map, NodeStore, Set};
use cdk_rsx_store::binding::Actor;
use cdk_rsx_store::module::Module;
use cdk_rsx_store::{
    Bindings, Error, HybridMemory, MemoryContract, Persistent, Result, Storage, Store, StoreWrite,
    VecMemory,
};
use std::ops::Bound::{Excluded, Included, Unbounded};

#[derive(Persistent)]
struct Root {
    map: Map<u64, u64>,
    other: Map<u64, u64>,
    set: Set<u64>,
    other_set: Set<u64>,
    nodes: NodeStore<u64>,
    copied_map: Cell<Option<Map<u64, u64>>>,
    copied_set: Cell<Option<Set<u64>>>,
}
impl MemoryContract for Root {
    const VERSION: u32 = 1;
}
#[derive(Bindings)]
struct Services {
    map: Map<u64, u64>,
    other: Map<u64, u64>,
    set: Set<u64>,
    other_set: Set<u64>,
    nodes: NodeStore<u64>,
    copied_map: Cell<Option<Map<u64, u64>>>,
    copied_set: Cell<Option<Set<u64>>>,
}
type Backing = HybridMemory<VecMemory, VecMemory>;
fn setup(storage: Storage) -> Result<(Store<Backing>, Actor<Root, Services>)> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let root = Module::create(&mut store, |tx| {
        tx.with_storage(storage, |tx| {
            Ok(Root {
                map: Map::from_iter(tx, (0..300).map(|key| (key, key * 10)))?,
                other: Map::new(tx)?,
                set: Set::from_iter(tx, 0..20)?,
                other_set: Set::from_iter(tx, 10..30)?,
                nodes: NodeStore::new(tx)?,
                copied_map: Cell::new(tx, None)?,
                copied_set: Cell::new(tx, None)?,
            })
        })
    })?;
    let actor = Actor::bind(&store, root, |_, saved| {
        Ok(Services {
            map: saved.map,
            other: saved.other,
            set: saved.set,
            other_set: saved.other_set,
            nodes: saved.nodes,
            copied_map: saved.copied_map,
            copied_set: saved.copied_set,
        })
    })?;
    Ok((store, actor))
}

#[test]
fn ordered_iterators_work_with_rust_adapters_and_release_borrows() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let (mut store, actor) = setup(placement)?;
        actor.read(&store, |app| {
            let map = app.map();
            assert_eq!(
                map.range(Included(&120), Excluded(&125))?
                    .collect::<Result<Vec<_>>>()?,
                (120..125).map(|key| (key, key * 10)).collect::<Vec<_>>()
            );
            assert_eq!(
                map.range_rev(Included(&120), Excluded(&125))?
                    .collect::<Result<Vec<_>>>()?,
                (120..125)
                    .rev()
                    .map(|key| (key, key * 10))
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                map.keys_range_rev(Excluded(&120), Included(&125))?
                    .collect::<Result<Vec<_>>>()?,
                vec![125, 124, 123, 122, 121]
            );
            assert_eq!(
                map.iter_from(Included(&297))?
                    .values()
                    .collect::<Result<Vec<_>>>()?,
                vec![2970, 2980, 2990]
            );
            assert_eq!(
                map.iter_rev()?
                    .take(3)
                    .map(|item| item.map(|(key, _)| key))
                    .collect::<Result<Vec<_>>>()?,
                vec![299, 298, 297]
            );
            assert!(map.range(Included(&8), Excluded(&7))?.next().is_none());
            assert!(map.range_rev(Included(&8), Excluded(&7))?.next().is_none());
            assert_eq!(
                app.set()
                    .range(Excluded(&4), Included(&8))?
                    .collect::<Result<Vec<_>>>()?,
                vec![5, 6, 7, 8]
            );
            assert_eq!(
                app.set()
                    .iter_rev_from(Excluded(&4))?
                    .collect::<Result<Vec<_>>>()?,
                vec![3, 2, 1, 0]
            );
            Ok(())
        })?;
        actor.update(&mut store, |app| {
            let mut visited = 0;
            let found = app.map().find(|key, _| {
                // A held writer here would cause RefCell reentry failure.
                app.other().put(*key, *key)?;
                visited += 1;
                Ok(*key == 3)
            })?;
            assert_eq!(found, Some((3, 30)));
            assert_eq!(visited, 4);
            assert_eq!(
                app.set().fold(0, |sum, key| {
                    app.other().put(key, key)?;
                    Ok(sum + key)
                })?,
                190
            );
            let mut ended = app.map().range(Excluded(&299), Unbounded)?;
            assert!(ended.next().is_none());
            app.map().put(300, 3000)?;
            assert!(ended.next().is_none());
            let mut live = app.map().iter_rev()?;
            assert_eq!(live.try_next()?, Some((300, 3000)));
            app.map().put(301, 3010)?;
            assert_eq!(live.next(), Some(Err(Error::StaleCursor)));
            assert!(live.next().is_none());
            assert_eq!(live.try_next_key()?, None);
            assert_eq!(
                app.map().find(|key, _| {
                    app.map().put(*key, 700)?;
                    Ok(false)
                }),
                Err(Error::StaleCursor)
            );
            let mut adapted = app.map().iter()?.map(|entry| {
                let (key, value) = entry?;
                app.map().put(key, value + 1)?;
                Ok((key, value))
            });
            assert!(adapted.next().unwrap().is_ok());
            assert_eq!(adapted.next(), Some(Err(Error::StaleCursor)));
            assert!(adapted.next().is_none());
            // Inputs can read another collection without a held writer borrow.
            assert_eq!(
                app.other()
                    .try_extend(app.map().range(Included(&290), Included(&294))?)?,
                5
            );
            assert_eq!(
                app.other().extend(
                    app.map()
                        .range(Included(&295), Included(&299))?
                        .map(Result::unwrap)
                )?,
                5
            );
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn scoped_mutation_builders_preserve_source_placement_and_owned_attachments() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let (mut store, actor) = setup(placement)?;
        actor.update(&mut store, |app| {
            assert_eq!(
                app.map().edit(&3, |value| {
                    *value += 1;
                    Ok(*value)
                })?,
                Some(31)
            );
            assert_eq!(app.map().edit(&999, |_| Ok(()))?, None);
            assert!(!app.map().upsert(3, |value| Ok(value.unwrap() + 1))?);
            assert_eq!(app.map().swap(3, 33)?, Some(32));
            assert_eq!(app.map().replace(3, 34)?, Some(33));
            assert_eq!(app.map().replace(999, 1)?, None);
            assert_eq!(app.map().take_entry(&3)?, Some((3, 34)));
            let copy = app.map().copied()?;
            let copy_view = app.map().bind(copy);
            assert_eq!(copy_view.storage()?, placement);
            app.copied_map().set(Some(copy))?;
            copy_view.put(999, 42)?;
            assert!(!app.map().contains_key(&999)?);
            let filtered = app
                .map()
                .filter_map(|key, value| Ok((key % 2 == 0).then_some((key, value + 1))))?;
            assert_eq!(app.map().bind(filtered).storage()?, placement);
            app.copied_map().set(Some(filtered))?;
            let union = app.set().union(&app.other_set())?;
            assert_eq!(
                app.map()
                    .bind(Map::<u64, ()>::from_id(union.id()))
                    .storage()?,
                placement
            );
            assert_eq!(app.set().bind(union).len()?, 30);
            app.copied_set().set(Some(union))?;
            let intersection = app.set().intersection(&app.other_set())?;
            assert_eq!(
                app.set()
                    .bind(intersection)
                    .iter()?
                    .collect::<Result<Vec<_>>>()?,
                (10..20).collect::<Vec<_>>()
            );
            let difference = app.set().difference(&app.other_set())?;
            assert_eq!(
                app.set()
                    .bind(difference)
                    .iter()?
                    .collect::<Result<Vec<_>>>()?,
                (0..10).collect::<Vec<_>>()
            );
            app.copied_set().set(Some(difference))?;
            Ok(())
        })?;
        actor.read(&store, |app| {
            let copy = app.copied_map().get()?.unwrap();
            assert_eq!(app.map().bind(copy).get(&2)?, Some(21));
            assert_eq!(app.map().bind(copy).get(&3)?, None);
            let set = app.copied_set().get()?.unwrap();
            assert_eq!(app.set().bind(set).len()?, 10);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn node_iterators_are_fallible_key_only_and_fused() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let (mut store, actor) = setup(placement)?;
        let ids = actor.update(&mut store, |app| {
            (0..100)
                .map(|value| app.nodes().insert(value))
                .collect::<Result<Vec<_>>>()
        })?;
        actor.read(&store, |app| {
            assert_eq!(app.nodes().ids()?.collect::<Result<Vec<_>>>()?, ids);
            assert_eq!(
                app.nodes()
                    .iter_from(Some(ids[95]))?
                    .map(|item| item.map(|(_, v)| v))
                    .collect::<Result<Vec<_>>>()?,
                vec![96, 97, 98, 99]
            );
            Ok(())
        })?;
        actor.update(&mut store, |app| {
            let mut iter = app.nodes().iter()?;
            assert_eq!(iter.try_next_id()?, Some(ids[0]));
            app.other().put(1, 1)?;
            assert_eq!(iter.try_next()?, Some((ids[1], 1)));
            app.nodes().edit(ids[2], |value| {
                *value = 200;
                Ok(())
            })?;
            assert_eq!(iter.next(), Some(Err(Error::StaleCursor)));
            assert!(iter.next().is_none());
            Ok(())
        })?;
    }
    Ok(())
}
