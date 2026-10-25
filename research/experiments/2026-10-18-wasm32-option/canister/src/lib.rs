//! Trusted qualification fixture. Explicit hooks exercise the adapter and Store;
//! ordinary applications use the generated root lifecycle tested separately.
use cdk_rsx::{query, update};
use cdk_rsx_collections::{retained, stable};
use cdk_rsx_platform::{RetainedMemory, RuntimeAllocator, StableMemory};
use cdk_rsx_store::{
    HybridMemory, MemoryContract, Persistent, Store, memory::Memory, module::Module,
};
#[global_allocator]
static ALLOCATOR: RuntimeAllocator = RuntimeAllocator;
mod shifted;
use shifted::Shifted;
type Backing = HybridMemory<Shifted, StableMemory>;
const SHIFT: u64 = 3u64 << 30;
const SHIFT_MAGIC: &[u8; 8] = b"SHIFTED1";
const MAGIC: &[u8; 8] = b"HIGHWIN1";
mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub(super) struct Root {
        pub(super) map: retained::Map<u64, u64>,
        pub(super) hash: retained::HashMap<u64, u64>,
        pub(super) sequence: retained::Vec<u64>,
        pub(super) stable: stable::Map<u64, u64>,
    }
}
use v1::Root;
fn checked<T>(r: cdk_rsx_store::Result<T>) -> T {
    cdk_rsx::checked(r)
}
fn retained() -> RetainedMemory {
    checked(unsafe { RetainedMemory::reopen() })
}
fn stable_memory() -> StableMemory {
    unsafe { StableMemory::acquire() }
}
fn store() -> Store<Backing> {
    let memory = retained();
    let mut p = [0; 8];
    checked(memory.read(0, &mut p));
    let base = if &p == SHIFT_MAGIC { SHIFT } else { 0 };
    checked(Store::open(HybridMemory::new(
        Shifted { memory, base },
        stable_memory(),
    )))
}
fn root(s: &Store<Backing>) -> Module<Root> {
    checked(Module::open(s))
}
fn high() -> RetainedMemory {
    let r = retained();
    let mut magic = [0; 8];
    checked(r.read(0, &mut magic));
    assert_eq!(&magic, MAGIC);
    r
}
#[unsafe(export_name = "canister_init")]
pub extern "C" fn initialize() {
    let mode = cdk_rsx::api::msg_arg_data()[0];
    let mut r = checked(unsafe { RetainedMemory::initialize() });
    if mode == 1 {
        checked(r.grow_to(8));
        checked(r.write(0, MAGIC));
    } else {
        let base = if mode == 2 {
            checked(r.grow_to(SHIFT));
            checked(r.write(0, SHIFT_MAGIC));
            SHIFT
        } else {
            0
        };
        let mut s = checked(Store::format(HybridMemory::new(
            Shifted { memory: r, base },
            stable_memory(),
        )));
        checked(Module::create(&mut s, |tx| {
            Ok(Root {
                map: retained::Map::new(tx)?,
                hash: retained::HashMap::new(tx)?,
                sequence: retained::Vec::new(tx)?,
                stable: stable::Map::new(tx)?,
            })
        }));
    }
}
#[unsafe(export_name = "canister_post_upgrade")]
pub extern "C" fn reopen() {
    let r = retained();
    let mut prefix = [0; 8];
    checked(r.read(0, &mut prefix));
    if &prefix != MAGIC {
        let s = store();
        let _ = root(&s);
    }
}
#[query]
fn revision() -> u64 {
    if cfg!(feature = "business-two") { 2 } else { 1 }
}
#[update]
fn populate(start: u64, count: u64, trap: bool) {
    assert!(count <= 2048);
    let mut s = store();
    let m = root(&s);
    checked(m.update(&mut s, |w, r| {
        for key in start..start + count {
            r.map.put(w, key, key ^ 0xaaaa)?;
            r.hash.insert(w, key, key ^ 0xaaaa)?;
            r.sequence.push(w, key ^ 0xaaaa)?;
            r.stable.put(w, key, key ^ 0xaaaa)?;
        }
        Ok(())
    }));
    if trap {
        cdk_rsx::trap("intentional target rollback");
    }
}
#[query]
fn verify(count: u64) -> (u64, u64, u64, u64) {
    let s = store();
    let m = root(&s);
    checked(m.read(&s, |read, r| {
        for key in 0..count {
            assert_eq!(r.map.get(read, &key)?, Some(key ^ 0xaaaa));
            assert_eq!(r.hash.get(read, &key)?, Some(key ^ 0xaaaa));
            assert_eq!(r.sequence.get(read, key as usize)?, Some(key ^ 0xaaaa));
            assert_eq!(r.stable.get(read, &key)?, Some(key ^ 0xaaaa));
        }
        Ok((
            r.map.len(read)?,
            r.hash.len(read)? as u64,
            r.sequence.len(read)? as u64,
            r.stable.len(read)?,
        ))
    }))
}
#[update]
fn sparse_write(length: u64, offsets: Vec<u64>, value: u64, trap: bool) -> u64 {
    assert!(offsets.len() <= 16);
    let mut memory = high();
    checked(memory.grow_to(length));
    checked(memory.with_retained_region_mut(|mut region| {
        for offset in offsets {
            let o = usize::try_from(offset).unwrap();
            region
                .get_mut(o..o + 8)
                .unwrap()
                .copy_from_slice(&value.to_le_bytes());
        }
        Ok(())
    }));
    if trap {
        cdk_rsx::trap("intentional high-window rollback");
    }
    memory.len()
}
#[query]
fn sparse_read(offsets: Vec<u64>) -> (u64, Vec<u64>) {
    let memory = high();
    let values = checked(memory.with_retained_region(|region| {
        offsets
            .into_iter()
            .map(|offset| {
                let o = usize::try_from(offset).unwrap();
                let value = u64::from_le_bytes(region.get(o..o + 8).unwrap().try_into().unwrap());
                let mut standard = [0; 8];
                memory.read(offset, &mut standard)?;
                assert_eq!(value, u64::from_le_bytes(standard));
                Ok(value)
            })
            .collect()
    }));
    (memory.len(), values)
}
#[update]
fn stable_write(offset: u64, value: u64, trap: bool) {
    let mut memory = stable_memory();
    checked(memory.grow_to(offset + 8));
    checked(memory.write(offset, &value.to_le_bytes()));
    if trap {
        cdk_rsx::trap("intentional stable64 rollback");
    }
}
#[query]
fn stable_read(offset: u64) -> u64 {
    let memory = stable_memory();
    let mut out = [0; 8];
    checked(memory.read(offset, &mut out));
    u64::from_le_bytes(out)
}
