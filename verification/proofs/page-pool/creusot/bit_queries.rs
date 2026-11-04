//! Checked ghost facts for the production packed-word queries.
//!
//! trailing_zeros uses the pinned Creusot std NumExt contract. Its opaque
//! trusted std specification is an existing primitive trust boundary; this
//! module introduces no trusted function or additional intrinsic contract.
use super::*;

#[logic(open(super))]
pub(super) fn chunk_mask(offset: usize, slots: usize) -> u64 {
    if slots * 2usize == 64usize { !0u64 }
    else { ((1u64 << (slots * 2usize)) - 1u64) << (offset * 2usize) }
}

#[logic(open(super))]
pub(super) fn pair_field(word: u64, slot: usize) -> u64 {
    (word >> (slot * 2usize)) & 3u64
}

#[check(ghost)]
#[bitwise_proof]
#[requires(offset < 32usize && 0usize < slots && slots <= 32usize - offset && owner <= 3u8)]
#[ensures(result == (word & chunk_mask(offset, slots) == (EVEN_BITS * owner as u64) & chunk_mask(offset, slots)))]
#[ensures(result == (forall<q: usize> offset <= q && q < offset + slots ==> pair_field(word, q) == owner as u64))]
pub(super) fn chunk_matches(word: u64, offset: usize, slots: usize, owner: u8) -> bool {
    let bits = slots * 2usize;
    let mask = if bits == 64usize { !0u64 } else {
        ((1u64 << bits) - 1u64) << (offset * 2usize)
    };
    let pattern = EVEN_BITS * owner as u64;
    let difference = (word ^ pattern) & mask;
    if difference != 0 {
        let bit = first_set_bit(difference);
        let q = bit as usize / 2;
        proof_assert!(offset <= q && q < offset + slots);
        proof_assert!(pair_field(word, q) != owner as u64);
        proof_assert!(!(forall<slot: usize> offset <= slot && slot < offset + slots
            ==> pair_field(word, slot) == owner as u64));
    }
    word & mask == pattern & mask
}

#[check(ghost)]
#[bitwise_proof]
#[requires(word != 0u64)]
#[ensures(result == word.trailing_zeros_logic())]
#[ensures(result < 64u32)]
#[ensures(word & (1u64 << result) != 0u64)]
#[ensures(forall<bit: u32> bit < result ==> word & (1u64 << bit) == 0u64)]
pub(super) fn first_set_bit(word: u64) -> u32 {
    word.trailing_zeros()
}

#[check(ghost)]
#[bitwise_proof]
#[requires(offset < 32usize && 0usize < slots && slots <= 32usize - offset)]
#[ensures(result == if word & chunk_mask(offset, slots) == 0u64 { None }
    else { Some(((word & chunk_mask(offset, slots)).trailing_zeros_logic() as usize) >> 1usize) })]
#[ensures((result == None) == (forall<q: usize> offset <= q && q < offset + slots ==> pair_field(word, q) == 0u64))]
#[ensures(forall<q: usize> result == Some(q) ==> offset <= q && q < offset + slots
    && pair_field(word, q) != 0u64
    && (forall<earlier: usize> offset <= earlier && earlier < q ==> pair_field(word, earlier) == 0u64))]
pub(super) fn chunk_first_occupied(word: u64, offset: usize, slots: usize) -> Option<usize> {
    let bits = slots * 2usize;
    let mask = if bits == 64usize { !0u64 } else {
        ((1u64 << bits) - 1u64) << (offset * 2usize)
    };
    let value = word & mask;
    if value == 0 {
        None
    } else {
        let bit = first_set_bit(value);
        let q = bit as usize / 2;
        proof_assert!(offset <= q && q < offset + slots);
        proof_assert!(pair_field(word, q) != 0u64);
        proof_assert!(!(forall<slot: usize> offset <= slot && slot < offset + slots
            ==> pair_field(word, slot) == 0u64));
        Some(q)
    }
}
