// Full native64 scalar correspondence for the actual captured-self checker.
use super::*;
use std::cell::Cell;
struct RangeProbe { limit: u64, observations: Cell<u8> }
impl RangeProbe {
    fn len(&self) -> u64 {
        self.observations.set(self.observations.get() + 1);
        self.limit
    }
}

#[kani::proof]
#[kani::unwind(5)]
fn bounds_equivalence() {
    let limit: u64 = kani::any(); let offset: u64 = kani::any(); let len: usize = kani::any();
    let original = RangeProbe { limit, observations: Cell::new(0) };
    let normalized = RangeProbe { limit, observations: Cell::new(0) };
    let actual = original.original_bounds(offset, len).is_ok();
    let selected = normalized.normalized_bounds(offset, len).is_ok();
    let expected = u128::from(offset) + len as u128 <= u128::from(limit);
    assert!(actual == selected, "COPY_RANGE_SOURCE_NORMALIZATION_MATCHES");
    assert!(actual == expected, "COPY_RANGE_MATCHES_WIDE_ORACLE");
    assert!(original.observations.get() == normalized.observations.get(), "COPY_RANGE_OBSERVATION_ORDER_MATCHES");
    kani::cover!(offset == limit && len == 0 && actual, "COPY_RANGE_EMPTY_AT_CAPACITY");
    kani::cover!(offset == u64::MAX && len == 1 && !actual, "COPY_RANGE_WORD_OVERFLOW_REFUSED");
    kani::cover!(offset == 1 && len == 7 && limit == 8 && actual, "COPY_RANGE_EXACT_END_ACCEPTED");
}

#[kani::proof]
#[kani::unwind(5)]
fn wrong_range_model() {
    let limit: u64 = kani::any(); let offset: u64 = kani::any(); let len: usize = kani::any();
    let original = RangeProbe { limit, observations: Cell::new(0) };
    let actual = original.original_bounds(offset, len).is_ok();
    let sum = u128::from(offset) + len as u128;
    assert!(sum < 36893488147419103231u128, "COPY_RANGE_MODEL_WIDE_SUM_SAFE");
    kani::cover!(offset == limit && len == 0 && actual, "COPY_RANGE_MODEL_EXACT_END_WITNESS");
    assert!(actual == (sum < u128::from(limit)), "NEGATIVE_COPY_RANGE_STRICT_END_MODEL");
}

#[kani::proof]
#[kani::unwind(5)]
fn changed_range_body() {
    let limit: u64 = kani::any(); let offset: u64 = kani::any(); let len: usize = kani::any();
    let original = RangeProbe { limit, observations: Cell::new(0) };
    let actual = original.original_bounds(offset, len).is_ok();
    let sum = u128::from(offset) + len as u128;
    assert!(sum < 36893488147419103231u128, "COPY_RANGE_BODY_WIDE_SUM_SAFE");
    kani::cover!(offset == limit && len == 0, "COPY_RANGE_BODY_EXACT_END_WITNESS");
    assert!(actual == (sum <= u128::from(limit)), "NEGATIVE_COPY_RANGE_CHANGED_SOURCE_END");
}
