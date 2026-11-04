//! Imported source equality contracts, qualified by the native Kani producer.
//! These four comparison leaves are an explicit cross-verifier boundary.
use super::*;

#[trusted]
#[check(terminates)]
#[erasure(<Owner as core::cmp::PartialEq>::eq)]
#[ensures(result == same_variant(*left, *right))]
pub(super) fn owner_eq(left: &Owner, right: &Owner) -> bool {
    <Owner as core::cmp::PartialEq>::eq(left, right)
}

#[trusted]
#[check(terminates)]
#[erasure(<Owner as core::cmp::PartialEq>::ne)]
#[ensures(result == !same_variant(*left, *right))]
pub(super) fn owner_ne(left: &Owner, right: &Owner) -> bool {
    <Owner as core::cmp::PartialEq>::ne(left, right)
}

#[trusted]
#[check(terminates)]
#[erasure(<Run as core::cmp::PartialEq>::eq)]
#[ensures(result == same_fields(*left, *right))]
pub(super) fn run_eq(left: &Run, right: &Run) -> bool {
    <Run as core::cmp::PartialEq>::eq(left, right)
}

#[trusted]
#[check(terminates)]
#[erasure(<Run as core::cmp::PartialEq>::ne)]
#[ensures(result == !same_fields(*left, *right))]
pub(super) fn run_ne(left: &Run, right: &Run) -> bool {
    <Run as core::cmp::PartialEq>::ne(left, right)
}

#[logic(open(super))]
pub(super) fn same_variant(left: Owner, right: Owner) -> bool {
    match (left, right) {
        (Owner::Runtime, Owner::Runtime)
        | (Owner::Store, Owner::Store)
        | (Owner::Control, Owner::Control) => true,
        _ => false,
    }
}

#[logic(open(super))]
pub(super) fn same_fields(left: Run, right: Run) -> bool {
    left.start == right.start && left.count == right.count
}

#[check(ghost)]
#[ensures((left.deep_model() == right.deep_model()) == same_variant(left, right))]
fn owner_model_matches_oracle(left: Owner, right: Owner) {}

#[check(ghost)]
#[ensures((left.deep_model() == right.deep_model()) == same_fields(left, right))]
fn run_model_matches_oracle(left: Run, right: Run) {}

#[ensures(result == (left.deep_model() == right.deep_model()))]
#[erasure(super::super::equality_targets::owner_eq)]
pub(super) fn owner_eq_client(left: &Owner, right: &Owner) -> bool {
    ghost!(owner_model_matches_oracle(*left, *right));
    owner_eq(left, right)
}

#[ensures(result == (left.deep_model() != right.deep_model()))]
#[erasure(super::super::equality_targets::owner_ne)]
pub(super) fn owner_ne_client(left: &Owner, right: &Owner) -> bool {
    ghost!(owner_model_matches_oracle(*left, *right));
    owner_ne(left, right)
}

#[ensures(result == (left.deep_model() == right.deep_model()))]
#[erasure(super::super::equality_targets::run_eq)]
pub(super) fn run_eq_client(left: &Run, right: &Run) -> bool {
    ghost!(run_model_matches_oracle(*left, *right));
    run_eq(left, right)
}

#[ensures(result == (left.deep_model() != right.deep_model()))]
#[erasure(super::super::equality_targets::run_ne)]
pub(super) fn run_ne_client(left: &Run, right: &Run) -> bool {
    ghost!(run_model_matches_oracle(*left, *right));
    run_ne(left, right)
}
