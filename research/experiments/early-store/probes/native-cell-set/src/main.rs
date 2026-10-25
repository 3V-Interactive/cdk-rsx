//! Native mechanism screen; raw owner lifetime, not an IC or actor benchmark.
use cdk_rsx_collections::retained::Map;
use cdk_rsx_store::memory::{RetainedRegion, RetainedRegionMut};
use cdk_rsx_store::retained::Cell;
use cdk_rsx_store::storage::ObjectType;
use cdk_rsx_store::{
    Memory, OwnerId, ResourceId, Result, Retained, Store, StoreRead, StoreWrite, VecMemory,
};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell as Counter,
    rc::Rc,
};

thread_local! {
    static TRACK: Counter<bool> = const { Counter::new(false) };
    static ALLOCS: Counter<u64> = const { Counter::new(0) };
}
struct Alloc;
#[global_allocator]
static ALLOCATOR: Alloc = Alloc;
fn allocated() {
    let _ = TRACK.try_with(|t| {
        if t.get() {
            ALLOCS.with(|n| n.set(n.get() + 1));
        }
    });
}
unsafe impl GlobalAlloc for Alloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        allocated();
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        unsafe { System.dealloc(p, layout) }
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, n: usize) -> *mut u8 {
        allocated();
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
        self.inner.with_retained_region_mut(f)
    }
    fn with_retained_bytes_mut<T>(
        &mut self,
        offset: u64,
        n: usize,
        f: impl FnOnce(&mut [u8]) -> Result<T>,
    ) -> Result<T> {
        self.inner.with_retained_bytes_mut(offset, n, f)
    }
    fn with_retained_bytes<T>(
        &self,
        offset: u64,
        n: usize,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.inner.with_retained_bytes(offset, n, f)
    }
}
#[repr(C)]
#[derive(Clone, Copy, Retained)]
struct Head {
    counter: u64,
    words: [u64; 39],
}
const OWNER: OwnerId = OwnerId(7701);
const HEADER: ObjectType = ObjectType {
    kind: 7701,
    schema: 0x7701,
    size: 32,
};
fn header(read: &dyn StoreRead, id: ResourceId) -> Result<u64> {
    let mut result = 0;
    read.with_object_bytes(id, HEADER, 0, 8, &mut |bytes| {
        result = u64::from_le_bytes(bytes.try_into().unwrap());
        Ok(())
    })?;
    Ok(result)
}
fn round(
    read: &dyn StoreRead,
    cells: &[Cell<Head>],
    map: Map<u64, u64>,
    head: ResourceId,
    repeats: usize,
    mixed: bool,
) -> Result<u64> {
    let mut checksum = 0;
    for _ in 0..repeats {
        if mixed {
            checksum += header(read, head)?;
        }
        for (i, c) in cells.iter().enumerate() {
            let value = c.get(read)?;
            checksum += std::hint::black_box(value.counter + value.words[17]);
            if mixed {
                checksum += map.get(read, &((i % 32) as u64))?.unwrap();
            }
        }
        if mixed {
            checksum += header(read, head)?;
        }
    }
    Ok(checksum)
}
fn run(heads: usize, repeats: usize, mode: &str, mixed: bool) -> Result<()> {
    let traffic = Rc::new(Traffic::default());
    let mut store = Store::format(Observed {
        inner: VecMemory::new(),
        traffic: traffic.clone(),
    })?;
    let (cells, map, head) = store.write(OWNER, |write| {
        let cells = (0..heads)
            .map(|_| {
                Cell::new(
                    write,
                    Head {
                        counter: 0,
                        words: [17; 39],
                    },
                )
            })
            .collect::<Result<Vec<_>>>()?;
        let map = Map::new(write)?;
        for i in 0..32 {
            map.put(write, i, i)?;
        }
        let head = write.create(HEADER.kind, HEADER.schema)?;
        let mut header = [0; 32];
        header[..8].copy_from_slice(&17u64.to_le_bytes());
        let block = write.alloc_initialized(head, 32, &header)?;
        let mut meta = write.meta(head)?;
        meta.root = Some(block);
        meta.len = 32;
        write.set_meta(head, meta)?;
        Ok((cells, map, head))
    })?;
    for _ in 0..2 {
        store.write(OWNER, |w| round(w, &cells, map, head, repeats, mixed))?;
    }
    for counter in [
        &traffic.reads,
        &traffic.read_bytes,
        &traffic.writes,
        &traffic.write_bytes,
        &traffic.regions,
    ] {
        counter.set(0);
    }
    ALLOCS.set(0);
    TRACK.set(true);
    let start = std::time::Instant::now();
    let mut checksum = 0u64;
    let commands = 1000;
    for _ in 0..commands {
        checksum = checksum.wrapping_add(if mode == "query" {
            store.read(OWNER, |r| round(r, &cells, map, head, repeats, mixed))?
        } else {
            store.write(OWNER, |w| {
                std::hint::black_box(w.reclaim_step(8)?);
                let sum = round(w, &cells, map, head, repeats, mixed)?;
                if mode == "write" {
                    for c in &cells {
                        let mut value = c.get(w)?;
                        value.counter += 1;
                        c.set(w, value)?;
                    }
                }
                Ok(sum)
            })?
        });
    }
    let nanos = start.elapsed().as_nanos();
    TRACK.set(false);
    let counters = (
        ALLOCS.get(),
        traffic.reads.get(),
        traffic.read_bytes.get(),
        traffic.writes.get(),
        traffic.write_bytes.get(),
        traffic.regions.get(),
    );
    store.read(OWNER, |r| {
        for cell in &cells {
            let value = cell.get(r)?;
            assert_eq!(
                value.counter,
                if mode == "write" { commands as u64 } else { 0 }
            );
            assert_eq!(value.words, [17; 39]);
        }
        for i in 0..32 {
            assert_eq!(map.get(r, &i)?, Some(i));
        }
        assert_eq!(header(r, head)?, 17);
        Ok(())
    })?;
    println!(
        "{{\"heads\":{heads},\"repeats\":{repeats},\"mode\":\"{mode}\",\"mixed\":{mixed},\"commands\":{commands},\"checksum\":{checksum},\"nanos\":{nanos},\"allocations\":{},\"reads\":{},\"read_bytes\":{},\"writes\":{},\"write_bytes\":{},\"regions\":{}}}",
        counters.0, counters.1, counters.2, counters.3, counters.4, counters.5
    );
    Ok(())
}
fn main() -> Result<()> {
    for heads in [1, 16, 64, 128] {
        for repeats in [1, 8] {
            for mode in ["query", "update", "write"] {
                for mixed in [false, true] {
                    run(heads, repeats, mode, mixed)?;
                }
            }
        }
    }
    Ok(())
}
