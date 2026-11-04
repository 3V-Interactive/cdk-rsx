// Deliberately false identity contract: the run count cannot be discarded.
use super::Run;

#[kani::proof]
fn negative_run_identity_drops_count() {
    let left = Run { start: kani::any(), count: kani::any() };
    let right = Run { start: left.start, count: kani::any() };
    kani::cover!(left.count != right.count, "different counts are reachable");
    kani::cover!(left.count == right.count, "equal counts are reachable");
    assert!(<Run as core::cmp::PartialEq>::eq(&left, &right)
        == (left.start == right.start), "NEGATIVE_CONTROL_RUN_COUNT");
}
