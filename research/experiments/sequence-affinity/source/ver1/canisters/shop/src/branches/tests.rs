use super::*;
use crate::{api, root};
use cdk_rsx_store::{HybridMemory, Store, VecMemory};
fn args() -> (api::InitArgs,) {
    (api::InitArgs {
        name: "Test market".into(),
        banner: "Welcome".into(),
    },)
}
#[test]
fn child_constructed_used_detached_and_moved_across_service_calls() -> Result<()> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let app = root::create(&mut store, args())?;
    app.update(&mut store, |shop| {
        shop.branches().create(4)?;
        assert!(shop.branches().inventory(4, |i| i.listing(1))?.is_none());
        shop.branches()
            .inventory(4, |i| i.add(1, "Test stock", 10, 100, b"Test description"))?;
        shop.branches().inventory(4, |i| i.reserve(1, 3))?;
        shop.branches().move_to(4, 8)?;
        assert_eq!(
            shop.branches()
                .inventory(8, |i| i.listing(1))?
                .unwrap()
                .available,
            97
        );
        Ok(())
    })?;
    let baseline = store.stats()?.live_resources;
    let mut store = Store::open(store.into_memory())?;
    let app = root::open(&store)?;
    assert_eq!(
        app.read(&store, |s| s.branches().inventory(8, |i| i.listing(1)))?
            .unwrap()
            .price,
        10
    );
    app.update(&mut store, |s| s.branches().remove(8))?;
    for _ in 0..128 {
        if store.stats()?.retired_resources == 0 {
            break;
        }
        app.update(&mut store, |s| s.inventory().reclaim(8))?;
    }
    assert!(store.stats()?.live_resources < baseline);
    assert!(matches!(
        app.read(&store, |s| s.branches().inventory(8, |i| i.listing(1))),
        Err(Error::NotFound)
    ));
    Ok(())
}

#[test]
fn moving_empty_branch_preserves_it() -> Result<()> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let app = root::create(&mut store, args())?;
    app.update(&mut store, |shop| {
        shop.branches().create(1)?;
        shop.branches().move_to(1, 2)?;
        assert!(shop.branches().inventory(2, |i| i.listing(1))?.is_none());
        Ok(())
    })
}

// Test-only old-image fixture. No production escape into Branches' private map.
#[cfg(feature = "revision-two")]
pub(crate) fn old_with_alias(
    tx: &mut impl cdk_rsx_store::StoreWrite,
    inventory: inventory::memory::v1::MemoryHandle,
) -> Result<memory::v1::MemoryHandle> {
    Ok(memory::v1::MemoryHandle {
        inner: cdk_rsx_store::module::ModuleRef::new_in(tx, Storage::Stable, |tx| {
            let inventories = cdk_rsx_store::collections::map::Map::new(tx)?;
            inventories.put(tx, 7, inventory)?;
            Ok(memory::v1::Memory { inventories })
        })?,
    })
}
#[test]
fn use_new_and_detached_child_before_publication() -> Result<()> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let app = root::create(&mut store, args())?;
    app.update(&mut store, |app| {
        let mem = app.branches().memory;
        let child = mem.create(|tx| inventory::memory::current::new(tx, Storage::Stable))?;
        let instance = Inventory::bind(child);
        mem.service(&instance)
            .add(1, "Test stock", 10, 100, b"Test description")?;
        let map = mem.inventories()?;
        map.put(1, child)?;
        let detached = map.take(&1)?.unwrap();
        mem.service(&instance).reserve(1, 3)?;
        map.put(2, detached)?;
        Ok(())
    })?;
    assert_eq!(
        app.read(&store, |app| app.branches().inventory(2, |i| i.listing(1)))?
            .unwrap()
            .available,
        97
    );
    Ok(())
}
