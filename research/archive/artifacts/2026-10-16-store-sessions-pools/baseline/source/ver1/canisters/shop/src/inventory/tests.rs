//! Only Inventory's own tests inspect its private versioned representation.
use super::*;
use crate::{root, settings};
use cdk_rsx_store::collections::map::Map;
use cdk_rsx_store::module::ActorMemory;
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{Codec, HybridMemory, Storage, Store, StoreRead, VecMemory};
use memory::v1 as Old;
#[test]
fn root_conversion_delegates_and_child_conversion_preserves_payloads() -> Result<()> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let old =
        cdk_rsx_store::module::initialize_actor::<root::memory::v1::Memory, _>(&mut store, |tx| {
            let child = ModuleRef::new_in(tx, Storage::Retained, |tx| {
                Ok(Old::InventoryRoot {
                    listings: Map::new(tx)?,
                })
            })?;
            child.update(tx, |tx, memory| {
                for id in 0..7 {
                    let listing = Old::Listing {
                        name: BoundedString::new(format!("Listing {id}"))?,
                        control: Cell::new(
                            tx,
                            Old::Stock {
                                price: 40 + id,
                                available: 10 + id as u32,
                            },
                        )?,
                        description: Blob::new(tx, b"Preserved description.")?,
                    };
                    memory.listings.put(tx, id, listing)?;
                }
                Ok(())
            })?;
            let inventory = Old::MemoryHandle { inner: child };
            let branches = crate::branches::tests::old_with_alias(tx, inventory)?;
            Ok(root::memory::v1::Memory {
                inventory,
                branches,
                settings: settings::memory::v1::new(
                    tx,
                    Storage::Stable,
                    BoundedString::new("Market")?,
                    BoundedString::new("Welcome")?,
                )?,
            })
        })?;
    let (old_child, old_map, old_listing, settings_bytes) = old.read(&store, |read, m| {
        let inventory = m.inventory.inner.get(read)?;
        let mut bytes = Vec::new();
        m.settings.encode(&mut bytes)?;
        Ok((
            m.inventory.inner.resource(),
            inventory.listings.id(),
            inventory.listings.get(read, &6)?.unwrap(),
            bytes,
        ))
    })?;
    assert!(matches!(root::open(&store), Err(Error::SchemaMismatch)));
    let current = root::memory::current::Memory::install(&mut store)?;
    current.read(&store, |read, m| {
        let mut bytes = Vec::new();
        m.settings.encode(&mut bytes)?;
        assert_eq!(bytes, settings_bytes);
        assert_eq!(m.inventory.inner.storage(read)?, Storage::Retained);
        let inv = m.inventory.inner.get(read)?;
        let listing = inv.listings.get(read, &6)?.unwrap();
        assert_eq!(listing.description, old_listing.description);
        assert_ne!(listing.control.resource(), old_listing.control.resource());
        let stock = listing.control.get(read)?;
        assert_eq!((stock.price, stock.available, stock.reserved), (46, 16, 0));
        for id in [old_child, old_map, old_listing.control.resource()] {
            assert!(matches!(
                read.meta(id),
                Err(Error::Retired | Error::StaleHandle)
            ));
        }
        Ok(())
    })?;
    assert_eq!(store.stats()?.retired_resources, 0);
    let app = root::open(&store)?;
    app.update(&mut store, |s| {
        s.inventory().set_featured(6, true)?;
        assert_eq!(s.checkout().purchase(6, 1)?, 46);
        assert_eq!(
            s.branches()
                .inventory(7, |i| i.listing(6))?
                .unwrap()
                .available,
            15
        );
        s.settings().set_banner("Upgraded")
    })?;
    let store = Store::open(store.into_memory())?;
    let app = root::open(&store)?;
    assert_eq!(app.read(&store, |s| s.pricing().currency())?, "COIN");
    assert_eq!(app.read(&store, |s| s.settings().banner())?, "Upgraded");
    assert!(
        app.read(&store, |s| s.inventory().listing(6))?
            .unwrap()
            .featured
    );
    Ok(())
}
