use super::*;

#[kani::proof]
// Keep a checked bound for the ordinary word-owner construction; no default
// safety or unwinding assertion is disabled.
#[kani::unwind(66)]
fn actual_segment_dirty_union_empty_and_clear() {
    let first: usize = kani::any();
    let first_end: usize = kani::any();
    let next: usize = kani::any();
    let next_end: usize = kani::any();
    let position: usize = kani::any();
    kani::assume(first <= first_end && first_end <= 512);
    kani::assume(next <= next_end && next_end <= 512);
    let original: [u64; 64] = kani::any();
    let mut segment = Segment {
        buffer: Buffer::Scoped(original.to_vec()),
        dirty_start: Cell::new(usize::MAX), dirty_end: Cell::new(0),
        dirty_position: Cell::new(position),
    };
    let base = segment.buffer.pointer();
    segment.mark(first, first_end);
    segment.mark(next, next_end);
    let expected = if first == first_end {
        if next == next_end { None } else { Some((next, next_end)) }
    } else if next == next_end { Some((first, first_end)) }
    else { Some((if first < next { first } else { next },
                 if first_end > next_end { first_end } else { next_end })) };
    assert!(segment.range() == expected);
    assert!(segment.dirty_position.get() == position);
    assert!(segment.buffer.pointer() == base && segment.buffer.len() == 512);
    let query: u8 = kani::any();
    kani::assume(query < 64);
    match &mut segment.buffer {
        Buffer::Scoped(words) => assert!(words[query as usize] == original[query as usize]),
        Buffer::Pooled { .. } => unreachable!(),
    }
    kani::cover!(first == first_end && next == next_end && expected.is_none(),
                 "empty edits never dirty an initially clean segment");
    kani::cover!(first == 8 && first_end == 12 && next == 32 && next_end == 40,
                 "disjoint edits coalesce into one bounding interval");
    kani::cover!(first == 0 && first_end == 512 && next == next_end,
                 "empty edit preserves an already dirty complete segment");
    segment.clear_dirty();
    assert!(segment.range().is_none());
    assert!(segment.dirty_start.get() == usize::MAX && segment.dirty_end.get() == 0);
    assert!(segment.dirty_position.get() == position && segment.buffer.pointer() == base);
}
