mod facade { include!("allocation_facade_support.rs"); }
use super::*;

#[cfg(allocation_facade_growth)]
#[kani::proof] #[kani::unwind(80)]
fn failed_growth_heap() { facade::failed_growth::<2, 1>(); }
#[cfg(allocation_facade_growth)]
#[kani::proof] #[kani::unwind(80)]
fn failed_growth_hinted() { facade::failed_growth::<3, 2>(); }
#[cfg(allocation_facade_fast)]
#[kani::proof] #[kani::unwind(80)]
fn direct_resize_heap() { facade::direct_resize_fast::<2, 1>(); }
#[cfg(allocation_facade_fast)]
#[kani::proof] #[kani::unwind(80)]
fn direct_resize_hinted() { facade::direct_resize_fast::<3, 2>(); }
#[cfg(allocation_facade_invalid)]
#[kani::proof] #[kani::unwind(80)]
fn invalid_resize_heap() { facade::invalid_resize::<2, 1>(); }
#[cfg(allocation_facade_invalid)]
#[kani::proof] #[kani::unwind(80)]
fn invalid_resize_hinted() { facade::invalid_resize::<3, 2>(); }
