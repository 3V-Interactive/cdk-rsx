//! Explicit imports of independently checked native iteration/insertion facts.
//! They are not Creusot body proofs or a whole allocator assumption.
use super::*;

#[trusted]
#[check(ghost)]
#[bitwise_proof]
#[requires(order < 7usize && offset < PAGE && offset@ % width(order)@ == 0)]
#[ensures(offset ^ width(order) < PAGE)]
#[ensures((offset ^ width(order))@ % width(order)@ == 0)]
#[ensures((if offset < offset ^ width(order) { offset } else { offset ^ width(order) })@ % width(order + 1usize)@ == 0)]
#[ensures((if offset < offset ^ width(order) { offset } else { offset ^ width(order) }) < PAGE)]
#[ensures((if offset < offset ^ width(order) { offset } else { offset ^ width(order) }) <= offset)]
#[ensures(offset@ + width(order)@ <= (if offset < offset ^ width(order) { offset } else { offset ^ width(order) })@ + width(order + 1usize)@)]
pub(super) fn merge_geometry(offset: usize, order: usize) {}

#[trusted]
#[check(ghost)]
#[bitwise_proof]
#[requires(order < 7usize && offset < PAGE && offset@ % width(order)@ == 0 && cell < 256usize)]
#[requires(clear_effect(*before, *after, offset ^ width(order), order))]
#[requires(bit_is_set(*before, offset ^ width(order), order))]
#[requires(free_prefix(*before, cell, 8) + pending(offset, order, cell) <= 1)]
#[ensures(free_prefix(*after, cell, 8)
    + pending(if offset < offset ^ width(order) { offset } else { offset ^ width(order) }, order + 1usize, cell)
    == free_prefix(*before, cell, 8) + pending(offset, order, cell))]
pub(super) fn merge_coverage(before: Snapshot<creusot_std::logic::Seq<u64>>, after: Snapshot<creusot_std::logic::Seq<u64>>,
    offset: usize, order: usize, cell: usize) {}

#[trusted]
#[check(ghost)]
#[bitwise_proof]
#[requires(order < 8usize && offset < PAGE && offset@ % width(order)@ == 0 && cell < 256usize)]
#[requires(set_effect(*before, *after, offset, order))]
#[requires(free_prefix(*before, cell, 8) + pending(offset, order, cell) <= 1)]
#[ensures(free_prefix(*after, cell, 8) == free_prefix(*before, cell, 8) + pending(offset, order, cell))]
pub(super) fn insertion_coverage(before: Snapshot<creusot_std::logic::Seq<u64>>, after: Snapshot<creusot_std::logic::Seq<u64>>,
    offset: usize, order: usize, cell: usize) {}

// Source: buddy_set_exact checks all eight words and both summary oracles.
#[trusted]
#[check(ghost)]
#[requires(order < 8usize && offset < PAGE && offset@ % width(order)@ == 0)]
#[requires(clear::summaries(*before) && set_effect(before.free@, after.free@, offset, order))]
#[requires(after.nonempty_words == before.nonempty_words | (1u8 << (packed_bit(offset, order) >> 6usize)))]
#[requires(after.available == before.available | (1u8 << order))]
#[ensures(clear::summaries(*after))]
pub(super) fn set_summaries(before: Snapshot<PageHeader>, after: Snapshot<PageHeader>, offset: usize, order: usize) {}
