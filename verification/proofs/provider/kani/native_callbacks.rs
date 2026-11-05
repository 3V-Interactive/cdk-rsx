#[kani::proof]
#[kani::unwind(70)]
fn actual_callback_admits_exact_store_geometry() {
    let image = fixture();
    let base = image.bytes.as_ptr();
    let start: usize = kani::any();
    let end: usize = kani::any();
    image.with_retained_region(|region| {
        assert!(region.as_ptr() == base && region.len() == IMAGE_BYTES);
        let window = region.get(start..end);
        assert!(window.is_some() == admitted(start, end));
        if let Some(window) = window {
            assert!(window.as_ptr() == base.wrapping_add(start));
            assert!(window.len() == end - start);
            if !window.is_empty() {
                let query: usize = kani::any();
                kani::assume(query < window.len());
                let expected = if start + query < ROOT_BYTES { INITIAL } else { 0 };
                assert!(window[query] == expected);
            }
        }
        kani::cover!(start == 0 && end == ROOT_BYTES && window.is_some(),
                     "actual callback admits the complete Store root");
        kani::cover!(start == PAGE && end == 2 * PAGE && window.is_some(),
                     "actual callback admits the first zeroed Store page");
        kani::cover!(start == 3 * PAGE && end == 4 * PAGE && window.is_some(),
                     "actual callback admits a later disjoint Store page");
        kani::cover!(start == 2 * PAGE && end == 2 * PAGE + 1 && window.is_none(),
                     "actual callback denies Runtime ownership");
        kani::cover!(start == ROOT_BYTES && end == ROOT_BYTES + 1 && window.is_none(),
                     "actual callback denies provider controls");
        kani::cover!(start == 4 * PAGE && end == 4 * PAGE + 1 && window.is_none(),
                     "actual callback denies the unclaimed hole");
        kani::cover!(start == PAGE && end == 4 * PAGE && window.is_none(),
                     "actual callback denies a range crossing Runtime");
        kani::cover!(start == IMAGE_BYTES && end == IMAGE_BYTES && window.is_some(),
                     "actual callback preserves empty page endpoint semantics");
        kani::cover!(start == usize::MAX && end == 0 && window.is_none(),
                     "full-width reversed range rejects before projection");
        Ok(())
    }).unwrap();
    assert!(image.bytes.as_ptr() == base && image.bytes.len() == IMAGE_BYTES);
}

#[kani::proof]
#[kani::unwind(70)]
fn actual_mutable_callback_frames_live_loans_and_rejoins_owner() {
    let mut ultimate = fixture();
    let base = ultimate.bytes.as_mut_ptr();
    let slot: usize = kani::any();
    kani::assume(slot < 8);
    let value: u8 = kani::any();
    // These short raw loans are disjoint initialized regions of the SAME live
    // Vec allocation. No allocation, provider mutation or relocation follows
    // until their last use. Kani checks concrete accesses; this is not a generic
    // Rust provenance/alias-model proof.
    let root = unsafe { core::slice::from_raw_parts(base, 8) };
    let control = unsafe { core::slice::from_raw_parts(base.add(page_pool::HEADER_OFFSET), 8) };
    let runtime = unsafe { core::slice::from_raw_parts(base.add(2 * PAGE), 8) };
    let later_store = unsafe { core::slice::from_raw_parts(base.add(3 * PAGE), 8) };
    let root_before = root[slot];
    let control_before = control[slot];
    let runtime_before = runtime[slot];
    let later_before = later_store[slot];
    {
        let current = &mut ultimate;
        current.with_retained_region_mut(|mut cap| {
            assert!(cap.as_ptr() == base && cap.len() == IMAGE_BYTES);
            assert!(cap.get_mut(ROOT_BYTES..ROOT_BYTES + 1).is_none());
            assert!(cap.get_mut(2 * PAGE..2 * PAGE + 1).is_none());
            assert!(cap.get_mut(4 * PAGE..4 * PAGE + 1).is_none());
            cap.get_mut(PAGE..PAGE + 8).unwrap()[slot] = value;
            assert!(cap.as_region().get(PAGE..PAGE + 8).unwrap()[slot] == value);
            assert!(root[slot] == root_before && control[slot] == control_before);
            assert!(runtime[slot] == runtime_before && later_store[slot] == later_before);
            Ok(())
        }).unwrap();
        assert!(current.bytes[PAGE + slot] == value);
        assert!(root[slot] == root_before && control[slot] == control_before);
        assert!(runtime[slot] == runtime_before && later_store[slot] == later_before);
        // Last use of all shared neighbor loans precedes this new mutation.
        current.write((PAGE + 8) as u64, &[0x71]).unwrap();
    }
    assert!(ultimate.bytes[PAGE + slot] == value && ultimate.bytes[PAGE + 8] == 0x71);
    assert!(ultimate.bytes[slot] == root_before);
    assert!(ultimate.bytes[page_pool::HEADER_OFFSET + slot] == control_before);
    assert!(ultimate.bytes[2 * PAGE + slot] == runtime_before);
    assert!(ultimate.bytes[3 * PAGE + slot] == later_before);
    assert!(ultimate.bytes.as_ptr() == base && ultimate.bytes.len() == IMAGE_BYTES);
    let bytes = ultimate.into_bytes();
    assert!(bytes[PAGE + slot] == value && bytes[PAGE + 8] == 0x71);
    assert!(bytes[slot] == root_before && bytes[2 * PAGE + slot] == runtime_before);
    kani::cover!(slot == 7 && value == 0x33, "real mutable callback returns to current and ultimate owner");
}

#[kani::proof]
#[kani::unwind(70)]
fn actual_mutable_callback_obeys_geometry() {
    let mut image = fixture();
    let start: usize = kani::any();
    let end: usize = kani::any();
    image.with_retained_region_mut(|mut cap| {
        let window = cap.get_mut(start..end);
        assert!(window.is_some() == admitted(start, end));
        if let Some(window) = window { assert!(window.len() == end - start); }
        kani::cover!(start == 0 && end == ROOT_BYTES, "mutable callback admits root");
        kani::cover!(start == 3 * PAGE && end == 4 * PAGE, "mutable callback admits later Store run");
        kani::cover!(start == 2 * PAGE && end == 2 * PAGE + 1, "mutable callback denies Runtime run");
        Ok(())
    }).unwrap();
}

#[kani::proof]
fn wrong_sized_retained_image_rejects_without_changing_owner() {
    let mut image = VecMemory::from_bytes(vec![INITIAL; PAGE + 1]);
    let base = image.bytes.as_ptr();
    assert!(image.initialize_retained_storage().is_err());
    assert!(!image.sparse && image.bytes.len() == PAGE + 1 && image.bytes.as_ptr() == base);
    let query: usize = kani::any();
    kani::assume(query < PAGE + 1);
    assert!(image.bytes[query] == INITIAL);
    let bytes = image.into_bytes();
    assert!(VecMemory::reopen_retained(bytes).is_err());
    kani::cover!(query == PAGE, "partial page rejects before formatting or sparse mode");
}
