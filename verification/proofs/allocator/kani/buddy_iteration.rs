// One unchanged production loop-body iteration; no high-level operation stub.
use super::*;
mod spec { include!("buddy_support.rs"); }

mod coverage { include!("../shared/coverage.rs"); }
fn free_count(words: [u64; 8], cell: usize) -> usize { coverage::free_count(words, cell) }

fn contains(first: usize, width: usize, cell: usize) -> bool {
    first <= cell && cell < first + width
}

#[kani::proof]
#[kani::unwind(10)]
fn coalesce_iteration_exact_effect() {
    let words: [u64; 8] = kani::any();
    let mut page = spec::page(words);
    let before = spec::copied(&page);
    let (order, node, offset) = spec::coordinate();
    kani::assume(order < 7);
    let buddy_bit = spec::START[order] + (node ^ 1);
    let present = words[buddy_bit / 64] & (1 << (buddy_bit % 64)) != 0;
    let result = unsafe { proof_coalesce_iteration(&mut page, offset, order) };
    let mut expected = words;
    if present {
        expected[buddy_bit / 64] &= !(1 << (buddy_bit % 64));
        let parent = (node / 2) * (512usize << order);
        assert!(result == Some((parent, order + 1)));
    } else {
        assert!(result.is_none());
    }
    spec::effects(&before, &page, expected);
    kani::cover!(order == 0 && present && node % 2 == 0, "minimum left child merges");
    kani::cover!(order == 0 && present && node % 2 == 1, "minimum right child merges");
    kani::cover!(order == 6 && present, "largest merging iteration");
    kani::cover!(order == 3 && !present, "missing buddy exits without mutation");
}

#[kani::proof]
#[kani::unwind(10)]
fn coalesce_iteration_free_pending_conservation() {
    let words: [u64; 8] = kani::any();
    let mut page = spec::page(words);
    let (order, node, offset) = spec::coordinate();
    kani::assume(order < 7);
    let cell: u8 = kani::any();
    let cell = cell as usize;
    let width = 1usize << order;
    let pending = contains(node * width, width, cell);
    let before_free = free_count(words, cell);
    // The per-cell projection of a real free/live/reserved/pending partition.
    kani::assume(before_free + usize::from(pending) <= 1);
    let result = unsafe { proof_coalesce_iteration(&mut page, offset, order) };
    let next_pending = match result {
        Some((start, next_order)) => contains(start / 256, 1 << next_order, cell),
        None => pending,
    };
    let after_free = free_count(page.free, cell);
    assert!(after_free + usize::from(next_pending) == before_free + usize::from(pending));
    assert!(after_free + usize::from(next_pending) <= 1);
    let buddy = contains((node ^ 1) * width, width, cell);
    kani::cover!(result.is_some() && pending, "pending cell stays exclusively pending");
    kani::cover!(result.is_some() && buddy, "free buddy cell transfers to pending");
    kani::cover!(result.is_some() && !pending && !buddy, "unrelated cell stays framed");
    kani::cover!(result.is_none(), "no-merge conservation is reachable");
}

#[kani::proof]
#[kani::unwind(10)]
fn initial_reserved_free_partition() {
    let cell: u8 = kani::any();
    let reserved = cell < 2;
    assert!(PAGE_HEADER == 512);
    assert!(free_count(INITIAL_FREE, cell as usize) + usize::from(reserved) == 1);
    assert!(INITIAL_FREE[7] & 0xc000_0000_0000_0000 == 0);
    kani::cover!(cell == 0, "first reserved cell");
    kani::cover!(cell == 1, "second reserved cell");
    kani::cover!(cell == 2, "first free cell");
    kani::cover!(cell == 255, "last free cell");
}

#[kani::proof]
#[kani::unwind(10)]
fn final_free_insertion_conservation() {
    let words: [u64; 8] = kani::any();
    let mut page = spec::page(words);
    let before = spec::copied(&page);
    let (order, node, offset) = spec::coordinate();
    let cell: u8 = kani::any();
    let cell = cell as usize;
    let pending = contains(node * (1 << order), 1 << order, cell);
    let before_free = free_count(words, cell);
    kani::assume(before_free + usize::from(pending) <= 1);
    unsafe { set_free(&mut page, offset, order) };
    let after_free = free_count(page.free, cell);
    assert!(after_free == before_free + usize::from(pending));
    assert!(after_free <= 1);
    let bit = spec::START[order] + node;
    let mut expected = words;
    expected[bit / 64] |= 1 << (bit % 64);
    spec::effects(&before, &page, expected);
    kani::cover!(order == 0 && pending, "minimum pending cell becomes free");
    kani::cover!(order == 7 && pending, "maximum pending cell becomes free");
    kani::cover!(!pending && before_free == 1, "unrelated free cell stays free");
}

#[kani::proof]
#[kani::unwind(10)]
fn coalesce_geometry_for_all_coordinates() {
    let (order, node, offset) = spec::coordinate();
    kani::assume(order < 7);
    let buddy = offset ^ block_bytes(order);
    let bit = spec::START[order] + (node ^ 1);
    let mut words = [0u64; 8];
    words[bit / 64] |= 1 << (bit % 64);
    let mut page = spec::page(words);
    let (parent, next_order) = unsafe { proof_coalesce_iteration(&mut page, offset, order) }.unwrap();
    assert!(buddy < PAGE && buddy % block_bytes(order) == 0);
    assert!(parent == offset.min(buddy) && next_order == order + 1);
    assert!(parent < PAGE && parent % block_bytes(next_order) == 0);
    assert!(parent <= offset && offset + block_bytes(order) <= parent + block_bytes(next_order));
    kani::cover!(order == 0 && node == 255, "last minimum node has an admitted parent");
    kani::cover!(order == 6 && node == 3, "last largest merging node has an admitted parent");
}
