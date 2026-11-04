mod spec { include!("slab_slot_support.rs"); }
use super::*;
use spec::transition;

#[kani::proof] #[kani::unwind(80)]
fn slab_bump_heap() { transition::<2, 1>(false); }
#[kani::proof] #[kani::unwind(80)]
fn slab_reuse_heap() { transition::<2, 1>(true); }
