// The native scalar model must reject losslessness of a narrowing header cast.
#[kani::proof]
fn negative_header_width_always_lossless() {
    let raw: u64 = kani::any();
    kani::assume((u32::MAX as u64) < raw);
    kani::cover!(raw == 225u64 | (1u64 << 32), "negative_header_225_high_word");
    assert!(raw as u32 as u64 == raw, "NEGATIVE_CONTROL_HEADER_WIDTH_LOSSLESS");
}
