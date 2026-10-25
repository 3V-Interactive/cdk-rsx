#![cfg(feature = "derive")]

mod support;

use cdk_rsx_collections::{HashMap, HashSet};
use cdk_rsx_store::binding::Actor;
use cdk_rsx_store::module::Module;
use cdk_rsx_store::{
    Bindings, Error, HybridMemory, MemoryContract, Persistent, Result, Storage, Store, StoreWrite,
    VecMemory,
};

#[derive(Persistent)]
struct Root {
    map: HashMap<u64, u64>,
    other: HashMap<u64, u64>,
    set: HashSet<u64>,
    other_set: HashSet<u64>,
}
impl MemoryContract for Root {
    const VERSION: u32 = 1;
}
#[derive(Bindings)]
struct Services {
    map: HashMap<u64, u64>,
    other: HashMap<u64, u64>,
    set: HashSet<u64>,
    other_set: HashSet<u64>,
}

type Backing = HybridMemory<VecMemory, VecMemory>;
fn setup(storage: Storage) -> Result<(Store<Backing>, Actor<Root, Services>)> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let root = Module::create(&mut store, |tx| {
        tx.with_storage(storage, |tx| {
            let map = HashMap::new(tx)?;
            let set = HashSet::new(tx)?;
            for key in 0..96 {
                map.put(tx, key, key * 10)?;
                set.insert(tx, key)?;
            }
            Ok(Root {
                map,
                other: HashMap::new(tx)?,
                set,
                other_set: HashSet::new(tx)?,
            })
        })
    })?;
    let actor = Actor::bind(&store, root, |_, saved| {
        Ok(Services {
            map: saved.map,
            other: saved.other,
            set: saved.set,
            other_set: saved.other_set,
        })
    })?;
    Ok((store, actor))
}

#[test]
fn scoped_hash_streams_release_borrows_for_callbacks_and_input_adapters() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let (mut store, actor) = setup(placement)?;
        actor.read(&store, |app| {
            assert_eq!(app.map().storage()?, placement);
            assert_eq!(app.set().storage()?, placement);
            let mut entries = app.map().iter()?.collect::<Result<Vec<_>>>()?;
            entries.sort_unstable();
            assert_eq!(
                entries,
                (0..96).map(|key| (key, key * 10)).collect::<Vec<_>>()
            );
            let mut keys = app.map().keys()?.collect::<Result<Vec<_>>>()?;
            keys.sort_unstable();
            assert_eq!(keys, (0..96).collect::<Vec<_>>());
            let mut values = app.map().values()?.collect::<Result<Vec<_>>>()?;
            values.sort_unstable();
            assert_eq!(values, (0..96).map(|key| key * 10).collect::<Vec<_>>());
            let mut set = app.set().iter()?.collect::<Result<Vec<_>>>()?;
            set.sort_unstable();
            assert_eq!(set, (0..96).collect::<Vec<_>>());
            assert_eq!(
                app.map().iter()?.take(7).collect::<Result<Vec<_>>>()?.len(),
                7
            );
            assert!(app.map().any(|key, _| Ok(*key == 20))?);
            assert!(app.map().all(|key, value| Ok(*value == key * 10))?);
            assert!(app.set().any(|key| Ok(*key == 20))?);
            assert!(app.set().all(|key| Ok(*key < 96))?);
            Ok(())
        })?;
        actor.update(&mut store, |app| {
            assert_eq!(
                app.map().find(|key, value| {
                    app.other().put(*key, *value)?;
                    Ok(*key == 20)
                })?,
                Some((20, 200))
            );
            assert_eq!(
                app.set().find(|key| {
                    app.other_set().insert(*key)?;
                    Ok(*key == 20)
                })?,
                Some(20)
            );
            app.map()
                .for_each(|key, value| app.other().put(key, value))?;
            app.set()
                .for_each(|key| app.other_set().insert(key).map(|_| ()))?;
            assert_eq!(
                app.map().fold(0, |sum, key, value| {
                    app.other().put(key, value)?;
                    Ok(sum + key)
                })?,
                4560
            );
            assert_eq!(
                app.set().fold(0, |sum, key| {
                    app.other_set().insert(key)?;
                    Ok(sum + key)
                })?,
                4560
            );
            assert_eq!(app.other().try_extend(app.map().iter()?)?, 0);
            assert_eq!(app.other_set().try_extend(app.set().iter()?)?, 0);
            assert_eq!(
                app.other().extend((100..104).map(|key| {
                    let value = app.map().get(&(key - 100)).unwrap().unwrap();
                    (key, value)
                }))?,
                4
            );
            assert_eq!(
                app.other_set().extend((100..104).map(|key| {
                    assert!(app.set().contains(&(key - 100)).unwrap());
                    key
                }))?,
                4
            );
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn hash_streams_check_mutations_and_fuse_after_errors_or_exhaustion() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let (mut store, actor) = setup(placement)?;
        actor.update(&mut store, |app| {
            let mut entries = app.map().iter()?;
            let first = entries.try_next()?.unwrap();
            app.other().put(999, 999)?;
            assert!(entries.try_next_key()?.is_some());
            app.map().put(first.0, first.1 + 1)?;
            assert_eq!(entries.next(), Some(Err(Error::StaleCursor)));
            assert!(entries.next().is_none());
            assert_eq!(entries.try_next_key()?, None);

            let mut keys = app.map().keys()?;
            assert!(keys.try_next()?.is_some());
            app.map().put(999, 999)?;
            assert_eq!(keys.next(), Some(Err(Error::StaleCursor)));
            assert!(keys.next().is_none());

            let mut values = app.map().values()?;
            assert!(values.try_next()?.is_some());
            app.map().remove(&999)?;
            assert_eq!(values.next(), Some(Err(Error::StaleCursor)));
            assert!(values.next().is_none());

            let mut set = app.set().iter()?;
            let key = set.try_next()?.unwrap();
            app.other_set().insert(999)?;
            assert!(set.try_next()?.is_some());
            app.set().remove(&key)?;
            assert_eq!(set.next(), Some(Err(Error::StaleCursor)));
            assert!(set.next().is_none());

            assert_eq!(
                app.map().find(|key, value| {
                    app.map().put(*key, value + 1)?;
                    Ok(false)
                }),
                Err(Error::StaleCursor)
            );
            assert_eq!(
                app.set().find(|key| {
                    app.set().remove(key)?;
                    Ok(false)
                }),
                Err(Error::StaleCursor)
            );

            let mut ended = app.map().iter()?;
            while ended.try_next()?.is_some() {}
            app.map().put(1000, 1000)?;
            assert_eq!(ended.try_next()?, None);
            let mut ended = app.set().iter()?;
            while ended.try_next()?.is_some() {}
            app.set().insert(1000)?;
            assert_eq!(ended.try_next()?, None);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn scoped_hash_mutations_report_results_and_clear_in_bounded_steps() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let (mut store, actor) = setup(placement)?;
        actor.update(&mut store, |app| {
            let map = app.map();
            assert!(!map.insert(3, 31)?);
            assert!(map.insert(100, 1000)?);
            assert_eq!(map.swap(3, 32)?, Some(31));
            assert_eq!(map.swap(101, 1010)?, None);
            assert_eq!(map.replace(3, 33)?, Some(32));
            assert_eq!(map.replace(999, 1)?, None);
            assert!(!map.contains_key(&999)?);
            assert_eq!(
                map.edit(&3, |value| {
                    *value += 1;
                    Ok(*value)
                })?,
                Some(34)
            );
            assert_eq!(map.edit(&999, |_| Ok(()))?, None);
            assert!(!map.upsert(3, |old| Ok(old.unwrap() + 1))?);
            assert!(map.upsert(999, |old| {
                assert!(old.is_none());
                Ok(7)
            })?);
            assert_eq!(map.get_key_value(&3)?, Some((3, 35)));
            assert_eq!(map.take(&3)?, Some(35));
            assert_eq!(map.take(&3)?, None);
            assert!(map.remove(&999)?);
            assert!(!map.remove(&999)?);
            assert_eq!(map.clear(0)?, 0);
            let before = map.len()?;
            let mut removed = 0;
            while !map.is_empty()? {
                let count = map.clear(7)?;
                assert!((1..=7).contains(&count));
                removed += count as u64;
            }
            assert_eq!(removed, before);

            let set = app.set();
            assert!(!set.insert(3)?);
            assert!(set.insert(100)?);
            assert_eq!(set.get(&3)?, Some(3));
            assert_eq!(set.take(&3)?, Some(3));
            assert_eq!(set.take(&3)?, None);
            assert!(set.remove(&100)?);
            assert!(!set.remove(&100)?);
            assert_eq!(set.clear(0)?, 0);
            let before = set.len()?;
            let mut removed = 0;
            while !set.is_empty()? {
                let count = set.clear(7)?;
                assert!((1..=7).contains(&count));
                removed += count as u64;
            }
            assert_eq!(removed, before);
            Ok(())
        })?;
        actor.read(&store, |app| {
            assert!(app.map().is_empty()?);
            assert!(app.set().is_empty()?);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn fallible_hash_extension_uses_the_host_trap_boundary() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let (mut store, actor) = setup(placement)?;
        let rejection = Error::InvalidInput("input rejected");
        assert_eq!(
            support::call(&mut store, |store| {
                actor.update(store, |app| {
                    app.other()
                        .try_extend([Ok((100, 1000)), Err(rejection.clone())])?;
                    Ok(())
                })
            }),
            Err(rejection.clone())
        );
        actor.read(&store, |app| {
            assert!(app.other().is_empty()?);
            Ok(())
        })?;
        assert_eq!(
            support::call(&mut store, |store| {
                actor.update(store, |app| {
                    app.other_set()
                        .try_extend([Ok(100), Err(rejection.clone())])?;
                    Ok(())
                })
            }),
            Err(rejection)
        );
        actor.read(&store, |app| {
            assert!(app.other_set().is_empty()?);
            Ok(())
        })?;
    }
    Ok(())
}
