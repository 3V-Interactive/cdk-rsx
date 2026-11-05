// Actual dense VecMemory branch: this is separate from sparse Store admission.
#[kani::proof]
fn actual_dense_callback_reads_owned_windows_and_returns_result() {
    let original: [u8; 32] = kani::any();
    let image = VecMemory::from_bytes(original.to_vec());
    let base = image.bytes.as_ptr();
    let start: usize = kani::any();
    let end: usize = kani::any();
    let expected = start as u128 <= end as u128 && end as u128 <= 32;
    let mut calls = 0usize;
    let returned = image.with_retained_region(|cap| {
        calls += 1;
        assert!(cap.as_ptr() == base && cap.len() == 32);
        let window = cap.get(start..end);
        assert!(window.is_some() == expected);
        if let Some(window) = window {
            assert!(window.len() == end - start);
            assert!(window.as_ptr() == base.wrapping_add(start));
            if !window.is_empty() {
                let query: u8 = kani::any();
                kani::assume((query as usize) < window.len());
                assert!(window[query as usize] == original[start + query as usize]);
            }
        }
        kani::cover!(start == 0 && end == 32 && window.is_some(), "actual dense callback lends its whole owner");
        kani::cover!(start == 32 && end == 32 && window.is_some(), "actual dense callback lends its empty endpoint");
        kani::cover!(start == 8 && end == 16 && original[8] != original[0] && window.is_some(),
                     "nonuniform owner distinguishes the admitted window from the buffer origin");
        kani::cover!(start == usize::MAX && end == 0 && window.is_none(), "actual dense callback rejects reversed range");
        Ok(17usize)
    }).unwrap();
    assert!(calls == 1 && returned == 17);
    assert!(image.bytes.len() == 32 && image.bytes.as_ptr() == base);
}

#[kani::proof]
fn actual_dense_callback_frames_loans_rejoins_owner_and_returns_error() {
    let original: [u8; 32] = kani::any();
    let value: u8 = kani::any();
    let fail: bool = kani::any();
    let index: u8 = kani::any();
    kani::assume(index < 8);
    let index = index as usize;
    let mut ultimate = VecMemory::from_bytes(original.to_vec());
    let base = ultimate.bytes.as_ptr();
    let mut calls = 0usize;
    {
        let current = &mut ultimate;
        let returned = current.with_retained_region_mut(|mut cap| {
            calls += 1;
            assert!(cap.as_ptr() == base && cap.len() == 32);
            {
                // Derive every loan from the admitted capability. There are no
                // preexisting references across whole-buffer mutable admission.
                let whole = cap.get_mut(0..32).unwrap();
                let (before, remaining) = whole.split_at_mut(8);
                let (middle, after) = remaining.split_at_mut(16);
                let before = &*before;
                let after = &*after;
                middle[index] = value;
                assert!(middle[index] == value);
                assert!(before[index] == original[index] && after[index] == original[24 + index]);
            }
            // All split loans end before this fresh capability reborrow.
            assert!(cap.as_region().get(8..16).unwrap()[index] == value);
            if fail { Err(Error::Bounds) } else { Ok(23usize) }
        });
        assert!(calls == 1);
        let correct = match returned {
            Ok(number) => !fail && number == 23,
            Err(Error::Bounds) => fail,
            Err(_) => false,
        };
        assert!(correct);
        assert!(current.bytes[8 + index] == value);
        assert!(current.bytes[index] == original[index] && current.bytes[24 + index] == original[24 + index]);
        // The callback and every subloan end before the next owner operation.
        current.write(16, &[0x71]).unwrap();
    }
    assert!(ultimate.bytes.as_ptr() == base && ultimate.bytes.len() == 32);
    let bytes = ultimate.into_bytes();
    let query: u8 = kani::any();
    kani::assume(query < 32);
    let query = query as usize;
    assert!(bytes[query] == if query == 16 { 0x71 } else if query == 8 + index { value } else { original[query] });
    kani::cover!(fail && original[8 + index] == 0xa5 && value == 0x31 && index == 7,
                 "actual callback returns error after its exact native byte effect and owner rejoin");
    kani::cover!(!fail && query == 31 && original[31] == 0xa5 && original[8 + index] != value && value == 0x31,
                 "actual callback normal return preserves a distant neighbor byte");
}

#[kani::proof]
fn negative_actual_dense_callback_changes_neighbor() {
    let mut image = VecMemory::from_bytes(vec![0xa5; 32]);
    image.with_retained_region_mut(|mut cap| {
        cap.get_mut(8..16).unwrap()[0] = 0x17;
        Ok(())
    }).unwrap();
    assert!(image.bytes[0] != 0xa5, "NEGATIVE_CONTROL_ACTUAL_DENSE_CALLBACK_NEIGHBOR_CHANGED");
}

#[kani::proof]
fn negative_actual_dense_callback_uses_buffer_origin_for_window() {
    let mut original = [0; 32];
    original[0] = 0x11;
    original[8] = 0x22;
    let image = VecMemory::from_bytes(original.to_vec());
    image.with_retained_region(|cap| {
        let window = cap.get(8..16).unwrap();
        assert!(window[0] == original[0], "NEGATIVE_CONTROL_ACTUAL_DENSE_CALLBACK_WRONG_WINDOW_ORIGIN");
        Ok(())
    }).unwrap();
}
