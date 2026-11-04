use super::*;
mod spec { include!("buddy_support.rs"); }

#[kani::proof]
#[kani::unwind(10)]
fn negative_acquired_cell_stays_free() {
    let mut page = spec::page(INITIAL_FREE);
    page.live_spans = 0;
    let offset = unsafe { proof_acquire_metadata(&mut page, 0) };
    assert!(offset == 512 && page.live_spans == 1);
    kani::cover!(page.free[0] == 8, "split publishes only the right sibling");
    assert!(page.free[0] & 4 != 0, "NEGATIVE_CONTROL_ACQUIRED_CELL_FREE");
}
