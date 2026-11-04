// Executes the unchanged contiguous production selection/split/counter block.
// The runner extracts it into proof_acquire_metadata; no helper is stubbed.
use super::*;
mod spec { include!("buddy_support.rs"); }

fn request(page: &PageHeader) -> (usize, usize) {
    let order: u8 = kani::any();
    let selected: u8 = kani::any();
    kani::assume(order < 8 && selected < 8 && selected >= order);
    kani::assume(page.available & (1 << selected) != 0);
    // Independent least-admissible-order characterization, not a call to the
    // production trailing-zero/mask expressions.
    for level in 0..8 {
        if level >= order as usize && level < selected as usize {
            kani::assume(page.available & (1 << level) == 0);
        }
    }
    kani::assume(page.live_spans < u16::MAX);
    (order as usize, selected as usize)
}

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
fn acquire_metadata_exact() {
    let words: [u64; 8] = kani::any();
    let mut page = spec::page(words);
    let mut before = spec::copied(&page);
    let (order, selected) = request(&page);
    let offset = unsafe { proof_acquire_metadata(&mut page, order) };
    let width = 256usize << selected;
    assert!(offset % width == 0 && offset + width <= 65536);
    let selected_bit = spec::START[selected] + offset / width;
    assert!(words[selected_bit / 64] & (1 << (selected_bit % 64)) != 0);
    // The selected node is also the first node at the selected order. This
    // arbitrary earlier node quantifies the complete level without 256 unrolls.
    let earlier: u8 = kani::any();
    if (earlier as usize) < offset / width {
        assert!(!free_at(words, selected, (earlier as usize) << selected));
    }
    let mut expected = words;
    expected[selected_bit / 64] &= !(1 << (selected_bit % 64));
    for level in 0..8 {
        if level >= order && level < selected {
            let bit = spec::START[level] + offset / (256usize << level) + 1;
            expected[bit / 64] |= 1 << (bit % 64);
        }
    }
    assert!(page.live_spans == before.live_spans + 1);
    before.live_spans += 1;
    spec::effects(&before, &page, expected);
    kani::cover!(order == 0 && selected == 7, "all seven split levels");
    kani::cover!(order == 7 && selected == 7, "largest order without splitting");
    kani::cover!(offset == 65280, "last smallest node selected");
}

#[kani::proof]
#[kani::unwind(10)]
fn acquire_pointwise_free_conservation() {
    let words: [u64; 8] = kani::any();
    let mut page = spec::page(words);
    let (order, selected) = request(&page);
    let cell: u8 = kani::any();
    let count = ancestors(words, cell as usize);
    // Local projection of the free-forest invariant. No live/reserved coverage
    // or reachable allocator history is assumed or claimed by this property.
    kani::assume(count <= 1);
    let offset = unsafe { proof_acquire_metadata(&mut page, order) };
    let first = offset / 256;
    let acquired = (cell as usize) >= first && (cell as usize) < first + (1 << order);
    let after = ancestors(page.free, cell as usize);
    assert!(after + usize::from(acquired) == count);
    assert!(after <= 1);
    kani::cover!(order == 0 && selected == 7 && acquired, "acquired cell loses its sole free owner");
    kani::cover!(order == 0 && selected == 7 && !acquired && after == 1,
        "split sibling retains its free owner");
    kani::cover!(count == 0 && after == 0, "unrelated occupied cell unchanged");
}
