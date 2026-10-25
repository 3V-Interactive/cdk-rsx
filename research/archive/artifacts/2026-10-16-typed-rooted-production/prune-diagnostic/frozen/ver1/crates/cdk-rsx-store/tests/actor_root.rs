#![cfg(feature = "derive")]
mod support;
use cdk_rsx_store::collections::{blob::Blob, cell::Cell, map::Map};
use cdk_rsx_store::module::{ActorMemory, Module, ModuleRef, UpgradeContext, initialize_actor};
use cdk_rsx_store::{
    Error, HybridMemory, Persistent, Result, Storage, Store, StoreWrite, VecMemory,
};

mod v1 {
    use super::*;
    #[derive(Persistent, cdk_rsx_store::MemoryContract)]
    pub struct Memory {
        pub entries: Map<u64, ModuleRef<Child>>,
        pub abandoned: Blob,
    }
    #[derive(Persistent, cdk_rsx_store::MemoryContract)]
    pub struct Child {
        pub value: Cell<u32>,
    }
    cdk_rsx_store::actor_memory!(Memory);
    pub fn new(tx: &mut impl StoreWrite) -> Result<Memory> {
        let entries = Map::new(tx)?;
        let child = ModuleRef::new_in(tx, Storage::Stable, |tx| {
            Ok(Child {
                value: Cell::new(tx, 23)?,
            })
        })?;
        entries.put(tx, 1, child)?;
        entries.put(tx, 2, child)?;
        // Unattached birth must not become a second persistent root.
        let _forgotten = Blob::new(tx, b"not in the root")?;
        Ok(Memory {
            entries,
            abandoned: Blob::new(tx, b"V1 only")?,
        })
    }
}
mod v2 {
    use super::*;
    #[derive(Persistent, cdk_rsx_store::MemoryContract)]
    pub struct Memory {
        pub entries: Map<u64, ModuleRef<v1::Child>>,
        pub added: u64,
    }
    cdk_rsx_store::actor_memory!(Memory, from v1::Memory => upgrade);
    fn upgrade(_: &mut UpgradeContext<'_>, old: &v1::Memory) -> Result<Memory> {
        Ok(Memory {
            entries: old.entries,
            added: 99,
        })
    }
}
fn store() -> Store<HybridMemory<VecMemory, VecMemory>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap()
}
#[test]
fn only_attached_graph_survives_and_last_alias_removal_reclaims_automatically() -> Result<()> {
    let mut k = store();
    let old = initialize_actor(&mut k, |tx| v1::new(tx))?;
    assert_eq!(k.stats()?.live_resources, 6); // catalog, root cell, map, module, cell, blob
    assert_eq!(k.stats()?.retired_resources, 0);
    let abandoned = old.read(&k, |_, root| Ok(root.abandoned))?;
    let root = v2::Memory::install(&mut k)?;
    assert_eq!(k.stats()?.live_resources, 5);
    assert_eq!(k.stats()?.retired_resources, 0);
    assert!(root.read(&k, |read, _| abandoned.len(read)).is_err());
    let child = root.read(&k, |read, root| Ok(root.entries.get(read, &1)?.unwrap()))?;
    root.update(&mut k, |tx, root| {
        root.entries.remove(tx, &1)?;
        Ok(())
    })?;
    assert_eq!(
        root.read(&k, |read, _| child.get(read)?.value.get(read)),
        Ok(23)
    );
    // Removing/reinserting during one command does not destroy the child.
    root.update(&mut k, |tx, root| {
        let child = root.entries.get(tx, &2)?.unwrap();
        root.entries.remove(tx, &2)?;
        root.entries.put(tx, 3, child)
    })?;
    root.update(&mut k, |tx, root| {
        root.entries.remove(tx, &3)?;
        Ok(())
    })?;
    // Installation drains automatic reclamation, including descendants.
    let mut k = Store::open(k.into_memory())?;
    let root = v2::Memory::install(&mut k)?;
    assert_eq!(k.stats()?.live_resources, 3);
    assert_eq!(k.stats()?.retired_resources, 0);
    assert!(root.read(&k, |read, _| child.get(read)).is_err());
    Ok(())
}
#[test]
fn marked_actor_rejects_other_owners_after_reopen() -> Result<()> {
    let mut k = store();
    initialize_actor(&mut k, |tx| v1::new(tx))?;
    let mut k = Store::open(k.into_memory())?;
    assert!(matches!(
        support::call(&mut k, |k| Module::create_named(k, "other", |tx| v1::new(
            tx
        ))),
        Err(Error::WrongOwner)
    ));
    v1::Memory::install(&mut k)?;
    Ok(())
}
#[test]
fn install_rejects_unmarked_multi_root_store_without_mutation() -> Result<()> {
    let mut k = store();
    Module::create(&mut k, |tx| v1::new(tx))?;
    Module::create_named(&mut k, "other", |tx| v1::new(tx))?;
    let before = k.stats()?;
    assert!(matches!(
        support::call(&mut k, |k| v1::Memory::install(k)),
        Err(Error::WrongOwner)
    ));
    assert!(matches!(
        support::call(&mut k, |k| v2::Memory::install(k)),
        Err(Error::WrongOwner)
    ));
    assert_eq!(k.stats()?.live_resources, before.live_resources);
    Module::<v1::Memory>::open_named(&k, "other")?;
    Ok(())
}
