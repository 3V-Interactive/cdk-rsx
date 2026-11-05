//! Explicit fresh-Kani-qualified bitmap primitive import, not a Creusot body proof.
use super::*;
use creusot_std::logic::Seq;

#[logic(open(super))]
pub(super) fn word_summary(words: Seq<u64>) -> u8 {
    (if words[0] != 0u64 { 1u8 } else { 0u8 })
    | ((if words[1] != 0u64 { 1u8 } else { 0u8 }) << 1usize)
    | ((if words[2] != 0u64 { 1u8 } else { 0u8 }) << 2usize)
    | ((if words[3] != 0u64 { 1u8 } else { 0u8 }) << 3usize)
    | ((if words[4] != 0u64 { 1u8 } else { 0u8 }) << 4usize)
    | ((if words[5] != 0u64 { 1u8 } else { 0u8 }) << 5usize)
    | ((if words[6] != 0u64 { 1u8 } else { 0u8 }) << 6usize)
    | ((if words[7] != 0u64 { 1u8 } else { 0u8 }) << 7usize)
}
#[logic(open(super))]
pub(super) fn order_summary(words: Seq<u64>) -> u8 {
    (if words[0] | words[1] | words[2] | words[3] != 0u64 { 1u8 } else { 0u8 })
    | ((if words[4] | words[5] != 0u64 { 1u8 } else { 0u8 }) << 1usize)
    | ((if words[6] != 0u64 { 1u8 } else { 0u8 }) << 2usize)
    | ((if words[7] & 0x00000000ffffffffu64 != 0u64 { 1u8 } else { 0u8 }) << 3usize)
    | ((if words[7] & 0x0000ffff00000000u64 != 0u64 { 1u8 } else { 0u8 }) << 4usize)
    | ((if words[7] & 0x00ff000000000000u64 != 0u64 { 1u8 } else { 0u8 }) << 5usize)
    | ((if words[7] & 0x0f00000000000000u64 != 0u64 { 1u8 } else { 0u8 }) << 6usize)
    | ((if words[7] & 0x3000000000000000u64 != 0u64 { 1u8 } else { 0u8 }) << 7usize)
}
#[logic(open(super))]
pub(super) fn summaries(header: PageHeader) -> bool {
    pearlite! { header.nonempty_words == word_summary(header.free@) && header.available == order_summary(header.free@) }
}

// The actual entire clear_free body is copied, not refactored into a broad
// reference. Fresh source, model, all-word/frame, cover and negative gates are
// required before importing this one primitive contract. Raw native memory,
// typed-field correspondence and cross-verifier semantics remain explicit TCB.
#[trusted]
#[check(terminates)]
#[erasure(super::super::clear_free)]
#[requires(order < 8usize && offset < PAGE && offset@ % width(order)@ == 0)]
#[requires(*(**own).ward() == page as *const PageHeader && summaries((**own).val()))]
#[ensures((^*own).ward() == (**own).ward())]
#[ensures(forall<i> 0 <= i && i < 8 ==> (^*own).val().free@[i] ==
    if i == (packed_bit(offset, order) >> 6usize)@ {
        (**own).val().free@[i] & !(1u64 << (packed_bit(offset, order) & 63usize))
    } else { (**own).val().free@[i] })]
#[ensures(summaries((^*own).val()))]
#[ensures((^*own).val().previous == (**own).val().previous && (^*own).val().next == (**own).val().next)]
#[ensures((^*own).val().live_spans == (**own).val().live_spans && (^*own).val().band == (**own).val().band)]
pub(super) unsafe fn clear_free_import(page: *mut PageHeader, offset: usize, order: usize,
    own: Ghost<&mut Perm<*const PageHeader>>) {
    let bit = tree_index(offset, order);
    unsafe {
        let word = &mut (*page).free[bit / 64];
        *word &= !(1 << (bit % 64));
        if *word == 0 {
            (*page).nonempty_words &= !(1 << (bit / 64));
        }
        let remains = if order <= 2 {
            (*page).nonempty_words & order_word_mask(order) != 0
        } else {
            *word & order_bit_mask(order) != 0
        };
        if !remains {
            (*page).available &= !(1 << order);
        }
    }
}
