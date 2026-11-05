mod facade { include!("allocation_facade_support.rs"); }
use super::*;

#[cfg(allocation_facade_failure)]
#[kani::proof]
fn negative_failed_resize_releases_old() { facade::failure_release_control(); }
#[cfg(allocation_facade_copy)]
#[kani::proof]
fn negative_resize_omits_copy() { facade::copied_prefix_control(); }
