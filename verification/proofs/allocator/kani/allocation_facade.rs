mod facade { include!("allocation_facade_support.rs"); }
use super::*;

#[kani::proof]
#[kani::unwind(80)]
fn failed_growth_heap() { facade::failed_growth::<2, 1>(); }
