#[kani::proof]
#[kani::unwind(36)]
fn actual_take_first_moves_owning_key_and_detaches_exact_child() {
    let value:u8=kani::any();let key=take(value);
    assert!(KEY_DROPS.get()==[0;2],"popped key owner remains live after Context loan ends");
    drop(key);assert!(KEY_DROPS.get()==[1,0],"caller drop retires only the returned key owner once");
    kani::cover!(value==255,"maximum payload take_first history is reachable");
}
#[kani::proof]
#[kani::unwind(36)]
fn actual_bounded_clear_detaches_exact_prefix_and_frames_sibling() {
    let value:u8=kani::any();let raw:u8=kani::any();let limit=(raw%4) as usize;let count=clear(value,limit);
    kani::cover!(limit==0 && count==0,"zero-limit populated clear is reachable");
    kani::cover!(limit==1 && count==1,"partial populated clear is reachable");
    kani::cover!(limit==3 && count==2,"clear stops at empty map below limit");
}
#[kani::proof]
#[kani::unwind(36)]
fn actual_borrow_refusal_preserves_populated_child_map() {
    let (directory,store)=backend::fixture_store(31,4);let scene=Scene::new(&store,91);
    let cx=std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    cx.fixture_transition(|scope|{
        let take=scene.map().fixture_shared(||scene.map().take_first(scope));
        assert!(matches!(take,Err(Error::Borrowed)),"take_first refuses a shared map borrow before popping");
        let clear=scene.map().fixture_shared(||scene.map().clear(scope,2));
        assert!(clear==Err(Error::Borrowed),"clear refuses a shared map borrow before popping");
        assert!(scene.map().len()==2 && cx.fixture_pending_len()==0 && KEY_DROPS.get()==[0;2],"both borrow refusals preserve owning map and pending state");
        for id in scene.ids {assert!(store.slot(id)?.parent==scene.owner && store.slot(id)?.state==backend::ATTACHED,"borrow refusal frames every directory edge");}
        scene.check_payloads(91);kani::cover!(scene.map().len()==2,"populated map borrow refusal is reachable");Ok(())
    }).unwrap();std::mem::forget(store);std::mem::forget(directory);
}
