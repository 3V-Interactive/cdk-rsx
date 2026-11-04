// Actual contiguous release coalescing/free-insertion source, with no stubs.
use super::*;
mod spec { include!("buddy_support.rs"); }

fn free_at(words: [u64; 8], level: usize, cell: usize) -> bool {
    let bit = spec::START[level] + (cell >> level);
    words[bit / 64] & (1 << (bit % 64)) != 0
}

fn ancestors(words: [u64; 8], cell: usize) -> usize {
    let mut count = 0;
    for level in 0..8 { count += usize::from(free_at(words, level, cell)); }
    count
}

#[kani::proof]
#[kani::unwind(10)]
fn release_metadata_exact() {
    let words: [u64; 8] = kani::any();
    let mut page = spec::page(words);
    let before = spec::copied(&page);
    let (order, _, offset) = spec::coordinate();
    let (start, end_order) = unsafe { proof_release_metadata(&mut page, offset, order) };
    assert!(end_order >= order && end_order < 8);
    let width = 256usize << end_order;
    assert!(start == (offset / width) * width && start + width <= 65536);
    let mut expected = words;
    for level in 0..8 {
        if level >= order && level < end_order {
            // At each consumed level the sibling of the original block's
            // ancestor was free in the input. Lower clears are different bits.
            let bit = spec::START[level] + ((offset / 256 >> level) ^ 1);
            assert!(words[bit / 64] & (1 << (bit % 64)) != 0);
            expected[bit / 64] &= !(1 << (bit % 64));
        }
    }
    if end_order < 7 {
        assert!(!free_at(words, end_order, (offset / 256) ^ (1 << end_order)));
    }
    let bit = spec::START[end_order] + start / width;
    expected[bit / 64] |= 1 << (bit % 64);
    spec::effects(&before, &page, expected);
    kani::cover!(order == 0 && end_order == 7, "all seven coalescing levels");
    kani::cover!(order == 0 && end_order == 0, "missing first buddy stops coalescing");
    kani::cover!(order == 7 && end_order == 7, "largest order inserted without a buddy test");
}

#[kani::proof]
#[kani::unwind(10)]
fn release_pointwise_free_conservation() {
    let words: [u64; 8] = kani::any();
    let mut page = spec::page(words);
    let (order, _, offset) = spec::coordinate();
    let cell: u8 = kani::any();
    let count = ancestors(words, cell as usize);
    let first = offset / 256;
    let released = (cell as usize) >= first && (cell as usize) < first + (1 << order);
    kani::assume(count <= 1);
    kani::assume(!released || count == 0);
    let (_, end_order) = unsafe { proof_release_metadata(&mut page, offset, order) };
    let after = ancestors(page.free, cell as usize);
    assert!(after == count + usize::from(released));
    assert!(after <= 1);
    kani::cover!(order == 0 && end_order == 7 && released, "released cell gains its free owner");
    kani::cover!(order == 0 && end_order == 7 && !released && after == 1,
        "coalesced sibling retains one free owner");
    kani::cover!(count == 0 && !released && after == 0, "unrelated occupied cell unchanged");
}
