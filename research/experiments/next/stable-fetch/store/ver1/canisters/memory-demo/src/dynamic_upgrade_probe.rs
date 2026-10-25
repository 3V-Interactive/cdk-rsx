//! Actual IC qualification of data-dependent nested module upgrades.
//! This frozen fixture is shared by both binaries; runtime statics differ.
use super::{Backing, checked, reply, store};
use cdk_rsx_store::collections::{blob::Blob, cell::Cell, map::Map};
use cdk_rsx_store::module::{
    MigrationPhase, Module, ModuleRef, UpgradeContext, UpgradePlan, WorkBudget,
};
use cdk_rsx_store::{
    Codec, Error, MemoryContract, Persistent, ResourceId, Result, Storage, Store, StoreRead,
    StoreWrite,
};

const NAME: &str = "dynamic-upgrade";
const CHILDREN: u64 = 32;
mod child_v1 {
    use super::*;
    #[derive(Persistent)]
    pub(super) struct Memory {
        pub counter: Cell<u32>,
        pub values: Map<u64, u32>,
        pub obsolete: Blob,
    }
    impl cdk_rsx_store::MemoryContract for Memory {
        const VERSION: u32 = 1;
    }
}
mod child_v2 {
    use super::*;
    #[derive(Persistent)]
    pub(super) struct Memory {
        pub counter: Cell<u64>,
        pub values: Map<u64, u64>,
        pub added: Cell<u64>,
        pub journal: Map<u64, u64>,
    }
    impl cdk_rsx_store::MemoryContract for Memory {
        const VERSION: u32 = 2;
    }
}
mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub(super) struct Memory {
        pub children: Map<u64, ModuleRef<child_v1::Memory>>,
    }
}
mod v2 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub(super) struct Memory {
        pub children: Map<u64, ModuleRef<child_v2::Memory>>,
        pub added: Cell<u64>,
    }
}
fn convert_child(cx: &mut UpgradeContext<'_>, old: &child_v1::Memory) -> Result<child_v2::Memory> {
    Ok(child_v2::Memory {
        counter: cx.convert_cell(old.counter, |_, value| Ok(u64::from(*value) + 1000))?,
        values: cx.rebuild_map(old.values, |value| Ok(u64::from(value) + 2000))?,
        added: cx.create(|write| Cell::new(write, 7))?,
        journal: cx.create(|write| Map::<u64, u64>::new(write))?,
    })
}
fn convert(cx: &mut UpgradeContext<'_>, old: &v1::Memory) -> Result<v2::Memory> {
    Ok(v2::Memory {
        children: cx.rebuild_map_with(old.children, |cx, child| {
            cx.upgrade_module(child, convert_child)
        })?,
        added: cx.create_in(Storage::Stable, |write| Cell::new(write, 71))?,
    })
}
const PLAN: UpgradePlan<v1::Memory, v2::Memory> = cdk_rsx_store::upgrade_plan!(
    v1::Memory => v2::Memory,
    convert,
    sources = ["src/dynamic_upgrade_probe.rs"],
);
fn placement(id: u64) -> Storage {
    if id.is_multiple_of(2) {
        Storage::Retained
    } else {
        Storage::Stable
    }
}
fn reply_words(values: &[u64]) {
    let mut out = Vec::with_capacity(values.len() * 8);
    for value in values {
        out.extend_from_slice(&value.to_le_bytes());
    }
    reply(&out);
}
fn phase(phase: MigrationPhase) -> u64 {
    match phase {
        MigrationPhase::Copying => 1,
        MigrationPhase::Validating => 2,
        MigrationPhase::Ready => 3,
        MigrationPhase::Cleanup => 4,
        MigrationPhase::Aborting => 5,
        MigrationPhase::Complete => 6,
    }
}
fn snapshot(k: &Store<Backing>) -> Result<Vec<u8>> {
    let mut handles = Vec::new();
    let version;
    let mut checksum = 0;
    if let Ok(root) = Module::<v2::Memory>::open_named(k, NAME) {
        version = 2;
        root.read(k, |read, root| {
            assert_eq!(root.children.len(read)?, CHILDREN + 1);
            assert_eq!(root.added.get(read)?, 71);
            assert_eq!(read.storage(root.added.resource())?, Storage::Stable);
            for id in 0..CHILDREN {
                let child = root.children.get(read, &id)?.ok_or(Error::NotFound)?;
                assert_eq!(child.storage(read)?, placement(id));
                child.resource().encode(&mut handles)?;
                child.read(read, |read, child| {
                    assert_eq!(child.counter.get(read)?, id + 1000);
                    assert_eq!(child.added.get(read)?, 7);
                    assert_eq!(child.journal.len(read)?, 0);
                    for resource in [
                        child.counter.resource(),
                        child.values.id(),
                        child.added.resource(),
                        child.journal.id(),
                    ] {
                        assert_eq!(read.storage(resource)?, placement(id));
                    }
                    assert_eq!(child.values.len(read)?, 4);
                    for key in 0..4 {
                        let value = child.values.get(read, &key)?.ok_or(Error::NotFound)?;
                        assert_eq!(value, id * 10 + key + 2000);
                        checksum += value;
                    }
                    Ok(())
                })?;
            }
            assert_eq!(
                root.children.get(read, &0)?,
                root.children.get(read, &CHILDREN)?
            );
            Ok(())
        })?;
    } else {
        version = 1;
        Module::<v1::Memory>::open_named(k, NAME)?.read(k, |read, root| {
            assert_eq!(root.children.len(read)?, CHILDREN + 1);
            for id in 0..CHILDREN {
                let child = root.children.get(read, &id)?.ok_or(Error::NotFound)?;
                assert_eq!(child.storage(read)?, placement(id));
                child.resource().encode(&mut handles)?;
                child.read(read, |read, child| {
                    for resource in [
                        child.counter.resource(),
                        child.values.id(),
                        child.obsolete.resource_id(),
                    ] {
                        resource.encode(&mut handles)?;
                    }
                    assert_eq!(u64::from(child.counter.get(read)?), id);
                    assert_eq!(child.obsolete.len(read)?, 16);
                    for key in 0..4 {
                        let value =
                            u64::from(child.values.get(read, &key)?.ok_or(Error::NotFound)?);
                        assert_eq!(value, id * 10 + key);
                        checksum += value;
                    }
                    Ok(())
                })?;
            }
            assert_eq!(
                root.children.get(read, &0)?,
                root.children.get(read, &CHILDREN)?
            );
            Ok(())
        })?;
    }
    let stats = k.stats()?;
    let mut out = Vec::new();
    for value in [
        version,
        CHILDREN,
        checksum,
        stats.live_resources,
        stats.retired_resources,
    ] {
        out.extend_from_slice(&value.to_le_bytes());
    }
    out.extend_from_slice(&handles);
    Ok(out)
}

#[unsafe(export_name = "canister_update dynamic_upgrade_init")]
pub extern "C" fn init() {
    let mut k = store();
    let root = checked(Module::create_named(&mut k, NAME, |write| {
        Ok(v1::Memory {
            children: Map::new(write)?,
        })
    }));
    for id in 0..CHILDREN {
        checked(root.update(&mut k, |write, root| {
            let children = root.children;
            let child = ModuleRef::new_in(write, placement(id), |write| {
                let values = Map::new(write)?;
                for key in 0..4 {
                    values.put(write, key, (id * 10 + key) as u32)?;
                }
                Ok(child_v1::Memory {
                    counter: Cell::new(write, id as u32)?,
                    values,
                    obsolete: Blob::new(write, b"obsolete payload")?,
                })
            })?;
            children.put(write, id, child)?;
            if id == 0 {
                children.put(write, CHILDREN, child)?;
            }
            Ok(())
        }));
    }
    reply(&checked(snapshot(&k)));
}
#[unsafe(export_name = "canister_query dynamic_upgrade_snapshot")]
pub extern "C" fn inspect() {
    reply(&checked(snapshot(&store())));
}
#[unsafe(export_name = "canister_update dynamic_upgrade_begin")]
pub extern "C" fn begin() {
    let mut k = store();
    let source = checked(Module::<v1::Memory>::open_named(&k, NAME));
    let job = checked(PLAN.begin(&source, &mut k));
    let progress = checked(job.progress(&k));
    reply_words(&[phase(progress.phase), progress.items]);
}
#[unsafe(export_name = "canister_query dynamic_upgrade_progress")]
pub extern "C" fn progress() {
    let k = store();
    let progress = checked(checked(PLAN.open_named(&k, NAME)).progress(&k));
    let mut out = Vec::new();
    for value in [
        phase(progress.phase),
        progress.items,
        progress.bytes,
        progress.pending_cleanup,
    ] {
        out.extend_from_slice(&value.to_le_bytes());
    }
    out.extend_from_slice(&progress.cursor);
    reply(&out);
}
#[unsafe(export_name = "canister_update dynamic_upgrade_step")]
pub extern "C" fn step() {
    let mut k = store();
    let job = checked(PLAN.open_named(&k, NAME));
    let progress = checked(job.step(&mut k, WorkBudget::new(16, 64 * 1024)));
    reply_words(&[phase(progress.phase), progress.items]);
}
#[unsafe(export_name = "canister_update dynamic_upgrade_reclaim")]
pub extern "C" fn reclaim() {
    let mut k = store();
    let root = checked(Module::<v2::Memory>::open_named(&k, NAME));
    checked(k.write(root.owner(), |write| write.reclaim_step(32)));
    reply_words(&[checked(k.stats()).retired_resources]);
}
#[unsafe(export_name = "canister_query dynamic_upgrade_old_resource")]
pub extern "C" fn old_resource() {
    let mut bytes = [0; ResourceId::ENCODED_SIZE];
    assert_eq!(unsafe { super::msg_arg_data_size() }, bytes.len() as i64);
    unsafe { super::msg_arg_data_copy(bytes.as_mut_ptr() as i64, 0, bytes.len() as i64) };
    let old = checked(ResourceId::decode(&bytes));
    let k = store();
    let root = checked(Module::<v2::Memory>::open_named(&k, NAME));
    assert!(matches!(
        k.read(root.owner(), |read| read.meta(old)),
        Err(Error::Retired | Error::StaleHandle)
    ));
    reply(&[1]);
}

#[unsafe(export_name = "canister_update dynamic_upgrade_frozen_write")]
pub extern "C" fn frozen_write() {
    let mut k = store();
    let source = checked(Module::<v1::Memory>::open_named(&k, NAME));
    let _ignored = source.update(&mut k, |_, _| Ok(()));
    reply(b"unexpected success");
}
