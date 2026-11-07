#[kani::proof]
#[kani::unwind(16)]
fn failed_recycled_refill_preserves_pinned_dirty_neighbor() {
    let victim:u64=kani::any();let neighbor:u64=kani::any();let backing:[u8;24]=kani::any();
    let cache=world(victim,neighbor,backing,true);
    let mut state=cache.state.replace(State::default());
    let pin=Rc::clone(state.segments.get(&8).unwrap());
    let lent=pin.bytes();let address=lent.as_ptr();let q=(kani::any::<u8>()&7) as usize;let byte=lent[q];
    let view=cache.view().unwrap();
    let victim_key=select_victim(&mut state).unwrap();
    assert!(victim_key==0,"FIFO_PRODUCES_UNPINNED_VICTIM_FOR_REFILL");
    let recycled=cache.evict_selected(&mut state,victim_key).unwrap();
    let result=cache.refill_selected(16,&mut state,Some(recycled),true);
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
    let victim_key=select_victim(&mut state).unwrap();
    let recycled=cache.evict_selected(&mut state,victim_key).unwrap();
    assert!(matches!(cache.refill_selected(16,&mut state,Some(recycled),true),Err(Error::Refill)),"RETRY_STARTS_AFTER_REFILL_FAILURE");
    assert!(state.segments.len()<cache.config.max_segments && state.segments.get(&16).is_none(),"RETRY_DERIVES_UNDER_CAPACITY_MISS");
    let loaded=cache.refill_selected(16,&mut state,None,true).unwrap();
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
    let reverse=true;let cache=world(first,second,backing,reverse);
    cache.memory.borrow().fail.set(false);
    let mut state=cache.state.replace(State::default());
    let pin_a=Rc::clone(state.segments.get(&0).unwrap());
    let pin_b=Rc::clone(state.segments.get(&8).unwrap());
    let view_a=cache.view().unwrap();let view_b=cache.view().unwrap();
    let lent_a=pin_a.bytes();let lent_b=pin_b.bytes();let pa=lent_a.as_ptr();let pb=lent_b.as_ptr();
    let q=(kani::any::<u8>()&7) as usize;
    let victim=select_victim(&mut state);
    assert!(victim.is_none(),"ALL_PINNED_PRODUCER_REFUSES_EVICTION");
    let loaded=cache.refill_selected(16,&mut state,None,victim.is_some()).unwrap();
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
    let victim=select_victim(&mut state);
    assert!(victim.is_none(),"PINNED_FAILURE_DERIVES_NO_VICTIM");
    let failed=cache.refill_selected(16,&mut state,None,victim.is_some());
    assert!(matches!(failed,Err(Error::Refill)),"PINNED_RETRY_STARTS_WITH_PARTIAL_READ_ERROR");
    assert!(state.segments.len()==2 && state.segments.get(&16).is_none() && state.fifo[0]==8 && state.fifo[1]==0,"PINNED_ERROR_RETAINS_RESIDENTS_AND_FIFO");
    let victim=select_victim(&mut state);
    assert!(victim.is_none(),"PINNED_RETRY_DERIVES_NO_VICTIM");
    let loaded=cache.refill_selected(16,&mut state,None,victim.is_some()).unwrap();let q=(kani::any::<u8>()&7) as usize;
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

#[kani::proof]
#[kani::unwind(16)]
fn fifo_produces_the_unpinned_victim_and_preserves_live_neighbor() {
    let first:u64=kani::any();let second:u64=kani::any();let reverse:bool=kani::any();
    let cache=world(first,second,[0;24],reverse);let mut state=cache.state.replace(State::default());
    let pin=Rc::clone(state.segments.get(&8).unwrap());let view=cache.view().unwrap();
    let lent=pin.bytes();let address=lent.as_ptr();let q=(kani::any::<u8>()&7) as usize;
    let chosen=select_victim(&mut state);
    assert!(chosen==Some(0),"FIFO_SELECTS_ONLY_UNPINNED_RESIDENT");
    assert!(state.fifo.len()==1 && state.fifo[0]==8,"FIFO_REMOVES_EXACTLY_SELECTED_IDENTITY");
    assert!(state.segments.len()==2 && state.segments.get(&0).is_some() && Rc::ptr_eq(state.segments.get(&8).unwrap(),&pin),"FIFO_PRODUCER_RETAINS_BOTH_RESIDENT_OWNERS");
    assert!(Rc::strong_count(state.segments.get(&0).unwrap())==1 && Rc::strong_count(&pin)==2,"FIFO_RESULT_CARRIES_EXCLUSIVE_VICTIM_AND_LIVE_NEIGHBOR");
    assert!(state.dirty.len()==2 && state.dirty[0]==0 && state.dirty[1]==8 && pin.dirty_position.get()==1,"FIFO_PRODUCER_FRAMES_DIRTY_MEMBERSHIP_AND_INVERSE");
    assert!(pin.range()==Some((2,7)) && lent.as_ptr()==address && lent[q]==second.to_le_bytes()[q],"FIFO_PRODUCER_FRAMES_LIVE_PINNED_SLICE");
    assert!(state.segments.get(&0).unwrap().bytes()[q]==first.to_le_bytes()[q] && cache.views.get()==1 && cache.memory.borrow().writes==0,"FIFO_PRODUCER_FRAMES_VICTIM_BYTES_AND_OTHER_STATE");
    kani::cover!(reverse && chosen==Some(0),"FIFO_ROTATION_PRODUCES_VALID_SELECTED_EVICTION_INPUT");
    kani::cover!(!reverse && chosen==Some(0),"FIFO_FRONT_PRODUCES_VALID_SELECTED_EVICTION_INPUT");
    drop(pin);drop(view);
}

#[kani::proof]
#[kani::unwind(16)]
fn all_pinned_fifo_produces_no_victim_and_frames_owners() {
    let first:u64=kani::any();let second:u64=kani::any();let reverse:bool=kani::any();
    let cache=world(first,second,[0;24],reverse);let mut state=cache.state.replace(State::default());
    let a=Rc::clone(state.segments.get(&0).unwrap());let b=Rc::clone(state.segments.get(&8).unwrap());
    let va=cache.view().unwrap();let vb=cache.view().unwrap();let la=a.bytes();let lb=b.bytes();
    let pa=la.as_ptr();let pb=lb.as_ptr();let q=(kani::any::<u8>()&7) as usize;
    let chosen=select_victim(&mut state);
    assert!(chosen.is_none(),"ALL_PINNED_FIFO_DERIVES_NO_SELECTED_VICTIM");
    assert!(state.fifo.len()==2 && state.fifo[0]==if reverse{8}else{0} && state.fifo[1]==if reverse{0}else{8},"ALL_PINNED_FIFO_RESTORES_ORIGINAL_ORDER");
    assert!(state.segments.len()==2 && Rc::ptr_eq(state.segments.get(&0).unwrap(),&a) && Rc::ptr_eq(state.segments.get(&8).unwrap(),&b),"ALL_PINNED_FIFO_FRAMES_RESIDENT_OWNERS");
    assert!(Rc::strong_count(&a)==2 && Rc::strong_count(&b)==2 && cache.views.get()==2,"ALL_PINNED_FIFO_FRAMES_OWNER_AND_VIEW_COUNTS");
    assert!(state.dirty.len()==2 && state.dirty[0]==0 && state.dirty[1]==8 && a.dirty_position.get()==0 && b.dirty_position.get()==1,"ALL_PINNED_FIFO_FRAMES_DIRTY_INVERSES");
    assert!(a.range()==Some((1,4)) && b.range()==Some((2,7)) && la.as_ptr()==pa && lb.as_ptr()==pb && la[q]==first.to_le_bytes()[q] && lb[q]==second.to_le_bytes()[q],"ALL_PINNED_FIFO_FRAMES_BOTH_LIVE_SLICES");
    assert!(cache.memory.borrow().writes==0,"ALL_PINNED_FIFO_PRODUCER_HAS_NO_PUBLICATION");
    kani::cover!(reverse && chosen.is_none(),"ALL_PINNED_REVERSED_FIFO_COMPLETES_BOUNDED_SCAN");
    kani::cover!(!reverse && chosen.is_none(),"ALL_PINNED_FORWARD_FIFO_COMPLETES_BOUNDED_SCAN");
    drop(a);drop(b);drop(va);drop(vb);
}
