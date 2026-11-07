#[kani::proof]
#[kani::unwind(36)]
fn negative_cleared_child_remains_attached() {
    let count=clear(91,2);kani::cover!(count==2,"nonempty clear completes before the false retained-entry claim");
    assert!(count==0,"NEGATIVE_CONTROL_CHILDMAP_CLEARED_ATTACHED");
}
#[kani::proof]
#[kani::unwind(36)]
fn negative_returned_key_is_retired_before_caller_drop() {
    let key=take(91);kani::cover!(key.order==0,"returned owning key precedes the false premature-retirement claim");
    assert!(KEY_DROPS.get()[0]==1,"NEGATIVE_CONTROL_CHILDMAP_RETURNED_KEY_RETIRED");
    drop(key);
}
