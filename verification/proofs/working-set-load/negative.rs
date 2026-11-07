#[kani::proof]
#[kani::unwind(16)]
fn returned_error_does_not_undo_victim_publication() {
    let cache=world(u64::MAX,17,[0;24],false);
    let mut state=cache.state.replace(State::default());
    state.fifo.pop_front();
    let _pin=Rc::clone(state.segments.get(&8).unwrap());
    let recycled=cache.evict_selected(&mut state,0).unwrap();
    assert!(matches!(cache.refill_selected(16,&mut state,Some(recycled),true),Err(Error::Refill)),"NEGATIVE_REACHES_REFILL_ERROR");
    assert!(cache.memory.borrow().bytes[1]==0,"NEGATIVE_LOAD_ERROR_UNDOES_VICTIM_WRITE");
}
