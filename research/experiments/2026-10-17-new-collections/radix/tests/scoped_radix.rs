#![cfg(feature = "derive")]

use cdk_rsx_collections::RadixMap;
use cdk_rsx_store::binding::Actor;
use cdk_rsx_store::module::Module;
use cdk_rsx_store::{
    Bindings, Codec, Error, HybridMemory, MemoryContract, Persistent, Result, Storage, Store,
    StoreWrite, VecMemory,
};
use core::ops::Bound::{Excluded, Included, Unbounded};
use std::collections::BTreeMap;

#[derive(Persistent)]
struct Root {
    map: RadixMap<u64>,
    alias: RadixMap<u64>,
    other: RadixMap<u64>,
    unreadable: RadixMap<Unreadable>,
}
impl MemoryContract for Root {
    const VERSION: u32 = 1;
}

#[derive(Bindings)]
struct Services {
    map: RadixMap<u64>,
    alias: RadixMap<u64>,
    other: RadixMap<u64>,
    unreadable: RadixMap<Unreadable>,
}

/// Keys-only streams must never need the value decoder. Values and entries
/// should report its error once, then fuse like ordinary fallible iterators.
struct Unreadable(u64);
impl Codec for Unreadable {
    const SCHEMA: u64 = 0x5241_4458_5445_5354;
    const MAX_SIZE: usize = u64::MAX_SIZE;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(_: &[u8]) -> Result<Self> {
        Err(Error::Codec("intentional value decode failure"))
    }
}

type Backing = HybridMemory<VecMemory, VecMemory>;

fn fixture() -> BTreeMap<Vec<u8>, u64> {
    (0..96u64)
        .map(|key| {
            (
                format!("group/{}/item/{key:03}", key % 4).into_bytes(),
                key * 10,
            )
        })
        .collect()
}

fn setup(storage: Storage) -> Result<(Store<Backing>, Actor<Root, Services>)> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let root = Module::create(&mut store, |tx| {
        tx.with_storage(storage, |tx| {
            let map = RadixMap::new(tx)?;
            for (key, value) in fixture() {
                map.put(tx, &key, value)?;
            }
            let unreadable = RadixMap::new(tx)?;
            unreadable.put(tx, b"first", Unreadable(1))?;
            unreadable.put(tx, b"second", Unreadable(2))?;
            Ok(Root {
                map,
                alias: map,
                other: RadixMap::new(tx)?,
                unreadable,
            })
        })
    })?;
    let actor = Actor::bind(&store, root, |_, saved| {
        Ok(Services {
            map: saved.map,
            alias: saved.alias,
            other: saved.other,
            unreadable: saved.unreadable,
        })
    })?;
    Ok((store, actor))
}

#[test]
fn scoped_queries_support_ordered_streams_ranges_prefixes_and_reopen() -> Result<()> {
    let expected: Vec<_> = fixture().into_iter().collect();
    for placement in [Storage::Retained, Storage::Stable] {
        let (mut store, actor) = setup(placement)?;
        for _ in 0..2 {
            actor.read(&store, |app| {
                assert_eq!(app.map().storage()?, placement);
                assert_eq!(app.map().len()?, 96);
                assert!(!app.map().is_empty()?);
                assert_eq!(app.map().iter()?.collect::<Result<Vec<_>>>()?, expected);
                assert_eq!(
                    app.map().keys()?.collect::<Result<Vec<_>>>()?,
                    expected
                        .iter()
                        .map(|(key, _)| key.clone())
                        .collect::<Vec<_>>()
                );
                assert_eq!(
                    app.map().values()?.collect::<Result<Vec<_>>>()?,
                    expected.iter().map(|(_, value)| *value).collect::<Vec<_>>()
                );
                assert_eq!(app.map().first()?, expected.first().cloned());
                assert_eq!(app.map().last()?, expected.last().cloned());

                let lower = b"group/1/item/021".as_slice();
                let upper = b"group/2/item/034".as_slice();
                let range: Vec<_> = expected
                    .iter()
                    .filter(|(key, _)| key.as_slice() >= lower && key.as_slice() < upper)
                    .cloned()
                    .collect();
                assert_eq!(
                    app.map()
                        .range_iter(Included(lower), Excluded(upper))?
                        .collect::<Result<Vec<_>>>()?,
                    range
                );
                assert_eq!(
                    app.map().range(Included(lower), Excluded(upper), 7)?,
                    range[..7]
                );
                assert_eq!(
                    app.map()
                        .range_iter(Excluded(lower), Included(lower))?
                        .next(),
                    None
                );

                let prefix = b"group/2/".as_slice();
                let prefixed: Vec<_> = expected
                    .iter()
                    .filter(|(key, _)| key.starts_with(prefix))
                    .cloned()
                    .collect();
                assert_eq!(
                    app.map().prefix_iter(prefix)?.collect::<Result<Vec<_>>>()?,
                    prefixed
                );
                assert_eq!(app.map().prefix(prefix, None, 5)?, prefixed[..5]);
                assert_eq!(
                    app.map().prefix(prefix, Some(&prefixed[2].0), 3)?,
                    prefixed[3..6]
                );
                assert_eq!(app.map().prefix_iter(b"missing/")?.next(), None);
                let query = b"group/2/item/002/suffix";
                assert_eq!(
                    app.map().longest_prefix(query)?,
                    Some((b"group/2/item/002".to_vec(), 20))
                );
                assert!(app.map().contains_key(b"group/2/item/002")?);
                assert_eq!(app.map().get(b"group/2/item/002")?, Some(20));
                assert_eq!(app.map().page(Some(&expected[7].0), 4)?, expected[8..12]);

                let mut mixed = app.map().iter()?;
                assert_eq!(mixed.try_next()?, Some(expected[0].clone()));
                assert_eq!(mixed.try_next_key()?, Some(expected[1].0.clone()));
                assert_eq!(mixed.try_next()?, Some(expected[2].clone()));
                assert_eq!(
                    app.map().iter()?.take(4).collect::<Result<Vec<_>>>()?,
                    expected[..4]
                );
                Ok(())
            })?;
            store = Store::open(store.into_memory())?;
        }
    }
    Ok(())
}

#[test]
fn update_streams_release_store_borrows_and_alias_mutations_invalidate_them() -> Result<()> {
    let expected: Vec<_> = fixture().into_iter().collect();
    for placement in [Storage::Retained, Storage::Stable] {
        let (mut store, actor) = setup(placement)?;
        actor.update(&mut store, |app| {
            // Iterator adapter callbacks call a different service while sharing
            // one write scope. A lingering Store borrow would panic here.
            let copied = app
                .map()
                .iter()?
                .map(|entry| {
                    let (key, value) = entry?;
                    app.other().put(&key, value)?;
                    Ok((key, value))
                })
                .collect::<Result<Vec<_>>>()?;
            assert_eq!(copied, expected);
            assert_eq!(app.other().page(None, usize::MAX)?, expected);

            let mut entries = app.map().iter()?;
            let first = entries.try_next()?.unwrap();
            app.other().put(b"unrelated", 1)?;
            assert_eq!(entries.try_next_key()?, Some(expected[1].0.clone()));
            app.alias().put(&first.0, first.1 + 1)?;
            assert_eq!(entries.next(), Some(Err(Error::StaleCursor)));
            assert!(entries.next().is_none());
            assert_eq!(entries.try_next_key()?, None);

            let mut keys = app.map().keys()?;
            assert!(keys.try_next()?.is_some());
            assert!(app.alias().insert(b"new key", 99)?);
            assert_eq!(keys.next(), Some(Err(Error::StaleCursor)));
            assert_eq!(keys.try_next()?, None);

            let mut values = app.map().values()?;
            assert!(values.try_next()?.is_some());
            assert!(app.alias().remove(b"new key")?);
            assert_eq!(values.next(), Some(Err(Error::StaleCursor)));
            assert_eq!(values.try_next()?, None);

            let mut prefix = app.map().prefix_iter(b"group/2/")?;
            assert!(prefix.try_next()?.is_some());
            app.alias().edit(b"group/2/item/002", |value| {
                *value += 1;
                Ok(())
            })?;
            assert_eq!(prefix.next(), Some(Err(Error::StaleCursor)));
            assert_eq!(prefix.try_next()?, None);

            let mut range = app.map().range_iter(Unbounded, Unbounded)?;
            assert!(range.try_next()?.is_some());
            assert_eq!(app.alias().clear(1)?, 1);
            assert_eq!(range.next(), Some(Err(Error::StaleCursor)));
            assert_eq!(range.try_next_key()?, None);

            let mut exhausted = app.map().iter()?;
            while exhausted.try_next()?.is_some() {}
            app.alias().put(b"after exhaustion", 100)?;
            assert_eq!(exhausted.try_next()?, None);
            assert_eq!(exhausted.try_next_key()?, None);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn keys_skip_value_decode_and_value_errors_fuse_in_query_and_update_scopes() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let (mut store, actor) = setup(placement)?;
        actor.read(&store, |app| {
            assert_eq!(
                app.unreadable().keys()?.collect::<Result<Vec<_>>>()?,
                vec![b"first".to_vec(), b"second".to_vec()]
            );
            let mut entries = app.unreadable().iter()?;
            assert!(matches!(
                entries.try_next(),
                Err(Error::Codec("intentional value decode failure"))
            ));
            assert!(entries.next().is_none());
            assert_eq!(entries.try_next_key()?, None);
            let mut values = app.unreadable().values()?;
            assert!(matches!(
                values.try_next(),
                Err(Error::Codec("intentional value decode failure"))
            ));
            assert!(values.next().is_none());
            Ok(())
        })?;
        actor.update(&mut store, |app| {
            assert_eq!(
                app.unreadable().keys()?.collect::<Result<Vec<_>>>()?,
                vec![b"first".to_vec(), b"second".to_vec()]
            );
            let mut entries = app.unreadable().iter()?;
            assert!(matches!(
                entries.try_next(),
                Err(Error::Codec("intentional value decode failure"))
            ));
            assert!(entries.next().is_none());
            assert_eq!(entries.try_next_key()?, None);
            let mut values = app.unreadable().values()?;
            assert!(matches!(
                values.try_next(),
                Err(Error::Codec("intentional value decode failure"))
            ));
            assert!(values.next().is_none());
            Ok(())
        })?;
    }
    Ok(())
}
