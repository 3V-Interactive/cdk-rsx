// Native arbitrary-u64 intrinsic qualification; no allocator algorithm is stubbed.
include!("../shared/count_model.rs");

#[kani::proof]
#[kani::unwind(65)]
fn count_ones_matches_bit_count() {
    let word: u64 = kani::any();
    assert!(word.count_ones() == bit_count(word));
    kani::cover!(word == 0, "zero-bit population is reachable");
    kani::cover!(word == u64::MAX, "all 64 set bits are reachable");
    kani::cover!(word == 0x5555_5555_5555_5555, "packed-owner matching mask is reachable");
}
