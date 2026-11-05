//! Actual splitting/counter fragment after selection and removal of one free node.
use super::*;

// This arithmetic statement is checked here, not imported as an allocator law.
#[check(ghost)]
#[bitwise_proof]
#[requires(0usize < parent && parent < 8usize)]
#[requires(offset < PAGE && offset@ % width(parent)@ == 0)]
#[requires(cell < 256usize)]
#[ensures(offset@ % width(parent - 1usize)@ == 0)]
#[ensures(offset + width(parent - 1usize) < PAGE)]
#[ensures((offset + width(parent - 1usize))@ % width(parent - 1usize)@ == 0)]
#[ensures(pending(offset, parent, cell)
    == pending(offset, parent - 1usize, cell)
        + pending(offset + width(parent - 1usize), parent - 1usize, cell))]
pub(super) fn split_geometry(offset: usize, parent: usize, cell: usize) {
    match parent { 1 => {}, 2 => {}, 3 => {}, 4 => {}, 5 => {}, 6 => {}, _ => {} }
    proof_assert!(width(parent)@ == 2 * width(parent - 1usize)@);
    proof_assert!((offset + width(parent - 1usize))@ / 256
        == offset@ / 256 + width(parent - 1usize)@ / 256);
}

// Lift the existing separately-qualified pointwise insertion primitive through a
// checked ghost loop. The resulting universal statement concerns the SAME two
// header images; it is not a collection of distinct allocator executions.
#[check(ghost)]
#[requires(0usize < parent && parent < 8usize)]
#[requires(offset < PAGE && offset@ % width(parent)@ == 0)]
#[requires(set_effect(*before, *after, offset + width(parent - 1usize), parent - 1usize))]
#[requires(forall<cell: usize> cell < 256usize ==>
    free_prefix(*before, cell, 8) + pending(offset, parent, cell) <= 1)]
#[ensures(forall<cell: usize> cell < 256usize ==>
    free_prefix(*after, cell, 8) + pending(offset, parent - 1usize, cell)
        == free_prefix(*before, cell, 8) + pending(offset, parent, cell))]
#[ensures(forall<cell: usize> cell < 256usize ==>
    free_prefix(*after, cell, 8) + pending(offset, parent - 1usize, cell) <= 1)]
pub(super) fn split_coverage_all(before: Snapshot<creusot_std::logic::Seq<u64>>,
    after: Snapshot<creusot_std::logic::Seq<u64>>, offset: usize, parent: usize) {
    ghost! {
        let sibling = snapshot!(offset + width(parent - 1usize)).into_ghost().into_inner();
        let mut cell = 0usize;
        #[invariant(cell <= 256usize)]
        #[invariant(forall<query: usize> query < cell ==>
            free_prefix(*after, query, 8) + pending(offset, parent - 1usize, query)
                == free_prefix(*before, query, 8) + pending(offset, parent, query))]
        #[invariant(forall<query: usize> query < cell ==>
            free_prefix(*after, query, 8) + pending(offset, parent - 1usize, query) <= 1)]
        #[variant(256 - cell@)]
        while cell < 256 {
            split_geometry(offset, parent, cell);
            insertion_coverage(before, after, sibling, parent - 1usize, cell);
            cell += 1;
        }
    };
}

#[check(terminates)]
#[bitwise_proof]
#[erasure(super::super::proof_split_metadata)]
#[requires(order <= found && found < 8usize)]
#[requires(offset < PAGE && offset@ % width(found)@ == 0)]
#[requires(*(**own).ward() == page as *const PageHeader && clear::summaries((**own).val()))]
#[requires((**own).val().live_spans < u16::MAX)]
#[requires(forall<cell: usize> cell < 256usize ==>
    free_prefix((**own).val().free@, cell, 8) + pending(offset, found, cell) <= 1)]
#[ensures((^*own).ward() == (**own).ward())]
#[ensures(clear::summaries((^*own).val()))]
#[ensures((^*own).val().live_spans@ == (**own).val().live_spans@ + 1)]
#[ensures((^*own).val().previous == (**own).val().previous && (^*own).val().next == (**own).val().next)]
#[ensures((^*own).val().band == (**own).val().band)]
#[ensures(forall<cell: usize> cell < 256usize ==>
    free_prefix((^*own).val().free@, cell, 8) + pending(offset, order, cell)
        == free_prefix((**own).val().free@, cell, 8) + pending(offset, found, cell))]
#[ensures(forall<cell: usize> cell < 256usize ==>
    free_prefix((^*own).val().free@, cell, 8) + pending(offset, order, cell) <= 1)]
unsafe fn split_metadata_proof(page: *mut PageHeader, offset: usize, mut found: usize, order: usize,
    mut own: Ghost<&mut Perm<*const PageHeader>>) {
    let initial = snapshot!((**own).val());
    let initial_found = snapshot!(found);
    let original_loan = snapshot!(*own);
    unsafe {
        #[invariant(^*original_loan == ^*own)]
        #[invariant(*(**own).ward() == page as *const PageHeader)]
        #[invariant(order <= found && found <= *initial_found && found < 8usize)]
        #[invariant(offset < PAGE && offset@ % width(found)@ == 0)]
        #[invariant(clear::summaries((**own).val()))]
        #[invariant((**own).val().previous == initial.previous && (**own).val().next == initial.next)]
        #[invariant((**own).val().live_spans == initial.live_spans && (**own).val().band == initial.band)]
        #[invariant(forall<cell: usize> cell < 256usize ==>
            free_prefix((**own).val().free@, cell, 8) + pending(offset, found, cell)
                == free_prefix(initial.free@, cell, 8) + pending(offset, *initial_found, cell))]
        #[invariant(forall<cell: usize> cell < 256usize ==>
            free_prefix((**own).val().free@, cell, 8) + pending(offset, found, cell) <= 1)]
        #[variant(found@ - order@)]
        while found > order {
            let parent = ghost!(found);
            ghost! { split_geometry(offset, found, 0usize); };
            found -= 1;
            let before = snapshot!((**own).val());
            set_free_proof(page, offset + block_bytes_proof(found), found, ghost!(&mut **own));
            ghost! {
                let sibling = snapshot!(offset + width(found)).into_ghost().into_inner();
                steps::set_summaries(before, snapshot!((**own).val()), sibling, found);
                split_coverage_all(snapshot!(before.free@), snapshot!((**own).val().free@), offset, *parent);
            };
        }
        (*Perm::as_mut(page, ghost!(&mut **own))).live_spans += 1;
    }
}

// Concrete seven-level and no-split clients establish that the universal
// premises are satisfiable and consume genuine, nonduplicable header resources.
#[bitwise_proof]
fn split_seven_levels_resource_client() {
    let (page, mut own) = Perm::new(PageHeader {
        previous: core::ptr::null_mut(), next: core::ptr::null_mut(), free: [0; TREE_WORDS],
        live_spans: 2, available: 0, nonempty_words: 0, band: 1,
    });
    unsafe { split_metadata_proof(page, 32768, 7, 0, ghost!(&mut *own)); }
    proof_assert!(forall<cell: usize> cell < 256usize ==>
        free_prefix((*own).val().free@, cell, 8) + pending(32768usize, 0usize, cell)
            == pending(32768usize, 7usize, cell));
    let header = unsafe { Perm::to_box(page, own) };
    assert!(header.live_spans == 3 && header.band == 1);
    assert!(header.previous.is_null() && header.next.is_null());
}

#[bitwise_proof]
fn split_no_levels_resource_client() {
    let (page, mut own) = Perm::new(PageHeader {
        previous: core::ptr::null_mut(), next: core::ptr::null_mut(), free: [0; TREE_WORDS],
        live_spans: 0, available: 0, nonempty_words: 0, band: 0,
    });
    unsafe { split_metadata_proof(page, 512, 0, 0, ghost!(&mut *own)); }
    let header = unsafe { Perm::to_box(page, own) };
    assert!(header.live_spans == 1 && header.band == 0);
}
