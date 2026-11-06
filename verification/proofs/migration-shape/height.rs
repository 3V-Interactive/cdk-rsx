//! Actual bounds/height consumers. Every production fanout is instantiated.
use super::*;

fn check_height(fanout: usize, maximum_height: usize) {
    let count: u64 = kani::any();
    let actual = height(fanout, count);
    assert!(actual <= maximum_height, "SHAPE_HEIGHT_IS_BOUNDED");
    let mut minimum = 1u128;
    let mut maximum = 1u128;
    let mut previous = 0u128;
    for _ in 0..=actual {
        previous = maximum - 1;
        minimum *= fanout as u128 / 2;
        maximum *= fanout as u128;
    }
    assert!(u128::from(count) < maximum, "SHAPE_ROOT_CAPACITY");
    assert!(actual == 0 || previous < u128::from(count), "SHAPE_HEIGHT_IS_MINIMAL");
    let actual_bounds = bounds(fanout, actual);
    assert!(actual_bounds.0 == minimum - 1 && actual_bounds.1 == maximum - 1,
        "SHAPE_BOUNDS_MATCH_REPEATED_MULTIPLICATION");
    kani::cover!(count == 0, "SHAPE_EMPTY_COUNT_REACHABLE");
    kani::cover!(count == u64::MAX, "SHAPE_MAX_COUNT_REACHABLE");
}

#[kani::proof]
#[kani::unwind(40)]
fn fanout_4() { check_height(4, 31); }

#[kani::proof]
#[kani::unwind(40)]
fn fanout_6() { check_height(6, 24); }

#[kani::proof]
#[kani::unwind(40)]
fn fanout_8() { check_height(8, 21); }

#[kani::proof]
#[kani::unwind(40)]
fn fanout_10() { check_height(10, 19); }

#[kani::proof]
#[kani::unwind(40)]
fn fanout_12() { check_height(12, 17); }

#[kani::proof]
#[kani::unwind(40)]
fn fanout_14() { check_height(14, 16); }

#[kani::proof]
#[kani::unwind(40)]
fn fanout_16() { check_height(16, 15); }

#[kani::proof]
#[kani::unwind(40)]
fn fanout_18() { check_height(18, 15); }

#[kani::proof]
#[kani::unwind(40)]
fn fanout_20() { check_height(20, 14); }

#[kani::proof]
#[kani::unwind(40)]
fn fanout_22() { check_height(22, 14); }

#[kani::proof]
#[kani::unwind(40)]
fn fanout_24() { check_height(24, 13); }

#[kani::proof]
#[kani::unwind(40)]
fn fanout_26() { check_height(26, 13); }

#[kani::proof]
#[kani::unwind(40)]
fn fanout_28() { check_height(28, 13); }

#[kani::proof]
#[kani::unwind(40)]
fn fanout_30() { check_height(30, 13); }

#[kani::proof]
#[kani::unwind(40)]
fn fanout_32() { check_height(32, 12); }

#[kani::proof]
#[kani::unwind(40)]
fn wrong_height() {
    let actual = height(4, 4);
    assert!(actual > 0, "SHAPE_HEIGHT_NEGATIVE_VALID_INTERNAL_ROOT");
    kani::cover!(actual == 1, "SHAPE_HEIGHT_NEGATIVE_REACHABLE");
    assert!(actual == 0, "NEGATIVE_SHAPE_WRONG_HEIGHT");
}

#[kani::proof]
#[kani::unwind(40)]
fn changed_height_body() {
    let actual = height(4, 4);
    assert!(actual > 0, "SHAPE_BODY_NEGATIVE_VALID_INTERNAL_ROOT");
    kani::cover!(actual > 0, "SHAPE_BODY_NEGATIVE_REACHABLE");
    assert!(actual == 1, "NEGATIVE_SHAPE_CHANGED_HEIGHT_BODY");
}
