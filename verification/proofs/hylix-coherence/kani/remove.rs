#[kani::proof]
#[kani::unwind(66)]
fn selected_detached_nonlast_remove_frames_pinned_neighbor() {
    let first:[u64;64]=kani::any();let second:[u64;64]=kani::any();
    let (mut index,left,right)=local_seed(first,second,true);
    assert!(coherent_core(&index,Some(&left),Some(&right),None));
    let pin=Rc::clone(&right);
    let bytes=pin.bytes();let pointer=bytes.as_ptr();
    let q:u16=kani::any();kani::assume(q<512);let before=bytes[q as usize];
    // Supplied embedding: the actual map has already detached this owner.
    // Moving the Rc here models that handoff; map removal itself is native-only.
    let victim=left;
    let victim_pointer=victim.buffer.pointer();let victim_before=victim.bytes()[q as usize];
    assert!(!coherent_core(&index,None,Some(&right),None) && coherent_core(&index,None,Some(&right),Some((0,&victim))));
    selected_remove_dirty(&mut index,0,&victim,|id| { assert!(id==512); &pin });
    assert!(index.dirty.as_slice()==[512] && pin.dirty_position.get()==0);
    assert!(victim.range().is_none() && pin.range()==Some((24,32)));
    assert!(coherent_core(&index,None,Some(&right),None) && coherent_core(&index,None,Some(&right),Some((0,&victim))));
    assert!(bytes.as_ptr()==pointer && bytes[q as usize]==before);
    assert!(victim.buffer.pointer()==victim_pointer && victim.bytes()[q as usize]==victim_before);
    assert!(Rc::strong_count(&pin)==2 && Rc::strong_count(&victim)==1);
    kani::cover!(q==511 && index.dirty==[512],"non-last swap removal updates an independently pinned moved resident");
    drop(pin);
    let last=right;
    assert!(coherent_core(&index,None,None,Some((512,&last))));
    selected_remove_dirty(&mut index,512,&last,|_|unreachable!());
    assert!(index.dirty.is_empty() && last.range().is_none() && coherent_core(&index,None,None,None));
    kani::cover!(index.dirty.is_empty(),"last removal empties the dirty set after detached-victim handoff");
}
