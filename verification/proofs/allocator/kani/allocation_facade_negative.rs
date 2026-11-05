mod facade { include!("allocation_facade_support.rs"); }
use super::*;

#[cfg(allocation_facade_failure)]
#[kani::proof] #[kani::unwind(80)]
fn negative_failed_resize_releases_old() {
    let live = facade::failed_growth::<2, 1>();
    assert!(!live, "NEGATIVE_CONTROL_FACADE_FAILURE_RELEASED_OLD");
}
#[cfg(allocation_facade_fast_negative)]
#[kani::proof] #[kani::unwind(80)]
fn negative_fast_resize_loses_pointer() { facade::fast_pointer_control(); }
