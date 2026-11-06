//! A physical composition over the actual query adapter, with one real Vec.
//! This does not claim the complete VecMemory direct callback implementation.
//! No descriptor creates permission: all references descend from the split owner.
use super::*;
use super::super::queries::vec_bounds_query::{admitted, query_bound};
use crate::page_pool::VecBounds;

enum PayloadError { Rejected }

#[ensures(match result { Ok(()) => true, _ => false })]
fn owned_payload(value: u8, fail: bool) -> Result<(), PayloadError> {
    let mut image = supplied_image();
    let original = snapshot!(image@);
    {
        let pages = image.len() / PAGE_BYTES;
        let (base, mut whole) = Perm::from_mut(&mut image[..]);
        ghost! { let _live = whole.inner.live(); };
        let live = ghost! { Perm::live_mut(&whole.inner) };
        let payload_start = unsafe { (base as *mut u8).add_live(PAGE_BYTES, live) };
        let root_cut = snapshot!(ROOT_BYTES@);
        let metadata_cut = snapshot!((PAGE_BYTES - ROOT_BYTES)@);
        let (mut root_permission, mut rest_permission) = ghost! {
            whole.inner.split_at_mut(root_cut.into_ghost().into_inner())
        }.split();
        let (metadata_permission, mut payload_permission) = ghost! {
            rest_permission.inner.split_at_mut(metadata_cut.into_ghost().into_inner())
        }.split();
        let _ = snapshot!((base as *const u8).offset_logic_assoc(ROOT_BYTES@, -ROOT_BYTES@));
        let _ = snapshot!((base as *const u8).offset_logic_zero());
        let metadata = ghost! { &*metadata_permission.inner };
        let view = VecBounds { pointer: base as *mut u8, pages };
        proof_assert!(query_bound(view, **metadata));
        ghost! { source_words(metadata); };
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
        assert!(view.contains_query(PAGE_BYTES * 3..PAGE_BYTES * 4, metadata));
        assert!(!view.contains_query(PAGE_BYTES * 4..PAGE_BYTES * 5, metadata));
        assert!(!view.contains_query(ROOT_BYTES..PAGE_BYTES, metadata));
        assert!(!view.contains_query(PAGE_BYTES * 2 - 1..PAGE_BYTES * 2 + 1, metadata));
        // Empty boundary requests deliberately do not inspect a page owner.
        assert!(view.contains_query(PAGE_BYTES * 2..PAGE_BYTES * 2, metadata));
        assert!(view.contains_query(PAGE_BYTES * 5..PAGE_BYTES * 5, metadata));
        assert!(!view.contains_query(PAGE_BYTES * 2 + 1..PAGE_BYTES * 2 + 1, metadata));
        assert!(!view.contains_query(usize::MAX..0, metadata));
        assert!(usize::MAX.checked_add(1).is_none());
        // Keep the admitted query result as the actual control-flow decision.
        // Checked additions and query effects are not supplied as premises.
        let offset = PAGE_BYTES + 7usize;
        let length = 1usize;
        let end = offset.checked_add(length).ok_or(PayloadError::Rejected)?;
        let accepted = view.contains_query(offset..end, metadata);
        assert!(accepted);
        // End every metadata loan before obtaining a mutable payload slice.
        drop(metadata);
        drop(metadata_permission);
        // Only the existing exclusive payload permission can create this slice.
        // The Copy descriptor and the accepted query grant no permission.
        let payload_pointer = core::ptr::slice_from_raw_parts_mut(payload_start, PAGE_BYTES * 4);
        ghost_let!(mut payload_token = &mut *payload_permission.inner);
        let payload = unsafe { Perm::as_mut(payload_pointer, ghost!(&mut **payload_token)) };
        let original_payload = snapshot!(payload@);
        let (selected_page, neighbors) = payload.split_at_mut(PAGE_BYTES);
        let root_pointer = core::ptr::slice_from_raw_parts_mut(base as *mut u8, ROOT_BYTES);
        ghost_let!(mut root_token = &mut *root_permission.inner);
        let root = unsafe { Perm::as_mut(root_pointer, ghost!(&mut **root_token)) };
        root[0] = 0x5au8;
        neighbors[7] = 0x77u8;
        // These independent live Rust references remain usable across callback.
        let result = if accepted {
            write_window(selected_page, offset - PAGE_BYTES..end - PAGE_BYTES, |window| {
                window[0] = value;
                if fail { Err(PayloadError::Rejected) } else { Ok(23usize) }
            })
        } else { Err(PayloadError::Rejected) };
        assert!(match result { Ok(number) => !fail && number == 23,
            Err(PayloadError::Rejected) => fail, _ => false });
        assert!(selected_page[7] == value);
        assert!(root[0] == 0x5au8 && neighbors[7] == 0x77u8);
        proof_assert!(forall<i> 0 <= i && i < selected_page@.len() && i != 7
            ==> selected_page@[i] == original_payload[i]);
        proof_assert!(forall<i> 0 <= i && i < neighbors@.len() && i != 7
            ==> neighbors@[i] == original_payload[PAGE_BYTES@ + i]);
        drop(root);
        drop(selected_page);
        drop(neighbors);
        drop(payload_token);
        drop(payload_permission);
        drop(root_token);
        proof_assert!(root_permission.inner.val_unsized()@[0] == 0x5au8);
        drop(root_permission);
        drop(rest_permission);
    }
    assert!(image[0] == 0x5au8);
    assert!(image[PAGE_BYTES + 7] == value);
    assert!(image[PAGE_BYTES * 2 + 7] == 0x77u8);
    // Ultimate owner rejoin transports ordinary Err writes as well as Ok.
    let bytes = image;
    assert!(bytes[PAGE_BYTES + 7] == value);
    assert!(bytes[0] == 0x5au8 && bytes[PAGE_BYTES * 2 + 7] == 0x77u8);
    proof_assert!(forall<i> 0 <= i && i < bytes@.len() && i != 0
        && i != PAGE_BYTES@ + 7 && i != PAGE_BYTES@ * 2 + 7 ==> bytes@[i] == original[i]);
    Ok(())
}

// Proof-side slice projection after production query admission. This is a checked
// composition helper, not a replacement/stub for VecMemory::check_range.
#[requires(range.start <= range.end && range.end@ <= payload@.len())]
#[requires(forall<bytes: &mut [u8]> bytes@.len() == range.end@ - range.start@
    ==> f.precondition((bytes,)))]
#[ensures((^payload)@.len() == payload@.len())]
#[ensures(forall<i> 0 <= i && i < payload@.len()
    && (i < range.start@ || range.end@ <= i) ==> (^payload)@[i] == payload@[i])]
#[ensures(exists<bytes: &mut [u8]> bytes@ == payload@.subsequence(range.start@, range.end@)
    && (^bytes)@ == (^payload)@.subsequence(range.start@, range.end@)
    && f.postcondition_once((bytes,), result))]
fn write_window<T>(payload: &mut [u8], range: Range<usize>,
    f: impl FnOnce(&mut [u8]) -> Result<T, PayloadError>) -> Result<T, PayloadError> {
    f(&mut payload[range])
}

// A complete fixed saved image, supplied rather than attributed to a proved
// constructor/history. The native companion compares every byte with the full
// production initialize/claim path and validates/reopens it.
#[logic(open(super))]
fn source_byte(index: Int) -> u8 {
    pearlite! { if index == HEADER_OFFSET@ { 5u8 }
        else if HEADER_OFFSET@ + 8 <= index && index < HEADER_OFFSET@ + 16 {
            if index == HEADER_OFFSET@ + 8 { 250u8 } else { 255u8 }
        }
        else if index == HEADER_OFFSET@ + 16 { 1u8 }
        else if HEADER_OFFSET@ + 24 <= index && index < HEADER_OFFSET@ + 32 {
            if index == HEADER_OFFSET@ + 24 { 254u8 } else { 255u8 }
        }
        else if index == HEADER_OFFSET@ + 34 { 1u8 }
        else if index == HEADER_OFFSET@ + 33 { 128u8 }
        else if index == HEADER_OFFSET@ + 40 { 128u8 }
        else if index == HEADER_OFFSET@ + 41 { 197u8 }
        else if index == HEADER_OFFSET@ + 48 { 1u8 }
        else if index == OWNER_OFFSET@ { 155u8 }
        else if index == HEAD_OFFSET@ || index == END_OFFSET@ { 15u8 }
        else if FREE_OFFSET@ <= index && index < HEAD_SUMMARY_OFFSET@ { 255u8 }
        else if index == HEAD_SUMMARY_OFFSET@ || index == END_SUMMARY_OFFSET@ { 1u8 }
        else { 0u8 } }
}

#[ensures(result@.len() == PAGE_BYTES@ * 5)]
#[ensures(forall<i> 0 <= i && i < result@.len() ==> result@[i] == source_byte(i))]
fn supplied_image() -> Vec<u8> {
    let mut image = creusot_std::vec![0u8; PAGE_BYTES * 5];
    let mut i = 0usize;
    #[invariant(i@ <= image@.len())]
    #[invariant(image@.len() == PAGE_BYTES@ * 5)]
    #[invariant(forall<j> 0 <= j && j < i@ ==> image@[j] == source_byte(j))]
    while i < image.len() {
        image[i] = if i == HEADER_OFFSET { 5u8 }
        else if HEADER_OFFSET + 8 <= i && i < HEADER_OFFSET + 16 {
            if i == HEADER_OFFSET + 8 { 250u8 } else { 255u8 }
        }
        else if i == HEADER_OFFSET + 16 { 1u8 }
        else if HEADER_OFFSET + 24 <= i && i < HEADER_OFFSET + 32 {
            if i == HEADER_OFFSET + 24 { 254u8 } else { 255u8 }
        }
        else if i == HEADER_OFFSET + 34 { 1u8 }
        else if i == HEADER_OFFSET + 33 { 128u8 }
        else if i == HEADER_OFFSET + 40 { (METADATA_END % 256) as u8 }
        else if i == HEADER_OFFSET + 41 { (METADATA_END / 256) as u8 }
        else if i == HEADER_OFFSET + 48 { 1u8 }
        else if i == OWNER_OFFSET { 155u8 }
        else if i == HEAD_OFFSET || i == END_OFFSET { 15u8 }
        else if FREE_OFFSET <= i && i < HEAD_SUMMARY_OFFSET { 255u8 }
        else if i == HEAD_SUMMARY_OFFSET || i == END_SUMMARY_OFFSET { 1u8 }
        else { 0u8 };
        i += 1;
    }
    image
}

#[check(ghost)]
#[bitwise_proof]
#[requires((**metadata).val_unsized()@.len() == (PAGE_BYTES - ROOT_BYTES)@)]
#[requires(forall<i> 0 <= i && i < (**metadata).val_unsized()@.len()
    ==> (**metadata).val_unsized()@[i] == source_byte(i + ROOT_BYTES@))]
#[ensures((control_words(**metadata))[HEADER_OFFSET@ / 8] == 5u64)]
#[ensures(owner_bits(control_words(**metadata), 1usize) == 2u64)]
#[ensures(owner_bits(control_words(**metadata), 2usize) == 1u64)]
#[ensures(owner_bits(control_words(**metadata), 3usize) == 2u64)]
#[ensures(owner_bits(control_words(**metadata), 4usize) == 0u64)]
fn source_words(metadata: Ghost<&Perm<*const [u8]>>) {}
