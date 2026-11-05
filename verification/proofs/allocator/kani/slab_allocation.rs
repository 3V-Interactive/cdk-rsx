mod spec { include!("slab_allocation_support.rs"); }
use super::*;

#[kani::proof] #[kani::unwind(80)]
fn partial_bump_heap_class0() { spec::transition::<2, 1, 0>(false); }
#[kani::proof] #[kani::unwind(80)]
fn partial_reuse_heap_class0() { spec::transition::<2, 1, 0>(true); }
#[kani::proof] #[kani::unwind(80)]
fn partial_bump_hinted_class0() { spec::transition::<3, 2, 0>(false); }
#[kani::proof] #[kani::unwind(80)]
fn partial_reuse_hinted_class0() { spec::transition::<3, 2, 0>(true); }
#[kani::proof] #[kani::unwind(80)]
fn partial_bump_heap_class15() { spec::transition::<2, 1, 15>(false); }
#[kani::proof] #[kani::unwind(80)]
fn partial_reuse_heap_class15() { spec::transition::<2, 1, 15>(true); }
#[kani::proof] #[kani::unwind(80)]
fn partial_bump_hinted_class15() { spec::transition::<3, 2, 15>(false); }
#[kani::proof] #[kani::unwind(80)]
fn partial_reuse_hinted_class15() { spec::transition::<3, 2, 15>(true); }
#[kani::proof] #[kani::unwind(80)]
fn chain_heap() { spec::chain_witness::<2, 1>(); }
#[kani::proof] #[kani::unwind(80)]
fn chain_hinted() { spec::chain_witness::<3, 2>(); }
