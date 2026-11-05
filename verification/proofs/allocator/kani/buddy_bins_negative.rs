// Hinted policy predecessor negative; body is shared with ordinary Heap.
mod spec { include!("buddy_support.rs"); }
use super::*;
include!("buddy_bins_negative_support.rs");
#[kani::proof]
fn negative_link_preserves_old_head_predecessor() { negative_link::<3,2>(); }
