//! Bit-cardinality correspondence for an independently qualified u64 intrinsic.
use super::*;
use creusot_std::logic::ops::NthBitLogic;

// Qualified native-u64 intrinsic leaf, never a whole allocator algorithm.
#[trusted]
#[check(terminates)]
#[erasure(u64::count_ones)]
#[ensures(result@ == bit_population(word, 64))]
pub(super) fn count_ones(word: u64) -> u32 { word.count_ones() }

#[trusted]
#[check(terminates)]
#[erasure(usize::div_ceil)]
#[requires(rhs == 32usize)]
#[ensures(result@ == (value@ + 31) / 32)]
pub(super) fn ceil32(value: usize, rhs: usize) -> usize { value.div_ceil(rhs) }

#[logic(open(super))]
#[variant(bits)]
pub(super) fn bit_population(word: u64, bits: Int) -> Int {
    pearlite! {
        if bits <= 0 || 64 < bits { 0 }
        else { bit_population(word, bits - 1)
            + if word.nth_bit(bits - 1) { 1 } else { 0 } }
    }
}

// Same ordinary oracle body consumed by Kani; it is not a production method.
#[erasure(super::super::count_model::bit_count)]
#[bitwise_proof]
#[ensures(result@ == bit_population(word, 64))]
pub(super) fn bit_count_checked(word: u64) -> u32 {
    let mut count = 0;
    #[invariant(count@ == bit_population(word, produced.len()))]
    #[invariant(count@ <= produced.len() && produced.len() <= 64)]
    for bit in 0..64 {
        count += ((word >> bit) & 1) as u32;
    }
    count
}

#[erasure(super::super::count_model::ceil32_model)]
#[ensures(result@ == (value@ + 31) / 32)]
pub(super) fn ceil32_model_checked(value: usize) -> usize {
    ((value as u128 + 31) / 32) as usize
}

#[logic(open(super))]
pub(super) fn matching_bits(word: u64, owner: u64) -> u64 {
    let difference = word ^ (EVEN_BITS * owner);
    !(difference | (difference >> 1usize)) & EVEN_BITS
}

#[logic(open(super))]
pub(super) fn pair_matches(word: u64, owner: u64, slot: Int) -> bool {
    word.nth_bit(slot * 2) == owner.nth_bit(0)
        && word.nth_bit(slot * 2 + 1) == owner.nth_bit(1)
}

#[logic(open(super))]
#[variant(slots)]
pub(super) fn pair_population(word: u64, owner: u64, slots: Int) -> Int {
    pearlite! {
        if slots <= 0 || 32 < slots { 0 }
        else { pair_population(word, owner, slots - 1)
            + if pair_matches(word, owner, slots - 1) { 1 } else { 0 } }
    }
}

#[check(ghost)]
#[bitwise_proof]
#[requires(owner <= 3u64 && slot < 32usize)]
#[ensures(!matching_bits(word, owner).nth_bit(slot@ * 2 + 1))]
#[ensures(matching_bits(word, owner).nth_bit(slot@ * 2) == pair_matches(word, owner, slot@))]
#[ensures(pair_matches(word, owner, slot@) == (bit_queries::pair_field(word, slot) == owner))]
fn matching_pair(word: u64, owner: u64, slot: usize) {}

#[check(ghost)]
#[requires(owner <= 3u64)]
#[ensures(bit_population(matching_bits(word, owner), 64) == pair_population(word, owner, 32))]
#[ensures(0 <= pair_population(word, owner, 32) && pair_population(word, owner, 32) <= 32)]
fn matching_population(word: u64, owner: u64) {
    let matched = snapshot!(matching_bits(word, owner));
    let mut slot = 0usize;
    #[invariant(slot <= 32usize)]
    #[invariant(bit_population(*matched, slot@ * 2) == pair_population(word, owner, slot@))]
    #[invariant(0 <= pair_population(word, owner, slot@)
        && pair_population(word, owner, slot@) <= slot@)]
    #[variant(32 - slot@)]
    while slot < 32usize {
        matching_pair(word, owner, slot);
        proof_assert!(bit_population(*matched, slot@ * 2 + 2) == bit_population(*matched, slot@ * 2 + 1));
        proof_assert!(bit_population(*matched, slot@ * 2 + 1) == bit_population(*matched, slot@ * 2)
            + if pair_matches(word, owner, slot@) { 1 } else { 0 });
        slot += 1;
    }
}

/// Cardinality defined per page, independently of the packed-word scan.
#[logic(open(super))]
#[variant(pages@)]
pub(super) fn owner_population(image: Seq<u64>, owner: u64, pages: usize) -> Int {
    pearlite! {
        if pages == 0usize || MAX_PAGES < pages { 0 }
        else { owner_population(image, owner, pages - 1usize)
            + if owner_bits(image, pages - 1usize) == owner { 1 } else { 0 } }
    }
}

#[check(ghost)]
#[bitwise_proof]
#[requires(well_sized(*image) && n < OWNER_WORDS && slot < 32usize)]
#[ensures(owner_bits(*image, n * 32usize + slot) ==
    bit_queries::pair_field(word_at(*image, OWNER_OFFSET, n), slot))]
fn word_slot(image: Snapshot<Seq<u64>>, n: usize, slot: usize) {}

#[check(ghost)]
#[requires(well_sized(*image) && n < OWNER_WORDS && owner <= 3u64)]
#[requires(word == word_at(*image, OWNER_OFFSET, n))]
#[ensures(owner_population(*image, owner, (n + 1usize) * 32usize)
    == owner_population(*image, owner, n * 32usize)
        + pair_population(word_at(*image, OWNER_OFFSET, n), owner, 32))]
fn word_count_step(image: Snapshot<Seq<u64>>, owner: u64, n: usize, word: u64) {
    let mut slot = 0usize;
    #[invariant(slot <= 32usize)]
    #[invariant(owner_population(*image, owner, n * 32usize + slot)
        == owner_population(*image, owner, n * 32usize) + pair_population(word, owner, slot@))]
    #[variant(32 - slot@)]
    while slot < 32usize {
        word_slot(image, n, slot);
        matching_pair(word, owner, slot);
        slot += 1;
    }
}

#[check(ghost)]
#[requires(well_sized(*image) && 0u64 < owner)]
#[requires(committed <= rounded && rounded <= MAX_PAGES)]
#[requires(forall<q: usize> committed <= q && q < rounded ==> owner_bits(*image, q) == 0u64)]
#[ensures(owner_population(*image, owner, rounded) == owner_population(*image, owner, committed))]
fn free_padding(image: Snapshot<Seq<u64>>, owner: u64, committed: usize, rounded: usize) {
    let mut p = committed;
    #[invariant(committed <= p && p <= rounded)]
    #[invariant(owner_population(*image, owner, p) == owner_population(*image, owner, committed))]
    #[variant(rounded@ - p@)]
    while p < rounded {
        p += 1;
    }
}

#[check(ghost)]
#[bitwise_proof]
#[ensures((owner as u8) as u64 == owner as u64)]
fn owner_cast(owner: Owner) {}

#[check(ghost)]
#[bitwise_proof]
#[requires(words <= OWNER_WORDS)]
#[ensures((words * 32usize)@ == words@ * 32)]
fn rounded_value(words: usize) {}

impl<B: Backing + provider::ResourceBacking> Pool<B> {
    #[erasure(Pool::<B>::allocated_pages)]
    #[requires(well_sized(control_words(**words)) && bound(*self, **words))]
    #[requires(queries::committed_model(control_words(**words)) <= MAX_PAGES)]
    #[requires(forall<q: usize> queries::committed_model(control_words(**words)) <= q && q < MAX_PAGES ==>
        owner_bits(control_words(**words), q) == 0u64)]
    #[ensures(result@ == owner_population(control_words(**words), owner as u64,
        queries::committed_model(control_words(**words))))]
    #[ensures(result <= MAX_PAGES)]
    pub fn allocated_pages_proof(&self, owner: Owner, words: Ghost<&Perm<*const [u8]>>) -> usize {
        ghost!(owner_cast(owner));
        let image = snapshot!(control_words(**words));
        let committed = snapshot!(queries::committed_model(*image));
        let mut scanned = ghost!(0usize);
        proof_assert!(1u64 <= owner as u64 && owner as u64 <= 3u64);
        let mut count = 0;
        #[invariant((*scanned)@ == produced.len() && *scanned <= OWNER_WORDS)]
        #[invariant(count@ == owner_population(*image, owner as u64, *scanned * 32usize))]
        #[invariant(count@ <= (*scanned)@ * 32)]
        #[variant(OWNER_WORDS@ - produced.len())]
        for n in 0..ceil32(self.committed_pages_proof(words), 32) {
            let word = snapshot!(word_at(*image, OWNER_OFFSET, n));
            ghost!(matching_population(word.into_ghost().into_inner(), owner as u64));
            ghost!(word_count_step(image, owner as u64, n, word.into_ghost().into_inner()));
            let difference = self.word_proof(OWNER_OFFSET, n, words) ^ (EVEN_BITS * owner as u64);
            count += count_ones(!(difference | (difference >> 1)) & EVEN_BITS) as usize;
            ghost!(*scanned += 1);
        }
        ghost!(rounded_value(*scanned));
        ghost!(free_padding(image, owner as u64, committed.into_ghost().into_inner(), *scanned * 32usize));
        count
    }
}


#[check(ghost)]
#[bitwise_proof]
fn counting_cases() {
    // One Control, one Store and one Runtime page; 29 free padding pairs.
    let image = snapshot!(Seq::create(PAGE_BYTES@ / 8, |i|
        if i == HEADER_OFFSET@ / 8 { 3u64 }
        else if i == OWNER_OFFSET@ / 8 { 27u64 }
        else { 0u64 }));
    proof_assert!(well_sized(*image));
    proof_assert!(queries::committed_model(*image) == 3usize);
    proof_assert!(forall<q: usize> 3usize <= q && q < MAX_PAGES ==> owner_bits(*image, q) == 0u64);
    proof_assert!(owner_population(*image, 1u64, 3usize) == 1);
    proof_assert!(owner_population(*image, 2u64, 3usize) == 1);
    proof_assert!(owner_population(*image, 3u64, 3usize) == 1);
    proof_assert!(owner_population(*image, 1u64, 0usize) == 0);
    let bad_padding = snapshot!((*image).set(OWNER_OFFSET@ / 8, 91u64));
    proof_assert!(owner_bits(*bad_padding, 3usize) == 1u64);
    proof_assert!(!(forall<q: usize> 3usize <= q && q < MAX_PAGES ==>
        owner_bits(*bad_padding, q) == 0u64));
}

#[check(ghost)]
#[ensures(bit_population(0u64, 0) == 0)]
fn bit_population_anchor() {}

#[requires(bound(*pool, **words) && validation::config_well_formed(pool.config))]
#[requires(validation::saved_valid(control_words(**words), pool.config, pages))]
#[ensures(result@ == owner_population(control_words(**words), owner as u64, pages))]
fn validated_count_client<B: Backing + provider::ResourceBacking>(pool: &Pool<B>, owner: Owner, pages: usize,
    words: Ghost<&Perm<*const [u8]>>) -> usize {
    proof_assert!(queries::committed_model(control_words(**words)) == pages);
    pool.allocated_pages_proof(owner, words)
}
