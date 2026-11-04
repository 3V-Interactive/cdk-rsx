mod spec { include!("slab_slot_support.rs"); }
use super::*;
use spec::transition;

#[kani::proof] #[kani::unwind(80)]
fn slab_bump_hinted() { transition::<3, 2>(false); }
#[kani::proof] #[kani::unwind(80)]
fn slab_reuse_hinted() { transition::<3, 2>(true); }
