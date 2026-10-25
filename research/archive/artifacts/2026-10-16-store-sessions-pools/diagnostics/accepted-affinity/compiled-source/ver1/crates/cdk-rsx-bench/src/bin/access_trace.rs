//! Native scoped-application diagnostic, not an IC instruction benchmark.
//!
//! The identical harness can run against the baseline and optimized Store. Both
//! storage tiers use VecMemory, so reads include lending and do not measure IC
//! stable copies or physical page faults. Every sample includes one actor scope;
//! setup, verification, stats and output are excluded. Store remains open, so
//! location caches are warm and each new scope gets fresh access caches.
#[path = "../counting.rs"]
mod counting;

use cdk_rsx_store::binding::{Access, Actor, Memory, MutAccess};
use cdk_rsx_store::collections::{
    log::AppendLog,
    map::Map,
    sequence::{Deque, HistoryRing},
};
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::{
    Bindings, HybridMemory, MemoryContract, Persistent, Result, Storage, Store, StoreWrite,
    VecMemory,
};
use counting::{CountingMemory, Counts, Meter};
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::ops::Bound;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

struct DiagnosticAllocator;
#[global_allocator]
static ALLOCATOR: DiagnosticAllocator = DiagnosticAllocator;
static ACTIVE: AtomicBool = AtomicBool::new(false);
static ALLOCATIONS: AtomicU64 = AtomicU64::new(0);
static ALLOCATED_BYTES: AtomicU64 = AtomicU64::new(0);
static DEALLOCATIONS: AtomicU64 = AtomicU64::new(0);
static REALLOCATIONS: AtomicU64 = AtomicU64::new(0);
static REALLOCATED_BYTES: AtomicU64 = AtomicU64::new(0);

unsafe impl GlobalAlloc for DiagnosticAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the native allocator receives the original valid request.
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() && ACTIVE.load(Ordering::Relaxed) {
            ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
            ALLOCATED_BYTES.fetch_add(layout.size() as u64, Ordering::Relaxed);
        }
        pointer
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the native allocator receives the original valid request.
        let pointer = unsafe { System.alloc_zeroed(layout) };
        if !pointer.is_null() && ACTIVE.load(Ordering::Relaxed) {
            ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
            ALLOCATED_BYTES.fetch_add(layout.size() as u64, Ordering::Relaxed);
        }
        pointer
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        if ACTIVE.load(Ordering::Relaxed) {
            DEALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        }
        // SAFETY: all allocations use System with their original layouts.
        unsafe { System.dealloc(pointer, layout) }
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: forward the original allocation and requested new size.
        let result = unsafe { System.realloc(pointer, layout, size) };
        if !result.is_null() && ACTIVE.load(Ordering::Relaxed) {
            REALLOCATIONS.fetch_add(1, Ordering::Relaxed);
            REALLOCATED_BYTES.fetch_add(size as u64, Ordering::Relaxed);
        }
        result
    }
}

mod data {
    use super::*;
    pub mod memory {
        use super::*;
        pub mod v1 {
            use super::*;
            #[derive(Persistent, MemoryContract)]
            pub struct Memory {
                pub(in super::super) map: Map<u64, u64>,
                pub(in super::super) queue: Deque<u64>,
                pub(in super::super) ring: HistoryRing<u64>,
                pub(in super::super) log: AppendLog<u64>,
            }
            #[derive(Clone, Copy, Persistent)]
            #[persistent(transparent)]
            pub struct MemoryHandle {
                pub(in super::super) inner: ModuleRef<Memory>,
            }
            pub fn new(tx: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
                Ok(MemoryHandle {
                    inner: ModuleRef::new_in(tx, storage, |tx| {
                        Ok(Memory {
                            map: Map::new(tx)?,
                            queue: Deque::new(tx)?,
                            ring: HistoryRing::new(tx, 64)?,
                            log: AppendLog::new(tx)?,
                        })
                    })?,
                })
            }
        }
        pub use v1 as current;
    }
    use memory::current as Mem;
    #[derive(Bindings)]
    pub struct Data {
        memory: Memory<Mem::Memory>,
    }
    impl<A: Access> DataView<'_, A> {
        pub fn scan(&self, start: u64, count: usize, keys_only: bool) -> Result<u64> {
            let mut cursor = self.memory.map()?.cursor(Bound::Included(&start))?;
            let mut checksum = 0_u64;
            for _ in 0..count {
                if keys_only {
                    checksum =
                        checksum.wrapping_add(cursor.next_key()?.expect("complete key scan"));
                } else {
                    let (key, value) = cursor.next()?.expect("complete entry scan");
                    checksum = checksum.wrapping_add(key).wrapping_add(value);
                }
            }
            Ok(checksum)
        }
        pub fn queue_page(&self, start: u64, count: usize) -> Result<u64> {
            let page = self.memory.queue()?.read_page(start, count)?;
            assert_eq!(page.len(), count);
            Ok(page.into_iter().sum())
        }
        pub fn queue_len(&self) -> Result<u64> {
            self.memory.queue()?.len()
        }
        pub fn log_len(&self) -> Result<u64> {
            self.memory.log()?.len()
        }
    }
    impl<A: MutAccess> DataView<'_, A> {
        pub fn fill_map(&self, keys: &[u64]) -> Result<()> {
            let map = self.memory.map()?;
            for &key in keys {
                map.put(key * 2, key * 3)?;
            }
            Ok(())
        }
        pub fn push_queue(&self, values: std::ops::Range<u64>) -> Result<u64> {
            let queue = self.memory.queue()?;
            let mut checksum = 0;
            for value in values {
                queue.push_back(value)?;
                checksum += value;
            }
            Ok(checksum)
        }
        pub fn pop_queue(&self, count: usize) -> Result<u64> {
            let queue = self.memory.queue()?;
            let mut checksum = 0;
            for _ in 0..count {
                checksum += queue.pop_front()?.expect("pop populated queue");
            }
            Ok(checksum)
        }
        pub fn append_log(&self, values: std::ops::Range<u64>) -> Result<u64> {
            let log = self.memory.log()?;
            let mut checksum = 0;
            for value in values {
                checksum += log.append(value)?;
            }
            Ok(checksum)
        }
        pub fn prune_log(&self, before: u64, count: usize) -> Result<u64> {
            Ok(self.memory.log()?.prune_before(before, count)?.removed as u64)
        }
        pub fn push_ring(&self, values: std::ops::Range<u64>) -> Result<u64> {
            let ring = self.memory.ring()?;
            let mut checksum = 0;
            for value in values {
                checksum += ring.push(value)?;
            }
            Ok(checksum)
        }
    }
}

#[derive(Persistent)]
struct Root {
    data: data::memory::v1::MemoryHandle,
}
impl MemoryContract for Root {
    const VERSION: u32 = 1;
}
#[derive(Bindings)]
struct Services {
    data: data::Data,
}
type Backing = HybridMemory<CountingMemory<VecMemory>, CountingMemory<VecMemory>>;
type App = Actor<Root, Services>;

struct Fixture {
    store: Store<Backing>,
    actor: App,
    retained: Meter,
    stable: Meter,
    placement: &'static str,
}
impl Fixture {
    fn new(storage: Storage) -> Result<Self> {
        let (retained_memory, retained) = CountingMemory::new();
        let (stable_memory, stable) = CountingMemory::new();
        let mut store = Store::format(HybridMemory::new(retained_memory, stable_memory))?;
        let root = Module::create(&mut store, |tx| {
            Ok(Root {
                data: data::memory::v1::new(tx, storage)?,
            })
        })?;
        let actor = Actor::bind(&store, root, |_, saved| {
            Ok(Services {
                data: data::Data::bind(saved.data),
            })
        })?;
        Ok(Self {
            store,
            actor,
            retained,
            stable,
            placement: if storage == Storage::Retained {
                "retained"
            } else {
                "stable"
            },
        })
    }
    fn sample(
        &mut self,
        name: &str,
        operations: usize,
        f: impl FnOnce(&mut Store<Backing>, &App) -> Result<u64>,
    ) -> u64 {
        let before = self.store.stats().unwrap();
        self.retained.reset();
        self.stable.reset();
        for counter in [
            &ALLOCATIONS,
            &ALLOCATED_BYTES,
            &DEALLOCATIONS,
            &REALLOCATIONS,
            &REALLOCATED_BYTES,
        ] {
            counter.store(0, Ordering::Relaxed);
        }
        ACTIVE.store(true, Ordering::Relaxed);
        let result = black_box(f(&mut self.store, &self.actor));
        ACTIVE.store(false, Ordering::Relaxed);
        let checksum = result.expect("diagnostic operation failed");
        let retained = self.retained.snapshot();
        let stable = self.stable.snapshot();
        let after = self.store.stats().unwrap();
        println!(
            "{},{name},{operations},{},{},{},{},{},{},{},{},{},{},{},{}",
            self.placement,
            counts_csv(retained),
            counts_csv(stable),
            ALLOCATIONS.load(Ordering::Relaxed),
            ALLOCATED_BYTES.load(Ordering::Relaxed),
            DEALLOCATIONS.load(Ordering::Relaxed),
            REALLOCATIONS.load(Ordering::Relaxed),
            REALLOCATED_BYTES.load(Ordering::Relaxed),
            after.allocated_blocks as i128 - before.allocated_blocks as i128,
            after.allocated_bytes as i128 - before.allocated_bytes as i128,
            before.allocated_bytes,
            after.allocated_bytes,
            checksum
        );
        checksum
    }
}

fn counts_csv(counts: Counts) -> String {
    format!(
        "{},{},{},{},{},{}",
        counts.reads,
        counts.read_bytes,
        counts.writes,
        counts.write_bytes,
        counts.growths,
        counts.grown_bytes
    )
}
fn sum(start: u64, count: u64) -> u64 {
    count * (start * 2 + count - 1) / 2
}

fn map_traces(storage: Storage) -> Result<()> {
    let mut fixture = Fixture::new(storage)?;
    let mut keys = (0..100_000_u64).collect::<Vec<_>>();
    let mut random = 0x5eed_2026_1016_u64;
    for index in (1..keys.len()).rev() {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        keys.swap(index, random as usize % (index + 1));
    }
    for batch in keys.chunks(512) {
        fixture
            .actor
            .update(&mut fixture.store, |app| app.data().fill_map(batch))?;
    }
    for (start, count, label) in [
        (50_000, 32, "mid32"),
        (50_000, 128, "mid128"),
        (0, 100_000, "full100k"),
    ] {
        for keys_only in [false, true] {
            let name = format!(
                "map_{}_{}",
                if keys_only { "keys" } else { "entries" },
                label
            );
            let checksum = fixture.sample(&name, count, |store, actor| {
                actor.read(store, |app| app.data().scan(start * 2, count, keys_only))
            });
            assert_eq!(
                checksum,
                sum(start, count as u64) * if keys_only { 2 } else { 5 }
            );
        }
    }
    Ok(())
}

fn sequence_traces(storage: Storage) -> Result<()> {
    let mut fixture = Fixture::new(storage)?;
    fixture
        .actor
        .update(&mut fixture.store, |app| app.data().push_queue(0..1))?;
    assert_eq!(
        fixture.sample("queue_push_existing_chunk", 1, |store, actor| actor
            .update(store, |app| app.data().push_queue(1..2))),
        1
    );
    fixture
        .actor
        .update(&mut fixture.store, |app| app.data().push_queue(2..16))?;
    assert_eq!(
        fixture.sample("queue_push_chunk_rollover", 1, |store, actor| actor
            .update(store, |app| app.data().push_queue(16..17))),
        16
    );
    fixture
        .actor
        .update(&mut fixture.store, |app| app.data().push_queue(17..160))?;
    for (start, count, label) in [
        (0, 8, "within_chunk8"),
        (12, 32, "cross_chunk32"),
        (12, 128, "cross_chunk128"),
    ] {
        assert_eq!(
            fixture.sample(&format!("queue_page_{label}"), count, |store, actor| actor
                .read(store, |app| app.data().queue_page(start, count))),
            sum(start, count as u64)
        );
    }
    fixture
        .actor
        .update(&mut fixture.store, |app| app.data().pop_queue(15))?;
    assert_eq!(
        fixture.sample("queue_pop_free_chunk", 1, |store, actor| actor
            .update(store, |app| app.data().pop_queue(1))),
        15
    );
    assert_eq!(
        fixture.sample("queue_pop_existing_chunk", 1, |store, actor| actor
            .update(store, |app| app.data().pop_queue(1))),
        16
    );
    assert_eq!(
        fixture.sample("queue_drain_remaining", 143, |store, actor| actor
            .update(store, |app| app.data().pop_queue(143))),
        sum(17, 143)
    );
    assert_eq!(
        fixture
            .actor
            .read(&fixture.store, |app| app.data().queue_len())?,
        0
    );
    assert_eq!(
        fixture.sample("queue_refill_after_drain160", 160, |store, actor| actor
            .update(store, |app| app.data().push_queue(0..160))),
        sum(0, 160)
    );
    assert_eq!(
        fixture
            .actor
            .read(&fixture.store, |app| app.data().queue_page(0, 160))?,
        sum(0, 160)
    );

    fixture
        .actor
        .update(&mut fixture.store, |app| app.data().append_log(0..160))?;
    assert_eq!(
        fixture.sample("log_prune32", 32, |store, actor| actor
            .update(store, |app| app.data().prune_log(32, 32))),
        32
    );
    assert_eq!(
        fixture.sample("log_prune_remaining128", 128, |store, actor| actor
            .update(store, |app| app.data().prune_log(160, 128))),
        128
    );
    assert_eq!(
        fixture
            .actor
            .read(&fixture.store, |app| app.data().log_len())?,
        0
    );
    assert_eq!(
        fixture.sample("log_refill_after_drain160", 160, |store, actor| actor
            .update(store, |app| app.data().append_log(160..320))),
        sum(160, 160)
    );

    fixture
        .actor
        .update(&mut fixture.store, |app| app.data().push_ring(0..64))?;
    assert_eq!(
        fixture.sample("ring_overwrite_existing", 1, |store, actor| actor
            .update(store, |app| app.data().push_ring(64..65))),
        64
    );
    assert_eq!(
        fixture.sample("ring_overwrite32", 32, |store, actor| actor
            .update(store, |app| app.data().push_ring(65..97))),
        sum(65, 32)
    );
    Ok(())
}

fn main() -> Result<()> {
    println!(
        "storage,case,operations,retained_reads,retained_read_bytes,retained_writes,retained_write_bytes,retained_growths,retained_grown_bytes,stable_reads,stable_read_bytes,stable_writes,stable_write_bytes,stable_growths,stable_grown_bytes,allocations,allocated_bytes,deallocations,reallocations,reallocated_bytes,allocated_blocks_delta,allocated_bytes_delta,allocated_bytes_before,allocated_bytes_after,checksum"
    );
    for storage in [Storage::Retained, Storage::Stable] {
        map_traces(storage)?;
        sequence_traces(storage)?;
    }
    Ok(())
}
