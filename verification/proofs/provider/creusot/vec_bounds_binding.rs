//! Admit a real split image inside the provider's existing transparency scope.
use super::*;
use super::super::super::borrowed_backing::BorrowedBacking;

#[check(ghost)]
#[requires(1usize <= backing.pages)]
#[requires(physical_bytes(**state).len() == (PAGE_BYTES - ROOT_BYTES)@)]
#[requires(physical_key(**state) == backing.base && page_count(**state) == backing.pages)]
#[requires(backing.payload@.len() == (backing.pages@ - 1) * PAGE_BYTES@)]
#[requires(clean_pages(**state) == Seq::create(backing.pages@, |_| false))]
#[ensures(physical_bound(*backing, **state))]
pub(in crate::page_pool) fn expose(backing: &BorrowedBacking, state: Ghost<&PhysicalState>) {}
