//! Source-linked quiescent Runtime reclamation, following arbitrary-image validation.
use super::*;
use super::provider::{PhysicalState, physical_words, physical_key, physical_byte_key, end_control, physical_bound, page_count};
use super::validation::{config_well_formed, saved_valid, saved_header, saved_coverage};
use super::queries::committed_model;
use super::lookup::exact_run;
use super::updates::{table_bit, boundary_consistent};
use super::partition::partition;

#[logic(open(super))]
pub(super) fn metadata_frame(before: Seq<u64>, after: Seq<u64>) -> bool {
    pearlite! { well_sized(before) && well_sized(after)
        && forall<i> 0 <= i && i < before.len()
            && !(OWNER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8)
            ==> after[i] == before[i] }
}

#[logic(open(super))]
pub(super) fn reclaimed_prefix(before: Seq<u64>, after: Seq<u64>, cursor: usize) -> bool {
    pearlite! { cursor <= MAX_PAGES && metadata_frame(before, after)
        && (forall<q: usize> q < MAX_PAGES ==> owner_bits(after, q) ==
            if q < cursor && owner_bits(before, q) == 1u64 { 0u64 } else { owner_bits(before, q) })
        && (forall<q: usize> q < MAX_PAGES ==> table_bit(after, HEAD_OFFSET, q) ==
            if q < cursor && owner_bits(before, q) == 1u64 { false }
            else { table_bit(before, HEAD_OFFSET, q) })
        && (forall<q: usize> q < MAX_PAGES ==> table_bit(after, END_OFFSET, q) ==
            if q < cursor && owner_bits(before, q) == 1u64 { false }
            else { table_bit(before, END_OFFSET, q) }) }
}

#[check(ghost)]
#[requires(saved_header(*before, config, pages) && metadata_frame(*before, *after))]
#[ensures(saved_header(*after, config, pages))]
fn header_frame(before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>, config: Config, pages: usize) {
    proof_assert!(forall<n: usize> n < 8usize ==>
        word_at(*after, HEADER_OFFSET, n) == word_at(*before, HEADER_OFFSET, n));
    proof_assert!(word_at(*after, ROOT_BYTES, 0usize) == word_at(*before, ROOT_BYTES, 0usize));
    proof_assert!(word_at(*after, ROOT_BYTES, 1usize) == word_at(*before, ROOT_BYTES, 1usize));
}

#[check(ghost)]
#[requires(saved_valid(*image, config, pages) && config_well_formed(config))]
#[ensures(config.reserved_pages <= pages && pages <= MAX_PAGES)]
#[ensures(reclaimed_prefix(*image, *image, config.reserved_pages))]
#[ensures(forall<q: usize> q < config.reserved_pages ==> owner_bits(*image, q) != 1u64)]
fn prefix_start(image: Snapshot<Seq<u64>>, config: Config, pages: usize) {
    proof_assert!(forall<q: usize> q < config.reserved_pages ==> owner_bits(*image, q) == 3u64);
}

#[check(ghost)]
#[requires(reclaimed_prefix(*before, *after, cursor))]
#[ensures(forall<q: usize> q < cursor ==> owner_bits(*after, q) != 1u64)]
fn prefix_no_runtime(before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>, cursor: usize) {}

#[check(ghost)]
#[requires(reclaimed_prefix(*before, *after, cursor) && cursor < MAX_PAGES)]
#[requires(owner_bits(*after, cursor) != 1u64)]
#[ensures(reclaimed_prefix(*before, *after, cursor + 1usize))]
fn skip_non_runtime(before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>, cursor: usize) {
    proof_assert!(owner_bits(*before, cursor) != 1u64);
}

#[check(ghost)]
#[requires(exact_run(*image, 1u64, run) && run.start <= cursor && cursor < run.start + run.count)]
#[requires(forall<q: usize> q < cursor ==> owner_bits(*image, q) != 1u64)]
#[ensures(run.start == cursor)]
fn run_starts_at_cursor(image: Snapshot<Seq<u64>>, cursor: usize, run: Run) {}

#[check(ghost)]
#[requires(reclaimed_prefix(*original, *before, run.start))]
#[requires(exact_run(*before, 1u64, run) && metadata_frame(*before, *after))]
#[requires(forall<q: usize> q < MAX_PAGES ==> owner_bits(*after, q) ==
    if run.start <= q && q < run.start + run.count { 0u64 } else { owner_bits(*before, q) })]
#[requires(forall<q: usize> q < MAX_PAGES ==> table_bit(*after, HEAD_OFFSET, q) ==
    if q == run.start { false } else { table_bit(*before, HEAD_OFFSET, q) })]
#[requires(forall<q: usize> q < MAX_PAGES ==> table_bit(*after, END_OFFSET, q) ==
    if q == run.start + run.count - 1usize { false } else { table_bit(*before, END_OFFSET, q) })]
#[ensures(reclaimed_prefix(*original, *after, run.start + run.count))]
fn prefix_after_release(original: Snapshot<Seq<u64>>, before: Snapshot<Seq<u64>>,
    after: Snapshot<Seq<u64>>, run: Run) {
    proof_assert!(forall<q: usize> run.start <= q && q < run.start + run.count ==>
        owner_bits(*original, q) == 1u64);
    proof_assert!(forall<q: usize> run.start <= q && q < run.start + run.count ==>
        !table_bit(*after, HEAD_OFFSET, q) && !table_bit(*after, END_OFFSET, q));
}

#[check(ghost)]
#[requires(saved_valid(*before, config, pages) && metadata_frame(*before, *after))]
#[requires(partition(*after) && free_consistent(*after))]
#[requires(boundary_consistent(*after, HEAD_OFFSET, HEAD_SUMMARY_OFFSET))]
#[requires(boundary_consistent(*after, END_OFFSET, END_SUMMARY_OFFSET))]
#[requires(exact_run(*before, 1u64, run))]
#[requires(forall<q: usize> q < MAX_PAGES ==> owner_bits(*after, q) ==
    if run.start <= q && q < run.start + run.count { 0u64 } else { owner_bits(*before, q) })]
#[ensures(saved_valid(*after, config, pages))]
fn valid_after_release(before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>,
    config: Config, pages: usize, run: Run) {
    header_frame(before, after, config, pages);
    proof_assert!(forall<q: usize> q < MAX_PAGES && run.start <= q && q < run.start + run.count ==>
        owner_bits(*before, q) == 1u64);
    proof_assert!(saved_coverage(*after, config));
}

#[check(ghost)]
#[requires(reclaimed_prefix(*before, *after, cursor))]
#[requires(exact_run(*before, owner, run) && (owner == 2u64 || owner == 3u64))]
#[ensures(exact_run(*after, owner, run))]
fn retained_run_preserved(before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>,
    cursor: usize, owner: u64, run: Run) {
    proof_assert!(forall<q: usize> run.start <= q && q < run.start + run.count ==>
        owner_bits(*before, q) == owner && owner_bits(*after, q) == owner);
    proof_assert!(forall<q: usize> run.start <= q && q < run.start + run.count ==>
        table_bit(*before, HEAD_OFFSET, q) == table_bit(*after, HEAD_OFFSET, q)
        && table_bit(*before, END_OFFSET, q) == table_bit(*after, END_OFFSET, q));
}

#[check(ghost)]
#[requires(reclaimed_prefix(*before, *after, cursor) && pages <= cursor)]
#[requires(saved_valid(*before, config, pages))]
#[ensures(reclaimed_prefix(*before, *after, MAX_PAGES))]
fn prefix_complete(before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>,
    config: Config, pages: usize, cursor: usize) {
    proof_assert!(forall<q: usize> pages <= q && q < MAX_PAGES ==> owner_bits(*before, q) == 0u64);
}

#[check(ghost)]
#[requires(reclaimed_prefix(*before, *after, MAX_PAGES))]
#[ensures(forall<owner: u64, run: Run> (owner == 2u64 || owner == 3u64)
    && exact_run(*before, owner, run) ==> exact_run(*after, owner, run))]
fn all_retained_runs_preserved(before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>) {
    proof_assert!(forall<q: usize> q < MAX_PAGES && owner_bits(*before, q) != 1u64 ==>
        owner_bits(*after, q) == owner_bits(*before, q)
        && table_bit(*after, HEAD_OFFSET, q) == table_bit(*before, HEAD_OFFSET, q)
        && table_bit(*after, END_OFFSET, q) == table_bit(*before, END_OFFSET, q));
}

impl<B: Backing + provider::ResourceBacking> Pool<B> {
    #[erasure(Pool::<B>::recover_runtime)]
    #[requires(config_well_formed(self.config))]
    #[requires(well_sized(physical_words(**physical)))]
    #[requires(physical_bound(self.backing, **physical))]
    #[ensures((^self).config == (*self).config)]
    #[ensures(provider::backing_payload((^self).backing) == provider::backing_payload(self.backing))]
    #[ensures(provider::backing_end((^self).backing) == provider::backing_end(self.backing))]
    #[ensures(physical_bound((^self).backing, ^*physical))]
    #[ensures(physical_key(^*physical) == physical_key(**physical))]
    #[ensures(physical_byte_key(^*physical) == physical_byte_key(**physical))]
    #[ensures(end_control(^*physical) == end_control(**physical))]
    #[ensures(page_count(^*physical) == page_count(**physical))]
    #[ensures(match result {
        Ok(()) => saved_valid(physical_words(**physical), (*self).config, page_count(**physical))
            && saved_valid(physical_words(^*physical), (^self).config, page_count(^*physical))
            && reclaimed_prefix(physical_words(**physical), physical_words(^*physical), MAX_PAGES)
            && (forall<q: usize> q < MAX_PAGES ==> owner_bits(physical_words(^*physical), q) != 1u64)
            && (forall<owner: u64, run: Run> (owner == 2u64 || owner == 3u64)
                && exact_run(physical_words(**physical), owner, run)
                ==> exact_run(physical_words(^*physical), owner, run)),
        Err(PoolError::Corrupt) => !saved_valid(physical_words(**physical), (*self).config, page_count(**physical))
            && physical_words(^*physical) == physical_words(**physical),
        _ => false,
    })]
    pub(super) fn recover_runtime_proof(&mut self, mut physical: Ghost<&mut PhysicalState>) -> Result<(), PoolError> {
        let before = snapshot!(physical_words(**physical));
        let config = snapshot!(self.config);
        let pages = snapshot!(page_count(**physical));
        let key = snapshot!(physical_key(**physical));
        let byte_key = snapshot!(physical_byte_key(**physical));
        let payload_before = snapshot!(provider::backing_payload(self.backing));
        let backing_before = snapshot!(self.backing);
        self.validate_proof(ghost!(&**physical))?;
        let mut words = ghost!((**physical).control_mut());
        proof_assert!(bound(*self, **words));
        ghost!(prefix_start(before, self.config, pages.into_ghost().into_inner()));
        let final_words = snapshot!(*words);
        let mut p = self.config.reserved_pages;
        #[invariant(^*words == ^*final_words)]
        #[invariant(config_well_formed(self.config) && self.config == *config)]
        #[invariant(provider::backing_pages(self.backing) == *pages)]
        #[invariant(*(**words).ward() == *byte_key)]
        #[invariant(provider::backing_payload(self.backing) == *payload_before)]
        #[invariant(provider::backing_end(self.backing) == provider::backing_end(*backing_before))]
        #[invariant(bound(*self, **words) && (**words).ward().thin().offset_logic(-ROOT_BYTES@) as *mut u8 == *key)]
        #[invariant(config.reserved_pages <= p && p <= *pages && *pages <= MAX_PAGES)]
        #[invariant(saved_valid(control_words(**words), *config, *pages))]
        #[invariant(committed_model(control_words(**words)) == *pages)]
        #[invariant(reclaimed_prefix(*before, control_words(**words), p))]
        #[variant((*pages)@ - p@)]
        while p < self.committed_pages_proof(ghost!(&**words)) {
            let current = snapshot!(control_words(**words));
            ghost!(prefix_no_runtime(before, current, p));
            if self.owner_proof(p, ghost!(&**words)) == Owner::Runtime as u8 {
                let run = self
                    .containing_proof(Owner::Runtime, p, ghost!(&**words))
                    .ok_or(PoolError::Corrupt)?;
                ghost!(run_starts_at_cursor(current, p, run));
                unsafe {
                    self.release_proof(Owner::Runtime, run, ghost!(&mut **words))?;
                }
                let after = snapshot!(control_words(**words));
                proof_assert!(metadata_frame(*current, *after));
                ghost!(valid_after_release(current, after, self.config, pages.into_ghost().into_inner(), run));
                ghost!(prefix_after_release(before, current, after, run));
                p += run.count;
            } else {
                ghost!(skip_non_runtime(before, current, p));
                p += 1;
            }
        }
        let after = snapshot!(control_words(**words));
        ghost!(prefix_complete(before, after, self.config, pages.into_ghost().into_inner(), p));
        ghost!(prefix_no_runtime(before, after, MAX_PAGES));
        ghost!(all_retained_runs_preserved(before, after));
        Ok(())
    }

    #[check(terminates)]
    #[erasure(Pool::<B>::attach)]
    #[ensures(result.backing == backing && result.config == config)]
    pub unsafe fn attach_proof(backing: B, config: Config) -> Self {
        Self { backing, config }
    }

    #[check(terminates)]
    #[erasure(Pool::<B>::into_backing)]
    #[ensures(result == self.backing)]
    pub fn into_backing_proof(self) -> B {
        self.backing
    }
}

#[logic(open(self))]
fn recovery_image(reclaimed: bool) -> Seq<u64> {
    pearlite! { Seq::create(PAGE_BYTES@ / 8, |i|
        if i == HEADER_OFFSET@ / 8 { 5u64 }
        else if i == HEADER_OFFSET@ / 8 + 1 { !5u64 }
        else if i == HEADER_OFFSET@ / 8 + 3 { !0u64 }
        else if i == HEADER_OFFSET@ / 8 + 4 { MAX_PAGES as u64 }
        else if i == HEADER_OFFSET@ / 8 + 5 { METADATA_END as u64 }
        else if i == HEADER_OFFSET@ / 8 + 6 { 1u64 }
        else if i == OWNER_OFFSET@ / 8 { if reclaimed { 643u64 } else { 663u64 } }
        else if i == HEAD_OFFSET@ / 8 || i == END_OFFSET@ / 8 { if reclaimed { 25u64 } else { 31u64 } }
        else if i == HEAD_SUMMARY_OFFSET@ / 8 || i == END_SUMMARY_OFFSET@ / 8 { 1u64 }
        else if FREE_OFFSET@ / 8 <= i && i < HEAD_SUMMARY_OFFSET@ / 8 { !0u64 }
        else { 0u64 }) }
}

/// Five committed pages include separate adjacent Runtime and Store runs.
/// These logical images establish satisfiability, not a physical permission.
#[check(ghost)]
#[bitwise_proof]
fn recovery_cases() {
    let config = snapshot!(Config {
        reserved_pages: 1usize, max_pages: MAX_PAGES, alignment_origin: 0usize, protected: None,
    });
    let before = snapshot!(recovery_image(false));
    let after = snapshot!(recovery_image(true));
    proof_assert!(config_well_formed(*config));
    proof_assert!(forall<p: usize> p < MAX_PAGES ==> owner_bits(*before, p) ==
        if p == 0usize { 3u64 } else if p == 1usize || p == 2usize { 1u64 }
        else if p == 3usize || p == 4usize { 2u64 } else { 0u64 });
    proof_assert!(forall<p: usize> p < MAX_PAGES ==> owner_bits(*after, p) ==
        if p == 0usize { 3u64 } else if p == 3usize || p == 4usize { 2u64 } else { 0u64 });
    proof_assert!(forall<p: usize> p < MAX_PAGES ==>
        table_bit(*before, HEAD_OFFSET, p) == (p < 5usize)
        && table_bit(*before, END_OFFSET, p) == (p < 5usize));
    proof_assert!(forall<p: usize> p < MAX_PAGES ==>
        table_bit(*after, HEAD_OFFSET, p) == (p == 0usize || p == 3usize || p == 4usize)
        && table_bit(*after, END_OFFSET, p) == (p == 0usize || p == 3usize || p == 4usize));
    proof_assert!(partition(*before) && partition(*after));
    proof_assert!(saved_header(*before, *config, 5usize) && saved_header(*after, *config, 5usize));
    proof_assert!(saved_coverage(*before, *config) && saved_coverage(*after, *config));
    proof_assert!(forall<n: usize> n < OWNER_WORDS ==>
        word_at(*before, OWNER_OFFSET, n) == if n == 0usize { 663u64 } else { 0u64 });
    proof_assert!(forall<n: usize> n < OWNER_WORDS ==>
        word_at(*after, OWNER_OFFSET, n) == if n == 0usize { 643u64 } else { 0u64 });
    proof_assert!(free_consistent(*before) && free_consistent(*after));
    proof_assert!(boundary_consistent(*before, HEAD_OFFSET, HEAD_SUMMARY_OFFSET));
    proof_assert!(boundary_consistent(*before, END_OFFSET, END_SUMMARY_OFFSET));
    proof_assert!(boundary_consistent(*after, HEAD_OFFSET, HEAD_SUMMARY_OFFSET));
    proof_assert!(boundary_consistent(*after, END_OFFSET, END_SUMMARY_OFFSET));
    proof_assert!(saved_valid(*before, *config, 5usize) && saved_valid(*after, *config, 5usize));
    proof_assert!(metadata_frame(*before, *after));
    proof_assert!(reclaimed_prefix(*before, *after, MAX_PAGES));
    proof_assert!(exact_run(*before, 1u64, Run { start: 1usize, count: 1usize }));
    proof_assert!(exact_run(*before, 1u64, Run { start: 2usize, count: 1usize }));
    proof_assert!(!exact_run(*before, 1u64, Run { start: 1usize, count: 2usize }));
    proof_assert!(exact_run(*before, 2u64, Run { start: 3usize, count: 1usize }));
    proof_assert!(exact_run(*before, 2u64, Run { start: 4usize, count: 1usize }));
    proof_assert!(exact_run(*after, 2u64, Run { start: 3usize, count: 1usize }));
    proof_assert!(exact_run(*after, 2u64, Run { start: 4usize, count: 1usize }));
    proof_assert!(!exact_run(*after, 2u64, Run { start: 3usize, count: 2usize }));
    proof_assert!(exact_run(*after, 3u64, Run { start: 0usize, count: 1usize }));
    let corrupt = snapshot!((*before).set(HEADER_OFFSET@ / 8 + 1, 0u64));
    proof_assert!(!saved_valid(*corrupt, *config, 5usize));
}
