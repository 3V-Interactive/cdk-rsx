#[kani::proof] #[kani::unwind(10)]
fn actual_raw_origin() {
    raw_origin();
    kani::cover!(true, "real allocated header-origin pointer through final owner drop");
}
#[kani::proof] #[kani::unwind(10)]
fn actual_append_live_prefix() {
    append_live(kani::any(), kani::any());
    kani::cover!(true, "live prefix and writable tail coexist on one allocation");
}
#[kani::proof] #[kani::unwind(10)]
fn actual_unpublished_cleanup() {
    cleanup_destination(kani::any());
    kani::cover!(true, "uninitialized failed destination rejoins initialized owner");
}
#[kani::proof] #[kani::unwind(10)]
fn actual_partial_initialization() {
    let count: u8 = kani::any::<u8>() % 4;
    initialized_prefix(count);
    kani::cover!(count == 0, "empty initialized prefix cleanup");
    kani::cover!(count == 1, "one initialized element cleanup");
    kani::cover!(count == 2, "two initialized elements cleanup");
    kani::cover!(count == 3, "complete initialization and final shared-owner cleanup");
}
