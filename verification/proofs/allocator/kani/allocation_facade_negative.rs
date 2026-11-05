mod facade { include!("allocation_facade_support.rs"); }
use super::*;

#[cfg(allocation_facade_failure)]
#[kani::proof] #[kani::unwind(80)]
fn negative_failed_resize_skips_provider() {
    let attempts = facade::failed_growth::<2, 1>();
    assert!(attempts == 0, "NEGATIVE_CONTROL_FACADE_FAILED_REPLACEMENT_SKIPPED");
}
#[cfg(allocation_facade_fast_negative)]
#[kani::proof] #[kani::unwind(80)]
fn negative_fast_resize_loses_pointer() { facade::fast_pointer_control(); }
