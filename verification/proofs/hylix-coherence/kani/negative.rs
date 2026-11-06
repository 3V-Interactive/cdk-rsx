#[kani::proof]
#[kani::unwind(66)]
fn negative_repeated_mark_loses_dirty_identity() {
    let mut state=resident_seed([0;64],[0;64],false);
    state.mark_dirty(0,8,16);state.mark_dirty(0,24,32);
    kani::cover!(coherent(&state,None),"repeated mark reaches coherent dirty identity control");
    assert!(state.dirty.is_empty(),"NEGATIVE_CONTROL_HYLIX_DIRTY_IDENTITY_LOST");
}
#[kani::proof]
#[kani::unwind(66)]
fn negative_nonlast_remove_keeps_old_moved_position() {
    let mut state=resident_seed([0;64],[0;64],true);
    let victim=state.segments.remove(&0).unwrap();state.remove_dirty(0,&victim);
    kani::cover!(state.dirty.as_slice()==[512],"non-last removal reaches moved-position control");
    assert!(state.segments[&512].dirty_position.get()==1,"NEGATIVE_CONTROL_HYLIX_MOVED_POSITION_STALE");
}
#[kani::proof]
#[kani::unwind(66)]
fn negative_nonlast_remove_changes_pinned_neighbor() {
    let mut state=resident_seed([0;64],[0x1122334455667788;64],true);
    let pin=Rc::clone(&state.segments[&512]);let bytes=pin.bytes();let before=bytes[7];
    let victim=state.segments.remove(&0).unwrap();state.remove_dirty(0,&victim);
    kani::cover!(Rc::strong_count(&pin)==2,"pinned moved resident reaches payload frame control");
    assert!(bytes[7]!=before,"NEGATIVE_CONTROL_HYLIX_PINNED_NEIGHBOR_CHANGED");
}
