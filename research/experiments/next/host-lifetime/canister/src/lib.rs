//! Research-only: exact production Store, with an alternative host lifetime.
//! Raw endpoints isolate host/access cost. Production business code is unchanged.
use cdk_rsx_platform::{RetainedMemory, StableMemory};
use cdk_rsx_store::{Store, Storage, OwnerId, Persistent, MemoryContract, StoreWrite};
use cdk_rsx_store::collections::{cell::Cell, map::Map, blob::BlobBuilder};
use cdk_rsx_store::memory::HybridMemory;
use cdk_rsx_store::module::{initialize_actor, open_actor};
use std::cell::{Cell as LocalCell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering};
type Memory = HybridMemory<RetainedMemory, StableMemory>;
cdk_rsx::install_allocator!();

#[derive(Persistent)]
struct RootMemory {
    cached: bool,
    cells: [Cell<u64>; 2],
    maps: [Map<u64, u64>; 2],
    builders: [BlobBuilder; 2],
}
impl MemoryContract for RootMemory { const VERSION: u32 = 1; }
cdk_rsx_store::actor_memory!(RootMemory);
#[derive(Clone, Copy)]
struct Bound { owner: OwnerId, cells: [Cell<u64>; 2], maps: [Map<u64,u64>; 2], builders: [BlobBuilder; 2] }
thread_local! {
    static CACHE: RefCell<Option<Store<Memory>>> = const { RefCell::new(None) };
    static BOUND: LocalCell<Option<Bound>> = const { LocalCell::new(None) };
    static CACHED: LocalCell<bool> = const { LocalCell::new(false) };
}
static LEASE: AtomicBool = AtomicBool::new(false);
struct Lease;
impl Lease { fn acquire() -> Self {
    if LEASE.swap(true, Ordering::Acquire) { cdk_rsx::api::trap("nested access"); } Self
} }
impl Drop for Lease { fn drop(&mut self) { LEASE.store(false, Ordering::Release) } }

#[link(wasm_import_module = "ic0")]
unsafe extern "C" {
    fn performance_counter(kind: i32) -> i64;
    fn msg_arg_data_size() -> i64;
    fn msg_arg_data_copy(dst: i64, offset: i64, size: i64);
    fn msg_reply_data_append(src: i64, size: i64);
    fn msg_reply();
}
fn counter() -> u64 { unsafe { performance_counter(0) as u64 } }
fn request<const N: usize>() -> [u64; N] {
    let mut words = [0; N];
    unsafe {
        assert_eq!(msg_arg_data_size(), (N * 8) as i64);
        msg_arg_data_copy(words.as_mut_ptr() as i64, 0, (N * 8) as i64);
    }
    words
}
fn reply(words: &[u64]) { unsafe {
    msg_reply_data_append(words.as_ptr() as i64, std::mem::size_of_val(words) as i64);
    msg_reply();
} }
fn access<T>(f: impl FnOnce(&mut Store<Memory>) -> T) -> T {
    let _lease = Lease::acquire();
    if CACHED.get() {
        CACHE.with_borrow_mut(|slot| f(slot.as_mut().expect("cache not installed")))
    } else { cdk_rsx::with_store(f) }
}
fn bind(mut store: Store<Memory>, initialize: bool, cached: bool) {
    let root = if initialize {
        initialize_actor(&mut store, |tx| {
            let c0 = tx.with_storage(Storage::Retained, |tx| Cell::new(tx, 42))?;
            let c1 = tx.with_storage(Storage::Stable, |tx| Cell::new(tx, 42))?;
            let m0 = tx.with_storage(Storage::Retained, Map::new)?;
            let m1 = tx.with_storage(Storage::Stable, Map::new)?;
            let b0 = tx.with_storage(Storage::Retained, |tx| BlobBuilder::create(tx, 65536))?;
            let b1 = tx.with_storage(Storage::Stable, |tx| BlobBuilder::create(tx, 65536))?;
            Ok(RootMemory { cached, cells: [c0,c1], maps:[m0,m1], builders:[b0,b1] })
        }).unwrap()
    } else { open_actor::<RootMemory, _>(&mut store).unwrap() };
    let (bound, cached) = root.read(&store, |_, r| Ok((Bound {owner:root.owner(),cells:r.cells,maps:r.maps,builders:r.builders},r.cached))).unwrap();
    BOUND.set(Some(bound));
    CACHED.set(cached);
    if cached { CACHE.with_borrow_mut(|slot| { assert!(slot.is_none()); *slot=Some(store); }) }
}
#[unsafe(export_name="canister_init")]
pub extern "C" fn initialize() {
    let [cached] = request::<1>();
    let memory = unsafe { HybridMemory::new(RetainedMemory::initialize().unwrap(), StableMemory::acquire()) };
    bind(Store::format(memory).unwrap(), true, cached != 0);
}
#[unsafe(export_name="canister_pre_upgrade")]
pub extern "C" fn pre_upgrade() { assert!(!LEASE.load(Ordering::Acquire)); cdk_rsx::assert_upgrade_ready(); }
#[unsafe(export_name="canister_post_upgrade")]
pub extern "C" fn post_upgrade() {
    assert!(!CACHED.get());
    CACHE.with_borrow(|slot| assert!(slot.is_none(), "cache survived binary startup"));
    let memory = unsafe { HybridMemory::new(RetainedMemory::reopen().unwrap(), StableMemory::acquire()) };
    bind(Store::open(memory).unwrap(), false, false);
}
#[unsafe(export_name="canister_update fill")]
pub extern "C" fn fill() {
    let [begin,count] = request::<2>();
    assert!(count <= 1000 && begin+count <= 10_000);
    let bound = BOUND.get().unwrap();
    access(|store| store.write(bound.owner, |write| {
        for i in begin..begin+count { let key=i*7919%10_000; for map in bound.maps { map.put(write,key,key+123)?; } }
        Ok(())
    }).unwrap());
    reply(&[]);
}
// op: 0 host acquisition only; 1 empty read frame; 2 cell get; 3 map get;
// 4 cell set same value; 5 map replace same value. All collections are rooted.
fn run(op: u64, backing: usize, repetitions: usize, scopes: usize) -> [u64; 5] {
    assert!(op <= 5 && backing < 2 && repetitions <= 32 && scopes <= 100);
    let bound = BOUND.get().unwrap();
    let mut inner=0; let mut checksum=0;
    let start=counter();
    for _ in 0..scopes {
        access(|store| {
            let start=counter();
            if op <= 3 {
                if op > 0 { checksum += store.read(bound.owner, |read| {
                    let mut sum=0;
                    for i in 0..repetitions {
                        sum += match op { 1 => 1, 2 => bound.cells[backing].get(read)?,
                            3 => bound.maps[backing].get(read,&((i as u64)*7919%10_000))?.unwrap(), _=> unreachable!() };
                    }
                    Ok(sum)
                }).unwrap(); }
            } else {
                checksum += store.write(bound.owner, |write| {
                    let mut sum=0;
                    for i in 0..repetitions {
                        if op==4 { bound.cells[backing].set(write,42)?; sum+=42; }
                        else { let key=(i as u64)*7919%10_000; bound.maps[backing].put(write,key,key+123)?; sum+=key+123; }
                    }
                    Ok(sum)
                }).unwrap();
            }
            inner+=counter()-start;
        });
    }
    let elapsed=counter()-start;
    [elapsed,inner,checksum,repetitions as u64,scopes as u64]
}
#[unsafe(export_name="canister_update probe")]
pub extern "C" fn probe() {
    let entered=counter();
    let [op,backing,repetitions,scopes] = request::<4>();
    let first=run(op,backing as usize,repetitions as usize,scopes as usize);
    let second=run(op,backing as usize,repetitions as usize,scopes as usize);
    let total=counter()-entered;
    let words=[first[0], first[1], second[0], second[1], first[2], second[2], total];
    reply(&words);
}
#[unsafe(export_name="canister_query verify")]
pub extern "C" fn verify() {
    let bound=BOUND.get().unwrap();
    let values=access(|store| store.read(bound.owner, |read| Ok([
        bound.cells[0].get(read)?,bound.cells[1].get(read)?,
        bound.maps[0].get(read,&0)?.unwrap(),bound.maps[1].get(read,&0)?.unwrap(),
        bound.maps[0].len(read)?,bound.maps[1].len(read)?,
    ])).unwrap());
    reply(&values);
}
#[unsafe(export_name="canister_update trap_write")]
pub extern "C" fn trap_write() {
    let bound=BOUND.get().unwrap();
    access(|store| store.write(bound.owner, |write| {
        for cell in bound.cells { cell.set(write,999)?; }
        for map in bound.maps { map.put(write,0,999)?; for key in 10000..10100 {map.put(write,key,999)?;} }
        Ok(())
    }).unwrap());
    cdk_rsx::api::trap("expected rollback");
}
#[unsafe(export_name="canister_update nested")]
pub extern "C" fn nested() { access(|_| access(|_| ())); reply(&[]); }

#[unsafe(export_name="canister_query stats")]
pub extern "C" fn stats() {
    let bound=BOUND.get().unwrap();
    let values=access(|store| {
        let stats=store.stats().unwrap();
        let retained=store.storage_stats(Storage::Retained).unwrap();
        let stable=store.storage_stats(Storage::Stable).unwrap();
        let lens=store.read(bound.owner,|read| Ok([bound.builders[0].stats(read)?.bytes,bound.builders[1].stats(read)?.bytes])).unwrap();
        [retained.physical_bytes,stable.physical_bytes,stats.allocated_blocks,stats.allocated_bytes,stats.arena_count,lens[0],lens[1],std::mem::size_of::<Store<Memory>>() as u64]
    });
    reply(&values);
}
#[unsafe(export_name="canister_update grow")]
pub extern "C" fn grow() {
    let [abort]=request::<1>();
    let bound=BOUND.get().unwrap();
    let chunk=vec![0x59;65536];
    access(|store| {
        let before=store.stats().unwrap();
        store.write(bound.owner,|write| {
            for builder in bound.builders { for _ in 0..32 { builder.append(write,&chunk)?; } }
            Ok(())
        }).unwrap();
        assert!(store.stats().unwrap().arena_count>before.arena_count);
    });
    if abort!=0 {cdk_rsx::api::trap("expected growth rollback")}
    reply(&[]);
}
