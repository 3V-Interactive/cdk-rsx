//! Test-only actor-root installation, DTS and whole-install rollback fixture.
use super::*;
use cdk_rsx_store::collections::{blob::Blob, cell::Cell};
use cdk_rsx_store::module::ActorMemory;
#[cfg(feature = "v2")]
use cdk_rsx_store::module::UpgradeContext;
use cdk_rsx_store::{Memory, MemoryContract, Persistent, Result};

static mut BURN: bool = false;
static mut INSTALL_INSTRUCTIONS: u64 = 0;

pub fn mode() -> Vec<u8> {
    let len = unsafe { msg_arg_data_size() } as usize;
    if len > 32 {
        return Vec::new();
    }
    let mut bytes = vec![0; len];
    unsafe {
        msg_arg_data_copy(bytes.as_mut_ptr() as i64, 0, len as i64);
    }
    bytes
}

mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub struct Memory {
        pub entries: Map<u64, u32>,
        pub stable: Cell<u32>,
        pub obsolete: Blob,
        pub updates: u64,
    }
    cdk_rsx_store::actor_memory!(Memory);
    #[cfg(not(feature = "v2"))]
    pub fn new(tx: &mut impl StoreWrite) -> Result<Memory> {
        let entries = Map::new(tx)?;
        for n in 0..17 {
            entries.put(tx, n, n as u32)?;
        }
        Ok(Memory {
            entries,
            stable: tx.with_storage(Storage::Stable, |tx| Cell::new(tx, 77))?,
            obsolete: tx.with_storage(Storage::Stable, |tx| Blob::new(tx, b"discard on V2"))?,
            updates: 0,
        })
    }
}
#[cfg(feature = "v2")]
mod v2 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub struct Memory {
        pub entries: Map<u64, u64>,
        pub stable: Cell<u64>,
        pub updates: u64,
    }
    cdk_rsx_store::actor_memory!(Memory, from v1::Memory => upgrade);
    pub fn new(tx: &mut impl StoreWrite) -> Result<Memory> {
        let entries = Map::new(tx)?;
        for n in 0..17 {
            entries.put(tx, n, n + 1000)?;
        }
        Ok(Memory {
            entries,
            stable: tx.with_storage(Storage::Stable, |tx| Cell::new(tx, 177))?,
            updates: 0,
        })
    }
    fn convert(value: u32) -> Result<u64> {
        // Entry 8 follows the first committed eight-item internal copy batch.
        // This suspends inside the actual driver, after earlier mutations.
        if value == 8 && unsafe { BURN } {
            let start = unsafe { performance_counter(0) } as u64;
            while (unsafe { performance_counter(0) } as u64) - start < 4_100_000_000 {}
        }
        Ok(u64::from(value) + 1000)
    }
    fn upgrade(cx: &mut UpgradeContext<'_>, old: &v1::Memory) -> Result<Memory> {
        Ok(Memory {
            entries: cx.rebuild_map(old.entries, convert)?,
            stable: cx.convert_cell(old.stable, |_, value| Ok(u64::from(*value) + 100))?,
            updates: old.updates,
        })
    }
}
#[cfg(not(feature = "v2"))]
use v1 as current;
#[cfg(feature = "v2")]
use v2 as current;

pub fn initialize(k: &mut Store<Backing>) {
    checked(cdk_rsx_store::module::initialize_actor(k, |tx| {
        current::new(tx)
    }));
}
pub fn install(k: &mut Store<Backing>, mode: &[u8]) {
    unsafe {
        BURN = mode == b"actor-burn" || mode == b"actor-fail";
    }
    let start = unsafe { performance_counter(0) } as u64;
    checked(current::Memory::install(k));
    let elapsed = (unsafe { performance_counter(0) } as u64) - start;
    unsafe {
        INSTALL_INSTRUCTIONS = elapsed;
        BURN = false;
    }
    if mode == b"actor-fail" {
        fail(&format!(
            "intentional failure after actor conversion and cleanup: {elapsed}"
        ));
    }
}
fn number<T: Into<u64>>(value: T) -> u64 {
    value.into()
}

#[unsafe(export_name = "canister_query actor_state")]
pub extern "C" fn state() {
    let k = store();
    let root = checked(Module::<current::Memory>::open(&k));
    let (updates, len, sum, stable) = checked(root.read(&k, |read, root| {
        let mut sum = 0u64;
        for n in 0..17 {
            sum += number(root.entries.get(read, &n)?.unwrap());
        }
        Ok((
            root.updates,
            root.entries.len(read)?,
            sum,
            number(root.stable.get(read)?),
        ))
    }));
    let stats = checked(k.stats());
    let values = [
        if cfg!(feature = "v2") { 2 } else { 1 },
        updates,
        len,
        sum,
        stable,
        stats.retired_resources,
        u64::from(checked(root.migration_pending(&k))),
        stats.live_resources,
        k.memory().retained().len(),
        unsafe { INSTALL_INSTRUCTIONS },
    ];
    reply(
        &values
            .into_iter()
            .flat_map(u64::to_le_bytes)
            .collect::<Vec<_>>(),
    );
}
#[unsafe(export_name = "canister_update actor_touch")]
pub extern "C" fn touch() {
    let mut k = store();
    let root = checked(Module::<current::Memory>::open(&k));
    checked(root.update(&mut k, |_, root| {
        root.updates += 1;
        Ok(())
    }));
    reply(&(if cfg!(feature = "v2") { 2u64 } else { 1u64 }).to_le_bytes());
}
#[unsafe(export_name = "canister_query actor_bytes")]
pub extern "C" fn bytes() {
    if unsafe { msg_arg_data_size() } != 16 {
        fail("expected offset and length");
    }
    let mut arg = [0u8; 16];
    unsafe {
        msg_arg_data_copy(arg.as_mut_ptr() as i64, 0, 16);
    }
    let offset = u64::from_le_bytes(arg[..8].try_into().unwrap());
    let len = u64::from_le_bytes(arg[8..].try_into().unwrap());
    if len > 65536 {
        fail("snapshot chunk too large");
    }
    let k = store();
    let mut bytes = vec![0; len as usize];
    checked(k.memory().retained().read(offset, &mut bytes));
    reply(&bytes);
}
