mod facade { include!("allocation_facade_support.rs"); }
use super::*;

#[kani::proof]
#[kani::unwind(80)]
fn invalid_resize_heap() { facade::invalid_resize::<2, 1>(); }
#[kani::proof]
#[kani::unwind(80)]
fn invalid_resize_hinted() { facade::invalid_resize::<3, 2>(); }
