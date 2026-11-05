//! Clearing one exact live run preserves the global run partition.
use super::*;
use super::partition::{partition, partition_cell, partition_edge};
use super::updates::{table_bit, boundary_consistent, boundary_update_effect, owner_update_keeps_boundaries};
use super::queries::committed_model;
use super::lookup::exact_run;
use super::equality::owner_eq;
use super::option_equality::option_run_ne;

#[check(ghost)]
#[requires(partition(*before) && well_sized(*after))]
#[requires(0usize < count && start < MAX_PAGES && count <= MAX_PAGES - start)]
#[requires(table_bit(*before, HEAD_OFFSET, start))]
#[requires(table_bit(*before, END_OFFSET, start + count - 1usize))]
#[requires(forall<q: usize> start < q && q < start + count ==>
    !table_bit(*before, HEAD_OFFSET, q))]
#[requires(forall<q: usize> start <= q && q < start + count - 1usize ==>
    !table_bit(*before, END_OFFSET, q))]
#[requires(forall<q: usize> q < MAX_PAGES ==> owner_bits(*after, q) ==
    if start <= q && q < start + count { 0u64 } else { owner_bits(*before, q) })]
#[requires(forall<q: usize> q < MAX_PAGES ==> table_bit(*after, HEAD_OFFSET, q) ==
    if q == start { false } else { table_bit(*before, HEAD_OFFSET, q) })]
#[requires(forall<q: usize> q < MAX_PAGES ==> table_bit(*after, END_OFFSET, q) ==
    if q == start + count - 1usize { false } else { table_bit(*before, END_OFFSET, q) })]
#[ensures(partition(*after))]
pub(super) fn release_keeps_partition(
    before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>, start: usize, count: usize,
) {
    proof_assert!(forall<q: usize> start <= q && q < start + count ==>
        !table_bit(*after, HEAD_OFFSET, q) && !table_bit(*after, END_OFFSET, q));
    proof_assert!(forall<q: usize> q < MAX_PAGES ==> partition_cell(*after, q));
    proof_assert!(forall<q: usize> q < MAX_PAGES - 1usize && q + 1usize < start ==>
        partition_edge(*after, q));
    proof_assert!(forall<q: usize> q < MAX_PAGES - 1usize && q + 1usize == start ==>
        partition_edge(*after, q));
    proof_assert!(forall<q: usize> q < MAX_PAGES - 1usize && start <= q && q < start + count - 1usize ==>
        partition_edge(*after, q));
    proof_assert!(forall<q: usize> q < MAX_PAGES - 1usize && q == start + count - 1usize ==>
        partition_edge(*after, q));
    proof_assert!(forall<q: usize> q < MAX_PAGES - 1usize && start + count - 1usize < q ==>
        partition_edge(*after, q));
    proof_assert!(forall<q: usize> q < MAX_PAGES - 1usize ==> partition_edge(*after, q));
}


#[check(ghost)]
#[requires(well_sized(*before) && well_sized(*headed) && well_sized(*ended) && well_sized(*after))]
#[requires(start < MAX_PAGES && last < MAX_PAGES)]
#[requires(forall<i> 0 <= i && i < before.len()
    && i != HEAD_OFFSET@ / 8 + start@ / 64 && i != HEAD_SUMMARY_OFFSET@ / 8 + start@ / 4096
    ==> headed[i] == before[i])]
#[requires(forall<i> 0 <= i && i < headed.len()
    && i != END_OFFSET@ / 8 + last@ / 64 && i != END_SUMMARY_OFFSET@ / 8 + last@ / 4096
    ==> ended[i] == headed[i])]
#[requires(forall<i> 0 <= i && i < ended.len()
    && !(OWNER_OFFSET@ / 8 <= i && i < HEAD_OFFSET@ / 8)
    && !(FREE_OFFSET@ / 8 <= i && i < HEAD_SUMMARY_OFFSET@ / 8)
    ==> after[i] == ended[i])]
#[ensures(forall<i> 0 <= i && i < before.len()
    && !(OWNER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8)
    ==> after[i] == before[i])]
fn release_table_frame(before: Snapshot<Seq<u64>>, headed: Snapshot<Seq<u64>>,
    ended: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>, start: usize, last: usize) {}

/// Every exact run containing the candidate's head has the candidate's identity.
#[check(ghost)]
#[ensures(forall<other: Run> exact_run(*image, owner, candidate)
    && exact_run(*image, owner, other)
    && other.start <= candidate.start && candidate.start < other.start + other.count
    ==> equality::same_fields(other, candidate))]
fn exact_run_candidates_unique(image: Snapshot<Seq<u64>>, owner: u64, candidate: Run) {
    proof_assert!(forall<other: Run> exact_run(*image, owner, candidate)
        && exact_run(*image, owner, other)
        && other.start <= candidate.start && candidate.start < other.start + other.count
        ==> other.start == candidate.start);
    proof_assert!(forall<other: Run> exact_run(*image, owner, candidate)
        && exact_run(*image, owner, other) && other.start == candidate.start
        ==> other.count == candidate.count);
}

impl<B: Backing + provider::ResourceBacking> Pool<B> {
    #[erasure(Pool::<B>::release)]
    #[requires(bound(*self, **words) && partition(control_words(**words)))]
    #[requires(committed_model(control_words(**words)) <= MAX_PAGES)]
    #[requires(forall<q: usize> committed_model(control_words(**words)) <= q && q < MAX_PAGES ==>
        owner_bits(control_words(**words), q) == 0u64)]
    #[requires(boundary_consistent(control_words(**words), HEAD_OFFSET, HEAD_SUMMARY_OFFSET))]
    #[requires(boundary_consistent(control_words(**words), END_OFFSET, END_SUMMARY_OFFSET))]
    #[ensures(bound(^self, ^*words) && partition(control_words(^*words)))]
    #[ensures((^self).config == (*self).config)]
    #[ensures(pool_key(^self) == pool_key(*self) && (^*words).ward() == (**words).ward())]
    #[ensures(provider::backing_payload((^self).backing) == provider::backing_payload(self.backing))]
    #[ensures(provider::backing_end((^self).backing) == provider::backing_end(self.backing))]
    #[ensures(free_consistent(control_words(**words)) ==> free_consistent(control_words(^*words)))]
    #[ensures(boundary_consistent(control_words(^*words), HEAD_OFFSET, HEAD_SUMMARY_OFFSET))]
    #[ensures(boundary_consistent(control_words(^*words), END_OFFSET, END_SUMMARY_OFFSET))]
    #[ensures(forall<i> 0 <= i && i < (control_words(**words)).len()
        && !(OWNER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8)
        ==> (control_words(^*words))[i] == (control_words(**words))[i])]
    #[ensures(match result {
        Ok(()) => !equality::same_variant(owner, Owner::Control) && exact_run(control_words(**words), owner as u64, run)
            && run.start + run.count <= committed_model(control_words(**words))
            && (forall<q: usize> q < MAX_PAGES ==> owner_bits(control_words(^*words), q) ==
                if run.start <= q && q < run.start + run.count { 0u64 }
                else { owner_bits(control_words(**words), q) })
            && (forall<q: usize> q < MAX_PAGES ==> table_bit(control_words(^*words), HEAD_OFFSET, q) ==
                if q == run.start { false } else { table_bit(control_words(**words), HEAD_OFFSET, q) })
            && (forall<q: usize> q < MAX_PAGES ==> table_bit(control_words(^*words), END_OFFSET, q) ==
                if q == run.start + run.count - 1usize { false }
                else { table_bit(control_words(**words), END_OFFSET, q) }),
        Err(PoolError::Invalid) => control_words(^*words) == control_words(**words)
            && (equality::same_variant(owner, Owner::Control)
                || !exact_run(control_words(**words), owner as u64, run)),
        _ => false,
    })]
    pub unsafe fn release_proof(&mut self, owner: Owner, run: Run,
        mut words: Ghost<&mut Perm<*const [u8]>>) -> Result<(), PoolError> {
        let before = snapshot!(control_words(**words));
        proof_assert!(owner as u64 != 0u64);
        ghost!(exact_run_candidates_unique(before, owner as u64, run));
        if owner_eq(&owner, &Owner::Control)
            || run.count == 0
            || option_run_ne(&self.containing_proof(owner, run.start, ghost!(&**words)), &Some(run))
        {
            return Err(PoolError::Invalid);
        }
        proof_assert!(exact_run(*before, owner as u64, run));
        self.boundary_proof(HEAD_OFFSET, HEAD_SUMMARY_OFFSET, run.start, false, ghost!(&mut **words));
        let headed = snapshot!(control_words(**words));
        ghost!(boundary_update_effect(before, headed, HEAD_OFFSET, HEAD_SUMMARY_OFFSET, run.start, false));
        self.boundary_proof(
            END_OFFSET,
            END_SUMMARY_OFFSET,
            run.start + run.count - 1,
            false,
            ghost!(&mut **words),
        );
        let ended = snapshot!(control_words(**words));
        ghost!(boundary_update_effect(headed, ended, END_OFFSET, END_SUMMARY_OFFSET,
            run.start + run.count - 1, false));
        self.owners_proof(run, 0, ghost!(&mut **words));
        let after = snapshot!(control_words(**words));
        ghost!(owner_update_keeps_boundaries(ended, after));
        ghost!(release_keeps_partition(before, after, run.start, run.count));
        ghost!(release_table_frame(before, headed, ended, after, run.start,
            run.start + run.count - 1));
        Ok(())
    }
}


/// A checked ordinary client: every admitted exact non-Control run is accepted.
#[requires(bound(*pool, **words) && partition(control_words(**words)))]
#[requires(committed_model(control_words(**words)) <= MAX_PAGES)]
#[requires(forall<q: usize> committed_model(control_words(**words)) <= q && q < MAX_PAGES ==>
    owner_bits(control_words(**words), q) == 0u64)]
#[requires(boundary_consistent(control_words(**words), HEAD_OFFSET, HEAD_SUMMARY_OFFSET))]
#[requires(boundary_consistent(control_words(**words), END_OFFSET, END_SUMMARY_OFFSET))]
#[requires(!equality::same_variant(owner, Owner::Control)
    && exact_run(control_words(**words), owner as u64, run))]
#[ensures(match result { Ok(()) => true, _ => false })]
#[ensures(partition(control_words(^*words)))]
pub(super) unsafe fn release_exact_client<B: Backing + provider::ResourceBacking>(pool: &mut Pool<B>, owner: Owner, run: Run,
    mut words: Ghost<&mut Perm<*const [u8]>>) -> Result<(), PoolError> {
    unsafe { pool.release_proof(owner, run, ghost!(&mut **words)) }
}
