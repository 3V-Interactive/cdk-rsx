// Ordinary policy predecessor negative; no copied bin algorithm.
mod spec { include!("buddy_support.rs"); }
use super::*;
include!("buddy_bins_negative_support.rs");
#[kani::proof]
fn negative_heap_link_preserves_old_head_predecessor() { negative_link::<2,1>(); }
