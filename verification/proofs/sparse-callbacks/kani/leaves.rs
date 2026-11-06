use super::*;

#[kani::proof]
fn actual_native64_conversion_and_map_error() {
    let input: u64 = kani::any();
    let mut calls = 0usize;
    let value = usize::try_from(input).map_err(|_| { calls += 1; Error::Bounds });
    assert!(matches!(value, Ok(converted) if converted as u64 == input));
    assert!(calls == 0);
    kani::cover!(input == u64::MAX, "native64 TryFrom preserves the largest u64 without calling map_err");
    let number: u8 = kani::any();
    let fail: bool = kani::any();
    let initial: core::result::Result<u8, u8> = if fail { Err(number) } else { Ok(number) };
    let mapped = initial.map_err(|error| { calls += 1; error ^ 0x80 });
    assert!(calls == if fail { 1 } else { 0 });
    assert!(match mapped { Ok(value) => !fail && value == number, Err(value) => fail && value == number ^ 0x80 });
    kani::cover!(fail && number == 0xff, "concrete map_err calls its mapper once only on Err");
}

#[kani::proof]
fn actual_direct_dense_reads_full_native_range_arithmetic() {
    let original: [u8; 32] = kani::any();
    let image = VecMemory::from_bytes(original.to_vec());
    let base = image.bytes.as_ptr();
    let offset: u64 = kani::any();
    let len: usize = kani::any();
    let admitted = offset as u128 + len as u128 <= 32;
    let mut calls = 0usize;
    let result = image.with_retained_bytes(offset, len, |window| {
        calls += 1;
        assert!(window.len() == len);
        assert!(window.as_ptr() == base.wrapping_add(offset as usize));
        if !window.is_empty() {
            let index: u8 = kani::any();
            kani::assume((index as usize) < window.len());
            assert!(window[index as usize] == original[offset as usize + index as usize]);
        }
        Ok(17usize)
    });
    assert!(calls == if admitted { 1 } else { 0 });
    assert!(matches!(result, Ok(17)) == admitted);
    assert!(image.bytes.as_ptr() == base && image.bytes.len() == 32);
    let query: u8 = kani::any(); kani::assume(query < 32);
    assert!(image.bytes[query as usize] == original[query as usize]);
    kani::cover!(offset == 32 && len == 0 && calls == 1, "direct callback accepts an empty one-past window without dereference");
    kani::cover!(offset == u64::MAX && len == 1 && calls == 0, "direct check_range rejects overflowing native addition before callback");
    kani::cover!(offset == 8 && len == 8 && original[8] != original[0] && calls == 1, "direct read distinguishes window origin on nonuniform data");
}

#[kani::proof]
fn actual_direct_dense_mutation_returns_error_and_rejoins_owner() {
    let original: [u8; 32] = kani::any();
    let value: u8 = kani::any();
    let fail: bool = kani::any();
    let mut ultimate = VecMemory::from_bytes(original.to_vec());
    let base = ultimate.bytes.as_ptr();
    let mut calls = 0usize;
    {
        let current = &mut ultimate;
        let result = current.with_retained_bytes_mut(8, 8, |window| {
            calls += 1;
            assert!(window.as_ptr() == base.wrapping_add(8));
            assert!(window.len() == 8 && window[0] == original[8]);
            window[0] = value;
            if fail { Err(Error::Capacity) } else { Ok(23usize) }
        });
        assert!(calls == 1);
        assert!(match result { Ok(number) => !fail && number == 23, Err(Error::Capacity) => fail, _ => false });
        assert!(current.bytes[8] == value);
    }
    assert!(ultimate.bytes.len() == 32 && ultimate.bytes.as_ptr() == base);
    let bytes = ultimate.into_bytes();
    let query: u8 = kani::any(); kani::assume(query < 32);
    assert!(bytes[query as usize] == if query == 8 { value } else { original[query as usize] });
    kani::cover!(fail && value != original[8] && query == 31, "ordinary Err keeps direct callback writes and the ultimate owner frame");
    kani::cover!(!fail && value != original[8] && query == 8, "successful direct callback rejoins its current and ultimate byte owner");
}

#[kani::proof]
fn negative_direct_callback_uses_wrong_origin() {
    let mut bytes = vec![0x11; 32]; bytes[8] = 0x22;
    let image = VecMemory::from_bytes(bytes);
    image.with_retained_bytes(8, 1, |window| {
        assert!(window[0] == 0x11, "NEGATIVE_CONTROL_DIRECT_CALLBACK_WRONG_ORIGIN");
        Ok(())
    }).unwrap();
}

#[kani::proof]
fn negative_direct_error_discards_callback_write() {
    let mut image = VecMemory::from_bytes(vec![0xa5; 32]);
    let result: Result<usize> = image.with_retained_bytes_mut(8, 1, |window| {
        window[0] = 0x31;
        Err(Error::Capacity)
    });
    assert!(matches!(result, Err(Error::Capacity)));
    assert!(image.bytes[8] == 0xa5, "NEGATIVE_CONTROL_DIRECT_ERR_DISCARDS_WRITE");
}

#[kani::proof]
fn negative_rejected_direct_callback_was_invoked() {
    let image = VecMemory::from_bytes(vec![0xa5; 32]);
    let mut called = false;
    let result = image.with_retained_bytes(33, 0, |_| { called = true; Ok(()) });
    assert!(matches!(result, Err(Error::Bounds)));
    assert!(called, "NEGATIVE_CONTROL_REJECTED_DIRECT_CALLBACK_INVOKED");
}
