use super::*;
#[kani::proof]
#[kani::unwind(20)]
fn negative_later_edit_replaces_prior_dirty_interval() {
    let segment = Segment {
        buffer: Buffer::Scoped(vec![0; 64]), dirty_start: Cell::new(usize::MAX),
        dirty_end: Cell::new(0), dirty_position: Cell::new(0),
    };
    segment.mark(8, 12);
    segment.mark(32, 40);
    assert!(segment.range() == Some((32, 40)), "NEGATIVE_CONTROL_HYLIX_PRIOR_DIRTY_RANGE_LOST");
}
