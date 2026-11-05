mod facade { include!("allocation_facade_support.rs"); }
use super::*;

#[kani::proof]
fn direct_resize_heap() { facade::direct_resize_fast::<2, 1>(); }
#[kani::proof]
fn direct_resize_hinted() { facade::direct_resize_fast::<3, 2>(); }
#[kani::proof]
fn invalid_resize_heap() { facade::invalid_resize::<2, 1>(); }
#[kani::proof]
fn invalid_resize_hinted() { facade::invalid_resize::<3, 2>(); }
