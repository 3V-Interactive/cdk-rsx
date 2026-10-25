//! Raw Store mechanism probe. Host nanoseconds and explicit bytes are not IC cost.
use cdk_rsx_store::{Error, Memory, OwnerId, Result, Store, StoreRead, StoreWrite, VecMemory};
use std::{cell::Cell, hint::black_box, time::Instant};
const OWNER: OwnerId = OwnerId(991);

#[derive(Clone, Copy, Default)]
struct Counts { reads: u64, read_bytes: u64, writes: u64, write_bytes: u64 }
struct Observed<const CAPTURE: bool> { inner: VecMemory, counts: Cell<Counts> }
impl<const CAPTURE: bool> Observed<CAPTURE> {
    fn new() -> Self { Self { inner: VecMemory::new(), counts: Cell::new(Counts::default()) } }
}
// SAFETY: This wrapper owns its backing; shared observations cannot mutate payload bytes, and I/O delegates.
unsafe impl<const CAPTURE: bool> Memory for Observed<CAPTURE> {
    fn len(&self) -> u64 { self.inner.len() }
    fn grow_to(&mut self, len: u64) -> Result<()> { self.inner.grow_to(len) }
    fn read(&self, offset: u64, bytes: &mut [u8]) -> Result<()> {
        if CAPTURE { let mut c = self.counts.get(); c.reads += 1; c.read_bytes += bytes.len() as u64; self.counts.set(c); }
        self.inner.read(offset, bytes)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        if CAPTURE { let mut c = self.counts.get(); c.writes += 1; c.write_bytes += bytes.len() as u64; self.counts.set(c); }
        self.inner.write(offset, bytes)
    }
}

#[cfg(descriptor_cache_probe)]
mod allocation {
    use std::{alloc::{GlobalAlloc, Layout, System}, sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed}};
    pub struct Observed;
    static ENABLED: AtomicBool = AtomicBool::new(false);
    static CALLS: AtomicU64 = AtomicU64::new(0);
    static BYTES: AtomicU64 = AtomicU64::new(0);
    static FREES: AtomicU64 = AtomicU64::new(0);
    unsafe impl GlobalAlloc for Observed {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            if ENABLED.load(Relaxed) { CALLS.fetch_add(1, Relaxed); BYTES.fetch_add(l.size() as u64, Relaxed); }
            unsafe { System.alloc(l) }
        }
        unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
            if ENABLED.load(Relaxed) { CALLS.fetch_add(1, Relaxed); BYTES.fetch_add(l.size() as u64, Relaxed); }
            unsafe { System.alloc_zeroed(l) }
        }
        unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
            if ENABLED.load(Relaxed) { CALLS.fetch_add(1, Relaxed); BYTES.fetch_add(n as u64, Relaxed); }
            unsafe { System.realloc(p, l, n) }
        }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            if ENABLED.load(Relaxed) { FREES.fetch_add(1, Relaxed); }
            unsafe { System.dealloc(p, l) }
        }
    }
    pub fn start() { CALLS.store(0, Relaxed); BYTES.store(0, Relaxed); FREES.store(0, Relaxed); ENABLED.store(true, Relaxed); }
    pub fn end() -> (u64, u64, u64) { ENABLED.store(false, Relaxed); (CALLS.load(Relaxed), BYTES.load(Relaxed), FREES.load(Relaxed)) }
}
#[cfg(descriptor_cache_probe)]
#[global_allocator]
static ALLOC: allocation::Observed = allocation::Observed;

fn bench<const CAPTURE: bool>(working: usize, touches: usize, scopes: u64, edit: bool, trial: u32) -> Result<()> {
    let mut store = Store::format(Observed::<CAPTURE>::new())?;
    let ids = store.write(OWNER, |tx| (0..working).map(|_| tx.create(42, 71)).collect::<Result<Vec<_>>>())?;
    store = Store::open(store.into_memory())?;
    store.write(OWNER, |_| Ok(()))?;
    let initial = store.stats()?;
    store.memory().counts.set(Counts::default());
    #[cfg(descriptor_cache_probe)]
    { cdk_rsx_store::storage::descriptor_probe::take(); allocation::start(); }
    let start = Instant::now();
    for scope in 0..scopes {
        store.write(OWNER, |tx| {
            for offset in 0..touches {
                let index = ((scope as usize * touches) + offset) % working;
                let mut meta = tx.meta(ids[index])?;
                if edit { meta.len += 1; tx.set_meta(ids[index], meta)?; }
                else { black_box(meta); }
            }
            Ok(())
        })?;
    }
    let ns = start.elapsed().as_nanos();
    #[cfg(descriptor_cache_probe)]
    let allocations = allocation::end();
    #[cfg(descriptor_cache_probe)]
    let probe = cdk_rsx_store::storage::descriptor_probe::take();
    let counts = store.memory().counts.get();
    let total = scopes as usize * touches;
    store.read(OWNER, |read| {
        for (index, id) in ids.iter().enumerate() {
            let meta = read.meta(*id)?;
            let expected = if edit { total / working + usize::from(index < total % working) } else { 0 } as u64;
            assert_eq!(meta.len, expected);
            assert_eq!(meta.revision, expected);
        }
        Ok(())
    })?;
    let after = store.stats()?;
    assert_eq!(after.live_resources, initial.live_resources);
    assert_eq!(after.retired_resources, 0);
    assert_eq!(after.allocated_blocks, initial.allocated_blocks);
    assert_eq!(after.allocated_bytes, initial.allocated_bytes);
    store = Store::open(store.into_memory())?;
    store.read(OWNER, |read| {
        assert_eq!(read.meta(ids[0])?.len, if edit { total.div_ceil(working) as u64 } else { 0 });
        Ok(())
    })?;
    store.write(OWNER, |tx| { for id in ids { tx.retire(id)?; } Ok(()) })?;
    for _ in 0..working + 1 { if !store.reclaim(OWNER, 1)?.pending { break; } }
    assert_eq!(store.stats()?.retired_resources, 0);
    assert_eq!(store.stats()?.live_resources, 0);
    print!("{{\"working\":{working},\"touches\":{touches},\"scopes\":{scopes},\"edit\":{edit},\"trial\":{trial},\"capture\":{CAPTURE},\"ns\":{ns},\"reads\":{},\"read_bytes\":{},\"writes\":{},\"write_bytes\":{}", counts.reads, counts.read_bytes, counts.writes, counts.write_bytes);
    #[cfg(descriptor_cache_probe)]
    print!(",\"hits\":{},\"misses\":{},\"decodes\":{},\"saves\":{},\"allocations\":{},\"allocated_bytes\":{},\"frees\":{}", probe.hits, probe.misses, probe.decodes, probe.saves, allocations.0, allocations.1, allocations.2);
    println!("}}");
    Ok(())
}

fn semantics() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let id = store.write(OWNER, |tx| tx.create(42, 71))?;
    assert_eq!(store.write(OWNER, |tx| Ok(tx.meta(id)?.len))?, 0);
    assert_eq!(store.write(OwnerId(992), |tx| Ok(tx.meta(id)))?, Err(Error::WrongOwner));
    store.write(OWNER, |tx| { let mut m = tx.meta(id)?; m.len = 7; tx.set_meta(id, m) })?;
    assert_eq!(store.write(OWNER, |tx| Ok(tx.meta(id)?.len))?, 7);
    store.write(OWNER, |tx| tx.retire(id))?;
    assert_eq!(store.write(OWNER, |tx| Ok(tx.meta(id)))?, Err(Error::Retired));
    assert!(!store.reclaim(OWNER, 1)?.pending);
    assert_eq!(store.write(OWNER, |tx| Ok(tx.meta(id)))?, Err(Error::StaleHandle));
    let replacement = store.write(OWNER, |tx| tx.create(42, 71))?;
    assert_ne!(id, replacement);
    assert_eq!(store.write(OWNER, |tx| Ok(tx.meta(id)))?, Err(Error::StaleHandle));
    assert_eq!(store.write(OWNER, |tx| Ok(tx.meta(replacement)?.len))?, 0);
    let child = store.write(OWNER, |tx| {
        let child = tx.create(43, 72)?;
        tx.retain(replacement, child)?;
        tx.dispose(child)?;
        Ok(child)
    })?;
    store.write(OWNER, |tx| { tx.release(replacement, child)?; tx.retain(replacement, child)?; Ok(()) })?;
    assert_eq!(store.write(OWNER, |tx| tx.inbound_refs(child))?, 1);
    store.write(OWNER, |tx| tx.release(replacement, child))?;
    assert_eq!(store.write(OWNER, |tx| Ok(tx.meta(child)))?, Err(Error::Retired));
    for _ in 0..8 { if !store.reclaim(OWNER, 1)?.pending { break; } }
    assert_eq!(store.write(OWNER, |tx| Ok(tx.meta(child)))?, Err(Error::StaleHandle));
    store.write(OWNER, |tx| tx.retire(replacement))?;
    assert!(!store.reclaim(OWNER, 1)?.pending);
    assert_eq!(store.stats()?.live_resources, 0);
    assert_eq!(store.stats()?.retired_resources, 0);
    println!("{{\"case\":\"scope_lifetime_owner_reuse\",\"pass\":true}}");
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.get(1).is_some_and(|arg| arg == "semantics") { return semantics(); }
    let working = args.get(1).map(|s| s.parse().unwrap()).unwrap_or(16);
    let touches = args.get(2).map(|s| s.parse().unwrap()).unwrap_or(16);
    let scopes = args.get(3).map(|s| s.parse().unwrap()).unwrap_or(100_000);
    let edit = args.get(4).is_some_and(|s| s == "edit");
    let trial = args.get(5).map(|s| s.parse().unwrap()).unwrap_or(0);
    assert!(working > 0 && touches > 0);
    #[cfg(descriptor_cache_probe)]
    return bench::<true>(working, touches, scopes, edit, trial);
    #[cfg(not(descriptor_cache_probe))]
    bench::<false>(working, touches, scopes, edit, trial)
}
