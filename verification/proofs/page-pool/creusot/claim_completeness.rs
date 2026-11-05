//! Conditional completeness view of the complete actual claim body.
//! The ordinary full-effects proof remains in claim.rs. This view admits a real
//! committed free interval and proves success plus chainable metadata effects,
//! without changing the page count. It adds no Store payload-history promise.
use super::*;
use super::super::free_queries::all_occupied;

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
    candidate@ + count@ <= (*pages)@ && candidate@ + count@ <= config.max_pages@)]
fn complete_unbase_candidate(from: usize, origin: usize, alignment: usize, rounded: usize, candidate: usize,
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
fn complete_search_progress(cursor: usize, free: usize, candidate: usize, used: usize,
    image: Snapshot<Seq<u64>>, config: Config, count: usize, alignment: usize, pages: Snapshot<usize>) {
    committed_skip_occupied(image, config, count, alignment, pages, candidate, used);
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
    choice == Some(config.reserved_pages))]
#[requires(no_fit_before(*image, config, count, alignment, *pages, cursor))]
#[requires(alignment != 0usize && alignment & (alignment - 1usize) == 0usize)]
#[ensures(committed_fit(*image, config, count, alignment, *pages) ==> choice != None)]
#[ensures(forall<found: usize> choice == Some(found) ==>
    no_fit_before(*image, config, count, alignment, *pages, found)
    && (committed_fit(*image, config, count, alignment, *pages) ==>
        found@ + config.alignment_origin@ + alignment@ - 1 <= usize::MAX@))]
fn complete_prefix_choice(image: Snapshot<Seq<u64>>, config: Config, owner: Owner,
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

impl<B: Backing + provider::ResourceBacking> Pool<B> {
    #[erasure(Pool::<B>::claim)]
    #[bitwise_proof]
    #[requires(config_well_formed(self.config))]
    #[requires(physical_bound(self.backing, **state) && physical_ready(**state))]
    #[requires(saved_valid(physical_words(**state), self.config, page_count(**state)))]
    #[requires(!equality::same_variant(owner, Owner::Control))]
    #[requires(committed_fit(physical_words(**state), self.config, count, alignment, page_count(**state)))]
    #[ensures(pool_key(^self).0 == pool_key(*self).0 && physical_key(^*state) == physical_key(**state))]
    #[ensures(physical_byte_key(^*state) == physical_byte_key(**state))]
    #[ensures(end_control(^*state) == end_control(**state))]
    #[ensures(backing_end((^self).backing) == backing_end(self.backing))]
    #[ensures(self.config == (^self).config)]
    #[ensures(physical_bound((^self).backing, ^*state) && physical_ready(^*state))]
    #[ensures(match result { Ok(run) => run.count == count
        && 0usize < run.count && self.config.reserved_pages <= run.start
        && run.start@ + run.count@ <= page_count(**state)@
        && exact_run(physical_words(^*state), owner as u64, run)
        && all_owned(physical_words(**state), run.start, run.start + run.count, 0u64)
        && (run.start@ + self.config.alignment_origin@ <= usize::MAX@)
        && ((run.start + self.config.alignment_origin) & (alignment - 1usize) == 0usize), _ => false })]
    #[ensures(saved_valid(physical_words(^*state), self.config, page_count(^*state)))]
    #[ensures(match result { Ok(run) => forall<q: usize> q < MAX_PAGES ==>
        owner_bits(physical_words(^*state), q) ==
            if run.start <= q && q < run.start + count { owner as u64 }
            else { owner_bits(physical_words(**state), q) }, _ => false })]
    #[ensures(match result { Ok(run) => forall<q: usize> q < MAX_PAGES ==>
        table_bit(physical_words(^*state), HEAD_OFFSET, q) ==
            if q == run.start { true } else { table_bit(physical_words(**state), HEAD_OFFSET, q) }, _ => false })]
    #[ensures(match result { Ok(run) => forall<q: usize> q < MAX_PAGES ==>
        table_bit(physical_words(^*state), END_OFFSET, q) ==
            if q == run.start + count - 1usize { true }
            else { table_bit(physical_words(**state), END_OFFSET, q) }, _ => false })]
    #[ensures(page_count(^*state) == page_count(**state))]
    pub(super) fn claim_committed_proof(&mut self, owner: Owner, count: usize, alignment: usize,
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
        #[variant(MAX_PAGES@ - p@)]
        loop {
            let cursor = snapshot!(p);
            let free = self.next_free_proof(p, ghost!((*state).control()));
            ghost! {
                let cursor = cursor.into_ghost().into_inner();
                complete_prefix_choice(original, self.config, owner, count, alignment, cursor, free, original_pages);
            };
            p = free.ok_or(PoolError::Exhausted)?;
            proof_assert!(no_fit_before(*original, *config, count, alignment, *original_pages, p));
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
                complete_unbase_candidate(from, origin, alignment, rounded, p,
                    original, self.config, count, original_pages);
            };
            proof_assert!(*from <= p);
            proof_assert!((p + self.config.alignment_origin) & (alignment - 1usize) == 0usize);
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
                    complete_search_progress(cursor, from, p, used, original, self.config,
                        count, alignment, original_pages);
                };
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
                self.header_proof(0, end as u64, ghost!((*state).control_mut()));
                self.header_proof(8, !(end as u64), ghost!((*state).control_mut()));
            }
            proof_assert!(page_count(**state) == *original_pages);
            if owner_eq(&owner, &Owner::Store) && p < committed {
                ghost! { minimum_normal_form(end, committed); };
                ghost!(payload_geometry(p));
                ghost!(payload_geometry(end));
                unsafe {
                    zero_payload(&mut self.backing, p * PAGE_BYTES..end.min(committed) * PAGE_BYTES,
                        ghost!(&mut **state));
                }
            }
            ghost! {
                if let Owner::Runtime = owner {
                    let before = snapshot!(**state);
                    handoff_payload(ghost!(&mut **state), run);
                    forget_bound(snapshot!(self.backing), before, snapshot!(**state));
                }
            };
            let before_mark = snapshot!(**state);
            let before_backing = snapshot!(self.backing);
            proof_assert!(physical_words(**state) == *original);
            self.mark_proof(owner, run, ghost!((*state).control_mut()));
            ghost! { metadata_frame(before_backing, snapshot!(self.backing), before_mark, snapshot!(**state)); };
            ghost! {
                let pages = original_pages.into_ghost().into_inner();
                marked_valid(original, snapshot!(physical_words(**state)),
                    self.config, pages, owner as u64, run);
            };
            return Ok(run);
        }
    }
}
