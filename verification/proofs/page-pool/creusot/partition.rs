//! A concrete partition invariant over the packed ownership and boundary tables.
//!
//! Every free page has no boundary bits. At each adjacent pair, live/free and
//! free/live transitions close and open a run; two live pages either continue
//! the same owner or have a matching end/head pair. The first/last live pages
//! are closed at the table edges. Adjacent runs of the same owner stay distinct.
use super::*;
use super::updates::{boundary_consistent, table_bit};

#[logic(open(super))]
pub(super) fn partition_cell(words: Seq<u64>, page: usize) -> bool {
    pearlite! {
        (owner_bits(words, page) == 0u64 ==>
            !table_bit(words, HEAD_OFFSET, page) && !table_bit(words, END_OFFSET, page))
        && (page == 0usize && owner_bits(words, page) != 0u64 ==>
            table_bit(words, HEAD_OFFSET, page))
        && (page == MAX_PAGES - 1usize && owner_bits(words, page) != 0u64 ==>
            table_bit(words, END_OFFSET, page))
    }
}

#[logic(open(super))]
pub(super) fn partition_edge(words: Seq<u64>, page: usize) -> bool {
    pearlite! {
        (owner_bits(words, page) != 0u64 && owner_bits(words, page + 1usize) == 0u64 ==>
            table_bit(words, END_OFFSET, page))
        && (owner_bits(words, page) == 0u64 && owner_bits(words, page + 1usize) != 0u64 ==>
            table_bit(words, HEAD_OFFSET, page + 1usize))
        && (owner_bits(words, page) != 0u64 && owner_bits(words, page + 1usize) != 0u64 ==>
            table_bit(words, END_OFFSET, page) == table_bit(words, HEAD_OFFSET, page + 1usize)
            && (!table_bit(words, END_OFFSET, page) ==>
                owner_bits(words, page) == owner_bits(words, page + 1usize)))
    }
}

#[logic(open(super))]
pub(super) fn partition(words: Seq<u64>) -> bool {
    pearlite! {
        well_sized(words)
        && (forall<page: usize> page < MAX_PAGES ==> partition_cell(words, page))
        && (forall<page: usize> page < MAX_PAGES - 1usize ==> partition_edge(words, page))
    }
}

/// This lemma consumes the checked mark contract, without trusting its algorithm.
#[check(ghost)]
#[requires(partition(*before) && well_sized(*after))]
#[requires(0usize < count && start < MAX_PAGES && count <= MAX_PAGES - start)]
#[requires(owner != 0u64)]
#[requires(forall<q: usize> start <= q && q < start + count ==> owner_bits(*before, q) == 0u64)]
#[requires(forall<q: usize> q < MAX_PAGES ==> owner_bits(*after, q) ==
    if start <= q && q < start + count { owner } else { owner_bits(*before, q) })]
#[requires(forall<q: usize> q < MAX_PAGES ==> table_bit(*after, HEAD_OFFSET, q) ==
    if q == start { true } else { table_bit(*before, HEAD_OFFSET, q) })]
#[requires(forall<q: usize> q < MAX_PAGES ==> table_bit(*after, END_OFFSET, q) ==
    if q == start + count - 1usize { true } else { table_bit(*before, END_OFFSET, q) })]
#[ensures(partition(*after))]
pub(super) fn mark_keeps_partition(
    before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>,
    start: usize, count: usize, owner: u64,
) {
    proof_assert!(forall<q: usize> q < MAX_PAGES ==> partition_cell(*after, q));
    proof_assert!(forall<q: usize> start <= q && q < start + count ==>
        !table_bit(*before, HEAD_OFFSET, q) && !table_bit(*before, END_OFFSET, q));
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

/// An ordinary checked client of the erasure-linked production mark operation.
#[requires(partition(control_words(**words)))]
#[requires(bound(*pool, **words))]
#[requires(0usize < run.count && run.start < MAX_PAGES && run.count <= MAX_PAGES - run.start)]
#[requires(forall<q: usize> run.start <= q && q < run.start + run.count ==>
    owner_bits(control_words(**words), q) == 0u64)]
#[ensures(partition(control_words(^*words)))]
#[ensures(pool_key(^pool) == pool_key(*pool))]
#[ensures(provider::backing_payload((^pool).backing) == provider::backing_payload(pool.backing))]
#[ensures(provider::backing_end((^pool).backing) == provider::backing_end(pool.backing))]
#[ensures((^*words).ward() == (**words).ward())]
#[ensures(bound(^pool, ^*words))]
#[ensures(free_consistent(control_words(**words)) ==> free_consistent(control_words(^*words)))]
#[ensures(boundary_consistent(control_words(**words), HEAD_OFFSET, HEAD_SUMMARY_OFFSET)
    ==> boundary_consistent(control_words(^*words), HEAD_OFFSET, HEAD_SUMMARY_OFFSET))]
#[ensures(boundary_consistent(control_words(**words), END_OFFSET, END_SUMMARY_OFFSET)
    ==> boundary_consistent(control_words(^*words), END_OFFSET, END_SUMMARY_OFFSET))]
#[ensures((^pool).config == pool.config)]
pub(super) fn mark_preserves_partition<B: Backing + provider::ResourceBacking>(
    pool: &mut Pool<B>, owner: Owner, run: Run, mut words: Ghost<&mut Perm<*const [u8]>>,
) {
    let before = snapshot!(control_words(**words));
    pool.mark_proof(owner, run, ghost!(&mut **words));
    let after = snapshot!(control_words(**words));
    proof_assert!(owner as u64 != 0u64);
    ghost!(mark_keeps_partition(before, after, run.start, run.count, owner as u64));
}

#[check(ghost)]
#[bitwise_proof]
pub(super) fn empty_partition_reachable() {
    let empty = snapshot!(Seq::create(PAGE_BYTES@ / 8, |_| 0u64));
    proof_assert!(partition(*empty));
    proof_assert!(forall<q: usize> q < MAX_PAGES ==> owner_bits(*empty, q) == 0u64);
}

/// Logical image witnesses, independent of initialization/provider contracts.
#[check(ghost)]
#[bitwise_proof]
pub(super) fn partition_examples() {
    let empty = snapshot!(Seq::create(PAGE_BYTES@ / 8, |_| 0u64));
    let one = snapshot!((*empty)
        .set(OWNER_OFFSET@ / 8, 1u64)
        .set(HEAD_OFFSET@ / 8, 1u64)
        .set(END_OFFSET@ / 8, 1u64));
    proof_assert!(forall<q: usize> q < MAX_PAGES ==>
        owner_bits(*one, q) == if q == 0usize { 1u64 } else { 0u64 });
    proof_assert!(forall<q: usize> q < MAX_PAGES ==>
        table_bit(*one, HEAD_OFFSET, q) == (q == 0usize)
        && table_bit(*one, END_OFFSET, q) == (q == 0usize));
    proof_assert!(partition(*one));

    let full = snapshot!(Seq::create(PAGE_BYTES@ / 8, |i|
        if OWNER_OFFSET@ / 8 <= i && i < HEAD_OFFSET@ / 8 { EVEN_BITS }
        else if i == HEAD_OFFSET@ / 8 { 1u64 }
        else if i == END_OFFSET@ / 8 + BOUNDARY_WORDS@ - 1 { 1u64 << 63usize }
        else { 0u64 }));
    proof_assert!(forall<q: usize> q < MAX_PAGES ==> owner_bits(*full, q) == 1u64);
    proof_assert!(forall<q: usize> q < MAX_PAGES ==>
        table_bit(*full, HEAD_OFFSET, q) == (q == 0usize)
        && table_bit(*full, END_OFFSET, q) == (q == MAX_PAGES - 1usize));
    proof_assert!(partition(*full));

    let missing_end = snapshot!((*one).set(END_OFFSET@ / 8, 0u64));
    proof_assert!(!partition_edge(*missing_end, 0usize));
    proof_assert!(!partition(*missing_end));
    let free_head = snapshot!((*empty).set(HEAD_OFFSET@ / 8, 1u64));
    proof_assert!(!partition_cell(*free_head, 0usize));
    proof_assert!(!partition(*free_head));
}
