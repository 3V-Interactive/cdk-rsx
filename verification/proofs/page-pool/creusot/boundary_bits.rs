//! Scalar inclusive boundary selection, using the pinned ctz/clz contracts.
use super::*;
use super::bit_queries::first_set_bit;

#[logic(open(super))]
pub(super) fn ray_mask(from: usize, forward: bool) -> u64 {
    if forward { !0u64 << from } else { !0u64 >> (63usize - from) }
}

#[logic(open(super))]
pub(super) fn word_clear(word: u64, start: usize, end: usize) -> bool {
    pearlite! { forall<bit: usize> start <= bit && bit < end ==> word & (1u64 << bit) == 0u64 }
}

#[check(ghost)]
#[bitwise_proof]
#[requires(word != 0u64)]
#[ensures(result == 63usize - word.leading_zeros_logic() as usize)]
#[ensures(result < 64usize)]
#[ensures(word & (1u64 << result) != 0u64)]
#[ensures(word_clear(word, result + 1usize, 64usize))]
pub(super) fn last_set_bit(word: u64) -> usize {
    63 - word.leading_zeros() as usize
}

#[check(ghost)]
#[bitwise_proof]
#[requires(from < 64usize)]
#[ensures(result == if word & ray_mask(from, forward) == 0u64 { None }
    else { Some(if forward { (word & ray_mask(from, forward)).trailing_zeros_logic() as usize }
        else { 63usize - (word & ray_mask(from, forward)).leading_zeros_logic() as usize }) })]
#[ensures((result == None) == if forward { word_clear(word, from, 64usize) }
    else { word_clear(word, 0usize, from + 1usize) })]
#[ensures(match result {
    None => true,
    Some(bit) => bit < 64usize && word & (1u64 << bit) != 0u64
        && if forward { from <= bit && word_clear(word, from, bit) }
        else { bit <= from && word_clear(word, bit + 1usize, from + 1usize) },
})]
pub(super) fn boundary_in_word(word: u64, from: usize, forward: bool) -> Option<usize> {
    let mask = if forward { !0u64 << from } else { !0u64 >> (63 - from) };
    let bits = word & mask;
    if bits == 0 {
        None
    } else if forward {
        let bit = first_set_bit(bits) as usize;
        proof_assert!(from <= bit);
        proof_assert!(word_clear(word, from, bit));
        Some(bit)
    } else {
        let bit = last_set_bit(bits);
        proof_assert!(bit <= from);
        proof_assert!(word_clear(word, bit + 1usize, from + 1usize));
        Some(bit)
    }
}

#[check(ghost)]
#[bitwise_proof]
fn boundary_bit_cases() {
    let none_forward = boundary_in_word(0, 0, true);
    let none_backward = boundary_in_word(0, 63, false);
    proof_assert!(none_forward == None && none_backward == None);
    let high = boundary_in_word(1u64 << 63, 0, true);
    let high_reverse = boundary_in_word(1u64 << 63, 63, false);
    let excluded = boundary_in_word(1u64 << 63, 62, false);
    proof_assert!(high == Some(63usize) && high_reverse == Some(63usize) && excluded == None);
    let low = boundary_in_word(1u64 | (1u64 << 63), 62, false);
    let next = boundary_in_word(1u64 | (1u64 << 63), 1, true);
    proof_assert!(low == Some(0usize) && next == Some(63usize));
}
