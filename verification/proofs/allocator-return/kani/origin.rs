use super::*;
// Native64 fixed-offset witness for the exact pointer-body import. Allocation
// failure and global Rust/IC provenance are outside this conditional observation.
fn actual_origin() -> bool {
    let layout = Layout::from_size_align(PAGE, PAGE).unwrap();
    let raw = unsafe { std::alloc::alloc(layout) };
    assert!(!raw.is_null() && raw.addr().is_multiple_of(PAGE));
    let low: bool = kani::any();
    let block = unsafe { raw.add(if low { 512 } else { 32768 }) };
    let correct = page_base(block).cast::<u8>() == raw;
    assert!(correct, "actual lower/upper pointer recovers the exact native page");
    kani::cover!(low, "same full owned page origin after lower span offset");
    kani::cover!(!low, "same full owned page origin after upper span offset");
    unsafe { std::alloc::dealloc(raw, layout) };
    correct
}
#[kani::proof] #[kani::unwind(4)]
fn origin() { assert!(actual_origin()); }
#[kani::proof] #[kani::unwind(4)]
fn origin_negative() {
    let correct = actual_origin();
    assert!(!correct, "NEGATIVE_CONTROL_ALLOCATOR_RETURN_PAGE_ORIGIN");
}
