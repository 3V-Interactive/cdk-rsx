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
    let zero = snapshot!(0usize@);
    let seven = snapshot!(7usize@);
    let page_size = snapshot!(PAGE_BYTES@);
    let root_size = snapshot!(ROOT_BYTES@);
    let page_seven = snapshot!(PAGE_BYTES@ + 7);
    let two_page_seven = snapshot!(PAGE_BYTES@ * 2 + 7);
    let offset = PAGE_BYTES + 7usize;
    let length = 1usize;
    let end = offset.checked_add(length).ok_or(PayloadError::Rejected)?;
    let accepted = {
        let pages = image.len() / PAGE_BYTES;
        let (base, whole) = Perm::from_ref(&image[..]);
        let live = ghost! { whole.into_inner().live() };
        // Only an address observation for the wrong-origin control. It never
        // supplies permission or a payload reference.
        let payload_start = unsafe { (base as *const u8).add_live(PAGE_BYTES, live) };
        let root_cut = snapshot!(ROOT_BYTES@);
        let metadata_cut = snapshot!((PAGE_BYTES - ROOT_BYTES)@);
        let (root_permission, rest_permission) = ghost! {
            whole.into_inner().split_at(root_cut.into_ghost().into_inner())
        }.split();
        let (metadata, payload_permission) = ghost! {
            rest_permission.into_inner().split_at(metadata_cut.into_ghost().into_inner())
        }.split();
        let _ = snapshot!((base as *const u8).offset_logic_assoc(ROOT_BYTES@, -ROOT_BYTES@));
        let _ = snapshot!((base as *const u8).offset_logic_zero());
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
        let accepted = view.contains_query(offset..end, metadata);
        assert!(accepted);
        // End every metadata loan before obtaining a mutable payload slice.
        drop(metadata);
        drop(payload_permission);
        drop(root_permission);
        drop(rest_permission);
        // The full shared permission loan ends before mutation. The same
        // Vec owner, without relocation/growth, supplies later safe byte loans.
        drop(whole);
        accepted
    };
    proof_assert!(image@ == *original);
    let (head_before, payload_before, head_after, payload_after) = {
        let (head, payload) = image.split_at_mut(PAGE_BYTES);
        let original_head = snapshot!(head@);
        let original_payload = snapshot!(payload@);
        proof_assert!(head@ == original.subsequence(0, PAGE_BYTES@));
        proof_assert!(payload@ == original.subsequence(PAGE_BYTES@, original.len()));
        let root = &mut head[..ROOT_BYTES];
        let original_root = snapshot!(root@);
        let (selected_page, neighbors) = payload.split_at_mut(PAGE_BYTES);
        let original_selected = snapshot!(selected_page@);
        let original_neighbors = snapshot!(neighbors@);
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
        proof_assert!(forall<i> 0 <= i && i < root@.len() && i != 0
            ==> root@[i] == original_root[i]);
        proof_assert!(forall<i> 0 <= i && i < selected_page@.len() && i != 7
            ==> selected_page@[i] == original_selected[i]);
        proof_assert!(forall<i> 0 <= i && i < neighbors@.len() && i != 7
            ==> neighbors@[i] == original_neighbors[i]);
        let root_after = snapshot!(root@);
        let selected_after = snapshot!(selected_page@);
        let neighbors_after = snapshot!(neighbors@);
        drop(root);
        proof_assert!(forall<i> ROOT_BYTES@ <= i && i < head@.len()
            ==> head@[i] == original_head[i]);
        let head_after = snapshot!(head@);
        ghost! { join_frame(original_head, head_after, original_root, root_after,
            snapshot!(original_head.subsequence(ROOT_BYTES@, original_head.len())),
            snapshot!(head_after.subsequence(ROOT_BYTES@, head_after.len())), root_size.into_ghost().into_inner(),
            zero.into_ghost().into_inner(), zero.into_ghost().into_inner(), zero.into_ghost().into_inner()); };
        drop(selected_page);
        drop(neighbors);
        let payload_after = snapshot!(payload@);
        ghost! { join_frame(original_payload, payload_after, original_selected, selected_after,
            original_neighbors, neighbors_after, page_size.into_ghost().into_inner(),
            seven.into_ghost().into_inner(), page_seven.into_ghost().into_inner(), seven.into_ghost().into_inner()); };
        (original_head, original_payload, head_after, payload_after)
    };
    ghost! { join_frame(original, snapshot!(image@), head_before, head_after, payload_before,
        payload_after, page_size.into_ghost().into_inner(), zero.into_ghost().into_inner(),
        page_seven.into_ghost().into_inner(), two_page_seven.into_ghost().into_inner()); };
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

// Pure transport of the actual before/after split postconditions. This checks
// arithmetic and sequence indexing only, and supplies no physical authority.
#[logic(open(super))]
fn framed(before: Seq<u8>, after: Seq<u8>, a: Int, b: Int, c: Int) -> bool {
    pearlite! { before.len() == after.len() && forall<i> 0 <= i && i < after.len()
        && i != a && i != b && i != c ==> after[i] == before[i] }
}

#[check(ghost)]
#[requires(0 <= cut && cut <= before.len() && before.len() == after.len())]
#[requires(before.subsequence(0, cut) == *left_before)]
#[requires(before.subsequence(cut, before.len()) == *right_before)]
#[requires(after.subsequence(0, cut) == *left_after)]
#[requires(after.subsequence(cut, after.len()) == *right_after)]
#[requires(framed(*left_before, *left_after, a, b, c))]
#[requires(framed(*right_before, *right_after, a - cut, b - cut, c - cut))]
#[ensures(framed(*before, *after, a, b, c))]
fn join_frame(before: Snapshot<Seq<u8>>, after: Snapshot<Seq<u8>>,
    left_before: Snapshot<Seq<u8>>, left_after: Snapshot<Seq<u8>>,
    right_before: Snapshot<Seq<u8>>, right_after: Snapshot<Seq<u8>>,
    cut: Int, a: Int, b: Int, c: Int) {
    proof_assert!(forall<j> 0 <= j && j < right_after.len() ==> after[cut + j] == right_after[j]);
    proof_assert!(forall<j> 0 <= j && j < right_before.len() ==> before[cut + j] == right_before[j]);
    proof_assert!(forall<i> 0 <= i && i < cut && i != a && i != b && i != c
        ==> after[i] == before[i]);
    proof_assert!(forall<i> cut <= i && i < after.len() && i != a && i != b && i != c
        ==> after[i] == before[i]);
}
