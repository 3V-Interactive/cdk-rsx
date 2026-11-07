#[kani::proof]
#[kani::unwind(3)]
fn actual_bounds_guard_matches_normalized_projection() {
    let at: u64 = kani::any();
    let length: usize = kani::any();
    let total: u64 = kani::any();
    assert!(read_guard(at,length,total) == normalized_guard(at,length,total),
        "actual read checked_add/is_none_or guard equals projection");
    assert!(write_guard(at,length,total) == normalized_guard(at,length,total),
        "actual write checked_add/is_none_or guard equals projection");
    kani::cover!(length == 0 && at == total, "empty range at logical end is reachable");
    kani::cover!(at > total, "start beyond logical end is reachable");
    kani::cover!(at.checked_add(length as u64).is_none(), "native64 addition overflow is reachable");
    kani::cover!(length != 0 && at.checked_add(length as u64) == Some(total), "nonempty exact-end range is reachable");
}

#[kani::proof]
#[kani::unwind(3)]
fn negative_empty_endpoint_guard_is_rejected() {
    let total:u64 = kani::any();
    assert!(read_guard(total,0,total), "NEGATIVE_CONTROL_MINIMA_MAPPING_EMPTY_ENDPOINT");
}
