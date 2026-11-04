//! Pure finite-word lemmas for the page authority's packed tables.
//!
//! These are specifications and proofs, not an executable replacement for
//! page_pool.rs. These lemmas do not by themselves prove that the production
//! expressions implement the specifications. Creusot checks the corresponding
//! executable control-table methods separately, using checked erasure.
use vstd::prelude::*;

verus! {

pub const EVEN_BITS: u64 = 0x5555_5555_5555_5555;

pub open spec fn owner_pair(word: u64, slot: u64) -> u64 {
    (word >> ((slot * 2) as u64)) & 3
}

pub open spec fn owner_mask(lo: u64, slots: u64) -> u64 {
    if slots == 32 { u64::MAX }
    else { (((1u64 << ((slots * 2) as u64)) - 1) as u64) << ((lo * 2) as u64) }
}

pub open spec fn free_pairs(word: u64) -> u64 {
    !(word | (word >> 1)) & EVEN_BITS
}

pub open spec fn matching_pairs(word: u64, owner: u64) -> u64 {
    let difference = word ^ ((EVEN_BITS * owner) as u64);
    !(difference | (difference >> 1)) & EVEN_BITS
}

pub open spec fn bit_set(word: u64, bit: u64) -> bool {
    word & (1u64 << bit) != 0
}

/// Mathematical bit cardinality, independent of Rust's count_ones intrinsic.
pub open spec fn popcount_prefix(word: u64, bits: nat) -> nat
    decreases bits,
{
    if bits == 0 { 0 }
    else {
        popcount_prefix(word, (bits - 1) as nat)
            + if bit_set(word, (bits - 1) as u64) { 1nat } else { 0nat }
    }
}

pub open spec fn matching_count(word: u64, owner: u64, slots: nat) -> nat
    decreases slots,
{
    if slots == 0 { 0 }
    else {
        matching_count(word, owner, (slots - 1) as nat)
            + if owner_pair(word, (slots - 1) as u64) == owner { 1nat } else { 0nat }
    }
}

pub open spec fn chunk_slots(page: u64, end: u64) -> u64 {
    if 32 - page % 32 < end - page { (32 - page % 32) as u64 }
    else { (end - page) as u64 }
}

/// The source's owners/contains loop stays in one packed word and advances.
pub proof fn owner_chunk_progress(page: u64, end: u64)
    requires page < end,
    ensures
        1 <= chunk_slots(page, end) <= 32 - page % 32,
        page < page + chunk_slots(page, end) <= end,
        page / 32 == (page + chunk_slots(page, end) - 1) / 32,
        page + chunk_slots(page, end) < end
            ==> (page + chunk_slots(page, end)) % 32 == 0,
{
}

pub proof fn owner_mask_geometry(lo: u64, slots: u64)
    requires lo < 32, 1 <= slots <= 32 - lo,
    ensures
        lo * 2 < 64,
        2 <= slots * 2 <= 64,
        slots * 2 == 64 ==> lo == 0 && slots == 32,
        slots != 32 ==> slots * 2 < 64,
{
}

pub proof fn pair_encoding_range(word: u64, slot: u64)
    requires slot < 32,
    ensures owner_pair(word, slot) <= 3,
{
    assert((word >> ((slot * 2) as u64)) & 3 <= 3) by (bit_vector);
}

pub proof fn replicated_owner(owner: u64, slot: u64)
    requires owner <= 3, slot < 32,
    ensures
        EVEN_BITS as int * owner as int <= u64::MAX as int,
        owner_pair((EVEN_BITS * owner) as u64, slot) == owner,
{
    assert(EVEN_BITS as int * owner as int <= u64::MAX as int) by (nonlinear_arith)
        requires owner <= 3, EVEN_BITS == 0x5555_5555_5555_5555u64;
    assert((((0x5555_5555_5555_5555u64 * owner) as u64) >> ((slot * 2) as u64)) & 3 == owner)
        by (bit_vector)
        requires owner <= 3, slot < 32;
}

pub proof fn masked_owner_update(old: u64, owner: u64, lo: u64, slots: u64, slot: u64)
    requires owner <= 3, lo < 32, 1 <= slots <= 32 - lo, slot < 32,
    ensures
        owner_pair(
            (old & !owner_mask(lo, slots)) | (((EVEN_BITS * owner) as u64) & owner_mask(lo, slots)),
            slot,
        ) == if lo <= slot < lo + slots { owner } else { owner_pair(old, slot) },
{
    let mask = owner_mask(lo, slots);
    replicated_owner(owner, slot);
    assert(
        (((old & !mask) | (((0x5555_5555_5555_5555u64 * owner) as u64) & mask))
            >> ((slot * 2) as u64)) & 3
        == if lo <= slot && slot < lo + slots { owner } else { (old >> ((slot * 2) as u64)) & 3 }
    ) by (bit_vector)
        requires owner <= 3, lo < 32, 1 <= slots <= 32 - lo, slot < 32,
            mask == if slots == 32 { u64::MAX }
                else { (((1u64 << ((slots * 2) as u64)) - 1) as u64) << ((lo * 2) as u64) };
}

pub proof fn free_pair_bit(word: u64, slot: u64)
    requires slot < 32,
    ensures bit_set(free_pairs(word), (slot * 2) as u64) <==> owner_pair(word, slot) == 0,
{
    assert(
        (!(word | (word >> 1)) & 0x5555_5555_5555_5555u64) & (1u64 << ((slot * 2) as u64)) != 0
        <==> (word >> ((slot * 2) as u64)) & 3 == 0
    ) by (bit_vector)
        requires slot < 32;
}

pub proof fn allocated_pair_bit(word: u64, owner: u64, slot: u64)
    requires owner <= 3, slot < 32,
    ensures bit_set(matching_pairs(word, owner), (slot * 2) as u64)
        <==> owner_pair(word, slot) == owner,
{
    replicated_owner(owner, slot);
    assert(
        (!( (word ^ ((0x5555_5555_5555_5555u64 * owner) as u64))
            | ((word ^ ((0x5555_5555_5555_5555u64 * owner) as u64)) >> 1))
            & 0x5555_5555_5555_5555u64) & (1u64 << ((slot * 2) as u64)) != 0
        <==> (word >> ((slot * 2) as u64)) & 3 == owner
    ) by (bit_vector)
        requires owner <= 3, slot < 32;
}

/// Exactly one matching bit is counted per matching two-bit owner slot.
/// Connecting this cardinality to count_ones requires the intrinsic's contract.
pub proof fn allocated_popcount_prefix(word: u64, owner: u64, slots: u64)
    requires owner <= 3, slots <= 32,
    ensures
        popcount_prefix(matching_pairs(word, owner), (slots * 2) as nat)
            == matching_count(word, owner, slots as nat),
        matching_count(word, owner, slots as nat) <= slots,
    decreases slots,
{
    if slots > 0 {
        let slot = (slots - 1) as u64;
        allocated_popcount_prefix(word, owner, slot);
        allocated_pair_bit(word, owner, slot);
        let matching = matching_pairs(word, owner);
        let difference = word ^ ((EVEN_BITS * owner) as u64);
        assert(matching & !0x5555_5555_5555_5555u64 == 0) by (bit_vector)
            requires matching == !(difference | (difference >> 1)) & 0x5555_5555_5555_5555u64;
        assert(matching & (1u64 << ((slot * 2 + 1) as u64)) == 0) by (bit_vector)
            requires slot < 32,
                matching & !0x5555_5555_5555_5555u64 == 0;
        reveal_with_fuel(popcount_prefix, 2);
        reveal(matching_count);
    }
}

pub proof fn allocated_word_count(word: u64, owner: u64)
    requires owner <= 3,
    ensures
        popcount_prefix(matching_pairs(word, owner), 64) == matching_count(word, owner, 32),
        matching_count(word, owner, 32) <= 32,
{
    allocated_popcount_prefix(word, owner, 32);
}

pub proof fn summary_bit_write(old: u64, word: u64, bit: u64, other: u64)
    requires bit < 64, other < 64,
    ensures
        bit_set(if word != 0 { old | (1u64 << bit) } else { old & !(1u64 << bit) }, other)
            == if other == bit { word != 0 } else { bit_set(old, other) },
{
    assert(
        (if word != 0 { old | (1u64 << bit) } else { old & !(1u64 << bit) })
            & (1u64 << other) != 0
        <==> if other == bit { word != 0 } else { old & (1u64 << other) != 0 }
    ) by (bit_vector)
        requires bit < 64, other < 64;
}

proof fn nonzero_has_bit(word: u64) -> (bit: u64)
    requires word != 0,
    ensures bit < 64, bit_set(word, bit),
    decreases word,
{
    if word & 1 != 0 {
        assert(word & (1u64 << 0u64) != 0) by (bit_vector)
            requires word & 1 != 0;
        0
    } else {
        assert(word >> 1 != 0 && word >> 1 < word) by (bit_vector)
            requires word != 0, word & 1 == 0;
        let lower = nonzero_has_bit(word >> 1);
        assert(lower < 63) by (bit_vector)
            requires lower < 64, (word >> 1) & (1u64 << lower) != 0;
        assert(word & (1u64 << ((lower + 1) as u64)) != 0) by (bit_vector)
            requires lower < 63, (word >> 1) & (1u64 << lower) != 0;
        (lower + 1) as u64
    }
}

pub proof fn free_word_iff_zero_pair(word: u64)
    ensures (free_pairs(word) != 0)
        <==> (exists|slot: u64| slot < 32 && #[trigger] owner_pair(word, slot) == 0),
{
    if free_pairs(word) != 0 {
        let bit = nonzero_has_bit(free_pairs(word));
        assert(bit % 2 == 0) by (bit_vector)
            requires bit < 64,
                (!(word | (word >> 1)) & 0x5555_5555_5555_5555u64) & (1u64 << bit) != 0;
        let slot = (bit / 2) as u64;
        assert(slot < 32 && slot * 2 == bit) by (bit_vector)
            requires bit < 64, bit % 2 == 0, slot == bit / 2;
        free_pair_bit(word, slot);
        assert(owner_pair(word, slot) == 0);
    } else {
        assert forall|slot: u64| slot < 32 implies #[trigger] owner_pair(word, slot) != 0 by {
            free_pair_bit(word, slot);
            let free = free_pairs(word);
            assert(free & (1u64 << ((slot * 2) as u64)) == 0) by (bit_vector)
                requires free == 0;
        }
    }
}

pub proof fn free_summary_bit_write(old: u64, owners: u64, bit: u64, other: u64)
    requires bit < 64, other < 64,
    ensures
        bit_set(
            if free_pairs(owners) != 0 { old | (1u64 << bit) }
            else { old & !(1u64 << bit) },
            other,
        ) == if other == bit {
            exists|slot: u64| slot < 32 && #[trigger] owner_pair(owners, slot) == 0
        } else { bit_set(old, other) },
{
    free_word_iff_zero_pair(owners);
    summary_bit_write(old, free_pairs(owners), bit, other);
}

}
