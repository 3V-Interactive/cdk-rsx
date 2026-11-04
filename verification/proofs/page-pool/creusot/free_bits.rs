//! Checked packed-word facts used by the production free-page search.
//! Intrinsic use inherits only the existing Creusot std trailing-zero contract.
use super::*;
use super::bit_queries::{first_set_bit, pair_field};

#[logic(open(super))]
pub(super) fn free_pairs(word: u64) -> u64 {
    !(word | (word >> 1usize)) & EVEN_BITS
}

#[logic(open(super))]
pub(super) fn suffix_bits(word: u64, offset: usize) -> u64 {
    word & (!0u64 << offset)
}

#[check(ghost)]
#[bitwise_proof]
#[ensures(forall<slot: usize> slot < 32usize ==>
    (free_pairs(word) & (1u64 << (slot * 2usize)) != 0u64)
        == (pair_field(word, slot) == 0u64))]
#[ensures(forall<bit: usize> bit < 64usize && bit & 1usize != 0usize ==>
    free_pairs(word) & (1u64 << bit) == 0u64)]
pub(super) fn free_pair_facts(word: u64) {}

#[check(ghost)]
#[bitwise_proof]
#[requires(offset < 64usize)]
#[ensures(result == if suffix_bits(word, offset) == 0u64 { None }
    else { Some(suffix_bits(word, offset).trailing_zeros_logic() as usize) })]
#[ensures((result == None) == (forall<bit: usize> offset <= bit && bit < 64usize ==>
    word & (1u64 << bit) == 0u64))]
#[ensures(forall<bit: usize> result == Some(bit) ==>
    offset <= bit && bit < 64usize && word & (1u64 << bit) != 0u64
    && (forall<earlier: usize> offset <= earlier && earlier < bit ==>
        word & (1u64 << earlier) == 0u64))]
pub(super) fn first_set_in_suffix(word: u64, offset: usize) -> Option<usize> {
    let bits = word & (!0u64 << offset);
    if bits == 0 {
        None
    } else {
        let bit = first_set_bit(bits) as usize;
        proof_assert!(offset <= bit && bit < 64usize);
        proof_assert!(word & (1u64 << bit) != 0u64);
        proof_assert!(!(forall<other: usize> offset <= other && other < 64usize ==>
            word & (1u64 << other) == 0u64));
        Some(bit)
    }
}

#[check(ghost)]
#[bitwise_proof]
#[requires(offset < 32usize)]
#[ensures(result == if suffix_bits(free_pairs(word), offset * 2usize) == 0u64 { None }
    else { Some((suffix_bits(free_pairs(word), offset * 2usize).trailing_zeros_logic() as usize) >> 1usize) })]
#[ensures((result == None) == (forall<slot: usize> offset <= slot && slot < 32usize ==>
    pair_field(word, slot) != 0u64))]
#[ensures(forall<slot: usize> result == Some(slot) ==>
    offset <= slot && slot < 32usize && pair_field(word, slot) == 0u64
    && (forall<earlier: usize> offset <= earlier && earlier < slot ==>
        pair_field(word, earlier) != 0u64))]
pub(super) fn first_free_in_word(word: u64, offset: usize) -> Option<usize> {
    free_pair_facts(word);
    let free = !(word | (word >> 1usize)) & EVEN_BITS;
    let bits = free & (!0u64 << (offset * 2usize));
    if bits == 0 {
        None
    } else {
        let bit = first_set_bit(bits) as usize;
        proof_assert!(bit & 1usize == 0usize);
        let slot = bit / 2;
        proof_assert!(offset <= slot && slot < 32usize);
        proof_assert!(pair_field(word, slot) == 0u64);
        proof_assert!(!(forall<other: usize> offset <= other && other < 32usize ==>
            pair_field(word, other) != 0u64));
        Some(slot)
    }
}
