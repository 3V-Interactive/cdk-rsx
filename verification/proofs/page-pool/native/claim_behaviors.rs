//! Executed native reachability cases over the complete actual Pool algorithm.
//! FixedImage is a real owned backing that refuses expansion, not a search stub.
#[path="../../../../cdk-rsx/ver1/crates/cdk-rsx-platform/src/memory/page_pool.rs"]
mod page_pool;
use core::ops::Range;
use page_pool::{Backing, Config, Owner, Pool, PoolError, Run, PAGE_BYTES, ROOT_BYTES, HEADER_OFFSET};

struct FixedImage {
    bytes: Vec<u8>,
    growth_calls: usize,
    last_growth: usize,
    zero_calls: usize,
    zero_start: usize,
    zero_end: usize,
}
unsafe impl Backing for FixedImage {
    fn control_ptr(&self) -> *mut u8 { self.bytes.as_ptr().cast_mut() }
    fn pages(&self) -> usize { self.bytes.len() / PAGE_BYTES }
    fn grow_to(&mut self, pages: usize) -> bool {
        self.growth_calls += 1;
        self.last_growth = pages;
        false
    }
    unsafe fn zero(&mut self, bytes: Range<usize>) {
        self.zero_calls += 1;
        self.zero_start = bytes.start;
        self.zero_end = bytes.end;
        self.bytes[bytes].fill(0);
    }
}
fn image(pages: usize) -> FixedImage {
    FixedImage { bytes: vec![0xa5; pages * PAGE_BYTES], growth_calls: 0,
        last_growth: 0, zero_calls: 0, zero_start: 0, zero_end: 0 }
}
fn config(pages: usize, origin: usize) -> Config {
    Config { reserved_pages: 1, max_pages: pages, alignment_origin: origin, protected: None }
}
fn owned(bytes: &[u8], page: usize) -> u64 {
    let offset = HEADER_OFFSET + 64 + page / 32 * 8;
    let word = u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap());
    word >> (page % 32 * 2) & 3
}
fn candidate(bytes: &[u8], cfg: Config, start: usize, count: usize, alignment: usize) {
    let committed = bytes.len() / PAGE_BYTES;
    assert!(count > 0 && alignment.is_power_of_two() && start >= cfg.reserved_pages);
    assert!(start.checked_add(count).is_some_and(|end| end <= committed));
    let absolute = start.checked_add(cfg.alignment_origin).unwrap();
    assert_eq!(absolute % alignment, 0);
    assert!((start..start + count).all(|p| owned(bytes, p) == 0));
}
fn check_store_result(pool: Pool<FixedImage>, run: Run, start: usize, count: usize) {
    assert_eq!((run.start, run.count), (start, count));
    assert!(pool.validate().is_ok());
    let backing = pool.into_backing();
    assert_eq!(backing.growth_calls, 0);
    assert_eq!((backing.zero_calls, backing.zero_start, backing.zero_end),
               (1, start * PAGE_BYTES, (start + count) * PAGE_BYTES));
    assert!(backing.bytes[..ROOT_BYTES].iter().all(|&v| v == 0xa5));
    assert!(backing.bytes[start * PAGE_BYTES..(start + count) * PAGE_BYTES].iter().all(|&v| v == 0));
    assert_eq!(backing.bytes[PAGE_BYTES], 0xa5);
}
fn fragmented_and_adjacent() {
    let cfg = config(8, 0);
    let mut pool = unsafe { Pool::initialize(image(8), cfg) }.unwrap();
    let a = pool.claim(Owner::Runtime, 1, 1).unwrap();
    let b = pool.claim(Owner::Runtime, 1, 1).unwrap();
    let c = pool.claim(Owner::Runtime, 1, 1).unwrap();
    let d = pool.claim(Owner::Runtime, 2, 1).unwrap();
    let e = pool.claim(Owner::Runtime, 1, 1).unwrap();
    assert_eq!((a.start,b.start,c.start,d.start,e.start), (1,2,3,4,6));
    unsafe { pool.release(Owner::Runtime, a).unwrap(); pool.release(Owner::Runtime, d).unwrap(); }
    assert_eq!(pool.containing(Owner::Runtime,2).unwrap().count,1);
    assert_eq!(pool.containing(Owner::Runtime,3).unwrap().count,1);
    let backing = pool.into_backing();
    candidate(&backing.bytes,cfg,4,2,1);
    assert_eq!((owned(&backing.bytes,1),owned(&backing.bytes,2),owned(&backing.bytes,3)),(0,1,1));
    let mut pool = unsafe { Pool::attach(backing,cfg) };
    let run = pool.claim(Owner::Store,2,1).unwrap();
    check_store_result(pool,run,4,2);
}
// A used+2 skip would miss the only fitting interval and falsely exhaust.
fn occupied_then_only_final_fit() {
    let cfg = config(5,0);
    let mut pool = unsafe { Pool::initialize(image(5),cfg) }.unwrap();
    let first = pool.claim(Owner::Runtime,1,1).unwrap();
    assert_eq!(pool.claim(Owner::Runtime,1,1).unwrap().start,2);
    unsafe { pool.release(Owner::Runtime,first).unwrap(); }
    let backing = pool.into_backing();
    candidate(&backing.bytes,cfg,3,2,1);
    assert_eq!((owned(&backing.bytes,1),owned(&backing.bytes,2)),(0,1));
    let mut pool = unsafe { Pool::attach(backing,cfg) };
    let run = pool.claim(Owner::Store,2,1).unwrap();
    check_store_result(pool,run,3,2);
}

fn final_fit_with_origin() {
    let cfg = config(8,2);
    let mut pool = unsafe { Pool::initialize(image(8),cfg) }.unwrap();
    assert_eq!(pool.claim(Owner::Runtime,5,1).unwrap().start,1);
    let backing = pool.into_backing();
    candidate(&backing.bytes,cfg,6,2,4);
    let mut pool = unsafe { Pool::attach(backing,cfg) };
    let run = pool.claim(Owner::Store,2,4).unwrap();
    check_store_result(pool,run,6,2);
}
fn crossed_owner_word() {
    let cfg = config(34,1);
    let mut pool = unsafe { Pool::initialize(image(34),cfg) }.unwrap();
    assert_eq!(pool.claim(Owner::Runtime,30,1).unwrap().start,1);
    let backing = pool.into_backing();
    candidate(&backing.bytes,cfg,31,2,2);
    let mut pool = unsafe { Pool::attach(backing,cfg) };
    let run = pool.claim(Owner::Store,2,2).unwrap();
    check_store_result(pool,run,31,2);
}
fn overflow_and_growth_refusal() {
    let cfg = config(2,usize::MAX);
    let mut pool = unsafe { Pool::initialize(image(2),cfg) }.unwrap();
    assert_eq!(pool.claim(Owner::Runtime,1,1),Err(PoolError::Exhausted));
    assert_eq!(pool.into_backing().growth_calls,0);
    let cfg = config(2,0);
    let mut pool = unsafe { Pool::initialize(image(1),cfg) }.unwrap();
    assert_eq!(pool.claim(Owner::Runtime,1,1),Err(PoolError::Exhausted));
    assert_eq!(pool.committed_pages(),1);
    assert!(pool.validate().is_ok());
    let backing = pool.into_backing();
    assert_eq!((backing.growth_calls,backing.last_growth),(1,2));
    // A free logical page still exists: provider refusal is not proof of no space.
    assert_eq!(owned(&backing.bytes,1),0);
}
fn main() {
    assert_eq!(usize::BITS,64);
    fragmented_and_adjacent(); occupied_then_only_final_fit();
    final_fit_with_origin(); crossed_owner_word();
    overflow_and_growth_refusal();
    println!("CLAIM_COMPLETENESS_NATIVE_OK");
}
