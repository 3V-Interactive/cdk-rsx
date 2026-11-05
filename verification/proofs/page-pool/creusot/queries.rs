//! Exact source-linked ownership predicates and first-occupied search.
use super::*;
use super::bit_queries::{chunk_first_occupied, chunk_matches, pair_field};

#[logic(open(super))]
pub(super) fn committed_model(words: Seq<u64>) -> usize {
    word_at(words, HEADER_OFFSET, 0usize) as usize
}

#[logic(open(super))]
pub(super) fn all_owned(words: Seq<u64>, start: usize, end: usize, owner: u64) -> bool {
    pearlite! { forall<q: usize> start <= q && q < end ==> owner_bits(words, q) == owner }
}

impl<B: Backing + provider::ResourceBacking> Pool<B> {
    #[erasure(Pool::<B>::contains)]
    #[bitwise_proof]
    #[requires(well_sized(control_words(**words)))]
    #[requires(bound(*self, **words))]
    #[requires(committed_model(control_words(**words)) <= MAX_PAGES)]
    #[ensures(result == (pages.start <= pages.end && pages.end <= committed_model(control_words(**words))
        && all_owned(control_words(**words), pages.start, pages.end, owner as u64)))]
    pub fn contains_proof(&self, owner: Owner, pages: Range<usize>, words: Ghost<&Perm<*const [u8]>>) -> bool {
        let image = snapshot!(control_words(**words));
        if pages.start > pages.end || pages.end > self.committed_pages_proof(words) {
            return false;
        }
        let mut p = pages.start;
        #[invariant(pages.start <= p && p <= pages.end)]
        #[invariant(all_owned(*image, pages.start, p, owner as u64))]
        #[variant(pages.end@ - p@)]
        while p < pages.end {
            let slots = (32 - p % 32).min(pages.end - p);
            let mask = if slots == 32 {
                !0
            } else {
                ((1u64 << (slots * 2)) - 1) << ((p % 32) * 2)
            };
            let modeled_word = snapshot!(word_at(*image, OWNER_OFFSET, div32(p)));
            let matches = ghost! {
                let word = modeled_word.into_ghost().into_inner();
                let matches = chunk_matches(word, p % 32, slots, owner as u8);
                range_match_correspondence(image, p, slots, owner as u8, word, matches);
                matches
            };
            proof_assert!(*matches == (*modeled_word & mask == EVEN_BITS * owner as u64 & mask));
            if self.word_proof(OWNER_OFFSET, p / 32, words) & mask != EVEN_BITS * owner as u64 & mask {
                return false;
            }
            p += slots;
        }
        true
    }

    #[erasure(Pool::<B>::first_occupied)]
    #[bitwise_proof]
    #[requires(well_sized(control_words(**words)))]
    #[requires(bound(*self, **words))]
    #[requires(run.start <= MAX_PAGES && run.count <= MAX_PAGES - run.start)]
    #[ensures((result == None) == all_owned(control_words(**words), run.start, run.start + run.count, 0u64))]
    #[ensures(match result {
        None => true,
        Some(q) => run.start <= q && q < run.start + run.count
            && owner_bits(control_words(**words), q) != 0u64
            && all_owned(control_words(**words), run.start, q, 0u64),
    })]
    pub(super) fn first_occupied_proof(&self, run: Run, words: Ghost<&Perm<*const [u8]>>) -> Option<usize> {
        let image = snapshot!(control_words(**words));
        let end = run.start + run.count;
        let mut p = run.start;
        #[invariant(run.start <= p && p <= end)]
        #[invariant(all_owned(*image, run.start, p, 0u64))]
        #[variant(end@ - p@)]
        while p < end {
            let n = p / 32;
            let slots = (32 - p % 32).min(end - p);
            let mask = if slots == 32 {
                !0
            } else {
                ((1u64 << (slots * 2)) - 1) << ((p % 32) * 2)
            };
            let word = self.word_proof(OWNER_OFFSET, n, words);
            let value = word & mask;
            let first = ghost! {
                let first = chunk_first_occupied(word, p % 32, slots);
                occupied_chunk_correspondence(image, p, slots, word, first);
                first
            };
            if value != 0 {
                let base = n * 32;
                let bit = value.trailing_zeros();
                proof_assert!(*first == Some((bit as usize) >> 1usize));
                return Some(base + bit as usize / 2);
            }
            proof_assert!(*first == None);
            p += slots;
        }
        None
    }
}

#[check(ghost)]
#[bitwise_proof]
#[requires(p < MAX_PAGES && 0usize < slots && slots <= 32usize - mod32(p))]
#[requires(slots <= MAX_PAGES - p)]
#[ensures(forall<slot: usize> mod32(p) <= slot && slot < mod32(p) + slots ==>
    p <= div32(p) * 32usize + slot && div32(p) * 32usize + slot < p + slots
    && div32(div32(p) * 32usize + slot) == div32(p)
    && mod32(div32(p) * 32usize + slot) == slot)]
pub(super) fn query_geometry(p: usize, slots: usize) {}

#[check(ghost)]
#[bitwise_proof]
#[requires(well_sized(*image))]
#[requires(p < MAX_PAGES && 0usize < slots && slots <= 32usize - mod32(p))]
#[requires(slots <= MAX_PAGES - p && owner <= 3u8)]
#[requires(word == word_at(*image, OWNER_OFFSET, div32(p)))]
#[requires(matched == (forall<slot: usize> mod32(p) <= slot && slot < mod32(p) + slots ==> pair_field(word, slot) == owner as u64))]
#[ensures(matched == all_owned(*image, p, p + slots, owner as u64))]
fn range_match_correspondence(image: Snapshot<Seq<u64>>, p: usize, slots: usize, owner: u8, word: u64, matched: bool) {
    query_geometry(p, slots);
    owner_step_geometry(p, slots);
    proof_assert!(forall<q: usize> p <= q && q < p + slots ==> owner_bits(*image, q) == pair_field(word, mod32(q)));
    proof_assert!(forall<slot: usize> mod32(p) <= slot && slot < mod32(p) + slots ==>
        owner_bits(*image, div32(p) * 32usize + slot) == pair_field(word, slot));
}

#[check(ghost)]
#[bitwise_proof]
#[requires(well_sized(*image))]
#[requires(p < MAX_PAGES && 0usize < slots && slots <= 32usize - mod32(p))]
#[requires(slots <= MAX_PAGES - p)]
#[requires(word == word_at(*image, OWNER_OFFSET, div32(p)))]
#[requires((first == None) == (forall<slot: usize> mod32(p) <= slot && slot < mod32(p) + slots ==> pair_field(word, slot) == 0u64))]
#[requires(forall<slot: usize> first == Some(slot) ==> mod32(p) <= slot && slot < mod32(p) + slots
    && pair_field(word, slot) != 0u64
    && (forall<earlier: usize> mod32(p) <= earlier && earlier < slot ==> pair_field(word, earlier) == 0u64))]
#[ensures(match first {
    None => all_owned(*image, p, p + slots, 0u64),
    Some(slot) => p <= div32(p) * 32usize + slot && div32(p) * 32usize + slot < p + slots
        && owner_bits(*image, div32(p) * 32usize + slot) != 0u64
        && all_owned(*image, p, div32(p) * 32usize + slot, 0u64),
})]
fn occupied_chunk_correspondence(image: Snapshot<Seq<u64>>, p: usize, slots: usize, word: u64, first: Option<usize>) {
    query_geometry(p, slots);
    owner_step_geometry(p, slots);
    match first {
        None => range_match_correspondence(image, p, slots, 0, word, true),
        Some(slot) => {
            proof_assert!(owner_bits(*image, div32(p) * 32usize + slot) == pair_field(word, slot));
            proof_assert!(forall<q: usize> p <= q && q < div32(p) * 32usize + slot ==>
                mod32(p) <= mod32(q) && mod32(q) < slot && div32(q) == div32(p));
        }
    }
}

#[requires(well_sized(control_words(**words)) && bound(*pool, **words))]
#[requires(committed_model(control_words(**words)) <= MAX_PAGES)]
#[requires(pages.start <= pages.end && pages.end <= committed_model(control_words(**words)))]
#[requires(all_owned(control_words(**words), pages.start, pages.end, owner as u64))]
#[ensures(result)]
pub(super) fn contains_client<B: Backing + provider::ResourceBacking>(pool: &Pool<B>, owner: Owner, pages: Range<usize>, words: Ghost<&Perm<*const [u8]>>) -> bool {
    pool.contains_proof(owner, pages, words)
}

#[check(ghost)]
#[bitwise_proof]
fn query_cases() {
    let full_store = chunk_matches(EVEN_BITS * 2, 0, 32, 2);
    proof_assert!(full_store);
    let wrong_owner = chunk_matches(EVEN_BITS * 2, 0, 32, 1);
    proof_assert!(!wrong_owner);
    let empty = chunk_first_occupied(0, 0, 32);
    proof_assert!(empty == None);
    let last = chunk_first_occupied(2u64 << 62, 31, 1);
    proof_assert!(last == Some(31usize));
    let image = snapshot!(Seq::create(PAGE_BYTES@ / 8, |_| EVEN_BITS * 2u64));
    range_match_correspondence(image, MAX_PAGES - 1, 1, 2, EVEN_BITS * 2, true);
    proof_assert!(all_owned(*image, MAX_PAGES - 1usize, MAX_PAGES, 2u64));
    proof_assert!(all_owned(*image, MAX_PAGES, MAX_PAGES, 2u64));
}
