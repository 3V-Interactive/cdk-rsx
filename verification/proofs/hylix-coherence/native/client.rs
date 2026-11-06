fn pending(a:u64,b:u64)->([u64;64],[u64;64]) {
    let mut left=[0;64];left[1]=a;let mut right=[0;64];right[3]=b;(left,right)
}
pub fn run() {
    let (first,second)=pending(0x3131313131313131,0x4747474747474747);
    let mut state=resident_seed(first,second,false);
    state.mark_dirty(0,8,16);state.mark_dirty(0,24,32);state.mark_dirty(512,24,32);
    assert!(coherent(&state,None) && state.dirty==[0,512]);
    let mut working=working_seed(state,None);
    let state=working.state.get_mut();
    let pin=Rc::clone(&state.segments[&512]);let bytes=pin.bytes();let pointer=bytes.as_ptr();
    let victim=state.segments.remove(&0).unwrap();
    assert!(!coherent(&state,None) && coherent(&state,Some((0,&victim))));
    // The actual eviction caller publishes the detached dirty interval before
    // removing its identity. This is the supplied caller-side handoff.
    let (start,end)=victim.range().unwrap();
    working.memory.get_mut().write(start as u64,&victim.bytes()[start..end]).unwrap();
    state.remove_dirty(0,&victim);
    assert!(state.dirty==[512] && pin.dirty_position.get()==0 && victim.range().is_none());
    assert!(bytes.as_ptr()==pointer && bytes[24..32]==[0x47;8] && Rc::strong_count(&pin)==2);
    drop(pin);drop(victim);
    working.finish().unwrap();
    assert!(working.state.borrow().dirty.is_empty() && working.memory.borrow().count==2);
    assert_eq!(working.memory.borrow().writes,[(8,24),(536,8)]);
    assert_eq!(&working.memory.borrow().bytes[8..16],&[0x31;8]);
    assert_eq!(&working.memory.borrow().bytes[536..544],&[0x47;8]);
    let mut working=working_seed(resident_seed(first,second,true),None);
    working.finish().unwrap();
    assert_eq!(working.memory.borrow().writes,[(536,8),(8,8)]);
    assert!(coherent(&working.state.borrow(),None) && working.state.borrow().dirty.is_empty());
    assert!(!working.active() && !working.writable());
    // The first write completes, the second partially writes then returns Err.
    // Actual finish must abort. The entire failed image is then abandoned.
    let mut failed=working_seed(resident_seed(first,second,true),Some(2));
    let outcome=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||failed.finish()));
    let payload=outcome.expect_err("provider mutation Err must abort finish");
    assert!(matches!(payload.downcast_ref::<Error>(),Some(Error::Bounds)));
    assert_eq!(&failed.memory.borrow().bytes[536..544],&[0x47;8]);
    assert_eq!(&failed.memory.borrow().bytes[8..16],&[0x31,0,0,0,0,0,0,0]);
    assert_eq!(failed.memory.borrow().count,2);drop(failed);
    println!("HYLIX_COHERENCE_NATIVE_OK");
}
