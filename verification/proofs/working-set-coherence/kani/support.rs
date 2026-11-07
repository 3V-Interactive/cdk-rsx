// Source cut: real HashMap, VecDeque, Vec, Rc, Cell, Segment and Buffer.
// The two resident keys have initialized eight-byte Scoped payloads. This
// exercises actual aliasing but makes no Pool/physical-image claim.
const FIRST: u64 = 0;
const SECOND: u64 = 512;

fn segment(word: u64) -> Rc<Segment> {
    Rc::new(Segment {
        buffer: Buffer::Scoped(vec![word]),
        dirty_start: Cell::new(usize::MAX),
        dirty_end: Cell::new(0),
        dirty_position: Cell::new(0),
    })
}

fn pair(first: u64, second: u64) -> State {
    let mut state = State::default();
    state.segments.insert(FIRST, segment(first));
    state.segments.insert(SECOND, segment(second));
    state.fifo.push_back(FIRST);
    state.fifo.push_back(SECOND);
    state
}

fn range(seed: u8) -> (usize, usize) {
    let start = (seed & 7) as usize;
    let end = start + 1 + ((seed >> 3) as usize % (8 - start));
    (start, end)
}

fn relation(state: &State) {
    assert_eq!(state.fifo.len(), 2, "resident FIFO cardinality");
    assert_eq!(state.fifo[0], FIRST, "resident FIFO first key");
    assert_eq!(state.fifo[1], SECOND, "resident FIFO second key");
    assert_eq!(state.segments.len(), 2, "resident map cardinality");
    assert!(state.dirty.len() <= 2, "dirty vector bounded by residents");
    for key in [FIRST, SECOND] {
        let segment = state.segments.get(&key).unwrap();
        let mut occurrences = 0;
        for (position, dirty) in state.dirty.iter().enumerate() {
            if *dirty == key {
                occurrences += 1;
                assert_eq!(segment.dirty_position.get(), position, "dirty inverse position");
            }
        }
        assert_eq!(occurrences, usize::from(segment.range().is_some()), "dirty membership is exact");
        if let Some((start, end)) = segment.range() {
            assert!(start < end && end <= 8, "dirty span is valid");
        }
    }
}
