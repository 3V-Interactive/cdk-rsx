//! Native raw-Store diagnostic: logical backing requests and transient allocations.
//! Not an IC instruction benchmark. Uses the native System allocator, not the
//! canister RuntimeAllocator. Counts complete Store read/write scopes, excluding
//! Store opening, construction, verification and output formatting.
//! The Store stays open: its location caches are warm; per-scope caches are fresh.
//! Allocation bytes are requested sizes, not live bytes. Reallocation bytes are
//! requested new sizes, not measured copied bytes. Logical reads include lending.
#[path = "../counting.rs"]
mod counting;

use cdk_rsx_store::collections::{cell::Cell, map::Map, sequence::Deque};
use cdk_rsx_store::{OwnerId, Result, Store};
use counting::{CountingMemory, Meter};
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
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
        // SAFETY: Forward the caller's unchanged valid allocation request.
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() && ACTIVE.load(Ordering::Relaxed) {
            ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
            ALLOCATED_BYTES.fetch_add(layout.size() as u64, Ordering::Relaxed);
        }
        p
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: Forward the caller's unchanged valid allocation request.
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() && ACTIVE.load(Ordering::Relaxed) {
            ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
            ALLOCATED_BYTES.fetch_add(layout.size() as u64, Ordering::Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        if ACTIVE.load(Ordering::Relaxed) {
            DEALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        }
        // SAFETY: All allocations are delegated to System with unchanged layout.
        unsafe { System.dealloc(p, layout) }
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: Forward the caller's valid pointer/layout and requested size.
        let result = unsafe { System.realloc(p, layout, size) };
        if !result.is_null() && ACTIVE.load(Ordering::Relaxed) {
            REALLOCATIONS.fetch_add(1, Ordering::Relaxed);
            REALLOCATED_BYTES.fetch_add(size as u64, Ordering::Relaxed);
        }
        result
    }
}

fn sample(name: &str, operations: u64, meter: &Meter, f: impl FnOnce() -> Result<u64>) -> u64 {
    meter.reset();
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
    let result = black_box(f());
    ACTIVE.store(false, Ordering::Relaxed);
    let value = result.expect("diagnostic operation failed");
    let counts = meter.snapshot();
    assert_eq!(counts.growths, 0, "setup must provide all backing capacity");
    println!(
        "{name},{operations},{},{},{},{},{},{},{},{},{}",
        counts.reads,
        counts.read_bytes,
        counts.writes,
        counts.write_bytes,
        ALLOCATIONS.load(Ordering::Relaxed),
        ALLOCATED_BYTES.load(Ordering::Relaxed),
        DEALLOCATIONS.load(Ordering::Relaxed),
        REALLOCATIONS.load(Ordering::Relaxed),
        REALLOCATED_BYTES.load(Ordering::Relaxed),
    );
    value
}

fn main() {
    const OWNER: OwnerId = OwnerId(1);
    let (memory, meter) = CountingMemory::new();
    let mut store = Store::format(memory).unwrap();
    let (cell, deque, map) = store
        .write(OWNER, |tx| {
            let cell = Cell::new(tx, 1_u64)?;
            let deque = Deque::<u64>::new(tx)?;
            deque.push_back(tx, 1)?;
            Ok((cell, deque, Map::<u64, u64>::new(tx)?))
        })
        .unwrap();
    for start in (0..10_000).step_by(512) {
        store
            .write(OWNER, |tx| {
                for key in start..(start + 512).min(10_000) {
                    map.put(tx, key, key)?;
                }
                Ok(())
            })
            .unwrap();
    }
    println!(
        "case,operations,reads,read_bytes,writes,write_bytes,allocations,allocated_bytes,deallocations,reallocations,reallocated_bytes"
    );
    sample("empty_read_scope", 1, &meter, || {
        store.read(OWNER, |_| Ok(0))
    });
    sample("empty_write_scope", 1, &meter, || {
        store.write(OWNER, |_| Ok(0))
    });
    assert_eq!(
        sample("cell_get_u64", 1, &meter, || store
            .read(OWNER, |r| cell.get(r))),
        1
    );
    assert_eq!(
        sample("cell_get_u64_batch32", 32, &meter, || {
            store.read(OWNER, |read| {
                let mut sum = 0;
                for _ in 0..32 {
                    sum += cell.get(read)?;
                }
                Ok(sum)
            })
        }),
        32
    );
    sample("cell_set_u64_existing_capacity", 1, &meter, || {
        store.write(OWNER, |tx| {
            cell.set(tx, 2)?;
            Ok(0)
        })
    });
    assert_eq!(store.read(OWNER, |r| cell.get(r)).unwrap(), 2);
    sample("deque_push_u64_existing_chunk", 1, &meter, || {
        store.write(OWNER, |tx| {
            deque.push_back(tx, 2)?;
            Ok(0)
        })
    });
    assert_eq!(store.read(OWNER, |r| deque.get(r, 1)).unwrap(), Some(2));
    assert_eq!(
        sample("deque_get_u64_batch32", 32, &meter, || {
            store.read(OWNER, |read| {
                let mut sum = 0;
                for index in 0..32 {
                    sum += deque.get(read, index % 2)?.unwrap();
                }
                Ok(sum)
            })
        }),
        48
    );
    assert_eq!(
        sample("map_get_10k_single", 1, &meter, || {
            store.read(OWNER, |r| Ok(map.get(r, &5000)?.unwrap()))
        }),
        5000
    );
    let probes: [u64; 32] = std::array::from_fn(|i| (i as u64 * 313 + 17) % 10_000);
    let expected: u64 = probes.iter().sum();
    assert_eq!(
        sample("map_get_10k_batch32", 32, &meter, || {
            store.read(OWNER, |r| {
                let mut sum = 0;
                for key in probes {
                    sum += map.get(r, &key)?.unwrap();
                }
                Ok(sum)
            })
        }),
        expected
    );
    sample("map_replace_10k_u64", 1, &meter, || {
        store.write(OWNER, |tx| {
            map.put(tx, 5000, 55)?;
            Ok(0)
        })
    });
    assert_eq!(store.read(OWNER, |r| map.get(r, &5000)).unwrap(), Some(55));
}
