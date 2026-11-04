// A shared word can retain a free node from a different buddy order.
use super::*;
mod spec { include!("buddy_support.rs"); }

#[kani::proof]
#[kani::unwind(10)]
fn negative_clearing_one_order_empties_shared_word() {
    let mut words = [0u64; 8];
    words[7] = 1 | (1u64 << 32); // order-three node zero and order-four node zero
    let mut page = spec::page(words);
    unsafe { clear_free(&mut page, 0, 3); }
    assert!(page.free[7] == 1u64 << 32);
    assert!(page.available & (1 << 4) != 0);
    assert!(page.nonempty_words & (1 << 7) == 0,
        "NEGATIVE_CONTROL_BUDDY_SHARED_WORD");
}
