//! One real byte owner, checked saved authority and a query-only Copy adapter.
use super::*;
use super::super::queries::vec_bounds_query::{admitted, query_bound};
use super::super::super::borrowed_backing::BorrowedBacking;
use crate::page_pool::VecBounds;

#[ensures(match result { Ok(()) => true, _ => false })]
fn owned_queries() -> Result<(), PoolError> {
    let mut image = creusot_std::vec![0xa5u8; PAGE_BYTES * 4];
    let original = snapshot!(image@);
    {
        let pages = image.len() / PAGE_BYTES;
        let (base, mut whole) = Perm::from_mut(&mut image[..]);
        ghost! {
            let _live = whole.inner.live();
            proof_assert!((base as *const u8).addr_logic()@ + original.len() <= usize::MAX@);
        };
        let live = ghost! { Perm::live_mut(&whole.inner) };
        let payload_start = unsafe { (base as *mut u8).add_live(PAGE_BYTES, live) };
        let root_cut = snapshot!(ROOT_BYTES@);
        let metadata_cut = snapshot!((PAGE_BYTES - ROOT_BYTES)@);
        let (root_permission, mut rest_permission) = ghost! {
            whole.inner.split_at_mut(root_cut.into_ghost().into_inner())
        }.split();
        let (mut metadata_permission, mut payload_permission) = ghost! {
            rest_permission.inner.split_at_mut(metadata_cut.into_ghost().into_inner())
        }.split();
        ghost_let!(mut payload_token = &mut *payload_permission.inner);
        let payload_pointer = core::ptr::slice_from_raw_parts_mut(payload_start, PAGE_BYTES * 3);
        let payload = unsafe { Perm::as_mut(payload_pointer, ghost!(&mut **payload_token)) };
        let backing = BorrowedBacking { base: base as *mut u8, pages, payload };
        ghost_let!(mut metadata_token = &mut *metadata_permission.inner);
        let mut state = borrow_control(ghost!(&mut **metadata_token), pages);
        let _ = snapshot!((base as *const u8).offset_logic_assoc(ROOT_BYTES@, -ROOT_BYTES@));
        let _ = snapshot!((base as *const u8).offset_logic_zero());
        ghost! { super::super::provider::vec_bounds_binding::expose(&backing, state.borrow()); };
        proof_assert!(physical_bound(backing, *state) && physical_ready(*state));
        let config = Config { reserved_pages: 1, max_pages: MAX_PAGES, alignment_origin: 0, protected: None };
        let mut pool = unsafe { Pool::initialize_proof(backing, config, state.borrow_mut())? };
        ghost! { super::super::lifecycle::initialized_is_saved_valid(
            snapshot!(physical_words(*state)), config, pages); };
        proof_assert!(super::saved_valid(physical_words(*state), config, pages));
        let before_store = snapshot!(physical_words(*state));
        let store = Run { start: 1, count: 1 };
        pool.mark_proof(Owner::Store, store, ghost! { state.control_mut() });
        ghost! { super::marked_valid(before_store, snapshot!(physical_words(*state)), config, pages, 2, store); };
        proof_assert!(super::saved_valid(physical_words(*state), config, pages));
        let before_runtime = snapshot!(physical_words(*state));
        let runtime = Run { start: 2, count: 1 };
        pool.mark_proof(Owner::Runtime, runtime, ghost! { state.control_mut() });
        ghost! { super::marked_valid(before_runtime, snapshot!(physical_words(*state)), config, pages, 1, runtime); };
        proof_assert!(super::saved_valid(physical_words(*state), config, pages));
        assert!(match pool.validate_proof(state.borrow()) { Ok(()) => true, _ => false });
        let before_install = snapshot!(physical_words(*state));
        pool.install_store_proof(ghost! { state.control_mut() })?;
        ghost! { super::super::queries::vec_bounds_query::installation_owner_frame(
            before_install, snapshot!(physical_words(*state))); };
        proof_assert!(owner_bits(physical_words(*state), 1usize) == 2u64);
        proof_assert!(owner_bits(physical_words(*state), 2usize) == 1u64);
        proof_assert!(owner_bits(physical_words(*state), 3usize) == 0u64);
        let view = VecBounds { pointer: base as *mut u8, pages };
        let metadata = ghost! { state.control() };
        proof_assert!(query_bound(view, **metadata));
        proof_assert!(admitted(view, **metadata));
        assert!(view.contains_query(0..ROOT_BYTES, metadata));
        proof_assert!(owner_bits(control_words(**metadata), 1usize) == 2u64);
        ghost! { super::super::queries::vec_bounds_query::single_store_page(view,
            snapshot!(control_words(**metadata)), PAGE_BYTES..PAGE_BYTES * 2, 1usize); };
        assert!(view.contains_query(PAGE_BYTES..PAGE_BYTES * 2, metadata));
        proof_assert!(owner_bits(control_words(**metadata), 2usize) == 1u64);
        ghost! { super::super::queries::vec_bounds_query::rejecting_page(view,
            snapshot!(control_words(**metadata)), PAGE_BYTES * 2..PAGE_BYTES * 3, 2usize); };
        assert!(!view.contains_query(PAGE_BYTES * 2..PAGE_BYTES * 3, metadata));
        assert!(!view.contains_query(PAGE_BYTES * 3..PAGE_BYTES * 4, metadata));
        assert!(!view.contains_query(ROOT_BYTES..PAGE_BYTES, metadata));
        assert!(!view.contains_query(PAGE_BYTES * 2 - 1..PAGE_BYTES * 2 + 1, metadata));
        // Empty boundary requests deliberately do not inspect a page owner.
        assert!(view.contains_query(PAGE_BYTES * 2..PAGE_BYTES * 2, metadata));
        assert!(view.contains_query(PAGE_BYTES * 4..PAGE_BYTES * 4, metadata));
        assert!(!view.contains_query(PAGE_BYTES * 2 + 1..PAGE_BYTES * 2 + 1, metadata));
        drop(metadata);
        let backing = pool.into_backing_proof();
        drop(backing);
        drop(payload_token);
        drop(payload_permission);
        drop(state);
        drop(metadata_token);
        drop(metadata_permission);
        proof_assert!(root_permission.inner.val_unsized()@[0] == 0xa5u8);
        drop(root_permission);
        drop(rest_permission);
    }
    assert!(image[0] == 0xa5u8);
    Ok(())
}
