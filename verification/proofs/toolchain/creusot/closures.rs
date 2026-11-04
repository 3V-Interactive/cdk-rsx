//! Strict-erasure frontend fixtures. These check source correspondence, not the
//! logical contract of the trusted callback-driving helpers below.
use creusot_std::prelude::*;

#[trusted]
fn apply<F: FnOnce(usize) -> bool>(f: F, value: usize) -> bool { f(value) }
#[trusted]
fn apply0<F: FnOnce() -> usize>(f: F) -> usize { f() }
#[trusted]
fn retain<F>(_f: F) {}

#[trusted]
fn limit_original(limit: usize) -> bool { apply(|value| value > limit, 7) }
#[trusted]
fn move_original(limit: usize) -> bool { apply(move |value| value > limit, 7) }
#[trusted]
fn nested_original(limit: usize) -> bool {
    apply(|outer| apply(|inner| inner > outer && outer > limit, 9), 7)
}
#[trusted]
fn read_original(start: usize) -> usize {
    let mut n = start;
    apply0(|| { let old = n; n = 0; old })
}
#[trusted]
fn effects_original(cell: &mut usize) -> usize {
    apply0(|| { *cell = 1; *cell = 2; *cell })
}
#[trusted]
fn capture_original(pair: (usize, usize)) -> usize { apply0(|| pair.0) }
#[trusted]
fn capture_order_original(pair: (usize, usize)) -> usize { apply0(|| pair.0 - pair.1) }
#[trusted]
fn binder_type_original() { retain(|value: usize| value); }
#[trusted]
fn binder_count_original() { retain(|first: usize, _second: usize| first); }
#[trusted]
fn binder_pattern_original() { retain(|value: (usize, usize)| value.0); }

mod proof {
    use super::*;

    #[erasure(super::limit_original)]
    fn checked_limit(bound: usize) -> bool { apply(|item| item > bound, 7) }

    #[erasure(super::move_original)]
    fn checked_move(bound: usize) -> bool { apply(move |item| item > bound, 7) }

    #[erasure(super::nested_original)]
    fn checked_nested(bound: usize) -> bool {
        apply(|outer_value| apply(|inner_value| inner_value > outer_value && outer_value > bound, 9), 7)
    }

    #[erasure(super::read_original)]
    fn checked_read(start: usize) -> usize {
        let mut n = start;
        apply0(|| { let old = n; n = 0; old })
    }

    #[erasure(super::effects_original)]
    fn checked_effects(cell: &mut usize) -> usize {
        apply0(|| { *cell = 1; *cell = 2; *cell })
    }

    #[erasure(super::capture_original)]
    fn checked_capture(pair: (usize, usize)) -> usize { apply0(|| pair.0) }

    #[erasure(super::capture_order_original)]
    fn checked_capture_order(pair: (usize, usize)) -> usize { apply0(|| pair.0 - pair.1) }

    #[erasure(super::binder_type_original)]
    fn checked_binder_type() { retain(|value: usize| value); }

    #[erasure(super::binder_count_original)]
    fn checked_binder_count() { retain(|first: usize, _second: usize| first); }

    #[erasure(super::binder_pattern_original)]
    fn checked_binder_pattern() { retain(|value: (usize, usize)| value.0); }
}
