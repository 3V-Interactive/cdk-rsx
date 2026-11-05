//! Expose checked concrete observations inside their declared transparency scope.
use super::*;
use super::super::super::borrowed_backing::BorrowedBacking;

#[check(ghost)]
#[ensures(backing_key(*backing) == backing.base)]
#[ensures(backing_pages(*backing) == backing.pages)]
#[ensures(backing_payload(*backing) == backing.payload@)]
pub(in crate::page_pool) fn expose(backing: &BorrowedBacking) {}
