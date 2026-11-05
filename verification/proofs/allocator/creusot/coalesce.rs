//! Actual coalescing and counter fragments; physical provider/bins remain outside.
use super::*;

#[logic(open(self))]
fn availability_bin(available: u8) -> usize {
    if available == 0u8 { 8usize } else if available >= 128u8 { 7usize }
    else if available >= 64u8 { 6usize } else if available >= 32u8 { 5usize }
    else if available >= 16u8 { 4usize } else if available >= 8u8 { 3usize }
    else if available >= 4u8 { 2usize } else if available >= 2u8 { 1usize } else { 0usize }
}

#[check(terminates)]
#[bitwise_proof]
#[erasure(super::super::proof_release_live_count)]
#[requires(*(**own).ward() == page as *const PageHeader && 0u16 < (**own).val().live_spans)]
#[ensures((^*own).ward() == (**own).ward())]
#[ensures(result == availability_bin((**own).val().available))]
#[ensures((^*own).val().live_spans@ + 1 == (**own).val().live_spans@)]
#[ensures((^*own).val().free@ == (**own).val().free@)]
#[ensures((^*own).val().available == (**own).val().available && (^*own).val().nonempty_words == (**own).val().nonempty_words)]
#[ensures((^*own).val().previous == (**own).val().previous && (^*own).val().next == (**own).val().next)]
#[ensures((^*own).val().band == (**own).val().band)]
#[ensures(clear::summaries((**own).val()) ==> clear::summaries((^*own).val()))]
pub(super) unsafe fn release_live_count_proof(page: *mut PageHeader,
    mut own: Ghost<&mut Perm<*const PageHeader>>) -> usize {
    unsafe {
        let previous_bin = largest_order_proof((*Perm::as_mut(page, ghost!(&mut **own))).available);
        (*Perm::as_mut(page, ghost!(&mut **own))).live_spans -= 1;
        previous_bin
    }
}

#[logic(open(self))]
fn empty(words: creusot_std::logic::Seq<u64>) -> bool {
    pearlite! { words.len() == 8 && forall<i> 0 <= i && i < 8 ==> words[i] == 0u64 }
}
#[logic(open(self))]
fn singleton(words: creusot_std::logic::Seq<u64>, offset: usize, order: usize) -> bool {
    pearlite! { words.len() == 8 && forall<i> 0 <= i && i < 8 ==> words[i] ==
        if i == (packed_bit(offset, order) >> 6usize)@ { 1u64 << (packed_bit(offset, order) & 63usize) } else { 0u64 } }
}

// Fixed snapshots describe one actual transition. The ghost induction never
// mutates a header or replays the allocator for a different query.
#[check(ghost)]
#[requires(order < 7usize && offset < PAGE && offset@ % width(order)@ == 0)]
#[requires(clear_effect(*before, *after, offset ^ width(order), order))]
#[requires(bit_is_set(*before, offset ^ width(order), order))]
#[requires(forall<cell: usize> cell < 256usize ==>
    free_prefix(*before, cell, 8) + pending(offset, order, cell) <= 1)]
#[ensures(forall<cell: usize> cell < 256usize ==>
    free_prefix(*after, cell, 8)
        + pending(if offset < offset ^ width(order) { offset } else { offset ^ width(order) }, order + 1usize, cell)
        == free_prefix(*before, cell, 8) + pending(offset, order, cell))]
#[ensures(forall<cell: usize> cell < 256usize ==>
    free_prefix(*after, cell, 8)
        + pending(if offset < offset ^ width(order) { offset } else { offset ^ width(order) }, order + 1usize, cell) <= 1)]
pub(super) fn merge_coverage_all(before: Snapshot<creusot_std::logic::Seq<u64>>,
    after: Snapshot<creusot_std::logic::Seq<u64>>, offset: usize, order: usize) {
    ghost! {
        let mut cell = 0usize;
        #[invariant(cell <= 256usize)]
        #[invariant(forall<query: usize> query < cell ==>
            free_prefix(*after, query, 8)
                + pending(if offset < offset ^ width(order) { offset } else { offset ^ width(order) }, order + 1usize, query)
                == free_prefix(*before, query, 8) + pending(offset, order, query))]
        #[invariant(forall<query: usize> query < cell ==>
            free_prefix(*after, query, 8)
                + pending(if offset < offset ^ width(order) { offset } else { offset ^ width(order) }, order + 1usize, query) <= 1)]
        #[variant(256 - cell@)]
        while cell < 256 {
            merge_coverage(before, after, offset, order, cell);
            cell += 1;
        }
    };
}

#[check(ghost)]
#[requires(order < 8usize && offset < PAGE && offset@ % width(order)@ == 0)]
#[requires(set_effect(*before, *after, offset, order))]
#[requires(forall<cell: usize> cell < 256usize ==>
    free_prefix(*before, cell, 8) + pending(offset, order, cell) <= 1)]
#[ensures(forall<cell: usize> cell < 256usize ==>
    free_prefix(*after, cell, 8) == free_prefix(*before, cell, 8) + pending(offset, order, cell))]
#[ensures(forall<cell: usize> cell < 256usize ==> free_prefix(*after, cell, 8) <= 1)]
pub(super) fn insertion_coverage_all(before: Snapshot<creusot_std::logic::Seq<u64>>,
    after: Snapshot<creusot_std::logic::Seq<u64>>, offset: usize, order: usize) {
    ghost! {
        let mut cell = 0usize;
        #[invariant(cell <= 256usize)]
        #[invariant(forall<query: usize> query < cell ==>
            free_prefix(*after, query, 8) == free_prefix(*before, query, 8) + pending(offset, order, query))]
        #[invariant(forall<query: usize> query < cell ==> free_prefix(*after, query, 8) <= 1)]
        #[variant(256 - cell@)]
        while cell < 256 {
            insertion_coverage(before, after, offset, order, cell);
            cell += 1;
        }
    };
}

#[check(terminates)]
#[bitwise_proof]
#[erasure(super::super::proof_release_metadata)]
#[requires(order < 8usize && offset < PAGE && offset@ % width(order)@ == 0)]
#[requires(*(**own).ward() == page as *const PageHeader && clear::summaries((**own).val()))]
#[requires(forall<cell: usize> cell < 256usize ==>
    free_prefix((**own).val().free@, cell, 8) + pending(offset, order, cell) <= 1)]
#[ensures((^*own).ward() == (**own).ward())]
#[ensures(result.1 < 8usize && order <= result.1 && result.0 < PAGE)]
#[ensures(result.0@ % width(result.1)@ == 0)]
#[ensures(result.0 <= offset && offset@ + width(order)@ <= result.0@ + width(result.1)@)]
#[ensures(result.1 == order ==> set_effect((**own).val().free@, (^*own).val().free@, result.0, result.1))]
#[ensures(clear::summaries((^*own).val()))]
#[ensures(forall<cell: usize> cell < 256usize ==>
    free_prefix((^*own).val().free@, cell, 8)
        == free_prefix((**own).val().free@, cell, 8) + pending(offset, order, cell))]
#[ensures(forall<cell: usize> cell < 256usize ==> free_prefix((^*own).val().free@, cell, 8) <= 1)]
#[ensures((^*own).val().previous == (**own).val().previous && (^*own).val().next == (**own).val().next)]
#[ensures((^*own).val().live_spans == (**own).val().live_spans && (^*own).val().band == (**own).val().band)]
#[ensures(order < 7usize && singleton((**own).val().free@, offset ^ width(order), order)
    ==> result.1 == order + 1usize
        && result.0 == if offset < offset ^ width(order) { offset } else { offset ^ width(order) })]
#[ensures(order < 7usize && singleton((**own).val().free@, offset ^ width(order), order)
    ==> singleton((^*own).val().free@, result.0, result.1))]
pub(super) unsafe fn release_metadata_proof(page: *mut PageHeader, mut offset: usize, mut order: usize,
    mut own: Ghost<&mut Perm<*const PageHeader>>) -> (usize, usize) {
    let initial = snapshot!((**own).val());
    let initial_offset = snapshot!(offset);
    let initial_order = snapshot!(order);
    let original_loan = snapshot!(*own);
    let single_buddy = snapshot!(order < 7usize && singleton((**own).val().free@, offset ^ width(order), order));
    unsafe {
        #[invariant(^*original_loan == ^*own)]
        #[invariant(*(**own).ward() == page as *const PageHeader)]
        #[invariant(order < 8usize && *initial_order <= order)]
        #[invariant(offset < PAGE && offset@ % width(order)@ == 0)]
        #[invariant(offset <= *initial_offset && (*initial_offset)@ + width(*initial_order)@ <= offset@ + width(order)@)]
        #[invariant(order == *initial_order ==> (**own).val().free@ == initial.free@)]
        #[invariant(order == *initial_order ==> offset == *initial_offset)]
        #[invariant(*single_buddy ==> order <= *initial_order + 1usize)]
        #[invariant(*single_buddy && order > *initial_order ==> empty((**own).val().free@))]
        #[invariant(*single_buddy && order > *initial_order ==>
            offset == if *initial_offset < *initial_offset ^ width(*initial_order) { *initial_offset }
                else { *initial_offset ^ width(*initial_order) })]
        #[invariant(clear::summaries((**own).val()))]
        #[invariant(forall<cell: usize> cell < 256usize ==>
            free_prefix((**own).val().free@, cell, 8) + pending(offset, order, cell)
                == free_prefix(initial.free@, cell, 8) + pending(*initial_offset, *initial_order, cell))]
        #[invariant(forall<cell: usize> cell < 256usize ==>
            free_prefix((**own).val().free@, cell, 8) + pending(offset, order, cell) <= 1)]
        #[invariant((**own).val().previous == initial.previous && (**own).val().next == initial.next)]
        #[invariant((**own).val().live_spans == initial.live_spans && (**own).val().band == initial.band)]
        #[variant(7 - order@)]
        while order + 1 < ORDERS {
            ghost! { merge_geometry(offset, order); };
            let buddy_offset = offset ^ block_bytes_proof(order);
            let bit = tree_index_proof(buddy_offset, order);
            if (*Perm::as_mut(page, ghost!(&mut **own))).free[bit / 64] & (1 << (bit % 64)) == 0 {
                break;
            }
            let before = snapshot!((**own).val().free@);
            let old_offset = ghost!(offset);
            let old_order = ghost!(order);
            clear::clear_free_import(page, buddy_offset, order, ghost!(&mut **own));
            offset = numeric::minimum(offset, buddy_offset);
            order += 1;
            ghost! {
                merge_coverage_all(before, snapshot!((**own).val().free@), *old_offset, *old_order);
            };
        }
        let header_before = snapshot!((**own).val());
        let before = snapshot!((**own).val().free@);
        set_free_proof(page, offset, order, ghost!(&mut **own));
        ghost! {
            insertion_coverage_all(before, snapshot!((**own).val().free@), offset, order);
            steps::set_summaries(header_before, snapshot!((**own).val()), offset, order);
        };
        (offset, order)
    }
}

// This new checked client composes two actual SDK fragments on one resource.
// It deliberately does not replace the enclosing release_span method or assume
// page-base recovery, global list membership, payload ownership or provider return.
#[check(terminates)]
#[bitwise_proof]
#[requires(order < 8usize && offset < PAGE && offset@ % width(order)@ == 0)]
#[requires(*(**own).ward() == page as *const PageHeader && clear::summaries((**own).val()))]
#[requires(1u16 < (**own).val().live_spans)]
#[requires(forall<cell: usize> cell < 256usize ==>
    free_prefix((**own).val().free@, cell, 8) + pending(offset, order, cell) <= 1)]
#[ensures((^*own).ward() == (**own).ward())]
#[ensures(result == availability_bin((**own).val().available))]
#[ensures((^*own).val().live_spans@ + 1 == (**own).val().live_spans@ && 0u16 < (^*own).val().live_spans)]
#[ensures(clear::summaries((^*own).val()))]
#[ensures((^*own).val().previous == (**own).val().previous && (^*own).val().next == (**own).val().next)]
#[ensures((^*own).val().band == (**own).val().band)]
#[ensures(forall<cell: usize> cell < 256usize ==>
    free_prefix((^*own).val().free@, cell, 8)
        == free_prefix((**own).val().free@, cell, 8) + pending(offset, order, cell))]
#[ensures(forall<cell: usize> cell < 256usize ==> free_prefix((^*own).val().free@, cell, 8) <= 1)]
#[ensures(order < 7usize && singleton((**own).val().free@, offset ^ width(order), order)
    ==> singleton((^*own).val().free@,
        if offset < offset ^ width(order) { offset } else { offset ^ width(order) }, order + 1usize))]
pub(super) unsafe fn release_nonfinal_client(page: *mut PageHeader, offset: usize, order: usize,
    mut own: Ghost<&mut Perm<*const PageHeader>>) -> usize {
    let previous = unsafe { release_live_count_proof(page, ghost!(&mut **own)) };
    let _ = unsafe { release_metadata_proof(page, offset, order, ghost!(&mut **own)) };
    previous
}

#[bitwise_proof]
fn coalesce_resource_client() {
    let (page, mut own) = Perm::new(PageHeader {
        previous: core::ptr::null_mut(), next: core::ptr::null_mut(), free: [0; TREE_WORDS],
        live_spans: 2, available: 0, nonempty_words: 0, band: 1,
    });
    let result = unsafe { release_metadata_proof(page, 32768, 7, ghost!(&mut *own)) };
    assert!(result == (32768, 7));
    proof_assert!(forall<cell: usize> cell < 256usize ==>
        free_prefix((*own).val().free@, cell, 8) == pending(32768usize, 7usize, cell));
    let header = unsafe { Perm::to_box(page, own) };
    assert!(header.free[7] == 1u64 << 61 && header.available == 128 && header.nonempty_words == 128);
    assert!(header.live_spans == 2 && header.band == 1);
}

#[bitwise_proof]
fn coalesce_merge_resource_client() {
    let (page, mut own) = Perm::new(PageHeader {
        previous: core::ptr::null_mut(), next: core::ptr::null_mut(),
        free: [8, 0, 0, 0, 0, 0, 0, 0], live_spans: 2, available: 1, nonempty_words: 1, band: 1,
    });
    let before = snapshot!((*own).val().free@);
    let result = unsafe { release_metadata_proof(page, 512, 0, ghost!(&mut *own)) };
    assert!(result == (512, 1));
    proof_assert!(forall<cell: usize> cell < 256usize ==>
        free_prefix((*own).val().free@, cell, 8) == free_prefix(*before, cell, 8) + pending(512usize, 0usize, cell));
    let header = unsafe { Perm::to_box(page, own) };
    assert!(header.free[0] == 0 && header.free[4] == 2);
    assert!(header.available == 2 && header.nonempty_words == 16);
    assert!(header.previous.is_null() && header.next.is_null());
    assert!(header.live_spans == 2 && header.band == 1);
}

#[bitwise_proof]
fn release_nonfinal_owning_client() {
    let (page, mut own) = Perm::new(PageHeader {
        previous: core::ptr::null_mut(), next: core::ptr::null_mut(),
        free: [8, 0, 0, 0, 0, 0, 0, 0], live_spans: 2, available: 1, nonempty_words: 1, band: 1,
    });
    let before = snapshot!((*own).val().free@);
    let previous = unsafe { release_nonfinal_client(page, 512, 0, ghost!(&mut *own)) };
    assert!(previous == 0);
    proof_assert!(forall<cell: usize> cell < 256usize ==>
        free_prefix((*own).val().free@, cell, 8) == free_prefix(*before, cell, 8) + pending(512usize, 0usize, cell));
    let header = unsafe { Perm::to_box(page, own) };
    assert!(header.live_spans == 1 && header.band == 1);
    assert!(header.available == 2 && header.nonempty_words == 16);
}

#[bitwise_proof]
fn release_last_count_owning_client() {
    let (page, mut own) = Perm::new(PageHeader {
        previous: core::ptr::null_mut(), next: core::ptr::null_mut(), free: [0; TREE_WORDS],
        live_spans: 1, available: 0, nonempty_words: 0, band: 1,
    });
    let previous = unsafe { release_live_count_proof(page, ghost!(&mut *own)) };
    assert!(previous == 8);
    let header = unsafe { Perm::to_box(page, own) };
    assert!(header.live_spans == 0 && header.free[7] == 0 && header.band == 1);
}
