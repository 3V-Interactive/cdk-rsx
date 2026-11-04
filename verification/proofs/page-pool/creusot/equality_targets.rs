//! Ordinary Rust comparison callers: erasure targets only, never proof callees.
use super::{Owner, Run};

#[creusot_std::prelude::trusted]
pub(super) fn owner_eq(left: &Owner, right: &Owner) -> bool { *left == *right }
#[creusot_std::prelude::trusted]
pub(super) fn owner_ne(left: &Owner, right: &Owner) -> bool { *left != *right }
#[creusot_std::prelude::trusted]
pub(super) fn run_eq(left: &Run, right: &Run) -> bool { *left == *right }
#[creusot_std::prelude::trusted]
pub(super) fn run_ne(left: &Run, right: &Run) -> bool { *left != *right }
