// Wrong model deliberately discards bit zero; both matching and failing cases exist.
include!("../shared/count_model.rs");

#[kani::proof]
#[kani::unwind(65)]
fn negative_count_ones_drops_low_bit() {
    let word: u64 = kani::any();
    kani::cover!(word & 1 == 0, "wrong model can agree");
    kani::cover!(word & 1 == 1, "discarded set bit is reachable");
    assert!(word.count_ones() == bit_count(word & !1), "NEGATIVE_CONTROL_COUNT_ONES");
}
