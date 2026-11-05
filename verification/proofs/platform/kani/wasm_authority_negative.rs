use super::*;
use page_pool::Backing;

#[cfg(wasm_authority_stale)]
#[kani::proof]
fn negative_receiver_pure_observation() {
    primitive::initialize(481, false);
    let mut first = large::backing();
    let second = large::backing();
    let previous = second.pages();
    assert!(first.grow_to(previous + 1));
    assert!(first.pages() == previous + 1);
    assert!(second.pages() == previous, "NEGATIVE_CONTROL_WASM_RECEIVER_PURE_COUNT");
}

#[cfg(wasm_authority_failed)]
#[kani::proof]
fn negative_failed_growth_committed() {
    primitive::initialize(481, false);
    let mut first = large::backing();
    let mut second = large::backing();
    let previous = first.pages();
    assert!(first.grow_to(previous + 1));
    primitive::set_failure(true);
    assert!(!second.grow_to(previous + 2));
    assert!(first.pages() == previous + 1);
    assert!(second.pages() == previous + 2, "NEGATIVE_CONTROL_WASM_FAILED_GROW_COMMITTED");
}
