use super::*;
mod spec { include!("buddy_support.rs"); }

#[kani::proof]
#[kani::unwind(10)]
fn negative_consumed_buddy_remains_free() {
    let mut page = spec::page([8, 0, 0, 0, 0, 0, 0, 0]);
    let result = unsafe { proof_coalesce_iteration(&mut page, 512, 0) };
    assert!(result == Some((512, 1)));
    kani::cover!(result.is_some(), "negative reaches a real merge");
    assert!(page.free[0] & 8 != 0, "NEGATIVE_CONTROL_COALESCE_BUDDY_REMAINS_FREE");
}
