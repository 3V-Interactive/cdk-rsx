//! Nested link publication must preserve unrelated edges, values and ownership.
mod support;

use cdk_rsx_collections::{Cell, RadixMap};
use cdk_rsx_store::codec::BoundedBytes;
use cdk_rsx_store::{
    Error, HybridMemory, OwnerId, Result, Storage, Store, StoreRead, StoreWrite, VecMemory,
};
use core::ops::Bound::Unbounded;
use std::collections::BTreeMap;

const OWNER: OwnerId = OwnerId(887);
type Backing = HybridMemory<VecMemory, VecMemory>;

fn store() -> Result<Store<Backing>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}

fn check(store: &Store<Backing>, map: RadixMap<u64>, model: &BTreeMap<Vec<u8>, u64>) -> Result<()> {
    store.read(OWNER, |read| {
        assert_eq!(map.len(read)?, model.len() as u64);
        assert_eq!(
            map.page(read, None, usize::MAX)?,
            model
                .iter()
                .map(|(k, &v)| (k.clone(), v))
                .collect::<Vec<_>>()
        );
        for (key, &value) in model {
            assert_eq!(map.get(read, key)?, Some(value), "key {key:?}");
        }
        Ok(())
    })
}

#[test]
fn nested_child_growth_preserves_sparse_and_dense_parent_slots() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        for dense in [false, true] {
            let mut store = store()?;
            let map = store.write(OWNER, |tx| tx.with_storage(placement, RadixMap::<u64>::new))?;
            let edges: Vec<u8> = if dense {
                (0..=254).step_by(2).collect()
            } else {
                vec![0, 17, 127, 255]
            };
            let selected = if dense { 254 } else { 127 };
            let mut model = BTreeMap::from([(vec![0x10], 900), (vec![0x80], 901)]);
            for &edge in &edges {
                model.insert(vec![0x80, edge], 1000 + u64::from(edge));
            }
            store.write(OWNER, |tx| {
                for (key, &value) in &model {
                    map.put(tx, key, value)?;
                }
                Ok(())
            })?;

            // The selected child's parent is below the outer root. Its saved
            // slot differs from both the byte edge and the sorted child index.
            // All sibling terminals and the parent terminal remain live.
            for rank in 0..256u64 {
                let edge = rank.wrapping_mul(157) as u8;
                let key = vec![0x80, selected, edge, 0xff, 0];
                store.write(OWNER, |tx| map.put(tx, &key, rank))?;
                model.insert(key, rank);
                if [0, 2, 3, 4, 14, 15, 16, 62, 63, 64, 65, 255].contains(&rank) {
                    store = Store::open(store.into_memory())?;
                    check(&store, map, &model)?;
                }
            }
            for rank in (0..256u64).rev() {
                let edge = rank.wrapping_mul(157) as u8;
                let key = vec![0x80, selected, edge, 0xff, 0];
                assert_eq!(
                    store.write(OWNER, |tx| map.take(tx, &key))?,
                    model.remove(&key)
                );
                if [0, 1, 3, 4, 15, 16, 63, 64, 255].contains(&rank) {
                    store = Store::open(store.into_memory())?;
                    check(&store, map, &model)?;
                }
            }
            let terminal = vec![0x80, selected];
            assert_eq!(
                store.write(OWNER, |tx| map.take(tx, &terminal))?,
                model.remove(&terminal)
            );
            store = Store::open(store.into_memory())?;
            check(&store, map, &model)?;
        }
    }
    Ok(())
}

#[test]
fn overflow_prefix_splits_and_collapses_publish_the_remaining_subtree() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let map = store.write(OWNER, |tx| tx.with_storage(placement, RadixMap::<u64>::new))?;
        let mut base = vec![0x80, 0xfe];
        base.extend_from_slice(&[0xaa; 96]);
        base.extend_from_slice(&[0, 0xff]);
        let mut late_split = base.clone();
        late_split[70] = 0xff;
        let mut early_split = base[..35].to_vec();
        early_split[34] = 0;
        let terminal = base[..19].to_vec();
        let mut descendant = base.clone();
        descendant.push(0x7f);
        let keys = [
            base.clone(),
            vec![0x10, 0xff],
            late_split.clone(),
            early_split.clone(),
            terminal.clone(),
            vec![],
            descendant.clone(),
        ];
        let mut model = BTreeMap::new();
        for (rank, key) in keys.iter().enumerate() {
            store.write(OWNER, |tx| map.put(tx, key, rank as u64))?;
            model.insert(key.clone(), rank as u64);
            store = Store::open(store.into_memory())?;
            check(&store, map, &model)?;
        }
        // Removing terminal ancestors and siblings forces unary compression,
        // including a long overflow prefix that eventually becomes the root.
        for key in [
            terminal,
            early_split,
            vec![0x10, 0xff],
            late_split,
            vec![],
            base,
            descendant,
        ] {
            assert_eq!(
                store.write(OWNER, |tx| map.take(tx, &key))?,
                model.remove(&key)
            );
            store = Store::open(store.into_memory())?;
            check(&store, map, &model)?;
            assert_eq!(store.read(OWNER, |read| map.get(read, &key))?, None);
        }
        store.write(OWNER, |tx| map.put(tx, &[0xff, 0, 0xff], 77))?;
        model.insert(vec![0xff, 0, 0xff], 77);
        store = Store::open(store.into_memory())?;
        check(&store, map, &model)?;
    }
    Ok(())
}

type Held = (Cell<u64>, Cell<u64>, BoundedBytes<2048>);

fn held(cell: Cell<u64>, large: bool) -> Result<Held> {
    Ok((
        cell,
        cell,
        BoundedBytes::new(vec![0x5a; if large { 1500 } else { 16 }])?,
    ))
}

#[test]
fn publication_keeps_reference_pins_cursor_revisions_and_message_rollback() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (map, a, b) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let map = RadixMap::<Held>::new(tx)?;
                let a = Cell::new(tx, 11u64)?;
                let b = Cell::new(tx, 22u64)?;
                for key in [
                    &[0x10][..],
                    &[0x80][..],
                    &[0x80, 0][..],
                    &[0x80, 127][..],
                    &[0x80, 127, 0][..],
                    &[0x80, 127, 1][..],
                ] {
                    map.put(tx, key, held(a, key.len() == 1)?)?;
                }
                assert_eq!(tx.inbound_refs(a.resource())?, 12);
                a.dispose(tx)?;
                Ok((map, a, b))
            })
        })?;
        // Two unchanged child slots, followed by widening to a new child node.
        for edge in 2..=4 {
            let mut cursor = store.read(OWNER, |read| map.cursor(read, Unbounded, Unbounded))?;
            assert!(store.read(OWNER, |read| cursor.next(read))?.is_some());
            store.write(OWNER, |tx| {
                map.put(tx, &[0x80, 127, edge], held(b, edge == 4)?)
            })?;
            assert_eq!(
                store.read(OWNER, |read| cursor.next(read)),
                Err(Error::StaleCursor)
            );
            assert_eq!(store.read(OWNER, |read| cursor.next(read))?, None);
        }
        store.write(OWNER, |tx| {
            map.put(tx, &[0x80, 127, 0], held(b, true)?)?;
            let moved = map.take(tx, &[0x80, 127, 1])?.unwrap();
            assert_eq!(moved.0.get(tx)?, 11);
            map.put(tx, &[0x80, 127, 6], moved)?;
            assert!(map.remove(tx, &[0x80, 127, 2])?);
            assert_eq!(tx.inbound_refs(a.resource())?, 10);
            assert_eq!(tx.inbound_refs(b.resource())?, 6);
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        let before = store.stats()?;
        let saved = store.read(OWNER, |read| map.page(read, None, usize::MAX))?;
        let retained = store.memory().retained().as_bytes().to_vec();
        let stable = store.memory().stable().as_bytes().to_vec();
        let rejected = support::write(&mut store, OWNER, |tx| -> Result<()> {
            // The existing node retains spare capacity for another child.
            // Splitting the new child's overflow prefix replaces its link.
            map.put(tx, &[0x80, 127, 5], held(b, false)?)?;
            let mut long = vec![0x80, 127, 9];
            long.extend_from_slice(&[0xff; 40]);
            map.put(tx, &long, held(a, true)?)?;
            map.put(tx, &long[..20], held(b, false)?)?;
            assert_eq!(map.len(tx)?, saved.len() as u64 + 3);
            Err(Error::InvalidInput("trap after parent publication"))
        });
        assert_eq!(
            rejected,
            Err(Error::InvalidInput("trap after parent publication"))
        );
        assert_eq!(store.stats()?, before);
        assert_eq!(store.memory().retained().as_bytes(), retained);
        assert_eq!(store.memory().stable().as_bytes(), stable);
        store.read(OWNER, |read| {
            assert_eq!(map.page(read, None, usize::MAX)?, saved);
            assert_eq!(read.inbound_refs(a.resource())?, 10);
            assert_eq!(read.inbound_refs(b.resource())?, 6);
            assert_eq!(a.get(read)?, 11);
            Ok(())
        })?;
        store.write(OWNER, |tx| {
            map.put(tx, &[0x80, 127, 5], held(b, false)?)?;
            assert_eq!(tx.inbound_refs(b.resource())?, 8);
            b.dispose(tx)
        })?;
        while store.write(OWNER, |tx| map.clear(tx, 1))? != 0 {}
        store = Store::open(store.into_memory())?;
        assert!(store.read(OWNER, |read| map.is_empty(read))?);
        assert!(store.read(OWNER, |read| a.get(read)).is_err());
        assert!(store.read(OWNER, |read| b.get(read)).is_err());
    }
    Ok(())
}
