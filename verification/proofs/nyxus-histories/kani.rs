use super::*;

fn words_equal(a: &[u64; TREE_WORDS], b: &[u64; TREE_WORDS]) -> bool {
    a[0] == b[0] && a[1] == b[1] && a[2] == b[2] && a[3] == b[3]
        && a[4] == b[4] && a[5] == b[5] && a[6] == b[6] && a[7] == b[7]
}

fn counter_pair(seed: u16, free: [u64; TREE_WORDS], available: u8, nonempty_words: u8, band: u8) -> (u16, u16) {
    let old = seed % u16::MAX;
    let mut header = PageHeader { previous: ptr::null_mut(), next: ptr::null_mut(),
        free, live_spans: old, available, nonempty_words, band };
    unsafe { issue_counter(&mut header); }
    assert!(header.live_spans == old + 1, "source issue increments one actual owned header");
    assert!(words_equal(&header.free, &free) && header.available == available && header.nonempty_words == nonempty_words && header.band == band);
    assert!(header.previous.is_null() && header.next.is_null());
    unsafe { return_counter(&mut header); }
    assert!(header.live_spans == old, "source return consumes one count increment");
    assert!(words_equal(&header.free, &free) && header.available == available && header.nonempty_words == nonempty_words && header.band == band);
    assert!(header.previous.is_null() && header.next.is_null());
    (old, header.live_spans)
}

#[kani::proof] #[kani::unwind(4)]
fn counter_native() {
    let (old, observed) = counter_pair(kani::any(), kani::any(), kani::any(), kani::any(), kani::any());
    assert!(observed == old);
    kani::cover!(old == 0, "zero header count roundtrip");
    kani::cover!(old == u16::MAX - 1, "maximum valid header increment roundtrip");
}

#[kani::proof] #[kani::unwind(4)]
fn counter_negative() {
    let (old, observed) = counter_pair(kani::any(), kani::any(), kani::any(), kani::any(), kani::any());
    kani::cover!(old == 0, "zero count completes before negative");
    kani::cover!(old == u16::MAX - 1, "maximum count completes before negative");
    assert!(observed == old + 1, "NEGATIVE_CONTROL_NYXUS_HISTORY_COUNTER");
}
