//! Actual complete coalescing/free-insertion fragment; counter/provider/bins excluded.
use super::*;

#[logic(open(self))]
fn empty(words: creusot_std::logic::Seq<u64>) -> bool {
    pearlite! { words.len() == 8 && forall<i> 0 <= i && i < 8 ==> words[i] == 0u64 }
}
#[logic(open(self))]
fn singleton(words: creusot_std::logic::Seq<u64>, offset: usize, order: usize) -> bool {
    pearlite! { words.len() == 8 && forall<i> 0 <= i && i < 8 ==> words[i] ==
        if i == (packed_bit(offset, order) >> 6usize)@ { 1u64 << (packed_bit(offset, order) & 63usize) } else { 0u64 } }
}

#[check(terminates)]
#[bitwise_proof]
#[erasure(super::super::proof_release_metadata)]
#[requires(order < 8usize && offset < PAGE && offset@ % width(order)@ == 0)]
#[requires(*(**own).ward() == page as *const PageHeader && clear::summaries((**own).val()))]
#[requires(*cell < 256usize)]
#[requires(free_prefix((**own).val().free@, *cell, 8) + pending(offset, order, *cell) <= 1)]
#[ensures((^*own).ward() == (**own).ward())]
#[ensures(result.1 < 8usize && order <= result.1 && result.0 < PAGE)]
#[ensures(result.0@ % width(result.1)@ == 0)]
#[ensures(result.0 <= offset && offset@ + width(order)@ <= result.0@ + width(result.1)@)]
#[ensures(result.1 == order ==> set_effect((**own).val().free@, (^*own).val().free@, result.0, result.1))]
#[ensures(clear::summaries((^*own).val()))]
#[ensures(free_prefix((^*own).val().free@, *cell, 8)
    == free_prefix((**own).val().free@, *cell, 8) + pending(offset, order, *cell))]
#[ensures(free_prefix((^*own).val().free@, *cell, 8) <= 1)]
#[ensures((^*own).val().previous == (**own).val().previous && (^*own).val().next == (**own).val().next)]
#[ensures((^*own).val().live_spans == (**own).val().live_spans && (^*own).val().band == (**own).val().band)]
#[ensures(order < 7usize && singleton((**own).val().free@, offset ^ width(order), order)
    ==> result.1 == order + 1usize
        && result.0 == if offset < offset ^ width(order) { offset } else { offset ^ width(order) })]
#[ensures(order < 7usize && singleton((**own).val().free@, offset ^ width(order), order)
    ==> singleton((^*own).val().free@, result.0, result.1))]
pub(super) unsafe fn release_metadata_proof(page: *mut PageHeader, mut offset: usize, mut order: usize,
    mut own: Ghost<&mut Perm<*const PageHeader>>, cell: Ghost<usize>) -> (usize, usize) {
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
        #[invariant(free_prefix((**own).val().free@, *cell, 8) + pending(offset, order, *cell)
            == free_prefix(initial.free@, *cell, 8) + pending(*initial_offset, *initial_order, *cell))]
        #[invariant(free_prefix((**own).val().free@, *cell, 8) + pending(offset, order, *cell) <= 1)]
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
                merge_coverage(before, snapshot!((**own).val().free@), *old_offset, *old_order, *cell);
            };
        }
        let header_before = snapshot!((**own).val());
        let before = snapshot!((**own).val().free@);
        set_free_proof(page, offset, order, ghost!(&mut **own));
        ghost! {
            insertion_coverage(before, snapshot!((**own).val().free@), offset, order, *cell);
            steps::set_summaries(header_before, snapshot!((**own).val()), offset, order);
        };
        (offset, order)
    }
}

#[bitwise_proof]
fn coalesce_resource_client() {
    let (page, mut own) = Perm::new(PageHeader {
        previous: core::ptr::null_mut(), next: core::ptr::null_mut(), free: [0; TREE_WORDS],
        live_spans: 2, available: 0, nonempty_words: 0, band: 1,
    });
    // A valid ordinary resource, with all 256 query cells handled by the same
    // generic contract. This witness uses one query; the caller supplies its
    // partition projection at every cell before claiming a global theorem.
    let result = unsafe { release_metadata_proof(page, 32768, 7, ghost!(&mut *own), ghost!(128usize)) };
    assert!(result == (32768, 7));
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
    let result = unsafe { release_metadata_proof(page, 512, 0, ghost!(&mut *own), ghost!(2usize)) };
    assert!(result == (512, 1));
    let header = unsafe { Perm::to_box(page, own) };
    assert!(header.free[0] == 0 && header.free[4] == 2);
    assert!(header.available == 2 && header.nonempty_words == 16);
    assert!(header.previous.is_null() && header.next.is_null());
    assert!(header.live_spans == 2 && header.band == 1);
}
