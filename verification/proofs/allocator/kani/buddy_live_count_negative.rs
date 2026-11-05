use super::*;
mod spec { include!("buddy_support.rs"); }
#[kani::proof]
#[kani::unwind(10)]
fn negative_release_decrements_twice() {
    let mut page = spec::page(kani::any());
    kani::assume(page.live_spans >= 2);
    let before = page.live_spans;
    unsafe { proof_release_live_count(&mut page); }
    kani::cover!(before == 2, "double decrement fault is reachable");
    assert!(page.live_spans == before - 2, "NEGATIVE_CONTROL_LIVE_DOUBLE_DECREMENT");
}
