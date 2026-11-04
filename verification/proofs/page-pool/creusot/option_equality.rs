//! Explicit instantiated Option<Run> comparison leaves; separately Kani-qualified.
use super::*;
use super::equality::same_fields;

#[trusted]
#[check(terminates)]
#[erasure(<Option<Run> as core::cmp::PartialEq>::eq)]
#[ensures(result == same_option_fields(*left, *right))]
pub(super) fn option_run_eq(left: &Option<Run>, right: &Option<Run>) -> bool {
    <Option<Run> as core::cmp::PartialEq>::eq(left, right)
}

#[trusted]
#[check(terminates)]
#[erasure(<Option<Run> as core::cmp::PartialEq>::ne)]
#[ensures(result == !same_option_fields(*left, *right))]
pub(super) fn option_run_ne(left: &Option<Run>, right: &Option<Run>) -> bool {
    <Option<Run> as core::cmp::PartialEq>::ne(left, right)
}

#[logic(open(super))]
pub(super) fn same_option_fields(left: Option<Run>, right: Option<Run>) -> bool {
    match (left, right) {
        (None, None) => true,
        (Some(a), Some(b)) => same_fields(a, b),
        _ => false,
    }
}

#[check(ghost)]
#[ensures((left.deep_model() == right.deep_model()) == same_option_fields(left, right))]
fn option_model_matches_oracle(left: Option<Run>, right: Option<Run>) {}

#[ensures(result == (left.deep_model() == right.deep_model()))]
#[erasure(super::super::option_equality_targets::option_run_eq)]
pub(super) fn option_run_eq_client(left: &Option<Run>, right: &Option<Run>) -> bool {
    ghost!(option_model_matches_oracle(*left, *right));
    option_run_eq(left, right)
}

#[ensures(result == (left.deep_model() != right.deep_model()))]
#[erasure(super::super::option_equality_targets::option_run_ne)]
pub(super) fn option_run_ne_client(left: &Option<Run>, right: &Option<Run>) -> bool {
    ghost!(option_model_matches_oracle(*left, *right));
    option_run_ne(left, right)
}
