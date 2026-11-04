// Full symbolic bitmap states, one actual source operation at a time.
use super::*;
mod spec { include!("buddy_support.rs"); }

#[kani::proof]
#[kani::unwind(10)]
fn buddy_geometry() {
    let (order, node, offset) = spec::coordinate();
    let bit = spec::START[order] + node;
    assert!(tree_index(offset, order) == bit);
    assert!(block_bytes(order) == 256usize << order);
    assert!(offset + block_bytes(order) <= PAGE);
    assert!(bit < 510 && bit / 64 < 8);
    assert!(order_word_mask(order) & (1 << (bit / 64)) != 0);
    assert!(order_bit_mask(order) & (1 << (bit % 64)) != 0);
    let words: [u64; 8] = kani::any();
    let availability = spec::order_summary(words);
    let expected = (0..8).rev().find(|&n| availability & (1 << n) != 0).unwrap_or(8);
    assert!(largest_order(availability) == expected);
    kani::cover!(order == 0 && node == 255, "final smallest node");
    kani::cover!(order == 7 && node == 1, "final largest node");
    kani::cover!(availability == 0, "exhausted bitmap");
    kani::cover!(availability == u8::MAX, "every order available");
}

#[kani::proof]
#[kani::unwind(10)]
fn buddy_set_exact() {
    let (order, node, offset) = spec::coordinate();
    let bit = spec::START[order] + node;
    let words: [u64; 8] = kani::any();
    let mut page = spec::page(words);
    let before = spec::copied(&page);
    unsafe { set_free(&mut page, offset, order); }
    let mut expected = words;
    expected[bit / 64] |= 1 << (bit % 64);
    spec::effects(&before, &page, expected);
    kani::cover!(spec::word_summary(words) == 0 && order == 7 && node == 1, "set last forest bit");
    kani::cover!(words[bit / 64] & (1 << (bit % 64)) != 0, "setting an existing bit");
}

#[kani::proof]
#[kani::unwind(10)]
fn buddy_clear_exact() {
    let (order, node, offset) = spec::coordinate();
    let bit = spec::START[order] + node;
    let words: [u64; 8] = kani::any();
    let mut page = spec::page(words);
    let before = spec::copied(&page);
    unsafe { clear_free(&mut page, offset, order); }
    let mut expected = words;
    expected[bit / 64] &= !(1 << (bit % 64));
    spec::effects(&before, &page, expected);
    kani::cover!(order <= 2 && words[bit / 64] != 0 && expected[bit / 64] == 0,
        "clear last bit of full-word order");
    kani::cover!(order == 3 && expected[7] & 0x0000_ffff_0000_0000 != 0,
        "clear shared word while another order survives");
    kani::cover!(words[bit / 64] & (1 << (bit % 64)) == 0, "clearing an absent bit");
}

#[kani::proof]
#[kani::unwind(10)]
fn buddy_roundtrip() {
    let (order, node, offset) = spec::coordinate();
    let bit = spec::START[order] + node;
    let words: [u64; 8] = kani::any();
    let mut page = spec::page(words);
    let before = spec::copied(&page);
    if words[bit / 64] & (1 << (bit % 64)) == 0 {
        unsafe { set_free(&mut page, offset, order); clear_free(&mut page, offset, order); }
    } else {
        unsafe { clear_free(&mut page, offset, order); set_free(&mut page, offset, order); }
    }
    spec::effects(&before, &page, words);
}
