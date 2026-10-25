//! Replacement specializations retain mutation debt and foreign ownership.
#![cfg(feature = "derive")]
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::region::{Foreign, Region};
use cdk_rsx_store::{Error, MemoryContract, Persistent, Result, Store, StoreRead, VecMemory};

#[derive(Persistent)]
struct ScalarMemory {
    region: Region<u64>,
}
impl MemoryContract for ScalarMemory {
    const VERSION: u32 = 1;
}

#[test]
fn scalar_replace_during_collection_preserves_value_and_mutation_debt() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let memory = Module::create(&mut store, |write| {
        Ok(ScalarMemory {
            // SAFETY: the initialized scalar has no local or foreign links.
            region: unsafe { Region::<u64>::new(write, |_| Ok(7))? },
        })
    })?;
    let before = memory.read(&store, |read, root| root.region.stats(read))?;
    let started = memory.update(&mut store, |write, root| root.region.collect(write, 1))?;
    assert!(started.pending);
    memory.update(&mut store, |write, root| {
        let mut writer = root.region.writer(write)?;
        // SAFETY: replace the current initialized root in its admitted writer.
        unsafe { writer.replace(writer.root::<u64>()?, 91)? };
        writer.finish()
    })?;
    let updated = memory.read(&store, |read, root| {
        let reader = root.region.reader(read)?;
        assert_eq!(unsafe { reader.get(reader.root::<u64>()?)? }, 91);
        root.region.stats(read)
    })?;
    assert!(updated.pending, "replacement must preserve mutation debt");
    assert_eq!(updated.live_objects, before.live_objects);
    assert_eq!(updated.allocated_objects, before.allocated_objects);
    assert_eq!(updated.live_bytes, before.live_bytes);
    let mut finished = false;
    for _ in 0..100 {
        let progress = memory.update(&mut store, |write, root| root.region.collect(write, 1))?;
        assert!(progress.work_units <= 1);
        if !progress.pending {
            finished = true;
            break;
        }
    }
    assert!(finished);
    memory.read(&store, |read, root| {
        let reader = root.region.reader(read)?;
        assert_eq!(unsafe { reader.get(reader.root::<u64>()?)? }, 91);
        Ok(())
    })
}

#[derive(Persistent)]
struct Counter {
    value: u64,
}
impl MemoryContract for Counter {
    const VERSION: u32 = 1;
}
type Owner = Foreign<ModuleRef<Counter>>;
#[derive(Persistent)]
struct ForeignMemory {
    region: Region<Owner>,
}
impl MemoryContract for ForeignMemory {
    const VERSION: u32 = 1;
}

#[test]
fn foreign_leaf_replace_preserves_pins_without_a_local_link_barrier() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let mut first = None;
    let memory = Module::create(&mut store, |write| {
        let child = ModuleRef::new(write, |_| Ok(Counter { value: 17 }))?;
        first = Some(child);
        Ok(ForeignMemory {
            // SAFETY: this explicit Store handle has no region-local words.
            region: unsafe { Region::<Owner>::new(write, |_| Ok(Foreign::new(child)))? },
        })
    })?;
    let first = first.unwrap();
    memory.update(&mut store, |write, root| root.region.collect(write, 1))?;
    let second = memory.update(&mut store, |write, root| {
        let child = ModuleRef::new(write, |_| Ok(Counter { value: 37 }))?;
        let mut writer = root.region.writer(write)?;
        // SAFETY: both replacements use the current initialized root and genuine
        // Store handles. Repeating one alias must not release its final pin.
        unsafe {
            let local = writer.root::<Owner>()?;
            writer.replace(local, Foreign::new(first))?;
            writer.replace(local, Foreign::new(child))?;
        }
        writer.finish()?;
        Ok(child)
    })?;
    memory.read(&store, |read, root| {
        assert!(matches!(
            first.get(read),
            Err(Error::Retired | Error::StaleHandle)
        ));
        assert_eq!(read.inbound_refs(second.resource())?, 1);
        let reader = root.region.reader(read)?;
        let saved = unsafe { reader.get(reader.root::<Owner>()?)? };
        assert_eq!(saved.get(), second);
        assert_eq!(saved.get().get(read)?.value, 37);
        Ok(())
    })?;
    let mut finished = false;
    for _ in 0..100 {
        let progress = memory.update(&mut store, |write, root| root.region.collect(write, 1))?;
        assert!(progress.work_units <= 1);
        if !progress.pending {
            assert_eq!(progress.live_objects, 1);
            finished = true;
            break;
        }
    }
    assert!(finished);
    memory.read(&store, |read, _| {
        assert_eq!(read.inbound_refs(second.resource())?, 1);
        assert_eq!(second.get(read)?.value, 37);
        Ok(())
    })
}
