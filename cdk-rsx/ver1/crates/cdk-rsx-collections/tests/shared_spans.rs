use cdk_rsx_collections::nyxus::{SharedBytes, SharedBytesBuilder, SharedSlice, SharedText};
use std::{cell::Cell, mem::MaybeUninit, panic::AssertUnwindSafe};

// Native Nyxus tracks current page runs process-wide. Another test could reuse
// an address between the final drop and contains(), invalidating a lifetime
// assertion even after correct reclamation. Keep this binary's allocations apart.
static ALLOCATOR_TEST: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn nested_spans_keep_exact_ranges_on_the_original_retained_owner() {
    let _allocator = ALLOCATOR_TEST.lock().unwrap();
    let owner = SharedSlice::copy_from_slice(b"header|alpha|beta|tail");
    let pointer = owner.as_ptr();
    let packet = SharedBytes::whole(owner.clone());
    let fields = packet.slice(7..17).unwrap();
    let alpha = fields.slice(0..5).unwrap();
    let beta = fields.slice(6..10).unwrap();
    let alias = beta.clone();
    assert_eq!(alpha.as_slice(), b"alpha");
    assert_eq!(beta.as_slice(), b"beta");
    assert_eq!(alpha.as_ptr(), pointer.wrapping_add(7));
    assert_eq!(beta.as_ptr(), pointer.wrapping_add(13));
    assert!(SharedBytes::shares_slice(&alpha, &owner));
    assert!(SharedBytes::shares_owner(&alpha, &beta));
    assert!(SharedBytes::ptr_eq(&beta, &alias));
    assert!(!SharedBytes::ptr_eq(&alpha, &beta));
    assert_eq!(SharedSlice::strong_count(&owner), 6);
    drop((owner, packet, fields, beta));
    assert_eq!(SharedBytes::strong_count(&alpha), 2);
    assert_eq!(alias.as_slice(), b"beta");
}

#[test]
fn invalid_ranges_do_not_clone_and_empty_ranges_stay_relative() {
    let _allocator = ALLOCATOR_TEST.lock().unwrap();
    let bytes = SharedBytes::copy_from_slice(b"prefix|body|suffix");
    let body = bytes.slice(7..11).unwrap();
    let count = SharedBytes::strong_count(&bytes);
    for range in [5..5, 0..5, 3..2, usize::MAX..usize::MAX] {
        assert!(body.slice(range).is_none());
        assert_eq!(SharedBytes::strong_count(&bytes), count);
    }
    let end = body.slice(4..4).unwrap();
    assert!(end.is_empty());
    assert_eq!(end.as_ptr(), body.as_ptr().wrapping_add(4));
    assert!(SharedBytes::shares_owner(&body, &end));
    assert!(end.slice(0..0).is_some());
    assert!(end.slice(0..1).is_none());
}

#[test]
fn the_final_small_span_keeps_then_releases_the_complete_large_allocation() {
    let _allocator = ALLOCATOR_TEST.lock().unwrap();
    const LENGTH: usize = 3 * cdk_rsx_engine_nyxus::PAGE_BYTES;
    let bytes = SharedBytes::from_reader(LENGTH, |output| {
        output.fill(MaybeUninit::new(0xa5));
        // SAFETY: the full destination was initialized just above.
        unsafe { core::slice::from_raw_parts_mut(output.as_mut_ptr().cast(), output.len()) }
    });
    let start = bytes.as_ptr() as usize;
    let last = bytes.slice(LENGTH - 1..LENGTH).unwrap();
    drop(bytes);
    assert_eq!(last.as_slice(), &[0xa5]);
    assert!(cdk_rsx_engine_nyxus::contains(start..start + LENGTH));
    drop(last);
    assert!(!cdk_rsx_engine_nyxus::contains(start..start + LENGTH));
}

#[test]
fn text_validates_only_its_span_and_nested_slices_preserve_utf8_boundaries() {
    let _allocator = ALLOCATOR_TEST.lock().unwrap();
    let owner = SharedBytes::copy_from_slice(b"\xffroute.\xce\xb1\xf0\x9f\x8c\x8d\xff");
    let bytes = owner.slice(1..13).unwrap();
    let pointer = bytes.as_ptr();
    let text = SharedText::from_utf8(bytes).unwrap();
    assert_eq!(text.as_str(), "route.\u{3b1}\u{1f30d}");
    assert_eq!(text.as_ptr(), pointer);
    let greek = text.slice(6..8).unwrap();
    let globe = text.slice(8..12).unwrap();
    assert_eq!(greek.as_str(), "\u{3b1}");
    assert_eq!(globe.as_str(), "\u{1f30d}");
    assert!(SharedText::shares_owner(&greek, &globe));
    assert!(SharedText::ptr_eq(&greek, &greek.clone()));
    let count = SharedBytes::strong_count(&owner);
    for range in [6..7, 7..8, 8..11, 13..13, 4..3] {
        assert!(text.slice(range).is_none());
        assert_eq!(SharedBytes::strong_count(&owner), count);
    }
    assert!(SharedText::from_utf8(owner.slice(0..1).unwrap()).is_err());
    assert_eq!(SharedBytes::strong_count(&owner), count);
    assert_eq!(text.slice(12..12).unwrap().as_str(), "");
}

#[test]
fn value_comparison_hashing_and_serialization_use_only_the_selected_span() {
    let _allocator = ALLOCATOR_TEST.lock().unwrap();
    let packet = SharedBytes::copy_from_slice(b"prefix|body|suffix");
    let body = packet.slice(7..11).unwrap();
    assert_eq!(body, SharedBytes::copy_from_slice(b"body"));
    assert_eq!(
        serde_json::to_string(&body).unwrap(),
        serde_json::to_string(b"body".as_slice()).unwrap()
    );
    let mut bytes = std::collections::HashMap::new();
    bytes.insert(body, 7);
    assert_eq!(bytes.get(b"body".as_slice()), Some(&7));
    let text = SharedText::from_utf8(packet.slice(7..11).unwrap()).unwrap();
    assert_eq!(text, SharedText::from("body"));
    assert_eq!(serde_json::to_string(&text).unwrap(), "\"body\"");
    let mut strings = std::collections::HashMap::new();
    strings.insert(text, 9);
    assert_eq!(strings.get("body"), Some(&9));
}

#[test]
fn appends_fill_exact_disjoint_final_ranges_while_earlier_borrows_live() {
    let _allocator = ALLOCATOR_TEST.lock().unwrap();
    let mut builder = SharedBytesBuilder::new(32);
    let first = builder.append_copy(b"first").unwrap();
    let first_borrow = first.as_slice();
    let destination = Cell::new(0);
    let second = builder
        .append_from_reader(6, |output| {
            destination.set(output.as_mut_ptr() as usize);
            output.write_copy_of_slice(b"second")
        })
        .unwrap();
    assert_eq!(second.as_ptr() as usize, destination.get());
    assert_eq!(second.as_ptr(), first_borrow.as_ptr().wrapping_add(5));
    assert_eq!(first_borrow, b"first");
    assert_eq!(second.as_slice(), b"second");
    assert!(SharedBytes::shares_owner(&first, &second));
    assert_eq!(builder.len(), 11);
    assert_eq!(builder.capacity(), 32);
    assert_eq!(builder.remaining(), 21);
    assert_eq!(SharedBytes::strong_count(&first), 3);
    drop(builder);
    assert_eq!(SharedBytes::strong_count(&first), 2);
    assert_eq!(first_borrow, b"first");
    assert_eq!(second.as_slice(), b"second");
}

#[test]
fn exhausted_and_empty_appends_do_not_invoke_readers() {
    let _allocator = ALLOCATOR_TEST.lock().unwrap();
    let mut builder = SharedBytesBuilder::new(3);
    assert!(builder.is_empty());
    let empty = builder
        .append_from_reader(0, |_| panic!("empty fill"))
        .unwrap();
    assert!(empty.is_empty());
    assert_eq!(builder.len(), 0);
    let bytes = builder.append_copy(b"abc").unwrap();
    let count = SharedBytes::strong_count(&bytes);
    assert!(
        builder
            .append_from_reader(1, |_| panic!("capacity fill"))
            .is_none()
    );
    assert!(
        builder
            .append_from_reader(usize::MAX, |_| panic!("overflow fill"))
            .is_none()
    );
    assert_eq!(SharedBytes::strong_count(&bytes), count);
    assert_eq!(builder.len(), 3);
    assert_eq!(builder.remaining(), 0);
    assert_eq!(bytes.as_slice(), b"abc");
    let end = builder.append_copy(b"").unwrap();
    assert!(SharedBytes::shares_owner(&empty, &end));
    assert_eq!(end.as_ptr(), bytes.as_ptr().wrapping_add(3));
    let mut zero = SharedBytesBuilder::new(0);
    assert!(zero.append_copy(b"").unwrap().is_empty());
    assert!(zero.append_copy(b"x").is_none());
}

#[test]
fn failed_appends_reinitialize_only_unpublished_bytes_and_release_the_whole_owner() {
    let _allocator = ALLOCATOR_TEST.lock().unwrap();
    const LENGTH: usize = 3 * cdk_rsx_engine_nyxus::PAGE_BYTES;
    for failure in 0..3 {
        let mut builder = SharedBytesBuilder::new(LENGTH);
        let first = builder.append_copy(b"first").unwrap();
        let first_borrow = first.as_slice();
        let start = first.as_ptr() as usize;
        let failed = std::panic::catch_unwind(AssertUnwindSafe(|| {
            builder.append_from_reader(6, |output| {
                output.fill(MaybeUninit::uninit());
                match failure {
                    0 => panic!("injected appender failure"),
                    1 => output[..1].write_copy_of_slice(b"x"),
                    _ => Box::leak(b"foreign".to_vec().into_boxed_slice()),
                }
            })
        }));
        assert!(failed.is_err());
        assert_eq!(builder.len(), 5);
        assert_eq!(first_borrow, b"first");
        assert_eq!(SharedBytes::strong_count(&first), 2);
        let second = builder.append_copy(b"second").unwrap();
        assert_eq!(second.as_ptr(), first_borrow.as_ptr().wrapping_add(5));
        assert_eq!(second.as_slice(), b"second");
        drop((builder, first));
        assert!(cdk_rsx_engine_nyxus::contains(start..start + LENGTH));
        drop(second);
        assert!(!cdk_rsx_engine_nyxus::contains(start..start + LENGTH));
    }
}

#[test]
fn spans_have_a_thin_owner_and_two_u32_words() {
    let _allocator = ALLOCATOR_TEST.lock().unwrap();
    assert_eq!(size_of::<SharedSlice<u8>>(), size_of::<usize>());
    assert_eq!(size_of::<SharedBytes>(), size_of::<usize>() + 8);
    assert_eq!(size_of::<SharedText>(), size_of::<SharedBytes>());
}

#[cfg(target_pointer_width = "64")]
#[test]
fn oversized_span_construction_rejects_before_allocating_or_filling() {
    let _allocator = ALLOCATOR_TEST.lock().unwrap();
    let too_large = u32::MAX as usize + 1;
    assert!(
        std::panic::catch_unwind(|| {
            SharedBytes::from_reader(too_large, |_| panic!("oversized fill"))
        })
        .is_err()
    );
    assert!(std::panic::catch_unwind(|| SharedBytesBuilder::new(too_large)).is_err());
}
