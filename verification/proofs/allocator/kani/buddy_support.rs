// Independent packed-forest oracle for the fixed production page geometry.
use super::*;

const _: () = {
    assert!(usize::BITS == 64);
    assert!(PAGE == 65_536 && MIN_BLOCK == 256 && ORDERS == 8);
    assert!(TREE_WORDS == 8 && TREE_BITS == 510);
};

// Consecutive binary-forest levels contain 256, 128, ..., 2 nodes. The final
// two bits are padding; all other bits denote one specific aligned extent.
pub(super) const START: [usize; 8] = [0, 256, 384, 448, 480, 496, 504, 508];

pub(super) fn word_summary(words: [u64; 8]) -> u8 {
    u8::from(words[0] != 0)
        | (u8::from(words[1] != 0) << 1)
        | (u8::from(words[2] != 0) << 2)
        | (u8::from(words[3] != 0) << 3)
        | (u8::from(words[4] != 0) << 4)
        | (u8::from(words[5] != 0) << 5)
        | (u8::from(words[6] != 0) << 6)
        | (u8::from(words[7] != 0) << 7)
}

pub(super) fn order_summary(words: [u64; 8]) -> u8 {
    u8::from(words[0] | words[1] | words[2] | words[3] != 0)
        | (u8::from(words[4] | words[5] != 0) << 1)
        | (u8::from(words[6] != 0) << 2)
        | (u8::from(words[7] & 0x0000_0000_ffff_ffff != 0) << 3)
        | (u8::from(words[7] & 0x0000_ffff_0000_0000 != 0) << 4)
        | (u8::from(words[7] & 0x00ff_0000_0000_0000 != 0) << 5)
        | (u8::from(words[7] & 0x0f00_0000_0000_0000 != 0) << 6)
        | (u8::from(words[7] & 0x3000_0000_0000_0000 != 0) << 7)
}

pub(super) fn page(words: [u64; 8]) -> PageHeader {
    PageHeader {
        // These links are never dereferenced by set_free/clear_free. Arbitrary
        // integer-derived raw values exercise framing, not pointer provenance.
        previous: kani::any::<usize>() as *mut PageHeader,
        next: kani::any::<usize>() as *mut PageHeader,
        free: words,
        live_spans: kani::any(),
        available: order_summary(words),
        nonempty_words: word_summary(words),
        band: kani::any(),
    }
}

pub(super) fn coordinate() -> (usize, usize, usize) {
    let order: u8 = kani::any();
    let node: u8 = kani::any();
    kani::assume(order < 8);
    kani::assume((node as usize) < (256usize >> order));
    let offset = node as usize * (256usize << order);
    (order as usize, node as usize, offset)
}

pub(super) fn effects(before: &PageHeader, after: &PageHeader, words: [u64; 8]) {
    for word in 0..8 {
        assert!(after.free[word] == words[word]);
    }
    assert!(after.nonempty_words == word_summary(words));
    assert!(after.available == order_summary(words));
    assert!(after.previous == before.previous && after.next == before.next);
    assert!(after.live_spans == before.live_spans && after.band == before.band);
}

pub(super) fn copied(page: &PageHeader) -> PageHeader {
    PageHeader {
        previous: page.previous,
        next: page.next,
        free: page.free,
        live_spans: page.live_spans,
        available: page.available,
        nonempty_words: page.nonempty_words,
        band: page.band,
    }
}
