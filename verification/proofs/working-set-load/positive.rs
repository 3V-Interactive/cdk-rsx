#[kani::proof]
#[kani::unwind(16)]
fn failed_recycled_refill_preserves_pinned_dirty_neighbor() {
    let victim:u64=kani::any();let neighbor:u64=kani::any();let backing:[u8;24]=kani::any();
    let reverse:bool=kani::any();let cache=world(victim,neighbor,backing,reverse);
    let mut state=cache.state.replace(State::default());
    let pin=Rc::clone(state.segments.get(&8).unwrap());
    let lent=pin.bytes();let address=lent.as_ptr();let q=(kani::any::<u8>()&7) as usize;let byte=lent[q];
    let view=cache.view().unwrap();
    let result=cache.load_into(&mut state,16);
    assert!(matches!(result,Err(Error::Refill)),"LOAD_RETURNS_REFILL_FAILURE");
    assert!(state.segments.len()==1 && state.segments.get(&0).is_none() && state.segments.get(&16).is_none(),"LOAD_ERROR_HAS_NO_VICTIM_OR_TARGET");
    assert!(state.fifo.len()==1 && state.fifo[0]==8,"LOAD_ERROR_FIFO_MATCHES_RESIDENTS");
    assert!(state.dirty.len()==1 && state.dirty[0]==8 && pin.dirty_position.get()==0,"LOAD_ERROR_REPAIRS_DIRTY_INVERSE");
    assert!(pin.range()==Some((2,7)),"LOAD_ERROR_PRESERVES_NEIGHBOR_DIRTY_RANGE");
    assert!(lent.as_ptr()==address && lent[q]==byte,"LOAD_ERROR_PRESERVES_PINNED_PAYLOAD");
    assert!(Rc::strong_count(&pin)==2,"LOAD_ERROR_PRESERVES_NEIGHBOR_PIN_COUNT");
    assert!(cache.views.get()==1,"LOAD_ERROR_PRESERVES_ACTIVE_VIEW");
    let memory=cache.memory.borrow();let v=victim.to_le_bytes();let at=(kani::any::<u8>()%24) as usize;
    assert!(memory.writes==1,"LOAD_ERROR_FOLLOWS_EXACT_VICTIM_WRITE");
    assert!(memory.bytes[at]==if (1..4).contains(&at){v[at]}else{backing[at]},"LOAD_ERROR_BACKING_FRAME_AND_PUBLICATION");
    kani::cover!(matches!(result,Err(Error::Refill)) && memory.writes==1,"SELECTED_EVICTION_DERIVES_FAILED_REFILL_PREDECESSOR");
    kani::cover!(reverse && matches!(result,Err(Error::Refill)),"FIFO_ROTATES_LIVE_PIN_BEFORE_SELECTING_VICTIM");
    kani::cover!(!reverse && matches!(result,Err(Error::Refill)),"FIFO_SELECTS_UNPINNED_FRONT_DIRECTLY");
    drop(memory);drop(state);drop(view);
}

#[kani::proof]
#[kani::unwind(16)]
fn failed_refill_retry_and_finish_publishes_surviving_dirty_bytes() {
    let victim:u64=kani::any();let neighbor:u64=kani::any();let backing:[u8;24]=kani::any();
    let mut cache=world(victim,neighbor,backing,true);
    let mut state=cache.state.replace(State::default());
    let pin=Rc::clone(state.segments.get(&8).unwrap());
    let view=cache.view().unwrap();
    assert!(matches!(cache.load_into(&mut state,16),Err(Error::Refill)),"RETRY_STARTS_AFTER_REFILL_FAILURE");
    let loaded=cache.load_into(&mut state,16).unwrap();
    let q=(kani::any::<u8>()&7) as usize;
    assert!(loaded.bytes()[q]==backing[16+q],"RETRY_READS_EXACT_TARGET_BYTES");
    assert!(loaded.range().is_none(),"RETRY_TARGET_IS_CLEAN");
    assert!(pin.bytes()[q]==neighbor.to_le_bytes()[q],"RETRY_PRESERVES_LIVE_NEIGHBOR_BYTES");
    assert!(state.segments.len()==2 && state.fifo.len()==2 && state.fifo[0]==8 && state.fifo[1]==16,"RETRY_REPUBLISHES_ONE_RESIDENT");
    assert!(state.segments.get(&0).is_none() && Rc::ptr_eq(state.segments.get(&8).unwrap(),&pin) && Rc::ptr_eq(state.segments.get(&16).unwrap(),&loaded),"RETRY_MAP_NAMES_EXACT_SEGMENT_OWNERS");
    assert!(state.dirty.len()==1 && state.dirty[0]==8 && pin.dirty_position.get()==0,"RETRY_PRESERVES_DIRTY_MEMBERSHIP_AND_INVERSE");
    drop(loaded);drop(pin);drop(view);
    *cache.state.get_mut()=state;
    assert!(cache.views.get()==0,"FINISH_FOLLOWS_NATURAL_VIEW_RELEASE");
    assert!(cache.finish()==Ok(()),"FINISH_COMPLETES_AFTER_RETRY");
    assert!(!cache.active.get() && !cache.writable.get() && cache.state.borrow().dirty.is_empty(),"FINISH_CLEARS_FRAME_AND_DIRTY_TRACKING");
    assert!(cache.state.borrow().segments.get(&8).unwrap().range().is_none() && cache.state.borrow().segments.get(&16).unwrap().range().is_none(),"FINISH_LEAVES_BOTH_RESIDENTS_CLEAN");
    let v=victim.to_le_bytes();let n=neighbor.to_le_bytes();let at=(kani::any::<u8>()%24) as usize;
    let memory=cache.memory.borrow();
    assert!(memory.writes==2,"FINISH_WRITES_ONLY_VICTIM_AND_DIRTY_NEIGHBOR");
    assert!(memory.bytes[at]==if (1..4).contains(&at){v[at]}else if (10..15).contains(&at){n[at-8]}else{backing[at]},"FINISH_COMPLETE_BACKING_RELATION");
    kani::cover!(memory.writes==2,"FAILED_REFILL_RETRY_FINISH_HISTORY_REACHABLE");
}

#[kani::proof]
#[kani::unwind(16)]
fn all_pinned_refill_is_uncached_and_frames_both_live_views() {
    let first:u64=kani::any();let second:u64=kani::any();let backing:[u8;24]=kani::any();
    let reverse:bool=kani::any();let cache=world(first,second,backing,reverse);
    cache.memory.borrow().fail.set(false);
    let mut state=cache.state.replace(State::default());
    let pin_a=Rc::clone(state.segments.get(&0).unwrap());
    let pin_b=Rc::clone(state.segments.get(&8).unwrap());
    let view_a=cache.view().unwrap();let view_b=cache.view().unwrap();
    let lent_a=pin_a.bytes();let lent_b=pin_b.bytes();let pa=lent_a.as_ptr();let pb=lent_b.as_ptr();
    let q=(kani::any::<u8>()&7) as usize;
    let loaded=cache.load_into(&mut state,16).unwrap();
    assert!(loaded.bytes()[q]==backing[16+q] && loaded.range().is_none(),"PINNED_READ_INITIALIZES_CLEAN_TARGET");
    assert!(Rc::strong_count(&loaded)==1 && state.segments.get(&16).is_none(),"PINNED_READ_REFUSES_CACHE_ADMISSION");
    assert!(state.segments.len()==2 && Rc::ptr_eq(state.segments.get(&0).unwrap(),&pin_a) && Rc::ptr_eq(state.segments.get(&8).unwrap(),&pin_b),"PINNED_READ_PRESERVES_EXACT_RESIDENT_OWNERS");
    assert!(state.fifo.len()==2 && state.fifo[0]==if reverse{8}else{0} && state.fifo[1]==if reverse{0}else{8},"PINNED_READ_RESTORES_COMPLETE_FIFO_ROTATION");
    assert!(state.dirty.len()==2 && state.dirty[0]==0 && state.dirty[1]==8 && pin_a.dirty_position.get()==0 && pin_b.dirty_position.get()==1,"PINNED_READ_FRAMES_DIRTY_INVERSES");
    assert!(pin_a.range()==Some((1,4)) && pin_b.range()==Some((2,7)),"PINNED_READ_FRAMES_DIRTY_RANGES");
    assert!(lent_a.as_ptr()==pa && lent_b.as_ptr()==pb && lent_a[q]==first.to_le_bytes()[q] && lent_b[q]==second.to_le_bytes()[q],"PINNED_READ_PRESERVES_BOTH_LIVE_BYTE_VIEWS");
    assert!(Rc::strong_count(&pin_a)==2 && Rc::strong_count(&pin_b)==2 && cache.views.get()==2,"PINNED_READ_FRAMES_RCS_AND_VIEW_COUNT");
    assert!(cache.memory.borrow().writes==0,"PINNED_READ_DOES_NOT_PUBLISH_DIRTY_RESIDENTS");
    let at=(kani::any::<u8>()%24) as usize;
    assert!(cache.memory.borrow().bytes[at]==backing[at],"PINNED_READ_FRAMES_ENTIRE_BACKING");
    kani::cover!(cache.views.get()==2 && Rc::strong_count(&loaded)==1,"ALL_PINNED_ROTATION_REACHES_UNCACHED_READ");
    drop(loaded);drop(pin_a);drop(pin_b);drop(view_a);drop(view_b);
    assert!(cache.views.get()==0 && state.segments.len()==2,"PINNED_READ_DROPS_SCRATCH_AND_RELEASES_VIEWS");
}

#[kani::proof]
#[kani::unwind(16)]
fn all_pinned_failed_refill_retries_without_cache_admission() {
    let first:u64=kani::any();let second:u64=kani::any();let backing:[u8;24]=kani::any();
    let cache=world(first,second,backing,true);
    let mut state=cache.state.replace(State::default());
    let pin_a=Rc::clone(state.segments.get(&0).unwrap());let pin_b=Rc::clone(state.segments.get(&8).unwrap());
    let view_a=cache.view().unwrap();let view_b=cache.view().unwrap();
    let lent_a=pin_a.bytes();let lent_b=pin_b.bytes();let pa=lent_a.as_ptr();let pb=lent_b.as_ptr();
    let failed=cache.load_into(&mut state,16);
    assert!(matches!(failed,Err(Error::Refill)),"PINNED_RETRY_STARTS_WITH_PARTIAL_READ_ERROR");
    assert!(state.segments.len()==2 && state.segments.get(&16).is_none() && state.fifo[0]==8 && state.fifo[1]==0,"PINNED_ERROR_RETAINS_RESIDENTS_AND_FIFO");
    let loaded=cache.load_into(&mut state,16).unwrap();let q=(kani::any::<u8>()&7) as usize;
    assert!(loaded.bytes()[q]==backing[16+q] && loaded.range().is_none() && Rc::strong_count(&loaded)==1,"PINNED_RETRY_OVERWRITES_FULL_SCRATCH_WITHOUT_RETAINING");
    assert!(lent_a.as_ptr()==pa && lent_b.as_ptr()==pb && lent_a[q]==first.to_le_bytes()[q] && lent_b[q]==second.to_le_bytes()[q],"PINNED_ERROR_AND_RETRY_FRAME_BOTH_LIVE_SLICES");
    assert!(state.segments.len()==2 && state.segments.get(&16).is_none() && Rc::ptr_eq(state.segments.get(&0).unwrap(),&pin_a) && Rc::ptr_eq(state.segments.get(&8).unwrap(),&pin_b),"PINNED_RETRY_KEEPS_EXACT_RESIDENT_OWNERS");
    assert!(state.fifo.len()==2 && state.fifo[0]==8 && state.fifo[1]==0 && state.dirty.len()==2 && state.dirty[0]==0 && state.dirty[1]==8,"PINNED_RETRY_PRESERVES_FIFO_AND_DIRTY_TRACKING");
    assert!(pin_a.dirty_position.get()==0 && pin_b.dirty_position.get()==1 && pin_a.range()==Some((1,4)) && pin_b.range()==Some((2,7)),"PINNED_RETRY_PRESERVES_DIRTY_INVERSES_AND_RANGES");
    assert!(cache.views.get()==2 && cache.memory.borrow().writes==0,"PINNED_RETRY_PRESERVES_VIEWS_WITHOUT_WRITES");
    let at=(kani::any::<u8>()%24) as usize;
    assert!(cache.memory.borrow().bytes[at]==backing[at],"PINNED_RETRY_PRESERVES_BACKING_BYTES");
    kani::cover!(matches!(failed,Err(Error::Refill)) && loaded.bytes()[q]==backing[16+q],"ALL_PINNED_ERROR_RETRY_HISTORY_REACHABLE");
    drop(loaded);drop(pin_a);drop(pin_b);drop(view_a);drop(view_b);
    assert!(cache.views.get()==0,"PINNED_RETRY_NATURALLY_RELEASES_VIEWS");
}
