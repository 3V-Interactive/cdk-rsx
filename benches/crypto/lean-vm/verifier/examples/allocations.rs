//! Single-threaded native allocation probe. Never linked into the canister.
//! The system allocator may reserve more than these requested layout sizes.
use lean_vm_verifier::{GUEST_BYTES, MAX_CLAIMS, MAX_PROOF_BYTES, Opening, Verifier};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    env, fs,
    path::Path,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

struct Counting;
#[global_allocator]
static ALLOCATOR: Counting = Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static REQUESTED: AtomicUsize = AtomicUsize::new(0);
static LARGEST: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);

fn allocated(size: usize) {
    REQUESTED.fetch_add(size, Relaxed);
    LARGEST.fetch_max(size, Relaxed);
    CALLS.fetch_add(1, Relaxed);
    let live = LIVE.fetch_add(size, Relaxed);
    PEAK.fetch_max(live.wrapping_add(size), Relaxed);
}

// SAFETY: every operation forwards the original pointer, size and layout
// unchanged to System. Bookkeeping uses only nonallocating atomic operations.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            allocated(layout.size());
        }
        p
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            allocated(layout.size());
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(p, layout) }
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let next = unsafe { System.realloc(p, layout, size) };
        if !next.is_null() {
            LIVE.fetch_sub(layout.size(), Relaxed);
            allocated(size);
        }
        next
    }
}

fn measure<T>(label: &str, f: impl FnOnce() -> T) -> T {
    let before = LIVE.load(Relaxed);
    PEAK.store(before, Relaxed);
    REQUESTED.store(0, Relaxed);
    LARGEST.store(0, Relaxed);
    CALLS.store(0, Relaxed);
    let result = f();
    let calls = CALLS.load(Relaxed);
    let total = REQUESTED.load(Relaxed);
    let largest = LARGEST.load(Relaxed);
    let peak = PEAK.load(Relaxed) - before;
    let retained = LIVE.load(Relaxed) - before;
    println!(
        "{label} alloc_or_realloc={calls} peak_extra_bytes={peak} retained_extra_bytes={retained} requested_bytes={total} largest_bytes={largest}"
    );
    result
}

fn read(path: &Path, max: usize) -> Vec<u8> {
    assert!(fs::metadata(path).unwrap().len() <= max as u64);
    fs::read(path).unwrap()
}

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let [directory, batches @ ..] = args.as_slice() else {
        panic!("usage: allocations FIXTURES N...")
    };
    let dir = Path::new(directory);
    let guest = read(&dir.join("guest.deflate"), GUEST_BYTES);
    let v = measure("prepare", || Verifier::prepare(&guest).unwrap());
    let mut storage = vec![u64::MAX; Opening::BYTES / 8];
    let mut opening = Opening::from_bytes(bytemuck::cast_slice_mut(&mut storage)).unwrap();
    for batch in batches {
        let n: usize = batch.parse().unwrap();
        assert!((1..=MAX_CLAIMS).contains(&n));
        let input = dir.join(n.to_string());
        let expected = read(&input.join("expected.bin"), 17 + 72 * n);
        assert_eq!(expected.len(), 17 + 72 * n);
        let proof = read(&input.join("proof.bin"), MAX_PROOF_BYTES);
        measure(batch, || v.verify(&expected, &proof).unwrap());
        measure(&format!("{batch}/loan"), || {
            v.verify_with(&expected, &proof, Some(&mut opening))
                .unwrap()
        });
    }
}
