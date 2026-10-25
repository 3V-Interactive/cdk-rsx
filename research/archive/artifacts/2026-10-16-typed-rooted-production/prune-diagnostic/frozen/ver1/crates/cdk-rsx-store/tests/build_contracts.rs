#![cfg(feature = "derive")]

use cdk_rsx_store::collections::{cell::Cell, map::Map};
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::{
    Codec, HybridMemory, Persistent, ResourceId, Storage, Store, StoreRead, StoreWrite, VecMemory,
};

#[derive(Persistent)]
struct Child {
    values: Map<u64, Cell<u64>>,
}
impl cdk_rsx_store::MemoryContract for Child {
    const VERSION: u32 = 1;
}

#[derive(Persistent)]
struct Root {
    children: Map<u64, ModuleRef<Child>>,
}
impl cdk_rsx_store::MemoryContract for Root {
    const VERSION: u32 = 1;
}

#[derive(Persistent)]
struct Opaque {
    reference: ResourceId,
}

#[test]
fn compiled_reference_depths_match_the_resources_the_constructors_create() {
    assert_eq!(u64::REFERENCE_DEPTH, Some(0));
    assert_eq!(Cell::<u64>::REFERENCE_DEPTH, Some(1));
    assert_eq!(Child::REFERENCE_DEPTH, Some(2));
    assert_eq!(ModuleRef::<Child>::REFERENCE_DEPTH, Some(3));
    assert_eq!(Root::REFERENCE_DEPTH, Some(4));
    assert_eq!(Opaque::REFERENCE_DEPTH, None);
    assert_eq!(Map::<u64, Opaque>::REFERENCE_DEPTH, None);

    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap();
    let root = Module::create(&mut store, |tx| {
        Ok(Root {
            children: Map::new(tx)?,
        })
    })
    .unwrap();
    root.update(&mut store, |tx, root| {
        let child = ModuleRef::new_in(tx, Storage::Stable, |tx| {
            let values = Map::new(tx)?;
            let value = tx.with_storage(Storage::Retained, |tx| Cell::new(tx, 23u64))?;
            values.put(tx, 1u64, value)?;
            assert_eq!(tx.reference_depth(value.resource())?, Some(1));
            assert_eq!(tx.reference_depth(values.id())?, Child::REFERENCE_DEPTH);
            Ok(Child { values })
        })?;
        assert_eq!(
            tx.reference_depth(child.resource())?,
            ModuleRef::<Child>::REFERENCE_DEPTH
        );
        assert_eq!(
            tx.reference_depth(root.children.id())?,
            Root::REFERENCE_DEPTH
        );
        root.children.put(tx, 1, child)
    })
    .unwrap();
}

#[test]
fn disposing_a_typed_module_preserves_its_alias_then_reclaims_both_storage_tiers() {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap();
    let root = Module::create(&mut store, |tx| {
        Ok(Root {
            children: Map::new(tx)?,
        })
    })
    .unwrap();
    let baseline = store.stats().unwrap().live_resources;
    let child = root
        .update(&mut store, |tx, root| {
            let child = ModuleRef::new_in(tx, Storage::Stable, |tx| {
                let values = Map::new(tx)?;
                for key in 0u64..16 {
                    let value = tx.with_storage(Storage::Retained, |tx| Cell::new(tx, key))?;
                    values.put(tx, key, value)?;
                }
                Ok(Child { values })
            })?;
            root.children.put(tx, 1, child)?;
            root.children.put(tx, 2, child)?;
            Ok(child)
        })
        .unwrap();
    root.update(&mut store, |tx, root| {
        child.dispose(tx)?;
        root.children.remove(tx, &1)?;
        let values = child.get(tx)?.values;
        assert_eq!(values.get(tx, &15)?.unwrap().get(tx)?, 15);
        Ok(())
    })
    .unwrap();
    root.update(&mut store, |tx, root| {
        root.children.remove(tx, &2)?;
        Ok(())
    })
    .unwrap();
    for _ in 0..1024 {
        if store.stats().unwrap().retired_resources == 0 {
            break;
        }
        store = Store::open(store.into_memory()).unwrap();
        let root = Module::<Root>::open(&store).unwrap();
        root.update(&mut store, |tx, _| tx.reclaim_step(3)).unwrap();
    }
    assert_eq!(store.stats().unwrap().retired_resources, 0);
    assert_eq!(store.stats().unwrap().live_resources, baseline);
    let root = Module::<Root>::open(&store).unwrap();
    assert!(
        root.read(&store, |read, root| root.children.is_empty(read))
            .unwrap()
    );
    assert!(root.read(&store, |read, _| child.get(read)).is_err());
}
