// One complete concrete seven-level source path, not a general release proof.
use super::*;
mod spec { include!("buddy_support.rs"); }

#[kani::proof]
#[kani::unwind(10)]
fn upper_half_seven_level_coalesce_witness() {
    let words = [0, 0, 2, 0, 0, 2, 1 << 33,
        (1 << 17) | (1 << 41) | (1 << 53) | (1 << 59)];
    let mut page = spec::page(words);
    let before = spec::copied(&page);
    let (offset, order) = unsafe { proof_release_metadata(&mut page, 32768, 0) };
    assert!(offset == 32768 && order == 7);
    spec::effects(&before, &page, [0, 0, 0, 0, 0, 0, 0, 1 << 61]);
    kani::cover!(page.available == 128 && page.nonempty_words == 128,
        "seven siblings become the single upper half-page free node");
}
