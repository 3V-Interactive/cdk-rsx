#[kani::proof]
#[kani::unwind(16)]
fn returned_error_does_not_undo_victim_publication() {
    // Bytes outside the declared dirty ranges already match the backing.
    let cache=world(0x0000_0000_ffff_ff00,0,[0;24],false);
    let mut state=cache.state.replace(State::default());
    let _pin=Rc::clone(state.segments.get(&8).unwrap());
    let victim_key=select_victim(&mut state).unwrap();
    let recycled=cache.evict_selected(&mut state,victim_key).unwrap();
    assert!(matches!(cache.refill_selected(16,&mut state,Some(recycled),true),Err(Error::Refill)),"NEGATIVE_REACHES_REFILL_ERROR");
    assert!(cache.memory.borrow().bytes[1]==0,"NEGATIVE_LOAD_ERROR_UNDOES_VICTIM_WRITE");
}

#[kani::proof]
#[kani::unwind(16)]
fn pinned_fifo_front_cannot_be_the_evicted_victim() {
    let cache=world(17,29,[0;24],true);
    let mut state=cache.state.replace(State::default());
    let pin=Rc::clone(state.segments.get(&8).unwrap());
    let victim_key=select_victim(&mut state).unwrap();
    let recycled=cache.evict_selected(&mut state,victim_key).unwrap();
    assert!(matches!(cache.refill_selected(16,&mut state,Some(recycled),true),Err(Error::Refill)),"PIN_NEGATIVE_REACHES_REFILL_ERROR");
    assert!(pin.bytes()[0]==29,"PIN_NEGATIVE_KEEPING_LIVE_PAYLOAD");
    assert!(state.segments.get(&8).is_none(),"NEGATIVE_PINNED_FIFO_FRONT_EVICTED");
}

#[kani::proof]
#[kani::unwind(16)]
fn all_pinned_result_has_no_resident_slot() {
    let cache=world(17,29,[0;24],false);
    cache.memory.borrow().fail.set(false);
    let mut state=cache.state.replace(State::default());
    let pin_a=Rc::clone(state.segments.get(&0).unwrap());
    let pin_b=Rc::clone(state.segments.get(&8).unwrap());
    let victim=select_victim(&mut state);
    assert!(victim.is_none(),"ADMISSION_NEGATIVE_DERIVES_NO_VICTIM");
    let loaded=cache.refill_selected(16,&mut state,None,victim.is_some()).unwrap();
    assert!(Rc::strong_count(&loaded)==1 && pin_a.bytes()[0]==17 && pin_b.bytes()[0]==29,"ADMISSION_NEGATIVE_REACHES_UNCACHED_READ");
    assert!(state.segments.get(&16).is_some(),"NEGATIVE_ALL_PINNED_RESULT_IS_RESIDENT");
}
