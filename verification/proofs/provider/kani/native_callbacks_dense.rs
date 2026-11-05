// Actual dense VecMemory branch: this is separate from sparse Store admission.
#[kani::proof]
fn actual_dense_callback_reads_owned_windows_and_returns_result() {
    let initial: u8 = kani::any();
    let image = VecMemory::from_bytes(vec![initial; 32]);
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
            if !window.is_empty() {
                let query: u8 = kani::any();
                kani::assume((query as usize) < window.len());
                assert!(window[query as usize] == initial);
            }
        }
        kani::cover!(start == 0 && end == 32 && window.is_some(), "actual dense callback lends its whole owner");
        kani::cover!(start == 32 && end == 32 && window.is_some(), "actual dense callback lends its empty endpoint");
        kani::cover!(start == usize::MAX && end == 0 && window.is_none(), "actual dense callback rejects reversed range");
        Ok(17usize)
    }).unwrap();
    assert!(calls == 1 && returned == 17);
    assert!(image.bytes.len() == 32 && image.bytes.as_ptr() == base);
}

#[kani::proof]
fn actual_dense_callback_frames_loans_rejoins_owner_and_returns_error() {
    let initial: u8 = kani::any();
    let value: u8 = kani::any();
    let fail: bool = kani::any();
    let index: u8 = kani::any();
    kani::assume(index < 8);
    let index = index as usize;
    let mut ultimate = VecMemory::from_bytes(vec![initial; 32]);
    let base = ultimate.bytes.as_mut_ptr();
    // Same initialized Vec allocation, disjoint neighbor loans. All raw access
    // is concrete and bounded; this is not a general Rust provenance theorem.
    let before = unsafe { core::slice::from_raw_parts(base, 8) };
    let after = unsafe { core::slice::from_raw_parts(base.add(24), 8) };
    let mut calls = 0usize;
    {
        let current = &mut ultimate;
        let returned = current.with_retained_region_mut(|mut cap| {
            calls += 1;
            assert!(cap.as_ptr() == base && cap.len() == 32);
            cap.get_mut(8..16).unwrap()[index] = value;
            assert!(cap.as_region().get(8..16).unwrap()[index] == value);
            assert!(before[index] == initial && after[index] == initial);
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
        assert!(before[index] == initial && after[index] == initial);
        // The neighbor loans end before the next owner operation.
        current.write(16, &[0x71]).unwrap();
    }
    assert!(ultimate.bytes.as_ptr() == base && ultimate.bytes.len() == 32);
    let bytes = ultimate.into_bytes();
    let query: u8 = kani::any();
    kani::assume(query < 32);
    let query = query as usize;
    assert!(bytes[query] == if query == 16 { 0x71 } else if query == 8 + index { value } else { initial });
    kani::cover!(fail && initial == 0xa5 && value == 0x31 && index == 7,
                 "actual callback returns error after its exact native byte effect and owner rejoin");
    kani::cover!(!fail && query == 31 && initial == 0xa5 && value == 0x31,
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
