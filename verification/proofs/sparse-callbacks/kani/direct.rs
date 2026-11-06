// Complete actual construction and direct callback methods. No region adapter,
// high-level callback stub, raw neighboring loan, or relocated provider is used.
#[kani::proof]
#[kani::unwind(10)]
fn actual_sparse_direct_read_owner() {
    let image = actual_fixture();
    let base = image.bytes.as_ptr();
    let mut calls = 0usize;
    let value = image.with_retained_bytes(PAGE as u64, 1, |window| {
        calls += 1;
        assert!(window.len() == 1);
        assert!(window.as_ptr() == base.wrapping_add(PAGE));
        assert!(window[0] == 0);
        Ok(17usize)
    });
    assert!(matches!(value, Ok(17)) && calls == 1);
    assert!(image.bytes.as_ptr() == base && image.bytes.len() == IMAGE_BYTES);
    kani::cover!(calls == 1, "actual constructed sparse Store direct read is reachable");
}

// Named fallback: the same owned initialized Vec has a reviewed saved format.
// This does not prove its construction/history; the complete native witness
// separately compares every fixture byte with actual initialization/claims.
#[kani::proof]
#[kani::unwind(10)]
fn supplied_sparse_direct_read_owner() {
    let image = fixture();
    let base = image.bytes.as_ptr();
    let mut calls = 0usize;
    let value = image.with_retained_bytes(PAGE as u64, 1, |window| {
        calls += 1;
        assert!(window.len() == 1);
        assert!(window.as_ptr() == base.wrapping_add(PAGE));
        assert!(window[0] == 0);
        Ok(17usize)
    });
    assert!(matches!(value, Ok(17)) && calls == 1);
    assert!(image.bytes.as_ptr() == base && image.bytes.len() == IMAGE_BYTES);
    kani::cover!(calls == 1, "supplied sparse Store direct read is reachable");
}
