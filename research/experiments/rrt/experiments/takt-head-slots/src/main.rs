//! Native mechanism screen with real module ownership; not an IC or actor benchmark.
use cdk_rsx_collections::retained::IndirectMap as SlotMap;
use cdk_rsx_collections::retained::Map;
use cdk_rsx_store::Native;
use cdk_rsx_store::codec::BoundedBytes;
use cdk_rsx_store::memory::{RetainedRegion, RetainedRegionMut};
use cdk_rsx_store::retained::{Cell, dynamic::ByteSlot};

use cdk_rsx_store::{
    Memory, MemoryContract, Persistent, Result, Retained, Store, StoreRead, StoreWrite, VecMemory,
};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell as Counter,
    rc::Rc,
};

thread_local! {
    static TRACK: Counter<bool> = const { Counter::new(false) };
    static ALLOCS: Counter<u64> = const { Counter::new(0) };
    static ALLOC_BYTES: Counter<u64> = const { Counter::new(0) };
    static SLOT_READS: Counter<u64> = const { Counter::new(0) };
    static SLOT_WRITES: Counter<u64> = const { Counter::new(0) };
    static BODY_BUILT: Counter<u64> = const { Counter::new(0) };
    static BODY_MATERIALIZED: Counter<u64> = const { Counter::new(0) };
}
struct Alloc;
#[global_allocator]
static ALLOCATOR: Alloc = Alloc;
fn allocated(bytes: usize) {
    let _ = TRACK.try_with(|t| {
        if t.get() {
            ALLOCS.with(|n| n.set(n.get() + 1));
            ALLOC_BYTES.with(|n| n.set(n.get() + bytes as u64));
        }
    });
}
unsafe impl GlobalAlloc for Alloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        allocated(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        unsafe { System.dealloc(p, layout) }
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, n: usize) -> *mut u8 {
        allocated(n);
        unsafe { System.realloc(p, layout, n) }
    }
}
#[derive(Default)]
struct Traffic {
    reads: Counter<u64>,
    read_bytes: Counter<u64>,
    writes: Counter<u64>,
    write_bytes: Counter<u64>,
    regions: Counter<u64>,
    regions_mut: Counter<u64>,
    windows: Counter<u64>,
    window_bytes: Counter<u64>,
    windows_mut: Counter<u64>,
    window_bytes_mut: Counter<u64>,
    pair_bytes: Counter<u64>,
}
struct Observed {
    inner: VecMemory,
    traffic: Rc<Traffic>,
}
// SAFETY: This wrapper owns its backing; shared observations cannot mutate payload bytes, and I/O delegates.
unsafe impl Memory for Observed {
    fn abort(&self, error: cdk_rsx_store::Error) -> ! {
        panic!("probe Store abort: {error:?}")
    }
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, n: u64) -> Result<()> {
        self.inner.grow_to(n)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.traffic.reads.set(self.traffic.reads.get() + 1);
        self.traffic
            .read_bytes
            .set(self.traffic.read_bytes.get() + out.len() as u64);
        self.inner.read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.traffic.writes.set(self.traffic.writes.get() + 1);
        self.traffic
            .write_bytes
            .set(self.traffic.write_bytes.get() + bytes.len() as u64);
        self.inner.write(offset, bytes)
    }
    fn with_retained_region<T>(
        &self,
        f: impl FnOnce(RetainedRegion<'_>) -> Result<T>,
    ) -> Result<T> {
        self.traffic.regions.set(self.traffic.regions.get() + 1);
        self.inner.with_retained_region(f)
    }
    fn with_retained_region_mut<T>(
        &mut self,
        f: impl FnOnce(RetainedRegionMut<'_>) -> Result<T>,
    ) -> Result<T> {
        self.traffic
            .regions_mut
            .set(self.traffic.regions_mut.get() + 1);
        self.inner.with_retained_region_mut(f)
    }
    fn with_retained_bytes_mut<T>(
        &mut self,
        offset: u64,
        n: usize,
        f: impl FnOnce(&mut [u8]) -> Result<T>,
    ) -> Result<T> {
        self.traffic
            .windows_mut
            .set(self.traffic.windows_mut.get() + 1);
        self.traffic
            .window_bytes_mut
            .set(self.traffic.window_bytes_mut.get() + n as u64);
        self.inner.with_retained_bytes_mut(offset, n, f)
    }
    fn with_retained_pair<T>(
        &mut self,
        source: (u64, usize),
        target: (u64, usize),
        f: impl FnOnce(&[u8], &mut [u8]) -> Result<T>,
    ) -> Result<T> {
        self.traffic
            .pair_bytes
            .set(self.traffic.pair_bytes.get() + target.1 as u64);
        self.inner.with_retained_pair(source, target, f)
    }
    fn with_retained_bytes<T>(
        &self,
        offset: u64,
        n: usize,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.traffic.windows.set(self.traffic.windows.get() + 1);
        self.traffic
            .window_bytes
            .set(self.traffic.window_bytes.get() + n as u64);
        self.inner.with_retained_bytes(offset, n, f)
    }
}
#[repr(C)]
#[derive(Clone, Copy, Retained)]
struct HeadFields<const WORDS: usize> {
    counter: u64,
    padding: [u64; WORDS],
    payloads: [ByteSlot<2_000_000, false>; 3],
}
#[repr(transparent)]
#[derive(Clone, Copy)]
struct Head<const N: usize>(HeadFields<N>);
impl<const N: usize> core::ops::Deref for Head<N> {
    type Target = HeadFields<N>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl<const N: usize> core::ops::DerefMut for Head<N> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
// SAFETY: transparent wrapper delegates exact ABI/graph/padding behavior to the
// derived record. Counters observe typed slot I/O without retaining any bytes.
unsafe impl<const N: usize> Retained for Head<N> {
    const ABI: cdk_rsx_store::codec::ContractId = HeadFields::<N>::ABI;
    const GRAPH: cdk_rsx_store::codec::graph::ContractGraph = HeadFields::<N>::GRAPH;
    const REFERENCE_GRAPH: cdk_rsx_store::codec::graph::ReferenceGraph =
        HeadFields::<N>::REFERENCE_GRAPH;
    const NATIVE_VALIDATE: () = HeadFields::<N>::NATIVE_VALIDATE;
    unsafe fn read(source: *const u8) -> Self {
        if TRACK.get() {
            SLOT_READS.set(SLOT_READS.get() + 1);
        }
        // SAFETY: same initialized extent and ABI as the derived inner record.
        Self(unsafe { HeadFields::<N>::read(source) })
    }
    unsafe fn write(self, target: *mut u8) {
        if TRACK.get() {
            SLOT_WRITES.set(SLOT_WRITES.get() + 1);
        }
        // SAFETY: same exclusive extent and padding guarantees as inner record.
        unsafe { self.0.write(target) }
    }
    fn visit_references(&self, visit: &mut dyn FnMut(cdk_rsx_store::ResourceId)) {
        self.0.visit_references(visit)
    }
    fn same_references(&self, other: &Self) -> bool {
        self.0.same_references(&other.0)
    }
}
mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub struct Root<const N: usize> {
        pub cells: Option<Map<u32, Cell<Head<N>>>>,
        pub slots: Option<Map<u32, Head<N>>>,
        pub private: Option<SlotMap<u32, Head<N>>>,
    }
}
fn body(write: &mut dyn StoreWrite, bytes: usize, tag: u8) -> Result<ByteSlot<2_000_000, false>> {
    if TRACK.get() {
        BODY_BUILT.set(BODY_BUILT.get() + bytes as u64);
    }
    BoundedBytes::<2_000_000>::try_from(vec![tag; bytes])?.lower(write)
}
fn reset(t: &Traffic) {
    for c in [
        &t.reads,
        &t.read_bytes,
        &t.writes,
        &t.write_bytes,
        &t.regions,
        &t.regions_mut,
        &t.windows,
        &t.window_bytes,
        &t.windows_mut,
        &t.window_bytes_mut,
        &t.pair_bytes,
    ] {
        c.set(0);
    }
    for key in [
        &ALLOCS,
        &ALLOC_BYTES,
        &SLOT_READS,
        &SLOT_WRITES,
        &BODY_BUILT,
        &BODY_MATERIALIZED,
    ] {
        key.set(0);
    }
}
fn print<const N: usize>(
    store: &Store<Observed>,
    t: &Traffic,
    mode: &str,
    phase: &str,
    heads: usize,
    bytes: usize,
    elapsed: u128,
    checksum: u64,
) -> Result<()> {
    TRACK.set(false);
    let counters = [
        ALLOCS.get(),
        ALLOC_BYTES.get(),
        SLOT_READS.get(),
        SLOT_WRITES.get(),
        BODY_BUILT.get(),
        BODY_MATERIALIZED.get(),
    ];
    let s = store.stats()?;
    println!(
        "{{\"mode\":\"{mode}\",\"phase\":\"{phase}\",\"slot_bytes\":{},\"heads\":{heads},\"body_bytes\":{bytes},\"nanos\":{elapsed},\"checksum\":{checksum},\"allocations\":{},\"allocation_requested_bytes\":{},\"slot_read_calls\":{},\"slot_read_bytes\":{},\"slot_write_calls\":{},\"slot_write_bytes\":{},\"body_built_bytes\":{},\"body_materialized_bytes\":{},\"reads\":{},\"read_bytes\":{},\"writes\":{},\"write_bytes\":{},\"regions\":{},\"regions_mut\":{},\"windows\":{},\"window_bytes\":{},\"windows_mut\":{},\"window_bytes_mut\":{},\"pair_bytes\":{},\"physical_bytes\":{},\"allocated_bytes\":{},\"live_resources\":{},\"retired_resources\":{},\"private_slots\":{},\"private_slot_bytes\":{}}}",
        size_of::<Head<N>>(),
        counters[0],
        counters[1],
        counters[2],
        counters[2] * size_of::<Head<N>>() as u64,
        counters[3],
        counters[3] * size_of::<Head<N>>() as u64,
        counters[4],
        counters[5],
        t.reads.get(),
        t.read_bytes.get(),
        t.writes.get(),
        t.write_bytes.get(),
        t.regions.get(),
        t.regions_mut.get(),
        t.windows.get(),
        t.window_bytes.get(),
        t.windows_mut.get(),
        t.window_bytes_mut.get(),
        t.pair_bytes.get(),
        s.physical_bytes,
        s.allocated_bytes,
        s.live_resources,
        s.retired_resources,
        s.private_slots,
        s.private_slot_bytes
    );
    Ok(())
}
fn get<const N: usize>(
    read: &dyn StoreRead,
    cells: Option<Map<u32, Cell<Head<N>>>>,
    slots: Option<Map<u32, Head<N>>>,
    private: Option<SlotMap<u32, Head<N>>>,
    key: u32,
) -> Result<Head<N>> {
    if let Some(map) = cells {
        map.get(read, &key)?.unwrap().get(read)
    } else if let Some(map) = slots {
        Ok(map.get(read, &key)?.unwrap())
    } else {
        Ok(private.unwrap().get(read, &key)?.unwrap())
    }
}
fn run<const N: usize>(heads: usize, bytes: usize, mode: &str) -> Result<()> {
    let traffic = Rc::new(Traffic::default());
    let mut store = Store::format(Observed {
        inner: VecMemory::new(),
        traffic: traffic.clone(),
    })?;
    reset(&traffic);
    TRACK.set(true);
    let start = std::time::Instant::now();
    let module = cdk_rsx_store::module::Module::<v1::Root<N>>::create(&mut store, |w| {
        let cells = if mode == "map-cell" {
            Some(Map::<u32, Cell<Head<N>>>::new(w)?)
        } else {
            None
        };
        let slots = if mode == "map-slot" {
            Some(Map::<u32, Head<N>>::new(w)?)
        } else {
            None
        };
        let private = if mode == "private-slot" {
            Some(SlotMap::<u32, Head<N>>::new(w)?)
        } else {
            None
        };
        for i in 0..heads {
            let h = Head(HeadFields {
                counter: 0,
                padding: [17; N],
                payloads: [body(w, bytes, (i % 251) as u8)?; 3],
            });
            if let Some(map) = cells {
                let cell = Cell::new(w, h)?;
                map.put(w, i as u32, cell)?;
            }
            if let Some(map) = slots {
                map.put(w, i as u32, h)?;
            }
            if let Some(map) = private {
                map.put(w, i as u32, h)?;
            }
        }
        Ok(v1::Root {
            cells,
            slots,
            private,
        })
    })?;
    let (cells, slots, private) = module.read(&store, |_, r| Ok((r.cells, r.slots, r.private)))?;
    let owner = module.owner();
    print::<N>(
        &store,
        &traffic,
        mode,
        "create",
        heads,
        bytes,
        start.elapsed().as_nanos(),
        0,
    )?;
    store.write(owner, |w| {
        w.reclaim_step(8)?;
        Ok(())
    })?;
    for (phase, commands) in [
        ("query", 100),
        ("body-query", 12),
        ("scalar", 100),
        ("replace", 12),
    ] {
        reset(&traffic);
        TRACK.set(true);
        let start = std::time::Instant::now();
        let mut checksum = 0;
        for round in 0..commands {
            if phase == "query" || phase == "body-query" {
                checksum += store.read(owner, |r| {
                    let mut sum = 0;
                    for i in 0..heads {
                        let h = get(r, cells, slots, private, i as u32)?;
                        if phase == "body-query" {
                            for p in h.payloads {
                                let value = p.to_bytes(r)?;
                                BODY_MATERIALIZED.set(BODY_MATERIALIZED.get() + value.len() as u64);
                                sum += value.iter().map(|x| *x as u64).sum::<u64>();
                            }
                        } else {
                            sum += std::hint::black_box(h.counter + h.padding[N / 2]);
                        }
                    }
                    Ok(sum)
                })?;
            } else {
                checksum += store.write(owner, |w| {
                    w.reclaim_step(8)?;
                    let mut sum = 0;
                    for i in 0..heads {
                        let cell = if let Some(map) = cells {
                            map.get(w, &(i as u32))?
                        } else {
                            None
                        };
                        let mut h = if let Some(cell) = cell {
                            cell.get(w)?
                        } else {
                            get(w, None, slots, private, i as u32)?
                        };
                        if phase == "scalar" {
                            h.counter += 1;
                        } else {
                            h.payloads[round % 3] = body(w, bytes, round as u8)?;
                        }
                        sum += std::hint::black_box(h.counter + h.padding[N / 2]);
                        if let Some(cell) = cell {
                            cell.set(w, h)?;
                        } else if let Some(map) = slots {
                            map.put(w, i as u32, h)?;
                        } else {
                            private.unwrap().put(w, i as u32, h)?;
                        }
                    }
                    Ok(sum)
                })?;
            }
        }
        print::<N>(
            &store,
            &traffic,
            mode,
            phase,
            heads,
            bytes,
            start.elapsed().as_nanos(),
            checksum,
        )?;
    }
    store.read(owner, |r| {
        for i in 0..heads {
            let h = get(r, cells, slots, private, i as u32)?;
            assert_eq!(h.counter, 100);
            assert_eq!(h.padding, [17; N]);
            for (j, p) in h.payloads.iter().enumerate() {
                assert_eq!(p.to_bytes(r)?, vec![9 + j as u8; bytes]);
            }
        }
        Ok(())
    })?;
    reset(&traffic);
    TRACK.set(true);
    let start = std::time::Instant::now();
    store.write(owner, |w| {
        for i in 0..heads {
            if let Some(m) = cells {
                m.remove(w, &(i as u32))?;
            } else if let Some(m) = slots {
                m.remove(w, &(i as u32))?;
            } else {
                private.unwrap().remove(w, &(i as u32))?;
            }
        }
        Ok(())
    })?;
    let mut rounds = 0;
    while store.stats()?.retired_resources != 0 {
        store.write(owner, |w| {
            w.reclaim_step(8)?;
            Ok(())
        })?;
        rounds += 1;
        assert!(rounds < 10000);
    }
    print::<N>(
        &store,
        &traffic,
        mode,
        "remove-and-reclaim",
        heads,
        bytes,
        start.elapsed().as_nanos(),
        0,
    )?;
    assert_eq!(store.stats()?.live_resources, 3);
    assert_eq!(store.stats()?.private_slots, 0);
    Ok(())
}
fn main() -> Result<()> {
    assert_eq!(size_of::<Head<188>>(), 1632);
    assert_eq!(size_of::<Head<105>>(), 968);
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let mode = &args[0];
    assert!(mode == "map-cell" || mode == "map-slot" || mode == "private-slot");
    if args.len() == 4 {
        let heads = args[1].parse().unwrap();
        let bytes = args[2].parse().unwrap();
        match args[3].as_str() {
            "1632" => run::<188>(heads, bytes, mode)?,
            "968" => run::<105>(heads, bytes, mode)?,
            _ => panic!("slot width"),
        };
    } else {
        assert_eq!(args.len(), 1);
        for heads in [1, 16, 128] {
            for bytes in [0, 304] {
                run::<188>(heads, bytes, mode)?;
                run::<105>(heads, bytes, mode)?;
            }
        }
    }
    Ok(())
}
