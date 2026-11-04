use super::*;
mod spec { include!("buddy_support.rs"); }

#[kani::proof]
#[kani::unwind(10)]
fn negative_coalesced_leaf_stays_free() {
    // Seven right siblings partition the rest of the upper half-page. Releasing
    // its first minimum block consumes all seven and publishes one order7 node.
    let words = [0, 0, 2, 0, 0, 2, 1 << 33,
        (1 << 17) | (1 << 41) | (1 << 53) | (1 << 59)];
    let mut page = spec::page(words);
    let (offset, order) = unsafe { proof_release_metadata(&mut page, 32768, 0) };
    assert!(offset == 32768 && order == 7 && page.free[7] == 1 << 61);
    kani::cover!(page.available == 128, "all seven levels coalesce into the upper half-page");
    assert!(page.free[2] & 2 != 0, "NEGATIVE_CONTROL_COALESCED_LEAF_FREE");
}
