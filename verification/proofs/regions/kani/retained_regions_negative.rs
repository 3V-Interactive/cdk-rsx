#[kani::proof]
fn negative_wrapped_address_extent_is_admitted() {
    assert!(!address_extent(u64::MAX, 1, u64::MAX));
    kani::cover!(!address_extent(u64::MAX, 1, u64::MAX), "address control reaches rejected overflow");
    assert!(address_extent(u64::MAX, 1, u64::MAX), "NEGATIVE_CONTROL_REGION_ADDRESS_WRAP_ACCEPTED");
}

#[kani::proof]
fn negative_readable_reborrow_admits_hole() {
    let mut bytes: [u8; BYTES] = kani::any();
    let probe = SparseProbe::new(true);
    let region = unsafe {
        RetainedRegionMut::from_raw_parts_with_bounds(bytes.as_mut_ptr(), BYTES as u64, &probe)
    }.unwrap();
    let view = region.as_region();
    let hole = view.get(8..9);
    assert!(probe.calls.get() == 1 && probe.start.get() == 8 && probe.end.get() == 9);
    kani::cover!(hole.is_none(), "hole control reaches an ownership-rejected readable reborrow");
    assert!(hole.is_some(), "NEGATIVE_CONTROL_REGION_SPARSE_HOLE_ADMITTED");
}

#[kani::proof]
#[kani::unwind(10)]
fn negative_mutation_changes_excluded_hole() {
    let mut bytes: [u8; BYTES] = kani::any();
    bytes[8] = 0xa5;
    let probe = SparseProbe::new(true);
    {
        let mut region = unsafe {
            RetainedRegionMut::from_raw_parts_with_bounds(bytes.as_mut_ptr(), BYTES as u64, &probe)
        }.unwrap();
        region.get_mut(0..8).unwrap().fill(7);
    }
    assert!(bytes[0] == 7 && bytes[7] == 7 && probe.calls.get() == 1);
    kani::cover!(bytes[8] == 0xa5, "frame control reaches an unchanged excluded hole byte");
    assert!(bytes[8] != 0xa5, "NEGATIVE_CONTROL_REGION_HOLE_CHANGED");
}
