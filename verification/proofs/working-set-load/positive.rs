#[kani::proof]
#[kani::unwind(16)]
fn failed_recycled_refill_preserves_pinned_dirty_neighbor() {
    let victim:u64=kani::any();let neighbor:u64=kani::any();let backing:[u8;24]=kani::any();
    let cache=world(victim,neighbor,backing,false);
    let mut state=cache.state.replace(State::default());
    assert!(state.fifo.pop_front()==Some(0),"SELECTED_VICTIM_LEFT_FIFO");
    let pin=Rc::clone(state.segments.get(&8).unwrap());
    let lent=pin.bytes();let address=lent.as_ptr();let q=(kani::any::<u8>()&7) as usize;let byte=lent[q];
    let view=View(&cache.views);
    let recycled=cache.evict_selected(&mut state,0).unwrap();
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
    let mut cache=world(victim,neighbor,backing,false);
    let mut state=cache.state.replace(State::default());
    assert!(state.fifo.pop_front()==Some(0),"RETRY_SELECTED_VICTIM_LEFT_FIFO");
    let pin=Rc::clone(state.segments.get(&8).unwrap());
    let view=View(&cache.views);
    let recycled=cache.evict_selected(&mut state,0).unwrap();
    assert!(matches!(cache.refill_selected(16,&mut state,Some(recycled),true),Err(Error::Refill)),"RETRY_STARTS_AFTER_REFILL_FAILURE");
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
