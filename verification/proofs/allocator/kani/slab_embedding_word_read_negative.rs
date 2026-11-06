mod spec { include!("slab_word_support.rs"); }
use spec::*;
#[kani::proof] #[kani::unwind(10)]
fn negative_word_read_swaps_bytes() {
    let value = read_cell([0x34, 0x12, 1, 2, 3, 4, 5, 6]);
    kani::cover!(value == 0x1234, "negative free-link word is initialized and byte-distinct");
    assert!(value == 0x3412, "NEGATIVE_CONTROL_SLAB_WORD_READ_ORDER");
}

