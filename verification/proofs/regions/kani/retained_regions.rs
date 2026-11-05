#[kani::proof]
fn address_extent_full_domain() {
    let base: u64 = kani::any();
    let length: u64 = kani::any();
    let maximum: u64 = kani::any();
    let expected = base as u128 + length as u128 <= maximum as u128;
    assert!(address_extent(base, length, maximum) == expected);
    kani::cover!(base == u64::MAX && length == 0 && maximum == u64::MAX,
                 "zero extent at the largest address is admitted arithmetically");
    kani::cover!(base == u64::MAX && length == 1 && !address_extent(base, length, maximum),
                 "address addition overflow rejects without dereferencing a pointer");
    kani::cover!(base > u32::MAX as u64 && length > 0 && expected,
                 "full-width high native address arithmetic is reachable");
    kani::cover!(base == maximum && length == 0,
                 "exact endpoint arithmetic is reachable");
}

#[kani::proof]
fn dense_constructor_and_read_projection() {
    let bytes: [u8; BYTES] = kani::any();
    let from_slice = RetainedRegion::from_slice(&bytes);
    let from_raw = unsafe { RetainedRegion::from_raw_parts(bytes.as_ptr(), BYTES as u64) }.unwrap();
    assert!(from_slice.len() == BYTES && from_raw.len() == BYTES);
    assert!(!from_slice.is_empty() && !from_raw.is_empty());
    assert!(from_slice.as_ptr() == bytes.as_ptr() && from_raw.as_ptr() == bytes.as_ptr());
    let choose_raw: bool = kani::any();
    let region = if choose_raw { from_raw } else { from_slice };
    let start: usize = kani::any();
    let end: usize = kani::any();
    let expected = start as u128 <= end as u128 && end as u128 <= BYTES as u128;
    let view = region.get(start..end);
    assert!(view.is_some() == expected);
    if let Some(window) = view {
        assert!(window.len() == end - start);
        assert!(window.as_ptr() == bytes.as_ptr().wrapping_add(start));
        if !window.is_empty() {
            let query: usize = kani::any();
            kani::assume(query < window.len());
            assert!(window[query] == bytes[start + query]);
        }
    }
    kani::cover!(choose_raw && start == BYTES && end == BYTES && view.is_some(),
                 "real raw owner admits its empty one-past endpoint");
    kani::cover!(!choose_raw && start == 0 && end == BYTES && view.is_some(),
                 "safe slice constructor admits the complete owned object");
    kani::cover!(start == usize::MAX && end == 0 && view.is_none(),
                 "reversed full-width range rejects before pointer projection");
}

#[kani::proof]
fn sparse_read_checks_exact_callback_and_copy() {
    let bytes: [u8; BYTES] = kani::any();
    let permit: bool = kani::any();
    let probe = SparseProbe::new(permit);
    let original = unsafe {
        RetainedRegion::from_raw_parts_with_bounds(bytes.as_ptr(), BYTES as u64, &probe)
    }.unwrap();
    let region = original.clone();
    assert!(region.len() == BYTES && region.as_ptr() == bytes.as_ptr());
    let start: usize = kani::any();
    let end: usize = kani::any();
    let structural = start as u128 <= end as u128 && end as u128 <= BYTES as u128;
    let view = region.get(start..end);
    assert!(view.is_some() == admitted(start, end, permit));
    assert!(probe.calls.get() == u8::from(structural));
    if structural {
        assert!(probe.start.get() == start && probe.end.get() == end);
    } else {
        assert!(probe.start.get() == usize::MAX && probe.end.get() == usize::MAX);
    }
    if let Some(window) = view {
        assert!(window.len() == end - start);
        let indexed = &region[start..end];
        assert!(indexed.len() == window.len());
        assert!(probe.calls.get() == 2);
        if !window.is_empty() {
            let query: usize = kani::any();
            kani::assume(query < window.len());
            assert!(window[query] == bytes[start + query] && indexed[query] == window[query]);
        }
    }
    kani::cover!(permit && start == 16 && end == 24 && view.is_some(),
                 "sparse copied region admits its complete payload window");
    kani::cover!(permit && start == 7 && end == 17 && view.is_none() && probe.calls.get() == 1,
                 "cross-hole range reaches ownership check and rejects");
    kani::cover!(!permit && start == 0 && end == 8 && view.is_none(),
                 "owner may reject an otherwise structurally valid window");
    kani::cover!(start == BYTES && end == BYTES && view.is_none(),
                 "sparse endpoint is still subject to ownership policy");
}

#[kani::proof]
#[kani::unwind(34)]
fn dense_mutable_range_has_exact_effect_and_frame() {
    let mut bytes: [u8; BYTES] = kani::any();
    let before = bytes;
    let origin = bytes.as_mut_ptr();
    let choose_raw: bool = kani::any();
    let start: usize = kani::any();
    let end: usize = kani::any();
    let value: u8 = kani::any();
    let expected = start as u128 <= end as u128 && end as u128 <= BYTES as u128;
    let accepted;
    {
        let mut region = if choose_raw {
            unsafe { RetainedRegionMut::from_raw_parts(origin, BYTES as u64) }.unwrap()
        } else { RetainedRegionMut::from_slice(&mut bytes) };
        assert!(region.len() == BYTES && !region.is_empty());
        assert!(region.as_ptr() == origin && region.as_mut_ptr() == origin);
        let window = region.get_mut(start..end);
        accepted = window.is_some();
        assert!(accepted == expected);
        if let Some(window) = window {
            assert!(window.len() == end - start);
            window.fill(value);
        }
    }
    let query: usize = kani::any();
    kani::assume(query < BYTES);
    assert!(bytes[query] == if expected && start <= query && query < end { value } else { before[query] });
    kani::cover!(choose_raw && start == 0 && end == BYTES && accepted,
                 "raw mutable owner fills every byte of its real object");
    kani::cover!(!choose_raw && start == 8 && end == 16 && accepted && query < 8,
                 "safe mutable projection preserves preceding neighbor bytes");
    kani::cover!(end == usize::MAX && !accepted,
                 "oversized mutable range rejects without changing bytes");
}

#[kani::proof]
#[kani::unwind(10)]
fn sparse_mutation_preserves_shared_hole_and_owner() {
    let mut bytes: [u8; BYTES] = kani::any();
    let before = bytes;
    let origin = bytes.as_mut_ptr();
    let hole = &bytes[8..16];
    let permit: bool = kani::any();
    let probe = SparseProbe::new(permit);
    let start: usize = kani::any();
    let end: usize = kani::any();
    let value: u8 = kani::any();
    let expected = admitted(start, end, permit);
    let structural = start as u128 <= end as u128 && end as u128 <= BYTES as u128;
    {
        let mut region = unsafe {
            RetainedRegionMut::from_raw_parts_with_bounds(origin, BYTES as u64, &probe)
        }.unwrap();
        assert!(region.len() == BYTES && region.as_ptr() == origin);
        {
            let readable = region.as_region();
            let view = readable.get(start..end);
            assert!(view.is_some() == expected);
            assert!(probe.calls.get() == u8::from(structural));
        }
        let window = region.get_mut(start..end);
        assert!(window.is_some() == expected);
        if let Some(window) = window { window.fill(value); }
        assert!(probe.calls.get() == 2 * u8::from(structural));
        if structural { assert!(probe.start.get() == start && probe.end.get() == end); }
        let hole_query: usize = kani::any();
        kani::assume(hole_query < 8);
        assert!(hole[hole_query] == before[8 + hole_query]);
    }
    let query: usize = kani::any();
    kani::assume(query < BYTES);
    assert!(bytes[query] == if expected && start <= query && query < end { value } else { before[query] });
    kani::cover!(permit && start == 0 && end == 8,
                 "sparse root-window fill coexists with a live shared hole loan");
    kani::cover!(permit && start == 16 && end == 24,
                 "sparse payload fill preserves the shared metadata hole");
    kani::cover!(permit && start == 8 && end == 9 && !expected,
                 "mutable and readable projections both reject the ownership hole");
}

#[kani::proof]
#[kani::unwind(10)]
fn safe_index_projections_keep_sparse_authority() {
    let mut bytes: [u8; BYTES] = kani::any();
    let before = bytes;
    let origin = bytes.as_mut_ptr();
    let probe = SparseProbe::new(true);
    let index: usize = kani::any();
    let prefix: usize = kani::any();
    kani::assume(index < 8 || (16 <= index && index < 24));
    kani::assume(prefix <= 8);
    let first: u8 = kani::any();
    let second: u8 = kani::any();
    {
        let mut region = unsafe {
            RetainedRegionMut::from_raw_parts_with_bounds(origin, BYTES as u64, &probe)
        }.unwrap();
        region[index] = first;
        assert!(region[index] == first && region.as_region()[index] == first);
        region[..prefix].fill(second);
        let view = region.as_region();
        let copied = view;
        assert!(copied.get(8..9).is_none());
        assert!(copied[..prefix].len() == prefix);
        assert!(region[16..24].len() == 8);
        if index >= prefix { assert!(copied[index] == first); }
        if prefix > 0 { assert!(copied[0] == second); }
    }
    let query: usize = kani::any();
    kani::assume(query < BYTES);
    assert!(bytes[query] == if query < prefix { second } else if query == index { first } else { before[query] });
    kani::cover!(index == 23 && prefix == 8,
                 "scalar payload index and complete root prefix remain separate");
    kani::cover!(index == 0 && prefix == 0,
                 "empty prefix leaves a previously written scalar index intact");
}

#[kani::proof]
fn empty_region_constructors_and_projections() {
    let mut bytes: [u8; 0] = [];
    {
        let safe = RetainedRegion::from_slice(&bytes);
        let raw = unsafe { RetainedRegion::from_raw_parts(bytes.as_ptr(), 0) }.unwrap();
        assert!(safe.is_empty() && raw.is_empty() && safe.len() == 0 && raw.len() == 0);
        assert!(safe.get(0..0).unwrap().is_empty() && raw[..0].is_empty());
        assert!(safe.get(0..1).is_none() && raw.get(1..0).is_none());
    }
    {
        let mut region = RetainedRegionMut::from_slice(&mut bytes);
        assert!(region.is_empty() && region.get_mut(0..0).unwrap().is_empty());
        assert!(region.get(0..0).unwrap().is_empty() && region[..0].is_empty());
        assert!(region.as_region().is_empty());
        assert!(region.get_mut(0..1).is_none());
    }
    let mut raw = unsafe { RetainedRegionMut::from_raw_parts(bytes.as_mut_ptr(), 0) }.unwrap();
    assert!(raw.is_empty() && raw.get_mut(0..0).unwrap().is_empty());
    kani::cover!(raw.is_empty(), "all empty region constructors retain usable zero-length loans");
}
