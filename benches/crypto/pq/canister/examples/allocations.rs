//! Single-threaded allocation check for public N100 verification bodies.
//! This excludes Wire, host fixture reads and stack usage.
use cdk_rsx_crypto_pq_bench::check;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

struct Counting;
#[global_allocator]
static ALLOCATOR: Counting = Counting;
static CALLS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);

// SAFETY: bookkeeping does not allocate and the original arguments are
// forwarded unchanged. Default zeroed allocation and reallocation use alloc.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        BYTES.fetch_add(layout.size(), Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

fn main() {
    let dir = PathBuf::from(env::args_os().nth(1).expect("corpus directory"));
    for (scheme, prefix, stride, backends) in [
        (0, "ml", 3768, 4),
        (1, "lean", 5718, 3),
        (2, "slh", 7924, 3),
        (3, "xmss", 1966, 3),
    ] {
        let data = fs::read(dir.join(format!("{prefix}-distinct"))).unwrap();
        for backend in 0..backends {
            CALLS.store(0, Relaxed);
            BYTES.store(0, Relaxed);
            let report = check(scheme, backend, &data[..100 * stride]);
            let (calls, bytes) = (CALLS.load(Relaxed), BYTES.load(Relaxed));
            assert_eq!(report.checked, 100);
            assert_eq!(&report.verdicts[..], &[1; 100]);
            println!("{prefix} backend={backend} allocations={calls} bytes={bytes}");
            assert_eq!((calls, bytes), (1, 100), "only the returned verdicts");
        }
    }
}
