//! IC-only qualification fixture. Both binaries compile this same frozen source
//! manifest, while V2 changes the ordinary runtime statics in the parent module.
//! Fixture creation is explicit, so the existing benchmark roots stay unchanged.
use super::{Backing, checked, fail, reply, store};
use cdk_rsx_store::collections::{blob::Blob, cell::Cell, map::Map};
use cdk_rsx_store::module::{
    MigrationPhase, MigrationProgress, Module, UpgradeContext, UpgradePlan, WorkBudget,
};
use cdk_rsx_store::{
    Codec, Error, MemoryContract, Persistent, ResourceId, Result, Store, StoreRead, StoreWrite,
};

// Inline frozen versions keep this deliberately small qualification contract and
// all converter dependencies in the one file pinned by upgrade_plan! below.
mod v1 {
    use super::*;
    #[derive(Persistent)]
    pub(super) struct Item {
        pub number: u32,
        pub control: Cell<u64>,
        pub payload: Blob,
    }
    #[derive(Persistent)]
    pub(super) struct Child {
        pub items: Map<u64, Item>,
    }
    #[derive(Persistent, MemoryContract)]
    pub(super) struct Memory {
        pub child: Child,
        pub settings: Cell<u64>,
        pub description: Blob,
    }
}
mod v2 {
    use super::*;
    #[derive(Persistent)]
    pub(super) struct Item {
        pub number: u64,
        pub control: Cell<u64>,
        pub payload: Blob,
        pub enabled: bool,
    }
    #[derive(Persistent)]
    pub(super) struct Child {
        pub items: Map<u64, Item>,
    }
    #[derive(Persistent, MemoryContract)]
    pub(super) struct Memory {
        pub child: Child,
        pub settings: Cell<u64>,
        pub description: Blob,
        pub upgraded: bool,
    }
}

fn convert_item(old: v1::Item) -> Result<v2::Item> {
    Ok(v2::Item {
        number: u64::from(old.number) + 1000,
        control: old.control,
        payload: old.payload,
        enabled: true,
    })
}
fn convert_child(cx: &mut UpgradeContext<'_>, old: &v1::Child) -> Result<v2::Child> {
    Ok(v2::Child {
        items: cx.rebuild_map(old.items, convert_item)?,
    })
}
fn convert(cx: &mut UpgradeContext<'_>, old: &v1::Memory) -> Result<v2::Memory> {
    Ok(v2::Memory {
        child: convert_child(cx, &old.child)?,
        settings: old.settings,
        description: old.description,
        upgraded: true,
    })
}
fn convert_failing(cx: &mut UpgradeContext<'_>, old: &v1::Memory) -> Result<v2::Memory> {
    Ok(v2::Memory {
        child: v2::Child {
            items: cx.rebuild_map(old.child.items, |item| {
                if item.number == 9 {
                    Err(Error::InvalidInput("qualification converter failure"))
                } else {
                    convert_item(item)
                }
            })?,
        },
        settings: old.settings,
        description: old.description,
        upgraded: true,
    })
}
const PLAN: UpgradePlan<v1::Memory, v2::Memory> = cdk_rsx_store::upgrade_plan!(
    v1::Memory => v2::Memory,
    convert,
    sources = ["src/upgrade_probe.rs"],
    revision = "ic-retained-probe-v1",
);
const FAILING_PLAN: UpgradePlan<v1::Memory, v2::Memory> = cdk_rsx_store::upgrade_plan!(
    v1::Memory => v2::Memory,
    convert_failing,
    sources = ["src/upgrade_probe.rs"],
    revision = "ic-retained-probe-failure-v1",
);

fn argument() -> Vec<u8> {
    let len = unsafe { super::msg_arg_data_size() };
    if !(0..=64).contains(&len) {
        fail("qualification argument exceeds bound");
    }
    let mut bytes = vec![0; len as usize];
    unsafe { super::msg_arg_data_copy(bytes.as_mut_ptr() as i64, 0, len) };
    bytes
}
fn instance(bytes: &[u8]) -> &str {
    core::str::from_utf8(bytes).unwrap_or_else(|_| fail("invalid qualification instance"))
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
fn progress_bytes(progress: &MigrationProgress) -> Vec<u8> {
    let mut out = Vec::new();
    for value in [
        phase(progress.phase),
        progress.items,
        progress.bytes,
        progress.pending_cleanup,
        progress.cursor.len() as u64,
    ] {
        out.extend_from_slice(&value.to_le_bytes());
    }
    out.extend_from_slice(&progress.cursor);
    out
}
fn blob_matches(read: &impl StoreRead, blob: Blob, expected: &[u8]) -> Result<()> {
    assert_eq!(blob.len(read)?, expected.len() as u64);
    let mut bytes = vec![0; expected.len()];
    assert_eq!(blob.read_range(read, 0, &mut bytes)?, bytes.len());
    assert_eq!(bytes, expected);
    Ok(())
}
fn child_identity(
    read: &impl StoreRead,
    out: &mut Vec<u8>,
    index: u64,
    control: Cell<u64>,
    payload: Blob,
) -> Result<()> {
    assert_eq!(control.get(read)?, 10 + index);
    blob_matches(read, payload, format!("payload-{index}").as_bytes())?;
    control.resource().encode(out)?;
    payload.resource_id().encode(out)
}
fn snapshot(k: &Store<Backing>, name: &str) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let stats = k.stats()?;
    let target = Module::<v2::Memory>::open_named(k, name);
    let version = if target.is_ok() { 2u64 } else { 1u64 };
    for value in [
        version,
        7,
        71,
        stats.live_resources,
        stats.retired_resources,
    ] {
        out.extend_from_slice(&value.to_le_bytes());
    }
    if let Ok(target) = target {
        target.read(k, |read, root| {
            assert!(root.upgraded);
            assert_eq!(root.child.items.len(read)?, 7);
            assert_eq!(root.settings.get(read)?, 71);
            blob_matches(read, root.description, b"unchanged root payload")?;
            root.child.items.id().encode(&mut out)?;
            root.settings.resource().encode(&mut out)?;
            root.description.resource_id().encode(&mut out)?;
            for index in 0..7 {
                let item = root.child.items.get(read, &index)?.ok_or(Error::NotFound)?;
                assert_eq!(item.number, index * 3 + 1000);
                assert!(item.enabled);
                child_identity(read, &mut out, index, item.control, item.payload)?;
            }
            Ok(())
        })?;
    } else {
        Module::<v1::Memory>::open_named(k, name)?.read(k, |read, root| {
            assert_eq!(root.child.items.len(read)?, 7);
            assert_eq!(root.settings.get(read)?, 71);
            blob_matches(read, root.description, b"unchanged root payload")?;
            root.child.items.id().encode(&mut out)?;
            root.settings.resource().encode(&mut out)?;
            root.description.resource_id().encode(&mut out)?;
            for index in 0..7 {
                let item = root.child.items.get(read, &index)?.ok_or(Error::NotFound)?;
                assert_eq!(u64::from(item.number), index * 3);
                child_identity(read, &mut out, index, item.control, item.payload)?;
            }
            Ok(())
        })?;
    }
    Ok(out)
}

#[unsafe(export_name = "canister_update upgrade_probe_init")]
pub extern "C" fn init() {
    let arg = argument();
    let name = instance(&arg);
    let mut k = store();
    checked(Module::create_named(&mut k, name, |write| {
        let items = Map::new(write)?;
        for index in 0..7 {
            let control = Cell::new(write, 10 + index)?;
            let payload = Blob::new(write, format!("payload-{index}").as_bytes())?;
            items.put(
                write,
                index,
                v1::Item {
                    number: index as u32 * 3,
                    control,
                    payload,
                },
            )?;
        }
        Ok(v1::Memory {
            child: v1::Child { items },
            settings: Cell::new(write, 71)?,
            description: Blob::new(write, b"unchanged root payload")?,
        })
    }));
    reply(&checked(snapshot(&k, name)));
}

#[unsafe(export_name = "canister_query upgrade_probe_snapshot")]
pub extern "C" fn inspect() {
    let arg = argument();
    reply(&checked(snapshot(&store(), instance(&arg))));
}

#[unsafe(export_name = "canister_update upgrade_probe_begin")]
pub extern "C" fn begin() {
    let arg = argument();
    let name = instance(&arg);
    let mut k = store();
    let source = checked(Module::<v1::Memory>::open_named(&k, name));
    let job = checked(PLAN.begin(&source, &mut k));
    reply(&progress_bytes(&checked(job.progress(&k))));
}

#[unsafe(export_name = "canister_query upgrade_probe_progress")]
pub extern "C" fn progress() {
    let arg = argument();
    let k = store();
    let job = checked(PLAN.open_named(&k, instance(&arg)));
    reply(&progress_bytes(&checked(job.progress(&k))));
}

#[unsafe(export_name = "canister_update upgrade_probe_step")]
pub extern "C" fn step() {
    let arg = argument();
    let mut k = store();
    let job = checked(PLAN.open_named(&k, instance(&arg)));
    let progress = checked(job.step(&mut k, WorkBudget::new(2, 4096)));
    reply(&progress_bytes(&progress));
}

#[unsafe(export_name = "canister_update upgrade_probe_reclaim")]
pub extern "C" fn reclaim() {
    let arg = argument();
    let mut k = store();
    let target = checked(Module::<v2::Memory>::open_named(&k, instance(&arg)));
    // Ordinary bounded allocator housekeeping finishes any terminal job object
    // queued by the driver's final turn; no application migration ledger exists.
    checked(k.write(target.owner(), |write| write.reclaim_step(2)));
    reply(&checked(k.stats()).retired_resources.to_le_bytes());
}

#[unsafe(export_name = "canister_query upgrade_probe_old_map")]
pub extern "C" fn old_map() {
    let arg = argument();
    if arg.len() < ResourceId::ENCODED_SIZE {
        fail("qualification needs the old map handle");
    }
    let old = checked(ResourceId::decode(&arg[..ResourceId::ENCODED_SIZE]));
    let name = instance(&arg[ResourceId::ENCODED_SIZE..]);
    let k = store();
    let target = checked(Module::<v2::Memory>::open_named(&k, name));
    assert!(matches!(
        Module::<v1::Memory>::open_named(&k, name),
        Err(Error::SchemaMismatch)
    ));
    assert!(matches!(PLAN.open_named(&k, name), Err(Error::NotFound)));
    assert!(matches!(
        k.read(target.owner(), |read| read.meta(old)),
        Err(Error::Retired | Error::StaleHandle)
    ));
    reply(&[1]);
}

#[unsafe(export_name = "canister_update upgrade_probe_atomic")]
pub extern "C" fn atomic() {
    let arg = argument();
    let name = instance(&arg);
    let mut k = store();
    let source = checked(Module::<v1::Memory>::open_named(&k, name));
    let before = checked(snapshot(&k, name));
    assert!(!checked(source.migration_pending(&k)));
    checked(source.update(&mut k, |write, root| root.settings.set(write, 71)));
    let (target, cleanup) = checked(PLAN.apply(&source, &mut k, WorkBudget::new(16, 65536)));
    assert_eq!(checked(cleanup.progress(&k)).phase, MigrationPhase::Cleanup);
    assert!(matches!(
        source.read(&k, |_, _| Ok(())),
        Err(Error::StaleHandle)
    ));
    checked(target.update(&mut k, |write, root| root.settings.set(write, 71)));
    let after = checked(snapshot(&k, name));
    assert_eq!(&before[72..], &after[72..]);
    let mut out = Vec::new();
    for value in [
        phase(checked(cleanup.progress(&k)).phase),
        checked(cleanup.progress(&k)).items,
    ] {
        out.extend_from_slice(&value.to_le_bytes());
    }
    reply(&out);
}

#[unsafe(export_name = "canister_update upgrade_probe_frozen_write")]
pub extern "C" fn frozen_write() {
    let arg = argument();
    let mut k = store();
    let source = checked(Module::<v1::Memory>::open_named(&k, instance(&arg)));
    let _ignored = source.update(&mut k, |_, _| Ok(()));
    reply(b"unexpected success");
}
#[unsafe(export_name = "canister_update upgrade_probe_atomic_budget_failure")]
pub extern "C" fn atomic_budget_failure() {
    let arg = argument();
    let mut k = store();
    let source = checked(Module::<v1::Memory>::open_named(&k, instance(&arg)));
    let _ignored = PLAN.apply(&source, &mut k, WorkBudget::new(2, 4096));
    reply(b"unexpected success");
}
#[unsafe(export_name = "canister_update upgrade_probe_atomic_converter_failure")]
pub extern "C" fn atomic_converter_failure() {
    let arg = argument();
    let mut k = store();
    let source = checked(Module::<v1::Memory>::open_named(&k, instance(&arg)));
    let _ignored = FAILING_PLAN.apply(&source, &mut k, WorkBudget::new(16, 65536));
    reply(b"unexpected success");
}
