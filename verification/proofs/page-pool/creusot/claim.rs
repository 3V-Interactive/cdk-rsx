//! Source-linked allocation, conditional on the explicit physical provider TCB.
use super::*;
use super::provider::*;
use super::queries::{all_owned, committed_model};
use super::free_queries::all_occupied;
use super::validation::{config_well_formed, saved_valid, saved_header, saved_coverage, config_control};
use super::updates::{table_bit, boundary_consistent};
use super::partition::partition;
use super::lookup::exact_run;
use super::equality::owner_eq;

#[check(ghost)]
#[bitwise_proof]
#[requires(alignment != 0usize && alignment & (alignment - 1usize) == 0usize)]
#[requires(base@ + alignment@ - 1 <= usize::MAX@)]
#[ensures(base <= (base + (alignment - 1usize)) & !(alignment - 1usize))]
#[ensures(((base + (alignment - 1usize)) & !(alignment - 1usize)) & (alignment - 1usize) == 0usize)]
fn rounded_alignment(base: usize, alignment: usize) {}

#[check(ghost)]
#[bitwise_proof]
#[requires(from@ + origin@ + alignment@ - 1 <= usize::MAX@)]
#[requires(alignment != 0usize && alignment & (alignment - 1usize) == 0usize)]
#[requires(rounded == ((from + origin + (alignment - 1usize)) & !(alignment - 1usize)))]
#[ensures(origin <= rounded && from <= rounded - origin)]
#[ensures((rounded - origin)@ + origin@ <= usize::MAX@)]
#[ensures((rounded - origin) + origin == rounded)]
#[ensures(rounded & (alignment - 1usize) == 0usize)]
#[ensures(alignment == 1usize ==> rounded - origin == from)]
fn candidate_arithmetic(from: usize, origin: usize, alignment: usize, rounded: usize) {
    rounded_alignment(from + origin, alignment);
}

/// Connect the actual checked-add Options using their checked std contracts.
#[check(ghost)]
#[bitwise_proof]
#[requires(alignment != 0usize)]
#[requires(forall<base: usize> absolute == Some(base) ==> base@ == from@ + origin@)]
#[requires(match absolute {
    None => padded == None,
    Some(base) => forall<total: usize> padded == Some(total) ==>
        total@ == base@ + alignment@ - 1 && total == base + (alignment - 1usize),
})]
#[ensures(match padded {
    None => true,
    Some(total) => from@ + origin@ + alignment@ - 1 <= usize::MAX@
        && total == from + origin + (alignment - 1usize),
})]
fn padded_result(from: usize, origin: usize, alignment: usize,
    absolute: Option<usize>, padded: Option<usize>) {
    if let Some(total) = padded {
        if let Some(base) = absolute {
            proof_assert!(base == from + origin);
            proof_assert!(total == from + origin + (alignment - 1usize));
        }
    }
}

#[check(ghost)]
#[bitwise_proof]
#[requires(origin <= rounded)]
#[requires((relative == None) == (rounded@ - origin@ < 0 || usize::MAX@ < rounded@ - origin@))]
#[requires(forall<candidate: usize> relative == Some(candidate) ==> candidate@ == rounded@ - origin@)]
#[ensures(relative == Some(rounded - origin))]
fn subtracted_result(origin: usize, rounded: usize, relative: Option<usize>) {
    proof_assert!(relative != None);
    if let Some(candidate) = relative {
        proof_assert!(candidate == rounded - origin);
    }
}

#[check(ghost)]
#[bitwise_proof]
#[requires(origin <= rounded && from <= rounded - origin)]
#[requires(rounded & (alignment - 1usize) == 0usize)]
#[requires(rounded - origin == from || alignment != 1usize)]
#[requires(candidate@ == rounded@ - origin@)]
#[ensures(candidate == rounded - origin && from <= candidate)]
#[ensures(candidate@ + origin@ <= usize::MAX@)]
#[ensures((candidate + origin) & (alignment - 1usize) == 0usize)]
#[ensures(alignment == 1usize ==> candidate == from)]
#[requires(config_well_formed(config) && origin == config.alignment_origin)]
#[requires(no_fit_before(*image, config, count, alignment, *pages, from))]
#[requires(alignment != 0usize && alignment & (alignment - 1usize) == 0usize)]
#[requires(from@ + origin@ + alignment@ - 1 <= usize::MAX@)]
#[requires(rounded == ((from + origin + (alignment - 1usize)) & !(alignment - 1usize)))]
#[ensures(no_fit_before(*image, config, count, alignment, *pages, candidate))]
#[ensures(committed_fit(*image, config, count, alignment, *pages) ==>
    candidate@ + count@ <= (*pages)@ && candidate@ + count@ <= config.max_(*pages)@)]
fn unbase_candidate(from: usize, origin: usize, alignment: usize, rounded: usize, candidate: usize,
    image: Snapshot<Seq<u64>>, config: Config, count: usize, pages: Snapshot<usize>) {
    proof_assert!(candidate == rounded - origin);
    committed_rounding_keeps_candidate(image, config, count, alignment, pages, from, candidate);
    committed_cursor_bound(image, config, count, alignment, pages, candidate);
}

#[check(ghost)]
#[bitwise_proof]
#[requires(cursor <= free && free <= candidate && candidate <= used && used < MAX_PAGES)]
#[ensures(MAX_PAGES@ - (used + 1usize)@ < MAX_PAGES@ - cursor@)]
#[requires(config_well_formed(config))]
#[requires(no_fit_before(*image, config, count, alignment, *pages, candidate))]
#[requires(used@ < candidate@ + count@ && owner_bits(*image, used) != 0u64)]
#[ensures(no_fit_before(*image, config, count, alignment, *pages, used + 1usize))]
fn search_progress(cursor: usize, free: usize, candidate: usize, used: usize,
    image: Snapshot<Seq<u64>>, config: Config, count: usize, alignment: usize, pages: Snapshot<usize>) {
    committed_skip_occupied(image, config, count, alignment, pages, candidate, used);
}

#[check(ghost)]
#[bitwise_proof]
#[requires(pages <= MAX_PAGES)]
#[ensures((pages * PAGE_BYTES)@ == pages@ * PAGE_BYTES@)]
fn payload_geometry(pages: usize) {}

#[check(ghost)]
#[requires(!equality::same_variant(owner, Owner::Control))]
#[ensures(owner as u64 == 1u64 || owner as u64 == 2u64)]
fn claim_owner(owner: Owner) {
    match owner {
        Owner::Runtime => {}, Owner::Store => {}, Owner::Control => {},
    }
}

#[logic(open(self))]
fn header_frame(before: Seq<u64>, after: Seq<u64>) -> bool {
    pearlite! { forall<i> 0 <= i && i < before.len()
        && i != HEADER_OFFSET@ / 8 && i != HEADER_OFFSET@ / 8 + 1
        ==> after[i] == before[i] }
}

#[check(ghost)]
#[bitwise_proof]
#[requires(saved_valid(*before, config, old_pages))]
#[requires(well_sized(*after) && header_frame(*before, *after))]
#[requires(old_pages <= new_pages && new_pages <= config.max_pages)]
#[requires(committed_model(*after) == new_pages)]
#[requires(word_at(*after, HEADER_OFFSET, 1usize) == !(new_pages as u64))]
#[ensures(saved_valid(*after, config, new_pages))]
#[ensures(forall<q: usize> q < MAX_PAGES ==> owner_bits(*after, q) == owner_bits(*before, q))]
#[ensures(forall<q: usize> q < MAX_PAGES ==>
    table_bit(*after, HEAD_OFFSET, q) == table_bit(*before, HEAD_OFFSET, q)
    && table_bit(*after, END_OFFSET, q) == table_bit(*before, END_OFFSET, q))]
fn header_advance(before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>,
    config: Config, old_pages: usize, new_pages: usize) {
    proof_assert!(forall<n: usize> n < OWNER_WORDS ==>
        word_at(*after, OWNER_OFFSET, n) == word_at(*before, OWNER_OFFSET, n));
    owner_region_frame(before, after);
    proof_assert!(forall<q: usize> q < MAX_PAGES ==> div64(q) < BOUNDARY_WORDS);
    proof_assert!(forall<n: usize> n < OWNER_WORDS ==> div64(n) < FREE_WORDS);
    proof_assert!(forall<n: usize> n < BOUNDARY_WORDS ==> div64(n) < BOUNDARY_SUMMARY_WORDS);
    proof_assert!(forall<n: usize> n < FREE_WORDS ==>
        word_at(*after, FREE_OFFSET, n) == word_at(*before, FREE_OFFSET, n));
    proof_assert!(forall<n: usize> n < BOUNDARY_WORDS ==>
        word_at(*after, HEAD_OFFSET, n) == word_at(*before, HEAD_OFFSET, n)
        && word_at(*after, END_OFFSET, n) == word_at(*before, END_OFFSET, n));
    proof_assert!(forall<n: usize> n < BOUNDARY_SUMMARY_WORDS ==>
        word_at(*after, HEAD_SUMMARY_OFFSET, n) == word_at(*before, HEAD_SUMMARY_OFFSET, n)
        && word_at(*after, END_SUMMARY_OFFSET, n) == word_at(*before, END_SUMMARY_OFFSET, n));
    proof_assert!(forall<q: usize> q < MAX_PAGES ==>
        owner_bits(*after, q) == owner_bits(*before, q)
        && table_bit(*after, HEAD_OFFSET, q) == table_bit(*before, HEAD_OFFSET, q)
        && table_bit(*after, END_OFFSET, q) == table_bit(*before, END_OFFSET, q));
    proof_assert!(partition(*after) && free_consistent(*after));
    proof_assert!(boundary_consistent(*after, HEAD_OFFSET, HEAD_SUMMARY_OFFSET)
        && boundary_consistent(*after, END_OFFSET, END_SUMMARY_OFFSET));
    proof_assert!(saved_coverage(*after, config) && saved_header(*after, config, new_pages));
}

#[check(ghost)]
#[requires(saved_valid(*before, config, pages) && well_sized(*after))]
#[requires(0usize < run.count && run.start < MAX_PAGES && run.count <= MAX_PAGES - run.start)]
#[requires(run.start + run.count <= pages && owner != 0u64 && owner != 3u64)]
#[requires(all_owned(*before, run.start, run.start + run.count, 0u64))]
#[requires(forall<q: usize> q < MAX_PAGES ==> owner_bits(*after, q) ==
    if run.start <= q && q < run.start + run.count { owner } else { owner_bits(*before, q) })]
#[requires(forall<q: usize> q < MAX_PAGES ==> table_bit(*after, HEAD_OFFSET, q) ==
    if q == run.start { true } else { table_bit(*before, HEAD_OFFSET, q) })]
#[requires(forall<q: usize> q < MAX_PAGES ==> table_bit(*after, END_OFFSET, q) ==
    if q == run.start + run.count - 1usize { true } else { table_bit(*before, END_OFFSET, q) })]
#[requires(forall<i> 0 <= i && i < before.len()
    && !(OWNER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8) ==> after[i] == before[i])]
#[requires(free_consistent(*after))]
#[requires(boundary_consistent(*after, HEAD_OFFSET, HEAD_SUMMARY_OFFSET))]
#[requires(boundary_consistent(*after, END_OFFSET, END_SUMMARY_OFFSET))]
#[ensures(saved_valid(*after, config, pages) && exact_run(*after, owner, run))]
fn marked_valid(before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>,
    config: Config, pages: usize, owner: u64, run: Run) {
    partition::mark_keeps_partition(before, after, run.start, run.count, owner);
    proof_assert!(forall<q: usize> run.start <= q && q < run.start + run.count ==>
        !table_bit(*before, HEAD_OFFSET, q) && !table_bit(*before, END_OFFSET, q));
    proof_assert!(exact_run(*after, owner, run));
    proof_assert!(committed_model(*after) == committed_model(*before));
    proof_assert!(forall<n: usize> n < 8usize ==>
        word_at(*after, HEADER_OFFSET, n) == word_at(*before, HEADER_OFFSET, n));
    proof_assert!(forall<n: usize> n < 2usize ==>
        word_at(*after, ROOT_BYTES, n) == word_at(*before, ROOT_BYTES, n));
    proof_assert!(saved_header(*after, config, pages));
    proof_assert!(forall<q: usize> q < MAX_PAGES ==>
        ((owner_bits(*after, q) == 3u64) == config_control(config, q))
        && (pages <= q ==> owner_bits(*after, q) == 0u64));
}

#[check(ghost)]
#[bitwise_proof]
#[requires(0usize < run.count && run.start < MAX_PAGES && run.count <= MAX_PAGES - run.start)]
#[requires(all_owned(*before, run.start, run.start + run.count, 0u64))]
#[requires(forall<q: usize> q < MAX_PAGES ==> owner_bits(*after, q) == owner_bits(*before, q))]
#[ensures(all_owned(*after, run.start, run.start + run.count, 0u64))]
fn free_interval_frame(before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>, run: Run) {
    proof_assert!(forall<q: usize> run.start <= q && q < run.start + run.count ==> q < MAX_PAGES);
}

#[check(ghost)]
#[requires(forall<q: usize> q < MAX_PAGES ==>
    owner_bits(*before_mark, q) == owner_bits(*original, q)
    && table_bit(*before_mark, HEAD_OFFSET, q) == table_bit(*original, HEAD_OFFSET, q)
    && table_bit(*before_mark, END_OFFSET, q) == table_bit(*original, END_OFFSET, q))]
#[requires(forall<q: usize> q < MAX_PAGES ==> owner_bits(*after, q) ==
    if run.start <= q && q < run.start + run.count { owner } else { owner_bits(*before_mark, q) })]
#[requires(forall<q: usize> q < MAX_PAGES ==> table_bit(*after, HEAD_OFFSET, q) ==
    if q == run.start { true } else { table_bit(*before_mark, HEAD_OFFSET, q) })]
#[requires(forall<q: usize> q < MAX_PAGES ==> table_bit(*after, END_OFFSET, q) ==
    if q == run.start + run.count - 1usize { true } else { table_bit(*before_mark, END_OFFSET, q) })]
#[ensures(forall<q: usize> q < MAX_PAGES ==> owner_bits(*after, q) ==
    if run.start <= q && q < run.start + run.count { owner } else { owner_bits(*original, q) })]
#[ensures(forall<q: usize> q < MAX_PAGES ==> table_bit(*after, HEAD_OFFSET, q) ==
    if q == run.start { true } else { table_bit(*original, HEAD_OFFSET, q) })]
#[ensures(forall<q: usize> q < MAX_PAGES ==> table_bit(*after, END_OFFSET, q) ==
    if q == run.start + run.count - 1usize { true } else { table_bit(*original, END_OFFSET, q) })]
fn claim_effects(original: Snapshot<Seq<u64>>, before_mark: Snapshot<Seq<u64>>,
    after: Snapshot<Seq<u64>>, run: Run, owner: u64) {}

// Quantified search facts stay behind checked helper contracts so the main
// byte/resource transition does not repeatedly expand the candidate predicate.
mod search {
    use super::*;

    // A candidate is wholly committed: finding it must not depend on provider growth.
    // Its absolute aligned address is representable, including the rounding margin
    // implied by a power-of-two alignment. Ownership remains an independent premise.
    #[logic(open(self))]
    pub(super) fn committed_candidate(words: Seq<u64>, config: Config,
        count: usize, alignment: usize, pages: usize, start: usize) -> bool {
        pearlite! { 0usize < count && alignment != 0usize
            && alignment & (alignment - 1usize) == 0usize
            && config.reserved_pages <= start && pages <= config.max_pages
            && start@ + count@ <= pages@
            && start@ + config.alignment_origin@ <= usize::MAX@
            && (start + config.alignment_origin) & (alignment - 1usize) == 0usize
            && all_owned(words, start, start + count, 0u64) }
    }

    #[logic(open(self))]
    pub(super) fn committed_fit(words: Seq<u64>, config: Config,
        count: usize, alignment: usize, pages: usize) -> bool {
        pearlite! { exists<start: usize> committed_candidate(words, config, count, alignment, pages, start) }
    }

    #[logic(open(self))]
    pub(super) fn no_fit_before(words: Seq<u64>, config: Config, count: usize,
        alignment: usize, pages: usize, cursor: usize) -> bool {
        pearlite! { forall<start: usize> start < cursor ==>
            !committed_candidate(words, config, count, alignment, pages, start) }
    }

    /// Introduce an explicit admitted interval; this proves the existential premise.
    #[check(ghost)]
    #[requires(0usize < count && alignment != 0usize
        && alignment & (alignment - 1usize) == 0usize)]
    #[requires(config.reserved_pages <= start && pages <= config.max_*pages)]
    #[requires(start@ + count@ <= (*pages)@)]
    #[requires(start@ + config.alignment_origin@ <= usize::MAX@)]
    #[requires((start + config.alignment_origin) & (alignment - 1usize) == 0usize)]
    #[requires(all_owned(*image, start, start + count, 0u64))]
    #[ensures(committed_fit(*image, config, count, alignment, *pages))]
    pub(super) fn committed_admit(image: Snapshot<Seq<u64>>, config: Config,
        count: usize, alignment: usize, pages: Snapshot<usize>, start: usize) {
        proof_assert!(committed_candidate(*image, config, count, alignment, *pages, start));
    }

    #[check(ghost)]
    #[requires(config_well_formed(config))]
    #[ensures(committed_fit(*image, config, count, alignment, *pages) ==>
        0usize < count && count <= config.max_pages && alignment != 0usize
        && alignment & (alignment - 1usize) == 0usize)]
    #[ensures(no_fit_before(*image, config, count, alignment, *pages, config.reserved_*pages))]
    pub(super) fn committed_request(image: Snapshot<Seq<u64>>, config: Config,
        count: usize, alignment: usize, pages: Snapshot<usize>) {}

    #[check(ghost)]
    #[bitwise_proof]
    #[requires(config_well_formed(config))]
    #[requires(no_fit_before(*image, config, count, alignment, *pages, cursor))]
    #[requires((choice == None) == (cursor >= config.max_pages || all_occupied(*image, cursor, MAX_PAGES)))]
    #[requires(match choice { None => true, Some(found) =>
        cursor < config.max_pages && cursor <= found && found < MAX_PAGES
        && owner_bits(*image, found) == 0u64 && all_occupied(*image, cursor, found),
    })]
    #[ensures(committed_fit(*image, config, count, alignment, *pages) ==> choice != None)]
    #[ensures(forall<found: usize> choice == Some(found) ==>
        no_fit_before(*image, config, count, alignment, *pages, found))]
    pub(super) fn committed_free_choice(image: Snapshot<Seq<u64>>, config: Config, count: usize,
        alignment: usize, pages: Snapshot<usize>, cursor: usize, choice: Option<usize>) {
        proof_assert!(forall<start: usize> committed_candidate(*image, config, count, alignment, *pages, start) ==>
            start < MAX_PAGES && start < start + count);
        proof_assert!(forall<start: usize> committed_candidate(*image, config, count, alignment, *pages, start) ==>
            owner_bits(*image, start) == 0u64);
    }

    #[check(ghost)]
    #[bitwise_proof]
    #[requires(alignment != 0usize && alignment & (alignment - 1usize) == 0usize)]
    #[ensures(forall<from: usize, target: usize> from <= target
        && target & (alignment - 1usize) == 0usize ==>
        from@ + alignment@ - 1 <= usize::MAX@
        && (from + (alignment - 1usize)) & !(alignment - 1usize) <= target)]
    pub(super) fn aligned_ceiling_bound(alignment: usize) {}

    #[check(ghost)]
    #[bitwise_proof]
    #[requires(config_well_formed(config))]
    #[requires(no_fit_before(*image, config, count, alignment, *pages, from))]
    #[requires(alignment != 0usize && alignment & (alignment - 1usize) == 0usize)]
    #[ensures(committed_fit(*image, config, count, alignment, *pages) ==>
        from@ + config.alignment_origin@ + alignment@ - 1 <= usize::MAX@)]
    pub(super) fn committed_rounding_safe(image: Snapshot<Seq<u64>>, config: Config,
        count: usize, alignment: usize, pages: Snapshot<usize>, from: usize) {
        aligned_ceiling_bound(alignment);
        proof_assert!(forall<start: usize> committed_candidate(*image, config, count, alignment, *pages, start) ==>
            (start + config.alignment_origin)@ == start@ + config.alignment_origin@);
        proof_assert!(forall<start: usize> committed_candidate(*image, config, count, alignment, *pages, start) ==>
            start@ + config.alignment_origin@ + alignment@ - 1 <= usize::MAX@);
    }

    #[check(ghost)]
    #[bitwise_proof]
    #[requires(config_well_formed(config))]
    #[requires(no_fit_before(*image, config, count, alignment, *pages, from))]
    #[requires(alignment != 0usize && alignment & (alignment - 1usize) == 0usize)]
    #[requires(from@ + config.alignment_origin@ + alignment@ - 1 <= usize::MAX@)]
    #[requires(candidate == ((from + config.alignment_origin + (alignment - 1usize))
        & !(alignment - 1usize)) - config.alignment_origin)]
    #[ensures(no_fit_before(*image, config, count, alignment, *pages, candidate))]
    pub(super) fn committed_rounding_keeps_candidate(image: Snapshot<Seq<u64>>, config: Config,
        count: usize, alignment: usize, pages: Snapshot<usize>, from: usize, candidate: usize) {
        aligned_ceiling_bound(alignment);
    }

    #[check(ghost)]
    #[requires(config_well_formed(config))]
    #[requires(no_fit_before(*image, config, count, alignment, *pages, cursor))]
    #[ensures(committed_fit(*image, config, count, alignment, *pages) ==>
        cursor@ + count@ <= (*pages)@ && cursor@ + count@ <= config.max_(*pages)@)]
    pub(super) fn committed_cursor_bound(image: Snapshot<Seq<u64>>, config: Config,
        count: usize, alignment: usize, pages: Snapshot<usize>, cursor: usize) {}

    #[check(ghost)]
    #[requires(config_well_formed(config))]
    #[requires(no_fit_before(*image, config, count, alignment, *pages, cursor))]
    #[requires(cursor <= used && used@ < cursor@ + count@ && used < MAX_PAGES)]
    #[requires(owner_bits(*image, used) != 0u64)]
    #[ensures(no_fit_before(*image, config, count, alignment, *pages, used + 1usize))]
    pub(super) fn committed_skip_occupied(image: Snapshot<Seq<u64>>, config: Config,
        count: usize, alignment: usize, pages: Snapshot<usize>, cursor: usize, used: usize) {}

}
use search::*;

#[logic(open(self))]
fn immediate(words: Seq<u64>, config: Config, owner: Owner, count: usize, alignment: usize) -> bool {
    pearlite! { !equality::same_variant(owner, Owner::Control) && 0usize < count
        && count <= config.max_pages - config.reserved_pages && alignment == 1usize
        && config.reserved_pages@ + config.alignment_origin@ <= usize::MAX@
        && config.reserved_pages + count <= committed_model(words)
        && all_owned(words, config.reserved_pages, config.reserved_pages + count, 0u64) }
}


#[check(ghost)]
#[bitwise_proof]
#[requires(config_well_formed(config))]
#[requires((choice == None) == (cursor >= config.max_pages || all_occupied(*image, cursor, MAX_PAGES)))]
#[requires(match choice { None => true, Some(found) =>
    cursor < config.max_pages && cursor <= found && found < MAX_PAGES
    && owner_bits(*image, found) == 0u64 && all_occupied(*image, cursor, found),
})]
#[ensures(immediate(*image, config, owner, count, alignment) && cursor == config.reserved_pages ==>
    choice == Some(config.reserved_*pages))]
#[requires(no_fit_before(*image, config, count, alignment, *pages, cursor))]
#[requires(alignment != 0usize && alignment & (alignment - 1usize) == 0usize)]
#[ensures(committed_fit(*image, config, count, alignment, *pages) ==> choice != None)]
#[ensures(forall<found: usize> choice == Some(found) ==>
    no_fit_before(*image, config, count, alignment, *pages, found)
    && (committed_fit(*image, config, count, alignment, *pages) ==>
        found@ + config.alignment_origin@ + alignment@ - 1 <= usize::MAX@))]
fn prefix_choice(image: Snapshot<Seq<u64>>, config: Config, owner: Owner,
    count: usize, alignment: usize, cursor: usize, choice: Option<usize>, pages: Snapshot<usize>) {
    committed_free_choice(image, config, count, alignment, pages, cursor, choice);
    if let Some(found) = choice {
        committed_rounding_safe(image, config, count, alignment, pages, found);
    }
    proof_assert!(immediate(*image, config, owner, count, alignment) && cursor == config.reserved_pages ==>
        cursor < config.max_pages && owner_bits(*image, cursor) == 0u64);
    proof_assert!(forall<found: usize> immediate(*image, config, owner, count, alignment)
        && cursor == config.reserved_pages && choice == Some(found) ==> found == cursor);
}

#[check(ghost)]
#[requires(first <= last && last <= pages)]
#[requires(start@ == first@ * PAGE_BYTES@ && end@ == last@ * PAGE_BYTES@)]
#[requires(last == if end_pages < committed { end_pages } else { committed })]
#[requires(forall<p: usize> p < pages ==> after[p@] ==
    if start@ / PAGE_BYTES@ <= p@ && p@ < end@ / PAGE_BYTES@ { true } else { before[p@] })]
#[ensures(forall<p: usize> p < pages ==> after[p@] ==
    if first <= p && p < committed && p@ < end_pages@ { true } else { before[p@] })]
fn cleared_prefix(before: Snapshot<Seq<bool>>, after: Snapshot<Seq<bool>>,
    first: usize, last: usize, start: usize, end: usize, pages: usize,
    end_pages: usize, committed: usize) {}

#[check(ghost)]
#[ensures(forall<chosen: usize> chosen@ <= left@ && chosen@ <= right@
    && (chosen == left || chosen == right) ==>
    chosen == if left < right { left } else { right })]
fn minimum_normal_form(left: usize, right: usize) {}

#[check(ghost)]
#[ensures((*trace).ext_eq(*trace))]
fn zero_trace_reflexive(trace: Snapshot<Seq<(usize, usize)>>) {}

#[check(ghost)]
#[requires(1usize <= first && first <= end && 1usize <= old_pages)]
#[requires(before.len() == (old_pages@ - 1) * PAGE_BYTES@)]
#[requires(before.len() <= grown.len() && after.len() == grown.len())]
#[requires(forall<i> 0 <= i && i < before.len() ==> grown[i] == before[i])]
#[requires(forall<i> 0 <= i && i < grown.len() ==> after[i] ==
    if equality::same_variant(owner, Owner::Store) && first < old_pages
        && (first@ - 1) * PAGE_BYTES@ <= i
        && i < ((if end < old_pages { end } else { old_pages })@ - 1) * PAGE_BYTES@ { 0u8 }
    else { grown[i] })]
#[ensures(forall<i> 0 <= i && i < before.len() ==> after[i] ==
    if equality::same_variant(owner, Owner::Store)
        && (first@ - 1) * PAGE_BYTES@ <= i && i < (end@ - 1) * PAGE_BYTES@ { 0u8 }
    else { before[i] })]
fn old_payload_window(before: Snapshot<Seq<u8>>, grown: Snapshot<Seq<u8>>,
    after: Snapshot<Seq<u8>>, owner: Owner, first: usize, end: usize, old_pages: usize) {}

// Compose the three small payload effects outside the bitvector search proof:
// growth frames old pages, Store clears its reused prefix, Runtime hands out its
// returned run. No assumption supplies the complete claim transition.
#[check(ghost)]
#[requires(!equality::same_variant(owner, Owner::Control))]
#[requires(1usize <= run.start && 0usize < run.count)]
#[requires(run.start@ + run.count@ <= pages@ && old_pages <= pages)]
#[requires(forall<p: usize> p < pages ==> grown[p@] ==
    if p < old_pages { original[p@] } else { true })]
#[requires(forall<p: usize> p < pages ==> cleared[p@] ==
    if equality::same_variant(owner, Owner::Store) && run.start <= p
        && p < old_pages && p@ < run.start@ + run.count@ { true } else { grown[p@] })]
#[requires(forall<p: usize> p < pages ==> finished[p@] ==
    if equality::same_variant(owner, Owner::Runtime) && run.start <= p
        && p@ < run.start@ + run.count@ { false } else { cleared[p@] })]
#[ensures(forall<p: usize> p < pages ==> finished[p@] ==
    if run.start <= p && p@ < run.start@ + run.count@ { equality::same_variant(owner, Owner::Store) }
    else if p < old_pages { original[p@] } else { true })]
#[ensures(equality::same_variant(owner, Owner::Store) ==>
    forall<p: usize> run.start <= p && p@ < run.start@ + run.count@ ==> finished[p@])]
fn payload_result(original: Snapshot<Seq<bool>>, grown: Snapshot<Seq<bool>>,
    cleared: Snapshot<Seq<bool>>, finished: Snapshot<Seq<bool>>, owner: Owner,
    run: Run, old_pages: usize, pages: usize) {}

impl<B: Backing + provider::ResourceBacking> Pool<B> {
    #[erasure(Pool::<B>::claim)]
    #[bitwise_proof]
    #[requires(config_well_formed(self.config))]
    #[requires(physical_bound(self.backing, **state) && physical_ready(**state))]
    #[requires(saved_valid(physical_words(**state), self.config, page_count(**state)))]
    #[ensures(self.config == (^self).config)]
    #[ensures(physical_bound((^self).backing, ^*state) && physical_ready(^*state))]
    #[ensures(pool_key(^self).0 == pool_key(*self).0 && physical_key(^*state) == physical_key(**state))]
    #[ensures(physical_byte_key(^*state) == physical_byte_key(**state))]
    #[ensures(end_control(^*state) == end_control(**state))]
    #[ensures(backing_end((^self).backing) == backing_end(self.backing))]
    #[ensures(match result {
        Ok(run) => forall<i> 0 <= i && i < backing_payload(self.backing).len() ==>
            backing_payload((^self).backing)[i] ==
                if equality::same_variant(owner, Owner::Store)
                    && (run.start@ - 1) * PAGE_BYTES@ <= i
                    && i < (run.start@ + run.count@ - 1) * PAGE_BYTES@ { 0u8 }
                else { backing_payload(self.backing)[i] },
        _ => backing_payload((^self).backing) == backing_payload(self.backing),
    })]
    #[ensures(saved_valid(physical_words(^*state), self.config, page_count(^*state)))]
    #[ensures(forall<i> 0 <= i && i < physical_words(**state).len()
        && !(HEADER_OFFSET@ / 8 <= i && i < HEADER_OFFSET@ / 8 + 2)
        && !(OWNER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8)
        ==> physical_words(^*state)[i] == physical_words(**state)[i])]
    #[ensures(immediate(physical_words(**state), self.config, owner, count, alignment) ==>
        match result { Ok(run) => run.start == self.config.reserved_pages && run.count == count, _ => false })]
    #[ensures(!equality::same_variant(owner, Owner::Control)
        && committed_fit(physical_words(**state), self.config, count, alignment, page_count(**state)) ==>
        match result {
            Ok(run) => run.start@ + run.count@ <= page_count(**state)@
                && page_count(^*state) == page_count(**state),
            _ => false,
        })]
    #[ensures(match result {
        Ok(run) => !equality::same_variant(owner, Owner::Control)
            && alignment != 0usize && alignment & (alignment - 1usize) == 0usize
            && run.count == count && 0usize < count
            && self.config.reserved_pages <= run.start && run.start + count <= self.config.max_pages
            && exact_run(physical_words(^*state), owner as u64, run)
            && all_owned(physical_words(**state), run.start, run.start + count, 0u64)
            && (run.start@ + self.config.alignment_origin@ <= usize::MAX@)
            && ((run.start + self.config.alignment_origin) & (alignment - 1usize) == 0usize)
            && page_count(^*state) == if page_count(**state) < run.start + count { run.start + count } else { page_count(**state) },
        Err(PoolError::Invalid) => physical_words(^*state) == physical_words(**state)
            && page_count(^*state) == page_count(**state)
            && (equality::same_variant(owner, Owner::Control) || count == 0usize
                || alignment == 0usize || alignment & (alignment - 1usize) != 0usize),
        Err(PoolError::Exhausted) => physical_words(^*state) == physical_words(**state)
            && page_count(^*state) == page_count(**state)
            && !equality::same_variant(owner, Owner::Control) && count != 0usize
            && alignment != 0usize && alignment & (alignment - 1usize) == 0usize,
        _ => false,
    })]
    #[ensures(match result {
        Ok(run) => forall<q: usize> q < MAX_PAGES ==>
            owner_bits(physical_words(^*state), q) ==
                if run.start <= q && q < run.start + count { owner as u64 }
                else { owner_bits(physical_words(**state), q) },
        _ => true,
    })]
    #[ensures(match result {
        Ok(run) => forall<q: usize> q < MAX_PAGES ==>
            table_bit(physical_words(^*state), HEAD_OFFSET, q) ==
                if q == run.start { true } else { table_bit(physical_words(**state), HEAD_OFFSET, q) },
        _ => true,
    })]
    #[ensures(match result {
        Ok(run) => forall<q: usize> q < MAX_PAGES ==>
            table_bit(physical_words(^*state), END_OFFSET, q) ==
                if q == run.start + count - 1usize { true }
                else { table_bit(physical_words(**state), END_OFFSET, q) },
        _ => true,
    })]
    #[ensures(match result {
        Ok(run) => zero_requests(^*state) == if equality::same_variant(owner, Owner::Store)
            && run.start < page_count(**state) {
                zero_requests(**state).push_back((run.start * PAGE_BYTES,
                    (if run.start + run.count < page_count(**state) { run.start + run.count }
                    else { page_count(**state) }) * PAGE_BYTES))
            } else { zero_requests(**state) },
        _ => zero_requests(^*state) == zero_requests(**state),
    })]
    #[ensures(match result {
        Ok(run) => equality::same_variant(owner, Owner::Store) ==> initialized_run(^*state, run),
        _ => true,
    })]
    #[ensures(match result {
        Ok(run) => forall<p: usize> p < page_count(^*state) ==> clean_pages(^*state)[p@] ==
                if run.start <= p && p@ < run.start@ + run.count@ { equality::same_variant(owner, Owner::Store) }
                else if p < page_count(**state) { clean_pages(**state)[p@] } else { true },
        _ => clean_pages(^*state) == clean_pages(**state),
    })]
    pub(super) fn claim_proof(&mut self, owner: Owner, count: usize, alignment: usize,
        mut state: Ghost<&mut PhysicalState>) -> Result<Run, PoolError> {
        let original = snapshot!(physical_words(**state));
        let entry_state = snapshot!(**state);
        let original_pages = snapshot!(page_count(*entry_state));
        let original_key = snapshot!(physical_key(**state));
        let original_clean = snapshot!(clean_pages(**state));
        let original_zeroes = snapshot!(zero_requests(*entry_state));
        let original_payload = snapshot!(backing_payload(self.backing));
        let original_backing = snapshot!(self.backing);
        proof_assert!(original_payload.len() == (page_count(**state)@ - 1) * PAGE_BYTES@);
        let config = snapshot!(self.config);
        ghost! { committed_request(original, self.config, count, alignment, original_pages); };
        if owner_eq(&owner, &Owner::Control) || count == 0 || !alignment.is_power_of_two() {
            return Err(PoolError::Invalid);
        }
        ghost!(claim_owner(owner));
        if count > self.config.max_pages {
            return Err(PoolError::Exhausted);
        }
        let mut p = self.config.reserved_pages;
        let final_state = snapshot!(*state);
        let final_self = snapshot!(self);
        #[invariant(^*state == ^*final_state)]
        #[invariant(end_control(**state) == end_control(**final_state))]
        #[invariant(zero_requests(*entry_state) == *original_zeroes)]
        #[invariant(page_count(*entry_state) == *original_pages)]
        #[invariant(^self == ^*final_self)]
        #[invariant(self.config == *config)]
        #[invariant(physical_words(**state) == *original && page_count(**state) == *original_pages)]
        #[invariant(physical_key(**state) == *original_key)]
        #[invariant(clean_pages(**state) == *original_clean)]
        #[invariant(zero_requests(**state) == *original_zeroes)]
        #[invariant(backing_payload(self.backing) == *original_payload)]
        #[invariant(backing_end(self.backing) == backing_end(*original_backing))]
        #[invariant(physical_bound(self.backing, **state) && physical_ready(**state))]
        #[invariant(config_well_formed(self.config) && saved_valid(physical_words(**state), self.config, page_count(**state)))]
        #[invariant(self.config.reserved_pages <= p && p <= MAX_PAGES)]
        #[invariant(no_fit_before(*original, *config, count, alignment, *original_pages, p))]
        #[invariant(immediate(*original, *config, owner, count, alignment) ==> p == self.config.reserved_pages)]
        #[variant(MAX_PAGES@ - p@)]
        loop {
            let cursor = snapshot!(p);
            let free = self.next_free_proof(p, ghost!((*state).control()));
            ghost! {
                let cursor = cursor.into_ghost().into_inner();
                prefix_choice(original, self.config, owner, count, alignment, cursor, free, original_pages);
            };
            p = free.ok_or(PoolError::Exhausted)?;
            proof_assert!(no_fit_before(*original, *config, count, alignment, *original_pages, p));
            proof_assert!(immediate(*original, *config, owner, count, alignment) ==> p == self.config.reserved_pages);
            let from = snapshot!(p);
            let origin = snapshot!(self.config.alignment_origin);
            let absolute = p.checked_add(self.config.alignment_origin);
            let padded = absolute.and_then(
                #[requires(0usize < alignment)]
                #[ensures((result == None) == (usize::MAX@ < n@ + alignment@ - 1))]
                #[ensures(forall<sum: usize> result == Some(sum) ==>
                    sum@ == n@ + alignment@ - 1 && sum == n + (alignment - 1usize))]
                |n| n.checked_add(alignment - 1),
            );
            proof_assert!(committed_fit(*original, *config, count, alignment, *original_pages) ==> padded != None);
            ghost! {
                let from = from.into_ghost().into_inner();
                let origin = origin.into_ghost().into_inner();
                padded_result(from, origin, alignment, absolute, padded);
            };
            p = padded.ok_or(PoolError::Exhausted)? & !(alignment - 1);
            proof_assert!(p == ((*from + self.config.alignment_origin + (alignment - 1usize))
                & !(alignment - 1usize)));
            ghost! {
                let from = from.into_ghost().into_inner();
                candidate_arithmetic(from, self.config.alignment_origin, alignment, p);
            };
            let rounded = snapshot!(p);
            let relative = p.checked_sub(self.config.alignment_origin);
            ghost!(subtracted_result(self.config.alignment_origin, p, relative));
            p = relative.ok_or(PoolError::Exhausted)?;
            ghost! {
                let from = from.into_ghost().into_inner();
                let origin = origin.into_ghost().into_inner();
                let rounded = rounded.into_ghost().into_inner();
                unbase_candidate(from, origin, alignment, rounded, p,
                    original, self.config, count, original_pages);
            };
            proof_assert!(*from <= p);
            proof_assert!((p + self.config.alignment_origin) & (alignment - 1usize) == 0usize);
            proof_assert!(immediate(*original, *config, owner, count, alignment) ==> p == self.config.reserved_pages);
            if p > self.config.max_pages - count {
                return Err(PoolError::Exhausted);
            }
            let run = Run { start: p, count };
            proof_assert!(0usize < run.count && run.start < MAX_PAGES
                && run.count <= MAX_PAGES - run.start && run.start + run.count <= self.config.max_pages);
            if let Some(used) = self.first_occupied_proof(run, ghost!((*state).control())) {
                ghost! {
                    let cursor = cursor.into_ghost().into_inner();
                    let from = from.into_ghost().into_inner();
                    search_progress(cursor, from, p, used, original, self.config,
                        count, alignment, original_pages);
                };
                proof_assert!(!immediate(*original, *config, owner, count, alignment));
                p = used + 1;
                continue;
            }
            proof_assert!(all_owned(*original, run.start, run.start + run.count, 0u64));
            let committed = self.committed_pages_proof(ghost!((*state).control()));
            proof_assert!(committed == *original_pages);
            let end = p + count;
            proof_assert!(committed_fit(*original, *config, count, alignment, *original_pages) ==> end <= committed);
            proof_assert!(end == run.start + run.count);
            proof_assert!(end <= self.config.max_pages);
            if end > committed {
                if !grow_pages(&mut self.backing, end, ghost!(&mut **state)) {
                    return Err(PoolError::Exhausted);
                }
                proof_assert!(physical_bound(self.backing, **state) && physical_ready(**state));
                proof_assert!(page_count(**state) == end);
                let before_header = snapshot!(**state);
                let before_header_backing = snapshot!(self.backing);
                self.header_proof(0, end as u64, ghost!((*state).control_mut()));
                ghost! { metadata_frame(before_header_backing, snapshot!(self.backing),
                    before_header, snapshot!(**state)); };
                proof_assert!(physical_bound(self.backing, **state) && physical_ready(**state));
                proof_assert!(page_count(**state) == end);
                proof_assert!(committed_model(physical_words(**state)) == end);
                let before_header = snapshot!(**state);
                let before_header_backing = snapshot!(self.backing);
                self.header_proof(8, !(end as u64), ghost!((*state).control_mut()));
                ghost! { metadata_frame(before_header_backing, snapshot!(self.backing),
                    before_header, snapshot!(**state)); };
                proof_assert!(physical_bound(self.backing, **state) && physical_ready(**state));
                proof_assert!(page_count(**state) == end);
                proof_assert!(word_at(physical_words(**state), HEADER_OFFSET, 1usize) == !(end as u64));
                proof_assert!(header_frame(*original, physical_words(**state)));
            }
            proof_assert!(physical_bound(self.backing, **state) && physical_ready(**state));
            proof_assert!(physical_key(**state) == *original_key && pool_key(*self).0 == *original_key);
            proof_assert!(page_count(**state) == if committed < end { end } else { committed });
            proof_assert!(committed_model(physical_words(**state)) == page_count(**state));
            proof_assert!(word_at(physical_words(**state), HEADER_OFFSET, 1usize)
                == !(page_count(**state) as u64));
            proof_assert!(header_frame(*original, physical_words(**state)));
            let headed = snapshot!(physical_words(**state));
            let resulting_pages = snapshot!(page_count(**state));
            let grown_clean = snapshot!(clean_pages(**state));
            let grown_payload = snapshot!(backing_payload(self.backing));
            proof_assert!(run.start@ + run.count@ == end@ && end <= page_count(**state));
            proof_assert!(*original_pages <= page_count(**state));
            proof_assert!(forall<q: usize> q < page_count(**state) ==> clean_pages(**state)[q@] ==
                if q < *original_pages { original_clean[q@] } else { true });
            proof_assert!(zero_requests(**state) == *original_zeroes);
            ghost! {
                let config = self.config;
                let initial = original_pages.into_ghost().into_inner();
                let pages = resulting_pages.into_ghost().into_inner();
                header_advance(original, headed, config, initial, pages);
            };
            if owner_eq(&owner, &Owner::Store) && p < committed {
                let zero_end = snapshot!(if end < committed { end } else { committed });
                ghost! { minimum_normal_form(end, committed); };
                proof_assert!(1usize <= p && p <= *zero_end && *zero_end <= page_count(**state));
                ghost!(payload_geometry(p));
                ghost! {
                    let zero_end = zero_end.into_ghost().into_inner();
                    payload_geometry(zero_end);
                };
                unsafe {
                    zero_payload(&mut self.backing, p * PAGE_BYTES..end.min(committed) * PAGE_BYTES,
                        ghost!(&mut **state));
                }
                proof_assert!(page_count(**state) == *resulting_pages);
                let cleared = snapshot!(clean_pages(**state));
                ghost! {
                    let last = zero_end.into_ghost().into_inner();
                    let pages = resulting_pages.into_ghost().into_inner();
                    cleared_prefix(grown_clean, cleared, p, last,
                        p * PAGE_BYTES, last * PAGE_BYTES, pages, end, committed);
                };
            }
            let cleared_clean = snapshot!(clean_pages(**state));
            let cleared_payload = snapshot!(backing_payload(self.backing));
            ghost! { old_payload_window(original_payload, grown_payload, cleared_payload,
                owner, run.start, end, committed); };
            proof_assert!(page_count(**state) == *resulting_pages);
            proof_assert!(run.start@ + run.count@ <= page_count(**state)@);
            proof_assert!(forall<q: usize> q < page_count(**state) ==> clean_pages(**state)[q@] ==
                if equality::same_variant(owner, Owner::Store) && run.start <= q
                    && q < committed && q@ < run.start@ + run.count@ { true } else { grown_clean[q@] });
            proof_assert!(zero_requests(**state) == if equality::same_variant(owner, Owner::Store)
                && run.start < committed { original_zeroes.push_back((run.start * PAGE_BYTES,
                    (if end < committed { end } else { committed }) * PAGE_BYTES)) }
                else { *original_zeroes });
            ghost! {
                if owner as u8 == Owner::Runtime as u8 {
                    let before_handoff = snapshot!(**state);
                    handoff_payload(ghost!(&mut **state), run);
                    forget_bound(snapshot!(self.backing), before_handoff, snapshot!(**state));
                }
            };
            let finished_clean = snapshot!(clean_pages(**state));
            proof_assert!(page_count(**state) == *resulting_pages);
            ghost! {
                let initial = original_pages.into_ghost().into_inner();
                let pages = resulting_pages.into_ghost().into_inner();
                payload_result(original_clean, grown_clean, cleared_clean, finished_clean,
                    owner, run, initial, pages);
            };
            let before_mark = snapshot!(physical_words(**state));
            proof_assert!(forall<q: usize> q < MAX_PAGES ==>
                owner_bits(*before_mark, q) == owner_bits(*original, q)
                && table_bit(*before_mark, HEAD_OFFSET, q) == table_bit(*original, HEAD_OFFSET, q)
                && table_bit(*before_mark, END_OFFSET, q) == table_bit(*original, END_OFFSET, q));
            proof_assert!(forall<i> 0 <= i && i < original.len()
                && !(HEADER_OFFSET@ / 8 <= i && i < HEADER_OFFSET@ / 8 + 2)
                && !(OWNER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8)
                ==> before_mark[i] == original[i]);
            proof_assert!(0usize < run.count && run.start < MAX_PAGES && run.count <= MAX_PAGES - run.start);
            ghost!(free_interval_frame(original, before_mark, run));
            let before_mark_state = snapshot!(**state);
            let before_mark_backing = snapshot!(self.backing);
            self.mark_proof(owner, run, ghost!((*state).control_mut()));
            ghost! { metadata_frame(before_mark_backing, snapshot!(self.backing),
                before_mark_state, snapshot!(**state)); };
            proof_assert!(physical_bound(self.backing, **state) && physical_ready(**state));
            proof_assert!(physical_key(**state) == *original_key && pool_key(*self).0 == *original_key);
            proof_assert!(page_count(**state) == *resulting_pages);
            let marked = snapshot!(physical_words(**state));
            ghost!(claim_effects(original, before_mark, marked, run, owner as u64));
            ghost! {
                let config = self.config;
                let pages = resulting_pages.into_ghost().into_inner();
                marked_valid(before_mark, marked, config, pages, owner as u64, run);
            };
            proof_assert!(clean_pages(**state) == *finished_clean);
            proof_assert!(forall<q: usize> q < page_count(**state) ==> clean_pages(**state)[q@] ==
                if run.start <= q && q@ < run.start@ + run.count@ { equality::same_variant(owner, Owner::Store) }
                else if q < *original_pages { original_clean[q@] } else { true });
            proof_assert!(forall<q: usize> q < MAX_PAGES ==>
                owner_bits(physical_words(**state), q) ==
                    if run.start <= q && q < run.start + count { owner as u64 }
                    else { owner_bits(*original, q) });
            proof_assert!(forall<q: usize> q < MAX_PAGES ==>
                table_bit(physical_words(**state), HEAD_OFFSET, q) ==
                    if q == run.start { true } else { table_bit(*original, HEAD_OFFSET, q) });
            proof_assert!(forall<q: usize> q < MAX_PAGES ==>
                table_bit(physical_words(**state), END_OFFSET, q) ==
                    if q == run.start + run.count - 1usize { true }
                    else { table_bit(*original, END_OFFSET, q) });
            let expected_zeroes = snapshot!(if equality::same_variant(owner, Owner::Store)
                && run.start < *original_pages {
                    original_zeroes.push_back((run.start * PAGE_BYTES,
                        (if run.start + run.count < *original_pages { run.start + run.count }
                        else { *original_pages }) * PAGE_BYTES))
                } else { *original_zeroes });
            proof_assert!(zero_requests(**state) == *expected_zeroes);
            ghost! { zero_trace_reflexive(expected_zeroes); };
            proof_assert!(zero_requests(**state).ext_eq(*expected_zeroes));
            proof_assert!(*original_zeroes == zero_requests(*entry_state));
            proof_assert!(*original_pages == page_count(*entry_state));
            proof_assert!(forall<i> 0 <= i && i < original_payload.len() ==>
                backing_payload(self.backing)[i] ==
                    if equality::same_variant(owner, Owner::Store)
                        && (run.start@ - 1) * PAGE_BYTES@ <= i
                        && i < (run.start@ + run.count@ - 1) * PAGE_BYTES@ { 0u8 }
                    else { original_payload[i] });
            return Ok(run);
        }
    }
}

#[check(ghost)]
#[requires(super::initialize::initialized(*words, config, pages))]
#[requires(config.reserved_pages == 1usize && config.alignment_origin == 0usize)]
#[requires(config.protected == None && 2usize <= pages)]
#[ensures(config_well_formed(config) && saved_valid(*words, config, pages))]
#[ensures(immediate(*words, config, Owner::Store, 1usize, 1usize))]
pub(super) fn fresh_store_admitted(words: Snapshot<Seq<u64>>, config: Config, pages: usize) {
    super::lifecycle::initialized_is_saved_valid(words, config, pages);
    proof_assert!(all_owned(*words, 1usize, 2usize, 0u64));
}

// A caller consumes the just-returned initialization guarantee, then hands the
// payload out. The retained control resource cannot keep claiming zero content
// after that point; arbitrary app writes need no per-write runtime bookkeeping.
#[requires(config_well_formed(pool.config))]
#[requires(physical_bound(pool.backing, **state) && physical_ready(**state))]
#[requires(saved_valid(physical_words(**state), pool.config, page_count(**state)))]
#[ensures(match result {
    Ok(run) => forall<p: usize> run.start <= p && p@ < run.start@ + run.count@ ==> !clean_pages(^*state)[p@],
    _ => true,
})]
pub(super) fn store_claim_handoff<B: Backing + provider::ResourceBacking>(pool: &mut Pool<B>, count: usize, alignment: usize,
    mut state: Ghost<&mut PhysicalState>) -> Result<Run, PoolError> {
    let result = pool.claim_proof(Owner::Store, count, alignment, ghost!(&mut **state));
    if let Ok(run) = result {
        proof_assert!(initialized_run(**state, run));
        handoff_payload(ghost!(&mut **state), run);
    }
    result
}

#[requires(config_well_formed(pool.config))]
#[requires(physical_bound(pool.backing, **state) && physical_ready(**state))]
#[requires(saved_valid(physical_words(**state), pool.config, page_count(**state)))]
#[requires(immediate(physical_words(**state), pool.config, Owner::Runtime, count, 1usize))]
#[ensures(match result { Ok(run) => run.start == pool.config.reserved_pages && run.count == count, _ => false })]
pub(super) fn claim_without_growth<B: Backing + provider::ResourceBacking>(pool: &mut Pool<B>, count: usize,
    state: Ghost<&mut PhysicalState>) -> Result<Run, PoolError> {
    pool.claim_proof(Owner::Runtime, count, 1, state)
}

/// Any aligned free committed interval suffices, even behind fragmentation.
#[requires(config_well_formed(pool.config))]
#[requires(physical_bound(pool.backing, **state) && physical_ready(**state))]
#[requires(saved_valid(physical_words(**state), pool.config, page_count(**state)))]
#[requires(committed_fit(physical_words(**state), pool.config, count, alignment, page_count(**state)))]
#[ensures(match result { Ok(run) => run.count == count, _ => false })]
#[ensures(match result { Ok(run) => run.start@ + run.count@ <= page_count(**state)@, _ => false })]
#[ensures(page_count(^*state) == page_count(**state))]
pub(super) fn claim_committed_without_growth<B: Backing + provider::ResourceBacking>(
    pool: &mut Pool<B>, count: usize, alignment: usize,
    state: Ghost<&mut PhysicalState>) -> Result<Run, PoolError> {
    pool.claim_proof(Owner::Runtime, count, alignment, state)
}

/// A concrete saved image satisfying the ordinary successful-client hypotheses.
#[check(ghost)]
#[bitwise_proof]
fn claim_positive_witness() {
    let config = Config {
        reserved_pages: 1usize, max_pages: 8usize, alignment_origin: 0usize, protected: None,
    };
    let image = snapshot!(Seq::create(PAGE_BYTES@ / 8, |i|
        if i == HEADER_OFFSET@ / 8 { 2u64 }
        else if i == HEADER_OFFSET@ / 8 + 1 { !2u64 }
        else if i == HEADER_OFFSET@ / 8 + 3 { !0u64 }
        else if i == HEADER_OFFSET@ / 8 + 4 { 8u64 }
        else if i == HEADER_OFFSET@ / 8 + 5 { METADATA_END as u64 }
        else if i == HEADER_OFFSET@ / 8 + 6 { 1u64 }
        else if i == OWNER_OFFSET@ / 8 { 3u64 }
        else if i == HEAD_OFFSET@ / 8 || i == END_OFFSET@ / 8
            || i == HEAD_SUMMARY_OFFSET@ / 8 || i == END_SUMMARY_OFFSET@ / 8 { 1u64 }
        else if FREE_OFFSET@ / 8 <= i && i < HEAD_SUMMARY_OFFSET@ / 8 { !0u64 }
        else { 0u64 }));
    proof_assert!(config_well_formed(config));
    proof_assert!(forall<q: usize> q < MAX_PAGES ==>
        owner_bits(*image, q) == if q == 0usize { 3u64 } else { 0u64 });
    proof_assert!(forall<q: usize> q < MAX_PAGES ==>
        table_bit(*image, HEAD_OFFSET, q) == (q == 0usize)
        && table_bit(*image, END_OFFSET, q) == (q == 0usize));
    proof_assert!(partition(*image));
    proof_assert!(saved_header(*image, config, 2usize));
    proof_assert!(forall<q: usize> q < MAX_PAGES ==> config_control(config, q) == (q == 0usize));
    proof_assert!(saved_coverage(*image, config));
    proof_assert!(forall<n: usize> n < OWNER_WORDS ==>
        word_at(*image, OWNER_OFFSET, n) == if n == 0usize { 3u64 } else { 0u64 });
    proof_assert!(free_consistent(*image));
    proof_assert!(boundary_consistent(*image, HEAD_OFFSET, HEAD_SUMMARY_OFFSET));
    proof_assert!(boundary_consistent(*image, END_OFFSET, END_SUMMARY_OFFSET));
    proof_assert!(saved_valid(*image, config, 2usize));
    proof_assert!(immediate(*image, config, Owner::Runtime, 1usize, 1usize));
    committed_admit(image, config, 1usize, 1usize, snapshot!(2usize), 1usize);
    proof_assert!(committed_fit(*image, config, 1usize, 1usize, 2usize));
}


/// Checked invalid-input client: Control can never be allocated by this API.
#[requires(config_well_formed(pool.config))]
#[requires(physical_bound(pool.backing, **state) && physical_ready(**state))]
#[requires(saved_valid(physical_words(**state), pool.config, page_count(**state)))]
#[ensures(match result { Err(PoolError::Invalid) => true, _ => false })]
#[ensures(physical_words(^*state) == physical_words(**state))]
#[ensures(page_count(^*state) == page_count(**state))]
fn claim_invalid_client<B: Backing + provider::ResourceBacking>(pool: &mut Pool<B>, count: usize, alignment: usize,
    state: Ghost<&mut PhysicalState>) -> Result<Run, PoolError> {
    pool.claim_proof(Owner::Control, count, alignment, state)
}
