mod facade { include!("allocation_facade_support.rs"); }
use super::*;

#[cfg(allocation_facade_failure)]
#[kani::proof]
fn negative_failed_resize_releases_old() { facade::failure_release_control(); }
#[cfg(allocation_facade_fast)]
#[kani::proof]
fn negative_fast_resize_loses_pointer() { facade::fast_pointer_control(); }
