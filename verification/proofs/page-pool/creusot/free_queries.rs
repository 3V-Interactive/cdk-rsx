//! Source-linked search of free owner pairs and the owner-word summary.
use super::*;
use super::bit_queries::pair_field;
use super::free_bits::{first_free_in_word, first_set_in_suffix, free_pairs};
use super::queries::query_geometry;

#[logic(open(super))]
pub(super) fn all_occupied(image: Seq<u64>, start: usize, end: usize) -> bool {
    pearlite! { forall<q: usize> start <= q && q < end ==> owner_bits(image, q) != 0u64 }
}

#[logic(open(super))]
pub(super) fn maximum_model<B>(pool: Pool<B>) -> usize { pool.config.max_pages }

#[check(ghost)]
#[bitwise_proof]
#[requires(well_sized(*image) && p < MAX_PAGES)]
#[requires(word == word_at(*image, OWNER_OFFSET, div32(p)))]
#[requires((first == None) == (forall<slot: usize> mod32(p) <= slot && slot < 32usize ==> pair_field(word, slot) != 0u64))]
#[requires(forall<slot: usize> first == Some(slot) ==> mod32(p) <= slot && slot < 32usize
    && pair_field(word, slot) == 0u64
    && (forall<earlier: usize> mod32(p) <= earlier && earlier < slot ==> pair_field(word, earlier) != 0u64))]
#[ensures((first == None) == all_occupied(*image, p, (div32(p) + 1usize) * 32usize))]
#[ensures(match first {
    None => true,
    Some(slot) => p <= div32(p) * 32usize + slot && div32(p) * 32usize + slot < (div32(p) + 1usize) * 32usize
        && owner_bits(*image, div32(p) * 32usize + slot) == 0u64
        && all_occupied(*image, p, div32(p) * 32usize + slot),
})]
fn free_word_correspondence(image: Snapshot<Seq<u64>>, p: usize, word: u64, first: Option<usize>) {
    let slots = 32 - p % 32;
    query_geometry(p, slots);
    owner_step_geometry(p, slots);
    proof_assert!(p + slots == (div32(p) + 1usize) * 32usize);
    match first {
        None => {
            proof_assert!(forall<q: usize> p <= q && q < p + slots ==>
                owner_bits(*image, q) == pair_field(word, mod32(q)));
        }
        Some(slot) => {
            proof_assert!(owner_bits(*image, div32(p) * 32usize + slot) == pair_field(word, slot));
            proof_assert!(forall<q: usize> p <= q && q < div32(p) * 32usize + slot ==>
                mod32(p) <= mod32(q) && mod32(q) < slot && div32(q) == div32(p));
        }
    }
}

#[check(ghost)]
#[bitwise_proof]
#[requires(n < OWNER_WORDS)]
#[ensures(n < (div64(n) + 1usize) * 64usize && (div64(n) + 1usize) * 64usize <= OWNER_WORDS)]
#[ensures(forall<bit: usize> mod64(n) <= bit && bit < 64usize ==>
    n <= div64(n) * 64usize + bit && div64(n) * 64usize + bit < (div64(n) + 1usize) * 64usize
    && div64(div64(n) * 64usize + bit) == div64(n)
    && mod64(div64(n) * 64usize + bit) == bit)]
#[ensures(forall<w: usize> n <= w && w < (div64(n) + 1usize) * 64usize ==>
    div64(w) == div64(n) && mod64(n) <= mod64(w))]
#[ensures(forall<bit: usize, w: usize> mod64(n) <= bit && bit < 64usize && n <= w && w < div64(n) * 64usize + bit ==>
    div64(w) == div64(n) && mod64(n) <= mod64(w) && mod64(w) < bit)]
fn summary_geometry(n: usize) {}

#[check(ghost)]
#[bitwise_proof]
#[requires(well_sized(*image) && n < OWNER_WORDS)]
#[requires(word == word_at(*image, FREE_OFFSET, div64(n)))]
#[requires((choice == None) == (forall<bit: usize> mod64(n) <= bit && bit < 64usize ==> word & (1u64 << bit) == 0u64))]
#[requires(forall<bit: usize> choice == Some(bit) ==> mod64(n) <= bit && bit < 64usize && word & (1u64 << bit) != 0u64
    && (forall<earlier: usize> mod64(n) <= earlier && earlier < bit ==> word & (1u64 << earlier) == 0u64))]
#[ensures(match choice {
    None => forall<w: usize> n <= w && w < (div64(n) + 1usize) * 64usize ==> !free_bit(*image, w),
    Some(bit) => n <= div64(n) * 64usize + bit && div64(n) * 64usize + bit < OWNER_WORDS
        && free_bit(*image, div64(n) * 64usize + bit)
        && (forall<w: usize> n <= w && w < div64(n) * 64usize + bit ==> !free_bit(*image, w)),
})]
fn summary_choice_correspondence(image: Snapshot<Seq<u64>>, n: usize, word: u64, choice: Option<usize>) {
    summary_geometry(n);
    match choice {
        None => {
            proof_assert!(forall<w: usize> n <= w && w < (div64(n) + 1usize) * 64usize ==>
                free_bit(*image, w) == (word & (1u64 << mod64(w)) != 0u64));
        }
        Some(bit) => {
            proof_assert!(free_bit(*image, div64(n) * 64usize + bit));
        }
    }
}

// A ghost-only induction turns summary-word facts into page-level coverage.
#[check(ghost)]
#[bitwise_proof]
#[requires(well_sized(*image) && free_consistent(*image))]
#[requires(start <= end && end <= OWNER_WORDS)]
#[requires(forall<w: usize> start <= w && w < end ==> !free_bit(*image, w))]
#[ensures(all_occupied(*image, start * 32usize, end * 32usize))]
fn summary_prefix_full(image: Snapshot<Seq<u64>>, start: usize, end: usize) {
    let mut w = start;
    #[invariant(start <= w && w <= end)]
    #[invariant(all_occupied(*image, start * 32usize, w * 32usize))]
    #[variant(end@ - w@)]
    while w < end {
        let modeled_word = snapshot!(word_at(*image, OWNER_OFFSET, w));
        ghost! {
            let word = modeled_word.into_ghost().into_inner();
            let first = first_free_in_word(word, 0);
            proof_assert!(free_pairs(word) == 0u64);
            proof_assert!(first == None);
            free_word_correspondence(image, w * 32, word, first);
        };
        w += 1;
    }
}

impl<B: Backing + provider::ResourceBacking> Pool<B> {
    #[check(terminates)]
    #[erasure(Pool::<B>::next_free)]
    #[bitwise_proof]
    #[requires(well_sized(control_words(**words)) && bound(*self, **words))]
    #[requires(self.config.max_pages <= MAX_PAGES && free_consistent(control_words(**words)))]
    #[ensures((result == None) == (from >= self.config.max_pages || all_occupied(control_words(**words), from, MAX_PAGES)))]
    #[ensures(match result {
        None => true,
        Some(q) => from < self.config.max_pages && from <= q && q < MAX_PAGES
            && owner_bits(control_words(**words), q) == 0u64
            && all_occupied(control_words(**words), from, q),
    })]
    pub(super) fn next_free_proof(&self, from: usize, words: Ghost<&Perm<*const [u8]>>) -> Option<usize> {
        let image = snapshot!(control_words(**words));
        if from >= self.config.max_pages {
            return None;
        }
        let mut n = from / 32;
        let mut free =
            !(self.word_proof(OWNER_OFFSET, n, words) | (self.word_proof(OWNER_OFFSET, n, words) >> 1)) & EVEN_BITS;
        free &= !0u64 << ((from % 32) * 2);
        let initial_word = snapshot!(word_at(*image, OWNER_OFFSET, div32(from)));
        let initial = ghost! {
            let word = initial_word.into_ghost().into_inner();
            let first = first_free_in_word(word, from % 32);
            free_word_correspondence(image, from, word, first);
            first
        };
        if free != 0 {
            proof_assert!(*initial == Some((free.trailing_zeros_logic() as usize) >> 1usize));
            return Some(n * 32 + free.trailing_zeros() as usize / 2);
        }
        proof_assert!(*initial == None);
        n += 1;
        #[invariant(n <= OWNER_WORDS)]
        #[invariant(div32(from) < n)]
        #[invariant(all_occupied(*image, from, n * 32usize))]
        #[variant(OWNER_WORDS@ - n@)]
        while n < OWNER_WORDS {
            let mut summary = self.word_proof(FREE_OFFSET, n / 64, words) & (!0u64 << (n % 64));
            let modeled_summary = snapshot!(word_at(*image, FREE_OFFSET, div64(n)));
            let selection = ghost! {
                let word = modeled_summary.into_ghost().into_inner();
                let choice = first_set_in_suffix(word, n % 64);
                summary_choice_correspondence(image, n, word, choice);
                match choice {
                    None => summary_prefix_full(image, n, (n / 64 + 1) * 64),
                    Some(bit) => summary_prefix_full(image, n, n / 64 * 64 + bit),
                }
                choice
            };
            if summary == 0 {
                proof_assert!(*selection == None);
                n = (n / 64 + 1) * 64;
                continue;
            }
            let old_n = snapshot!(n);
            n = n / 64 * 64 + summary.trailing_zeros() as usize;
            proof_assert!(*selection == Some(n - div64(*old_n) * 64usize));
            proof_assert!(n < OWNER_WORDS && free_bit(*image, n));
            proof_assert!(all_occupied(*image, from, n * 32usize));
            summary = !(self.word_proof(OWNER_OFFSET, n, words) | (self.word_proof(OWNER_OFFSET, n, words) >> 1)) & EVEN_BITS;
            let selected_word = snapshot!(word_at(*image, OWNER_OFFSET, n));
            let first = ghost! {
                let word = selected_word.into_ghost().into_inner();
                let first = first_free_in_word(word, 0);
                free_word_correspondence(image, n * 32, word, first);
                first
            };
            proof_assert!(summary != 0u64);
            proof_assert!(*first == Some((summary.trailing_zeros_logic() as usize) >> 1usize));
            return Some(n * 32 + summary.trailing_zeros() as usize / 2);
        }
        None
    }
}

#[requires(well_sized(control_words(**words)) && bound(*pool, **words))]
#[requires(pool.config.max_pages == 70usize && free_consistent(control_words(**words)))]
#[requires(owner_bits(control_words(**words), 69usize) != 0u64 && owner_bits(control_words(**words), 70usize) == 0u64)]
#[ensures(result == Some(70usize))]
pub(super) fn next_free_limit_client<B: Backing + provider::ResourceBacking>(pool: &Pool<B>, words: Ghost<&Perm<*const [u8]>>) -> Option<usize> {
    pool.next_free_proof(69, words)
}

#[check(ghost)]
#[bitwise_proof]
fn free_query_cases() {
    let last_slot = first_free_in_word(!0u64 >> 2, 0);
    proof_assert!(last_slot == Some(31usize));
    let full = first_free_in_word(!0, 0);
    proof_assert!(full == None);
    let last_word = first_set_in_suffix(1u64 << 63, 0);
    proof_assert!(last_word == Some(63usize));
    let image = snapshot!(Seq::create(PAGE_BYTES@ / 8, |i|
        if OWNER_OFFSET@ / 8 <= i && i < HEAD_OFFSET@ / 8 {
            if i == OWNER_OFFSET@ / 8 { EVEN_BITS | 3u64 }
            else if i == OWNER_OFFSET@ / 8 + 1 { EVEN_BITS }
            else if i == OWNER_OFFSET@ / 8 + 2 { EVEN_BITS & ((1u64 << 12usize) - 1u64) }
            else { 0u64 }
        } else if FREE_OFFSET@ / 8 <= i && i < HEAD_SUMMARY_OFFSET@ / 8 {
            if i == FREE_OFFSET@ / 8 { !0u64 << 2usize } else { !0u64 }
        } else if i == HEAD_OFFSET@ / 8 { 3u64 }
        else if i == END_OFFSET@ / 8 { 1u64 }
        else if i == END_OFFSET@ / 8 + 1 { 1u64 << 5usize }
        else if i == HEAD_SUMMARY_OFFSET@ / 8 { 1u64 }
        else if i == END_SUMMARY_OFFSET@ / 8 { 3u64 }
        else if i == HEADER_OFFSET@ / 8 { 70u64 }
        else if i == HEADER_OFFSET@ / 8 + 1 { !70u64 }
        else if i == HEADER_OFFSET@ / 8 + 3 { !0u64 }
        else if i == HEADER_OFFSET@ / 8 + 4 { 70u64 }
        else if i == HEADER_OFFSET@ / 8 + 5 { METADATA_END as u64 }
        else if i == HEADER_OFFSET@ / 8 + 6 { 1u64 }
        else { 0u64 }));
    proof_assert!(well_sized(*image) && free_consistent(*image));
    proof_assert!(owner_bits(*image, 69usize) != 0u64 && owner_bits(*image, 70usize) == 0u64);
}
