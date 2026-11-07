#[kani::proof]
#[kani::unwind(16)]
fn returned_error_does_not_undo_victim_publication() {
    let cache=world(u64::MAX,17,[0;24],false);
    let _pin=Rc::clone(cache.state.borrow().segments.get(&8).unwrap());
    assert!(matches!(cache.load(16),Err(Error::Refill)),"NEGATIVE_REACHES_REFILL_ERROR");
    assert!(cache.memory.borrow().bytes[1]==0,"NEGATIVE_LOAD_ERROR_UNDOES_VICTIM_WRITE");
}
