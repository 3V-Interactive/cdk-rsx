//! Ordinary Rust Option<Run> comparison callers, used only as erasure targets.
use super::Run;

#[creusot_std::prelude::trusted]
pub(super) fn option_run_eq(left: &Option<Run>, right: &Option<Run>) -> bool { *left == *right }
#[creusot_std::prelude::trusted]
pub(super) fn option_run_ne(left: &Option<Run>, right: &Option<Run>) -> bool { *left != *right }
