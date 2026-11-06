#[kani::proof]
#[kani::unwind(66)]
fn actual_detached_nonlast_remove_frames_pinned_neighbor() {
    let first:[u64;64]=kani::any();let second:[u64;64]=kani::any();
    let mut state=resident_seed(first,second,true);
    assert!(coherent(&state,None));
    let pin=Rc::clone(&state.segments[&512]);
    let bytes=pin.bytes();let pointer=bytes.as_ptr();
    let q:u16=kani::any();kani::assume(q<512);let before=bytes[q as usize];
    // Actual load removes the victim before invoking remove_dirty. This is
    // that same std map transition, not a proof of complete eviction/refill.
    let victim=state.segments.remove(&0).expect("segment cache entry");
    let victim_pointer=victim.buffer.pointer();let victim_before=victim.bytes()[q as usize];
    assert!(!coherent(&state,None) && coherent(&state,Some((0,&victim))));
    state.remove_dirty(0,&victim);
    assert!(state.dirty.as_slice()==[512] && pin.dirty_position.get()==0);
    assert!(victim.range().is_none() && pin.range()==Some((24,32)));
    assert!(coherent(&state,None) && coherent(&state,Some((0,&victim))));
    assert!(bytes.as_ptr()==pointer && bytes[q as usize]==before);
    assert!(victim.buffer.pointer()==victim_pointer && victim.bytes()[q as usize]==victim_before);
    assert!(Rc::strong_count(&pin)==2 && Rc::strong_count(&victim)==1);
    assert!(state.segments.len()==1 && state.fifo.as_slices().0==[0,512]);
    kani::cover!(q==511 && state.dirty==[512],"non-last swap removal updates an independently pinned moved resident");
    drop(pin);
    let last=state.segments.remove(&512).unwrap();
    assert!(coherent(&state,Some((512,&last))));
    state.remove_dirty(512,&last);
    assert!(state.dirty.is_empty() && last.range().is_none() && coherent(&state,None));
    kani::cover!(state.segments.is_empty(),"last removal empties the dirty set after detached-victim handoff");
}
