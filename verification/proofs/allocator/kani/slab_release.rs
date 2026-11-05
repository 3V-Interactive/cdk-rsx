mod spec { include!("slab_release_support.rs"); }
use super::*;

#[kani::proof] #[kani::unwind(80)]
fn nonfinal_heap_class0() { spec::transition::<2, 1, 0>(); }
#[kani::proof] #[kani::unwind(80)]
fn nonfinal_hinted_class0() { spec::transition::<3, 2, 0>(); }
#[kani::proof] #[kani::unwind(80)]
fn nonfinal_heap_class15() { spec::transition::<2, 1, 15>(); }
#[kani::proof] #[kani::unwind(80)]
fn nonfinal_hinted_class15() { spec::transition::<3, 2, 15>(); }
