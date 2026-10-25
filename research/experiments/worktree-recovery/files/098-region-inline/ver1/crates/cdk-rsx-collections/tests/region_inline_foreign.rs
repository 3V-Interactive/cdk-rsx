//! Owning-value regression for the experimental inline AVL representation.
//! Raw handles stay inside trusted collection-author scopes, never app services.
use cdk_rsx_collections::region::Map;
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::region::{Foreign, Region, RegionNative, RegionReader, gc::Progress};
use cdk_rsx_store::{Error, MemoryContract, Result, Store, StoreRead, VecMemory};

#[derive(cdk_rsx_store_derive::Persistent)]
struct Counter {
    value: u64,
}
impl MemoryContract for Counter {
    const VERSION: u32 = 1;
}
#[derive(Clone, Debug, cdk_rsx_store_derive::RegionNative)]
struct Entry {
    owners: [Foreign<ModuleRef<Counter>>; 3],
    label: String,
    tag: u64,
}
fn entry(owner: ModuleRef<Counter>, tag: u64) -> Entry {
    Entry {
        owners: [Foreign::new(owner); 3],
        label: format!("value-{tag}"),
        tag,
    }
}
type RootSlot = <Map<u64, Entry> as RegionNative>::Slot;
#[derive(cdk_rsx_store_derive::Persistent)]
struct Memory {
    region: Region<RootSlot>,
}
impl MemoryContract for Memory {
    const VERSION: u32 = 1;
}

unsafe fn map(reader: &RegionReader<'_>) -> Result<Map<u64, Entry>> {
    // SAFETY: all callers supply the currently attached initialized root's
    // reader; no slot/backing loan is kept through a callback or collection.
    unsafe { Map::lift(reader.get(reader.root::<RootSlot>()?)?, reader) }
}
fn denied(error: &Error) -> bool {
    matches!(error, Error::Retired | Error::StaleHandle)
}
fn refs(read: &dyn StoreRead, child: ModuleRef<Counter>) -> Result<u64> {
    match read.inbound_refs(child.resource()) {
        Ok(count) => Ok(count),
        Err(error) if denied(&error) => Ok(0),
        Err(error) => Err(error),
    }
}
fn counts(
    store: &Store<VecMemory>,
    module: Module<Memory>,
    children: &[ModuleRef<Counter>],
) -> Result<Vec<u64>> {
    module.read(store, |read, _| {
        children.iter().map(|&child| refs(read, child)).collect()
    })
}
fn drain(
    store: &mut Store<VecMemory>,
    module: Module<Memory>,
    children: &[ModuleRef<Counter>],
) -> Result<Progress> {
    let mut previous = counts(store, module, children)?;
    for _ in 0..50_000 {
        let progress = module.update(store, |write, memory| memory.region.collect(write, 1))?;
        assert!(progress.work_units <= 1);
        let now = counts(store, module, children)?;
        let mut released = 0;
        for (&before, &after) in previous.iter().zip(&now) {
            assert!(after <= before, "collection cannot create a foreign pin");
            released += before - after;
        }
        assert!(released <= progress.work_units as u64);
        previous = now;
        if !progress.pending {
            assert!(!progress.needs_collection);
            return Ok(progress);
        }
    }
    panic!("budget-one region collection did not drain");
}

#[test]
fn inline_owners_survive_rotations_replace_and_interleaved_sweep() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let mut saved_children = None;
    let module = Module::create(&mut store, |write| {
        let a = ModuleRef::new(write, |_| Ok(Counter { value: 11 }))?;
        let b = ModuleRef::new(write, |_| Ok(Counter { value: 22 }))?;
        saved_children = Some([a, b]);
        // SAFETY: every map/local/owned slot is initialized in this writer.
        // The root has ONLY the region; captured child handles are not pins.
        let region = unsafe {
            Region::<RootSlot>::new(write, |writer| {
                let map = Map::<u64, Entry>::new(writer)?;
                map.put(writer, 0, entry(a, 0))?;
                map.put(writer, 1, entry(b, 1))?;
                map.lower(writer)
            })?
        };
        Ok(Memory { region })
    })?;
    let [a, b] = saved_children.unwrap();
    let initial_resources = store.stats()?.live_resources;
    assert_eq!(counts(&store, module, &[a, b])?, [3, 3]);

    // Sorted insertion forces repeated AVL rotations. Each node's inline
    // value contributes three occurrences; rotations must not add/drop any.
    for key in 2..65 {
        module.update(&mut store, |write, memory| {
            let mut writer = memory.region.writer(write)?;
            unsafe { map(&writer.reader())?.put(&mut writer, key, entry(a, key))? };
            writer.finish()
        })?;
        assert_eq!(counts(&store, module, &[a, b])?, [key * 3, 3]);
    }
    module.update(&mut store, |write, memory| {
        let mut writer = memory.region.writer(write)?;
        unsafe { assert!(map(&writer.reader())?.replace(&mut writer, 0, entry(b, 1000))?) };
        writer.finish()
    })?;
    assert_eq!(counts(&store, module, &[a, b])?, [189, 6]);

    // Exact multiplicities include cancellations across old/new lists. These
    // publications still use writer.replace's additions-before-removals path.
    module.update(&mut store, |write, memory| {
        let mut writer = memory.region.writer(write)?;
        let mut mixed = entry(b, 1001);
        mixed.owners[1] = Foreign::new(a);
        unsafe { assert!(map(&writer.reader())?.replace(&mut writer, 1, mixed)?) };
        writer.finish()
    })?;
    assert_eq!(counts(&store, module, &[a, b])?, [190, 5]);
    module.update(&mut store, |write, memory| {
        let mut writer = memory.region.writer(write)?;
        unsafe { map(&writer.reader())?.put(&mut writer, 1, entry(b, 1002))? };
        writer.finish()
    })?;
    assert_eq!(counts(&store, module, &[a, b])?, [189, 6]);

    let mut detached_snapshots = Vec::new();
    for key in 2..65 {
        let removed = module.update(&mut store, |write, memory| {
            let mut writer = memory.region.writer(write)?;
            let removed = unsafe { map(&writer.reader())?.remove(&mut writer, &key)? }.unwrap();
            writer.finish()?;
            Ok(removed)
        })?;
        assert_eq!(removed.tag, key);
        assert_eq!(removed.label, format!("value-{key}"));
        detached_snapshots.push(removed);
        assert_eq!(counts(&store, module, &[a, b])?, [189, 6]);
    }
    // Unlinked physical nodes intentionally retain their pins until sweep.
    // Keeping detached Rust snapshots cannot extend those saved occurrences.
    drain(&mut store, module, &[a, b])?;
    assert_eq!(counts(&store, module, &[a, b])?, [0, 6]);
    module.read(&store, |read, memory| {
        assert!(denied(&a.get(read).unwrap_err()));
        assert_eq!(b.get(read)?.value, 22);
        assert!(denied(
            &detached_snapshots[0].owners[0].get().get(read).unwrap_err()
        ));
        memory.region.with_reader(read, |reader| unsafe {
            let map = map(reader)?;
            assert_eq!(map.len(reader)?, 2);
            for key in 2..65 {
                assert!(map.get(reader, &key)?.is_none());
            }
            Ok(())
        })
    })?;

    // Mutate between budget-one collector steps. New nodes add exactly three
    // occurrences; an interrupted step may release at most one old occurrence.
    for key in 100..132 {
        let before = counts(&store, module, &[b])?[0];
        module.update(&mut store, |write, memory| {
            let mut writer = memory.region.writer(write)?;
            unsafe {
                let map = map(&writer.reader())?;
                map.put(&mut writer, key, entry(b, key))?;
                assert_eq!(map.remove(&mut writer, &key)?.unwrap().tag, key);
            }
            writer.finish()
        })?;
        assert_eq!(counts(&store, module, &[b])?, [before + 3]);
        let progress =
            module.update(&mut store, |write, memory| memory.region.collect(write, 1))?;
        let after = counts(&store, module, &[b])?[0];
        assert!(after >= 6 && after <= before + 3);
        assert!(before + 3 - after <= progress.work_units as u64);
    }
    drain(&mut store, module, &[b])?;
    assert_eq!(counts(&store, module, &[a, b])?, [0, 6]);

    // A newly constructed, otherwise unattached child must be retained by the
    // complete node publication before scope finalization removes old pins.
    let c = module.update(&mut store, |write, memory| {
        let c = ModuleRef::new(write, |_| Ok(Counter { value: 33 }))?;
        let mut writer = memory.region.writer(write)?;
        unsafe { assert!(map(&writer.reader())?.replace(&mut writer, 0, entry(c, 2000))?) };
        writer.finish()?;
        Ok(c)
    })?;
    assert_eq!(counts(&store, module, &[a, b, c])?, [0, 3, 3]);
    module.read(&store, |read, memory| {
        assert_eq!(c.get(read)?.value, 33);
        memory.region.with_reader(read, |reader| unsafe {
            let map = map(reader)?;
            let value = map.get(reader, &0)?.unwrap();
            assert_eq!(value.tag, 2000);
            assert_eq!(value.label, "value-2000");
            for owner in value.owners {
                assert_eq!(owner.get().resource(), c.resource());
            }
            for key in 100..132 {
                assert!(map.get(reader, &key)?.is_none());
            }
            Ok(())
        })
    })?;
    module.update(&mut store, |write, memory| {
        let mut writer = memory.region.writer(write)?;
        unsafe {
            let map = map(&writer.reader())?;
            assert!(map.remove(&mut writer, &0)?.is_some());
            assert!(map.remove(&mut writer, &1)?.is_some());
        }
        writer.finish()
    })?;
    assert_eq!(counts(&store, module, &[a, b, c])?, [0, 3, 3]);
    drain(&mut store, module, &[a, b, c])?;
    assert_eq!(counts(&store, module, &[a, b, c])?, [0, 0, 0]);
    module.read(&store, |read, memory| {
        for child in [a, b, c] {
            assert!(denied(&child.get(read).unwrap_err()));
        }
        memory.region.with_reader(read, |reader| unsafe {
            assert!(map(reader)?.is_empty(reader)?);
            Ok(())
        })
    })?;
    loop {
        if !store.reclaim(module.owner(), 256)?.pending {
            break;
        }
    }
    assert_eq!(store.stats()?.live_resources, initial_resources - 2);
    assert_eq!(store.stats()?.retired_resources, 0);
    Ok(())
}
