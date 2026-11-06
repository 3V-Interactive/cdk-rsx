#[kani::proof]
#[kani::unwind(66)]
fn negative_repeated_mark_loses_dirty_identity() {
    let (mut index,mut left,right)=local_seed([0;64],[0;64],false);
    selected_mark_dirty(&mut index,&mut left,0,8,16);selected_mark_dirty(&mut index,&mut left,0,24,32);
    kani::cover!(coherent_core(&index,Some(&left),Some(&right),None),"repeated mark reaches coherent dirty identity control");
    assert!(index.dirty.is_empty(),"NEGATIVE_CONTROL_HYLIX_DIRTY_IDENTITY_LOST");
}
#[kani::proof]
#[kani::unwind(66)]
fn negative_nonlast_remove_keeps_old_moved_position() {
    let (mut index,left,right)=local_seed([0;64],[0;64],true);
    let victim=left;selected_remove_dirty(&mut index,0,&victim,|id| { assert!(id==512); &right });
    kani::cover!(index.dirty.as_slice()==[512],"non-last removal reaches moved-position control");
    assert!(right.dirty_position.get()==1,"NEGATIVE_CONTROL_HYLIX_MOVED_POSITION_STALE");
}
#[kani::proof]
#[kani::unwind(66)]
fn negative_nonlast_remove_changes_pinned_neighbor() {
    let (mut index,left,right)=local_seed([0;64],[0x1122334455667788;64],true);
    let pin=Rc::clone(&right);let bytes=pin.bytes();let before=bytes[7];
    let victim=left;selected_remove_dirty(&mut index,0,&victim,|id| { assert!(id==512); &right });
    kani::cover!(Rc::strong_count(&pin)==2,"pinned moved resident reaches payload frame control");
    assert!(bytes[7]!=before,"NEGATIVE_CONTROL_HYLIX_PINNED_NEIGHBOR_CHANGED");
}
