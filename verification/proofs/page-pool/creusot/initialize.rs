//! Erasure-linked initialization of the production page control format.
use super::*;
use super::provider::*;
use std::marker::Destruct;

// Explicit standard-library TCB: missing from pinned Creusot contracts and
// unavailable as an erasure target in the pinned std metadata. Same callback
// pre/post interface as the existing Option::is_some_and standard contract.
extern_spec! {
    impl<T> Option<T> {
        #[requires(match self { None => true, Some(t) => f.precondition((t,)) })]
        #[ensures(match self {
            None => resolve(f) && result == true,
            Some(t) => f.postcondition_once((t,), result),
        })]
        fn is_none_or(self, f: impl FnOnce(T) -> bool + Destruct) -> bool;
    }
}

#[logic(open(super))]
pub(super) fn valid_config(config: Config) -> bool {
    pearlite! {
        0usize < config.reserved_pages && config.reserved_pages <= config.max_pages
        && config.max_pages <= MAX_PAGES
        && match config.protected {
            None => true,
            Some(run) => config.reserved_pages <= run.start && 0usize < run.count
                && run.start@ + run.count@ <= config.max_pages@,
        }
    }
}

#[logic(open(super))]
pub(super) fn blank_tables(words: Seq<u64>) -> bool {
    pearlite! {
        well_sized(words)
        && (forall<n: usize> n < FREE_WORDS ==> word_at(words, FREE_OFFSET, n) == !0u64)
        && (forall<i> OWNER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8
            && !(FREE_OFFSET@ / 8 <= i && i < HEAD_SUMMARY_OFFSET@ / 8)
            ==> words[i] == 0u64)
    }
}

#[logic(open(super))]
pub(super) fn header_format(words: Seq<u64>, config: Config, protected: Run, pages: usize) -> bool {
    pearlite! {
        well_sized(words)
        && words[ROOT_BYTES@ / 8] == protected.start as u64
        && words[(ROOT_BYTES + 8usize)@ / 8] == protected.count as u64
        && words[HEADER_OFFSET@ / 8] == pages as u64
        && words[(HEADER_OFFSET + 8usize)@ / 8] == !(pages as u64)
        && words[(HEADER_OFFSET + 16usize)@ / 8] == 0u64
        && words[(HEADER_OFFSET + 24usize)@ / 8] == !0u64
        && words[(HEADER_OFFSET + 32usize)@ / 8] == config.max_pages as u64
        && words[(HEADER_OFFSET + 40usize)@ / 8] == METADATA_END as u64
        && words[(HEADER_OFFSET + 48usize)@ / 8] == config.reserved_pages as u64
        && words[(HEADER_OFFSET + 56usize)@ / 8] == config.alignment_origin as u64
    }
}

// A prefix update has no ownership-table effect. Keep this small sequence
// fact separate from mutable-resource and byte-decoder terms in the client.
#[check(ghost)]
#[requires(well_sized(*before) && 0 <= *index && *index < OWNER_OFFSET@ / 8)]
#[requires(forall<i> OWNER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8 ==> before[i] == 0u64)]
#[ensures(*result == before.set(*index, *value))]
#[ensures(well_sized(*result))]
#[ensures(forall<i> OWNER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8 ==> result[i] == 0u64)]
fn initialization_prefix_write(before: Snapshot<Seq<u64>>, index: Snapshot<Int>, value: Snapshot<u64>) -> Snapshot<Seq<u64>> {
    snapshot!(before.set(*index, *value))
}

// Reconstruct the fixed header using sequence facts alone, outside the
// mutable resource and byte-decoder context of the actual writes.
#[check(ghost)]
#[requires(well_sized(*before))]
#[ensures(header_format(before
    .set(ROOT_BYTES@ / 8, protected.start as u64)
    .set((ROOT_BYTES + 8usize)@ / 8, protected.count as u64)
    .set(HEADER_OFFSET@ / 8, *pages as u64)
    .set((HEADER_OFFSET + 8usize)@ / 8, !(*pages as u64))
    .set((HEADER_OFFSET + 16usize)@ / 8, 0u64)
    .set((HEADER_OFFSET + 24usize)@ / 8, !0u64)
    .set((HEADER_OFFSET + 32usize)@ / 8, config.max_pages as u64)
    .set((HEADER_OFFSET + 40usize)@ / 8, METADATA_END as u64)
    .set((HEADER_OFFSET + 48usize)@ / 8, config.reserved_pages as u64)
    .set((HEADER_OFFSET + 56usize)@ / 8, config.alignment_origin as u64),
    config, protected, *pages))]
fn header_format_written(before: Snapshot<Seq<u64>>, config: Config, protected: Run, pages: Snapshot<usize>) {}

#[check(ghost)]
#[requires(header_format(*before, config, protected, pages) && well_sized(*after))]
#[requires(forall<i> 0 <= i && i < before.len()
    && !(OWNER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8) ==> after[i] == before[i])]
#[ensures(header_format(*after, config, protected, pages))]
fn header_format_preserved(before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>,
    config: Config, protected: Run, pages: usize) {}

// All facts below are derived from the concrete packed words, not granted by
// the raw memset primitive. Arbitrary saved roots and non-metadata bytes remain.
#[check(ghost)]
#[bitwise_proof]
#[requires(blank_tables(*words))]
#[ensures(partition::partition(*words))]
#[ensures(free_consistent(*words))]
#[ensures(updates::boundary_consistent(*words, HEAD_OFFSET, HEAD_SUMMARY_OFFSET))]
#[ensures(updates::boundary_consistent(*words, END_OFFSET, END_SUMMARY_OFFSET))]
#[ensures(forall<q: usize> q < MAX_PAGES ==> owner_bits(*words, q) == 0u64)]
#[ensures(forall<q: usize> q < MAX_PAGES ==>
    !updates::table_bit(*words, HEAD_OFFSET, q) && !updates::table_bit(*words, END_OFFSET, q))]
fn blank_tables_valid(words: Snapshot<Seq<u64>>) {
    proof_assert!(forall<q: usize> q < MAX_PAGES ==>
        div32(q) < OWNER_WORDS && div64(q) < BOUNDARY_WORDS);
    proof_assert!(forall<n: usize> n < OWNER_WORDS ==> div64(n) < FREE_WORDS);
    proof_assert!(forall<n: usize> n < BOUNDARY_WORDS ==> div64(n) < BOUNDARY_SUMMARY_WORDS);
    proof_assert!(forall<q: usize> q < MAX_PAGES ==> owner_bits(*words, q) == 0u64);
    proof_assert!(forall<q: usize> q < MAX_PAGES ==>
        !updates::table_bit(*words, HEAD_OFFSET, q) && !updates::table_bit(*words, END_OFFSET, q));
    proof_assert!(forall<n: usize> n < OWNER_WORDS ==> free_bit(*words, n));
    proof_assert!(partition::partition(*words));
}

#[logic(open(super))]
pub(super) fn protected_run(config: Config) -> Run {
    pearlite! { match config.protected { None => Run {start: 0usize, count: 0usize}, Some(run) => run } }
}

#[logic(open(super))]
pub(super) fn initialized(words: Seq<u64>, config: Config, pages: usize) -> bool {
    pearlite! {
        valid_config(config) && minimum_pages(config) <= pages@
        && config.reserved_pages <= pages && pages <= config.max_pages
        && header_format(words, config, protected_run(config), pages)
        && partition::partition(words) && free_consistent(words)
        && updates::boundary_consistent(words, HEAD_OFFSET, HEAD_SUMMARY_OFFSET)
        && updates::boundary_consistent(words, END_OFFSET, END_SUMMARY_OFFSET)
        && (forall<q: usize> q < MAX_PAGES ==> owner_bits(words, q) ==
            if q < config.reserved_pages || match config.protected {
                None => false, Some(run) => run.start <= q && q < run.start + run.count,
            } { 3u64 } else { 0u64 })
        && (forall<q: usize> q < MAX_PAGES ==> updates::table_bit(words, HEAD_OFFSET, q) ==
            (q == 0usize || match config.protected { None => false, Some(run) => q == run.start }))
        && (forall<q: usize> q < MAX_PAGES ==> updates::table_bit(words, END_OFFSET, q) ==
            (q == config.reserved_pages - 1usize || match config.protected {
                None => false, Some(run) => q == run.start + run.count - 1usize,
            }))
    }
}

#[logic(open(super))]
pub(super) fn minimum_pages(config: Config) -> Int {
    pearlite! {
        let protected = protected_run(config);
        if config.reserved_pages@ < protected.start@ + protected.count@ {
            protected.start@ + protected.count@
        } else { config.reserved_pages@ }
    }
}

// Package already established concrete facts in a small pure obligation; this
// avoids unfolding every packed invariant together in the mutation-heavy VC.
#[check(ghost)]
#[requires(valid_config(config))]
#[requires(minimum_pages(config) <= (*pages)@)]
#[requires(config.reserved_pages <= *pages && *pages <= config.max_pages)]
#[requires(header_format(*words, config, protected_run(config), *pages))]
#[requires(partition::partition(*words) && free_consistent(*words))]
#[requires(updates::boundary_consistent(*words, HEAD_OFFSET, HEAD_SUMMARY_OFFSET))]
#[requires(updates::boundary_consistent(*words, END_OFFSET, END_SUMMARY_OFFSET))]
#[requires(forall<q: usize> q < MAX_PAGES ==> owner_bits(*words, q) ==
    if q < config.reserved_pages || match config.protected {
        None => false, Some(run) => run.start <= q && q < run.start + run.count,
    } { 3u64 } else { 0u64 })]
#[requires(forall<q: usize> q < MAX_PAGES ==> updates::table_bit(*words, HEAD_OFFSET, q) ==
    (q == 0usize || match config.protected { None => false, Some(run) => q == run.start }))]
#[requires(forall<q: usize> q < MAX_PAGES ==> updates::table_bit(*words, END_OFFSET, q) ==
    (q == config.reserved_pages - 1usize || match config.protected {
        None => false, Some(run) => q == run.start + run.count - 1usize,
    }))]
#[ensures(initialized(*words, config, *pages))]
fn assemble_initialized(words: Snapshot<Seq<u64>>, config: Config, pages: Snapshot<usize>) {}

impl<B: Backing + provider::ResourceBacking> Pool<B> {
    #[erasure(Pool::<B>::initialize)]
    #[requires(physical_bound(backing, **state) && physical_ready(**state))]
    #[ensures(match result {
        Ok(pool) => pool.config == config && physical_bound(pool.backing, ^*state)
            && physical_ready(^*state)
            && provider::backing_end(pool.backing) == provider::backing_end(backing)
            && (forall<i> 0 <= i && i < provider::backing_payload(backing).len() ==>
                provider::backing_payload(pool.backing)[i] == provider::backing_payload(backing)[i])
            && (minimum_pages(config) <= page_count(**state)@ ==>
                provider::backing_payload(pool.backing) == provider::backing_payload(backing))
            && initialized(physical_words(^*state), config, page_count(^*state))
            && (forall<i> 0 <= i && i < ROOT_BYTES@ / 8 ==>
                physical_words(^*state)[i] == physical_words(**state)[i]),
        Err(error) => physical_words(^*state) == physical_words(**state) && match error {
            PoolError::Invalid => !valid_config(config) && page_count(^*state) == page_count(**state),
            PoolError::Exhausted => valid_config(config) && page_count(**state)@ < minimum_pages(config),
            PoolError::Corrupt => valid_config(config) && config.max_pages < page_count(^*state),
        },
    })]
    #[ensures(physical_key(^*state) == physical_key(**state))]
    #[ensures(physical_byte_key(^*state) == physical_byte_key(**state))]
    #[ensures(end_control(^*state) == end_control(**state))]
    #[ensures(page_count(**state) <= page_count(^*state))]
    #[ensures(valid_config(config) && minimum_pages(config) <= page_count(**state)@ ==>
        page_count(^*state) == page_count(**state))]
    pub(super) unsafe fn initialize_proof(mut backing: B, config: Config, mut state: Ghost<&mut PhysicalState>) -> Result<Self, PoolError> {
        let original_words = snapshot!(physical_words(**state));
        if config.reserved_pages == 0
            || config.reserved_pages > config.max_pages
            || config.max_pages > MAX_PAGES
        {
            return Err(PoolError::Invalid);
        }
        let protected = config.protected.unwrap_or(Run { start: 0, count: 0 });
        if config.protected.is_some()
            && (protected.start < config.reserved_pages
                || protected.count == 0
                || protected
                    .start
                    .checked_add(protected.count)
                    .is_none_or(|end| end > config.max_pages))
        {
            return Err(PoolError::Invalid);
        }
        proof_assert!(valid_config(config));
        proof_assert!(protected == protected_run(config));
        let initial = config.reserved_pages.max(protected.start + protected.count);
        if observed_pages(&backing, ghost!(&**state)) < initial && !grow_pages(&mut backing, initial, ghost!(&mut **state)) {
            return Err(PoolError::Exhausted);
        }
        if observed_pages(&backing, ghost!(&**state)) > config.max_pages {
            return Err(PoolError::Corrupt);
        }
        proof_assert!(minimum_pages(config) <= page_count(**state)@);
        proof_assert!(config.reserved_pages <= page_count(**state) && page_count(**state) <= config.max_pages);
        let mut pool = Self { backing, config };
        // The Store root is distinct from provider controls and bitmap tables.
        unsafe {
            zero_metadata(
                control_add(observed_control_ptr(&pool.backing, ghost!(&**state)), HEADER_OFFSET, ghost!(&**state)),
                0,
                METADATA_END - HEADER_OFFSET, ghost!(&mut **state),
            );
        }
        let header_pages = snapshot!(page_count(**state));
        let header_before = snapshot!(physical_words(**state));
        let mut written = ghost! { header_before };
        pool.write_proof(ROOT_BYTES, protected.start as u64, ghost!((*state).control_mut()));
        written = ghost! { initialization_prefix_write(*written, snapshot!(ROOT_BYTES@ / 8), snapshot!(protected.start as u64)) };
        proof_assert!(physical_words(**state) == **written);
        pool.write_proof(ROOT_BYTES + 8, protected.count as u64, ghost!((*state).control_mut()));
        written = ghost! { initialization_prefix_write(*written, snapshot!((ROOT_BYTES + 8usize)@ / 8), snapshot!(protected.count as u64)) };
        proof_assert!(physical_words(**state) == **written);
        pool.header_proof(0, observed_pages(&pool.backing, ghost!(&**state)) as u64, ghost!((*state).control_mut()));
        written = ghost! { initialization_prefix_write(*written, snapshot!(HEADER_OFFSET@ / 8), snapshot!(*header_pages as u64)) };
        proof_assert!(physical_words(**state) == **written);
        pool.header_proof(8, !(observed_pages(&pool.backing, ghost!(&**state)) as u64), ghost!((*state).control_mut()));
        written = ghost! { initialization_prefix_write(*written, snapshot!((HEADER_OFFSET + 8usize)@ / 8), snapshot!(!(*header_pages as u64))) };
        proof_assert!(physical_words(**state) == **written);
        pool.header_proof(16, 0, ghost!((*state).control_mut())); // Store root not installed yet.
        written = ghost! { initialization_prefix_write(*written, snapshot!((HEADER_OFFSET + 16usize)@ / 8), snapshot!(0u64)) };
        proof_assert!(physical_words(**state) == **written);
        pool.header_proof(24, !0, ghost!((*state).control_mut()));
        written = ghost! { initialization_prefix_write(*written, snapshot!((HEADER_OFFSET + 24usize)@ / 8), snapshot!(!0u64)) };
        proof_assert!(physical_words(**state) == **written);
        pool.header_proof(32, config.max_pages as u64, ghost!((*state).control_mut()));
        written = ghost! { initialization_prefix_write(*written, snapshot!((HEADER_OFFSET + 32usize)@ / 8), snapshot!(config.max_pages as u64)) };
        proof_assert!(physical_words(**state) == **written);
        pool.header_proof(40, METADATA_END as u64, ghost!((*state).control_mut()));
        written = ghost! { initialization_prefix_write(*written, snapshot!((HEADER_OFFSET + 40usize)@ / 8), snapshot!(METADATA_END as u64)) };
        proof_assert!(physical_words(**state) == **written);
        pool.header_proof(48, config.reserved_pages as u64, ghost!((*state).control_mut()));
        written = ghost! { initialization_prefix_write(*written, snapshot!((HEADER_OFFSET + 48usize)@ / 8), snapshot!(config.reserved_pages as u64)) };
        proof_assert!(physical_words(**state) == **written);
        pool.header_proof(56, config.alignment_origin as u64, ghost!((*state).control_mut()));
        written = ghost! { initialization_prefix_write(*written, snapshot!((HEADER_OFFSET + 56usize)@ / 8), snapshot!(config.alignment_origin as u64)) };
        proof_assert!(physical_words(**state) == **written);
        proof_assert!(page_count(**state) == *header_pages);
        ghost!(header_format_written(header_before, config, protected, header_pages));
        proof_assert!(header_format(physical_words(**state), config, protected, *header_pages));
        proof_assert!(header_format(physical_words(**state), config, protected, page_count(**state)));
        proof_assert!(forall<i> OWNER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8 ==>
            physical_words(**state)[i] == 0u64);
        let header_words = snapshot!(physical_words(**state));
        let loop_count = snapshot!(page_count(**state));
        let final_state = snapshot!(*state);
        let payload_before_loop = snapshot!(provider::backing_payload(pool.backing));
        let backing_before_loop = snapshot!(pool.backing);
        #[invariant(^*state == ^*final_state)]
        #[invariant(page_count(**state) == *loop_count)]
        #[invariant(minimum_pages(config) <= page_count(**state)@)]
        #[invariant(config.reserved_pages <= page_count(**state) && page_count(**state) <= config.max_pages)]
        #[invariant(physical_key(**state) == physical_key(**final_state))]
        #[invariant(physical_byte_key(**state) == physical_byte_key(**final_state))]
        #[invariant(end_control(**state) == end_control(**final_state))]
        #[invariant(header_format(physical_words(**state), config, protected, *loop_count))]
        #[invariant(forall<i> 0 <= i && i < ROOT_BYTES@ / 8 ==>
            physical_words(**state)[i] == original_words[i])]
        #[invariant(forall<i> 0 <= i && i < physical_words(**state).len()
            && !(FREE_OFFSET@ / 8 <= i && i < HEAD_SUMMARY_OFFSET@ / 8)
            ==> physical_words(**state)[i] == header_words[i])]
        #[invariant(forall<n: usize> n < FREE_WORDS ==>
            word_at(physical_words(**state), FREE_OFFSET, n) ==
                if n@ < produced.len() { !0u64 } else { 0u64 })]
        #[invariant(physical_bound(pool.backing, **state) && physical_ready(**state))]
        #[invariant(pool.config == config)]
        #[invariant(provider::backing_payload(pool.backing) == *payload_before_loop)]
        #[invariant(provider::backing_end(pool.backing) == provider::backing_end(*backing_before_loop))]
        for n in 0..FREE_WORDS {
            pool.set_proof(FREE_OFFSET, n, !0, ghost!((*state).control_mut()));
        }
        proof_assert!(forall<n: usize> n < FREE_WORDS ==>
            word_at(physical_words(**state), FREE_OFFSET, n) == !0u64);
        proof_assert!(forall<i> OWNER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8
            && !(FREE_OFFSET@ / 8 <= i && i < HEAD_SUMMARY_OFFSET@ / 8)
            ==> physical_words(**state)[i] == 0u64);
        proof_assert!(blank_tables(physical_words(**state)));
        let blank = snapshot!(physical_words(**state));
        ghost!(blank_tables_valid(blank));
        pool.mark_proof(
            Owner::Control,
            Run {
                start: 0,
                count: config.reserved_pages,
            }, ghost!((*state).control_mut()),
        );
        let prefix = snapshot!(physical_words(**state));
        ghost!(partition::mark_keeps_partition(blank, prefix, 0, config.reserved_pages, 3));
        ghost!(header_format_preserved(blank, prefix, config, protected, loop_count.into_ghost().into_inner()));
        if config.protected.is_some() {
            let before_protected = snapshot!(physical_words(**state));
            pool.mark_proof(Owner::Control, protected, ghost!((*state).control_mut()));
            let after_protected = snapshot!(physical_words(**state));
            ghost!(partition::mark_keeps_partition(before_protected, after_protected,
                protected.start, protected.count, 3));
            ghost!(header_format_preserved(before_protected, after_protected, config, protected, loop_count.into_ghost().into_inner()));
        }
        proof_assert!(header_format(physical_words(**state), config, protected, page_count(**state)));
        proof_assert!(partition::partition(physical_words(**state)) && free_consistent(physical_words(**state)));
        proof_assert!(updates::boundary_consistent(physical_words(**state), HEAD_OFFSET, HEAD_SUMMARY_OFFSET)
            && updates::boundary_consistent(physical_words(**state), END_OFFSET, END_SUMMARY_OFFSET));
        proof_assert!(forall<q: usize> q < MAX_PAGES ==> owner_bits(physical_words(**state), q) ==
            if q < config.reserved_pages || match config.protected {
                None => false, Some(run) => run.start <= q && q < run.start + run.count,
            } { 3u64 } else { 0u64 });
        proof_assert!(forall<q: usize> q < MAX_PAGES ==> updates::table_bit(physical_words(**state), HEAD_OFFSET, q) ==
            (q == 0usize || match config.protected { None => false, Some(run) => q == run.start }));
        proof_assert!(forall<q: usize> q < MAX_PAGES ==> updates::table_bit(physical_words(**state), END_OFFSET, q) ==
            (q == config.reserved_pages - 1usize || match config.protected {
                None => false, Some(run) => q == run.start + run.count - 1usize,
            }));
        proof_assert!(minimum_pages(config) <= page_count(**state)@);
        proof_assert!(config.reserved_pages <= page_count(**state) && page_count(**state) <= config.max_pages);
        proof_assert!(protected == protected_run(config));
        let final_words = snapshot!(physical_words(**state));
        let final_pages = snapshot!(page_count(**state));
        ghost!(assemble_initialized(final_words, config, final_pages));
        Ok(pool)
    }
}

// Checked positive client: a valid format request with sufficient existing
// pages returns Ok. The initializer is called with the actual unique resource.
#[requires(physical_bound(backing, **state) && physical_ready(**state))]
#[requires(valid_config(config) && minimum_pages(config) <= page_count(**state)@)]
#[requires(page_count(**state) <= config.max_pages)]
#[ensures(match result { Ok(_) => true, Err(_) => false })]
pub(super) unsafe fn initialize_without_growth<B: Backing + provider::ResourceBacking>(
    backing: B, config: Config, state: Ghost<&mut PhysicalState>,
) -> Result<Pool<B>, PoolError> {
    unsafe { Pool::<B>::initialize_proof(backing, config, state) }
}
