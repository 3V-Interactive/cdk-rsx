//! IC-only proof of one graph and one write scope spanning both physical stores.
//! This is qualification machinery, deliberately separate from application APIs.
use super::{Backing, checked, fail, reply, store};
use cdk_rsx_store::collections::{blob::Blob, cell::Cell, map::Map};
use cdk_rsx_store::module::{
    MigrationPhase, Module, ModuleRef, UpgradeContext, UpgradePlan, WorkBudget,
};
use cdk_rsx_store::{
    Codec, Error, Memory, MemoryContract, Persistent, Result, Storage, Store, StoreRead, StoreWrite,
};

mod child {
    use super::*;
    #[derive(Persistent)]
    pub(super) struct Memory {
        // This map's nodes live in stable memory; its value points back into
        // retained memory. No address translation is exposed to application code.
        pub links: Map<u64, Cell<u64>>,
        pub cold: Cell<u64>,
        pub payload: Blob,
    }
    impl cdk_rsx_store::MemoryContract for Memory {
        const VERSION: u32 = 1;
    }
}
mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub(super) struct Memory {
        pub fast: Cell<u64>,
        pub child: ModuleRef<child::Memory>,
    }
}
mod v2 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub(super) struct Memory {
        pub fast: Cell<u64>,
        pub child: ModuleRef<child::Memory>,
        pub upgraded: bool,
    }
}
const NAME: &str = "mixed-graph";
const PLAN: UpgradePlan<v1::Memory, v2::Memory> = cdk_rsx_store::upgrade_plan!(
    v1::Memory => v2::Memory,
    convert,
    sources = ["src/hybrid_probe.rs"],
);
fn convert(_: &mut UpgradeContext<'_>, old: &v1::Memory) -> Result<v2::Memory> {
    Ok(v2::Memory {
        fast: old.fast,
        child: old.child,
        upgraded: true,
    })
}

fn inspect_graph(
    read: &impl StoreRead,
    fast: Cell<u64>,
    child: ModuleRef<child::Memory>,
) -> Result<([u64; 3], Vec<u8>)> {
    assert_eq!(read.storage(fast.resource())?, Storage::Retained);
    assert_eq!(child.storage(read)?, Storage::Stable);
    let fast_value = fast.get(read)?;
    child.read(read, |read, data| {
        assert_eq!(read.storage(data.links.id())?, Storage::Stable);
        assert_eq!(read.storage(data.cold.resource())?, Storage::Stable);
        assert_eq!(read.storage(data.payload.resource_id())?, Storage::Stable);
        let linked = data.links.get(read, &7)?.ok_or(Error::NotFound)?;
        assert_eq!(linked.resource(), fast.resource());
        assert_eq!(read.storage(linked.resource())?, Storage::Retained);
        let mut bytes = [0; b"stable child graph data!".len()];
        assert_eq!(data.payload.read_range(read, 0, &mut bytes)?, bytes.len());
        assert_eq!(&bytes, b"stable child graph data!");
        let mut handles = Vec::new();
        for id in [
            fast.resource(),
            child.resource(),
            data.links.id(),
            data.cold.resource(),
            data.payload.resource_id(),
        ] {
            id.encode(&mut handles)?;
        }
        Ok((
            [fast_value, data.cold.get(read)?, linked.get(read)?],
            handles,
        ))
    })
}
fn snapshot(k: &Store<Backing>) -> Result<Vec<u8>> {
    let (version, values, handles) = if let Ok(root) = Module::<v2::Memory>::open_named(k, NAME) {
        let (values, handles) = root.read(k, |read, root| {
            assert!(root.upgraded);
            inspect_graph(read, root.fast, root.child)
        })?;
        (2, values, handles)
    } else {
        let root = Module::<v1::Memory>::open_named(k, NAME)?;
        let (values, handles) =
            root.read(k, |read, root| inspect_graph(read, root.fast, root.child))?;
        (1, values, handles)
    };
    let stats = k.stats()?;
    let mut out = Vec::new();
    for value in [
        version,
        values[0],
        values[1],
        values[2],
        k.memory().stable().len(),
        k.memory().retained().len(),
        stats.live_resources,
        stats.retired_resources,
    ] {
        out.extend_from_slice(&value.to_le_bytes());
    }
    out.extend_from_slice(&handles);
    Ok(out)
}

#[unsafe(export_name = "canister_update hybrid_init")]
pub extern "C" fn init() {
    let mut k = store();
    let before_stable = k.memory().stable().len();
    checked(Module::create_named(&mut k, NAME, |write| {
        let fast = Cell::new(write, 101)?;
        let child = ModuleRef::new_in(write, Storage::Stable, |write| {
            let links = Map::new(write)?;
            links.put(write, 7, fast)?;
            Ok(child::Memory {
                links,
                cold: Cell::new(write, 202)?,
                payload: Blob::new(write, b"stable child graph data!")?,
            })
        })?;
        Ok(v1::Memory { fast, child })
    }));
    assert!(k.memory().stable().len() > before_stable);
    reply(&checked(snapshot(&k)));
}
#[unsafe(export_name = "canister_query hybrid_snapshot")]
pub extern "C" fn inspect() {
    reply(&checked(snapshot(&store())));
}

fn write_both(
    write: &mut impl StoreWrite,
    fast: Cell<u64>,
    child: ModuleRef<child::Memory>,
    value: u64,
) -> Result<()> {
    // A distinct first value makes a successful write through the stable map
    // observable; simply reading the cross-store handle is not enough.
    fast.set(write, value + 1)?;
    child.update(write, |write, child| {
        // These writes route through stable storage to a retained value, then
        // update a stable value within the same store command.
        let linked = child.links.get(write, &7)?.ok_or(Error::NotFound)?;
        linked.set(write, value)?;
        child.cold.set(write, value + 100)
    })
}
// Each first scope completes successfully. A storage failure in the third must
// still roll back the whole IC execution, even when its Result is ignored.
fn fail_after_two_writes(storage: Storage, closure_error: bool) {
    let mut k = store();
    let root = checked(Module::<v1::Memory>::open_named(&k, NAME));
    let (fast, cold) = checked(root.read(&k, |read, root| {
        root.child
            .read(read, |_, child| Ok((root.fast, child.cold)))
    }));
    checked(k.write(root.owner(), |write| fast.set(write, 1001)));
    checked(k.write(root.owner(), |write| cold.set(write, 2002)));
    checked(k.read(root.owner(), |read| {
        assert_eq!(fast.get(read)?, 1001);
        assert_eq!(cold.get(read)?, 2002);
        Ok(())
    }));
    let ignored: Result<()> = k.write(root.owner(), |write| {
        fast.set(write, 3003)?;
        cold.set(write, 4004)?;
        if closure_error {
            return Err(Error::InvalidInput("third write scope failure"));
        }
        let resource = match storage {
            Storage::Retained => fast.resource(),
            Storage::Stable => cold.resource(),
        };
        let block = write.meta(resource)?.root.ok_or(Error::NotFound)?;
        let end = write.block_len(resource, block)?;
        let _ignored = write.write_block(resource, block, end, &[0xee]);
        Ok(())
    });
    let _ = ignored;
    reply(b"unexpected success");
}
#[unsafe(export_name = "canister_update hybrid_ignored_retained_error")]
pub extern "C" fn ignored_retained_error() {
    fail_after_two_writes(Storage::Retained, false)
}
#[unsafe(export_name = "canister_update hybrid_ignored_stable_error")]
pub extern "C" fn ignored_stable_error() {
    fail_after_two_writes(Storage::Stable, false)
}
#[unsafe(export_name = "canister_update hybrid_ignored_scope_error")]
pub extern "C" fn ignored_scope_error() {
    fail_after_two_writes(Storage::Retained, true)
}
#[unsafe(export_name = "canister_update hybrid_trap")]
pub extern "C" fn trap_both() {
    let mut k = store();
    let root = checked(Module::<v1::Memory>::open_named(&k, NAME));
    checked(root.update(&mut k, |write, root| {
        write_both(write, root.fast, root.child, 999)
    }));
    fail("intentional mixed-store IC trap");
}
#[unsafe(export_name = "canister_update hybrid_write")]
pub extern "C" fn write() {
    let mut k = store();
    if let Ok(root) = Module::<v2::Memory>::open_named(&k, NAME) {
        checked(root.update(&mut k, |write, root| {
            write_both(write, root.fast, root.child, 303)
        }));
    } else {
        let root = checked(Module::<v1::Memory>::open_named(&k, NAME));
        checked(root.update(&mut k, |write, root| {
            write_both(write, root.fast, root.child, 303)
        }));
    }
    reply(&checked(snapshot(&k)));
}
#[unsafe(export_name = "canister_update hybrid_convert")]
pub extern "C" fn upgrade() {
    let mut k = store();
    let before = checked(snapshot(&k));
    let source = checked(Module::<v1::Memory>::open_named(&k, NAME));
    let (root, cleanup) = checked(PLAN.apply(&source, &mut k, WorkBudget::new(8, 8192)));
    for _ in 0..128 {
        if checked(cleanup.step(&mut k, WorkBudget::new(8, 8192))).phase == MigrationPhase::Complete
        {
            break;
        }
    }
    for _ in 0..128 {
        if checked(k.stats()).retired_resources == 0 {
            break;
        }
        checked(k.write(root.owner(), |write| write.reclaim_step(8)));
    }
    assert_eq!(checked(k.stats()).retired_resources, 0);
    let after = checked(snapshot(&k));
    assert_eq!(&before[8..32], &after[8..32]);
    assert_eq!(&before[64..], &after[64..]);
    assert_eq!(
        checked(k.stats()).live_resources,
        u64::from_le_bytes(before[48..56].try_into().unwrap())
    );
    reply(&after);
}
#[unsafe(export_name = "canister_update hybrid_reclaim")]
pub extern "C" fn reclaim() {
    let mut k = store();
    let root = checked(Module::<v2::Memory>::open_named(&k, NAME));
    let before = checked(k.stats());
    let (retained, stable) = checked(root.update(&mut k, |write, _| {
        let retained = Cell::new(write, 51u64)?;
        let stable = write.with_storage(Storage::Stable, |write| Cell::new(write, 52u64))?;
        assert_eq!(write.storage(retained.resource())?, Storage::Retained);
        assert_eq!(write.storage(stable.resource())?, Storage::Stable);
        retained.retire(write)?;
        stable.retire(write)?;
        Ok((retained, stable))
    }));
    assert_eq!(
        checked(k.stats()).retired_resources,
        before.retired_resources + 2
    );
    for _ in 0..128 {
        if checked(k.stats()).retired_resources == 0 {
            break;
        }
        checked(k.write(root.owner(), |write| write.reclaim_step(1)));
    }
    assert_eq!(checked(k.stats()).retired_resources, 0);
    let after = checked(k.stats());
    assert_eq!(after.live_resources, before.live_resources);
    assert_eq!(after.allocated_blocks, before.allocated_blocks);
    assert_eq!(after.allocated_bytes, before.allocated_bytes);
    assert_eq!(after.group_reserved_bytes, before.group_reserved_bytes);
    for cell in [retained, stable] {
        assert!(matches!(
            root.read(&k, |read, _| cell.get(read)),
            Err(Error::StaleHandle | Error::Retired)
        ));
    }
    reply(&checked(snapshot(&k)));
}
