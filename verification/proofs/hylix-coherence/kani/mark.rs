#[kani::proof]
#[kani::unwind(66)]
fn actual_repeated_mark_preserves_unique_resident_dirty_index() {
    let first:[u64;64]=kani::any();let second:[u64;64]=kani::any();
    let mut state=resident_seed(first,second,false);
    let a:u16=kani::any();let b:u16=kani::any();let c:u16=kani::any();let d:u16=kani::any();
    kani::assume(a<b && b<=512 && c<=d && d<=512);
    let query:u8=kani::any();kani::assume(query<64);
    let p0=state.segments[&0].buffer.pointer();let p1=state.segments[&512].buffer.pointer();
    assert!(coherent(&state,None) && state.dirty.is_empty());
    state.mark_dirty(0,512,512);
    assert!(coherent(&state,None) && state.dirty.is_empty());
    state.mark_dirty(0,a as usize,b as usize);
    state.mark_dirty(0,c as usize,d as usize);
    let expected=if c==d {(a as usize,b as usize)} else {(a.min(c) as usize,b.max(d) as usize)};
    assert!(state.dirty.as_slice()==[0] && state.segments[&0].dirty_position.get()==0);
    assert!(state.segments[&0].range()==Some(expected));
    assert!(coherent(&state,None));
    state.mark_dirty(512,24,32);state.mark_dirty(512,40,40);
    assert!(state.dirty.as_slice()==[0,512] && state.segments[&512].dirty_position.get()==1);
    assert!(state.segments[&512].range()==Some((24,32)) && coherent(&state,None));
    assert!(state.segments[&0].buffer.pointer()==p0 && state.segments[&512].buffer.pointer()==p1);
    assert!(Rc::strong_count(&state.segments[&0])==1 && Rc::strong_count(&state.segments[&512])==1);
    if let (Buffer::Scoped(left),Buffer::Scoped(right))=(&state.segments[&0].buffer,&state.segments[&512].buffer) {
        assert!(left[query as usize]==first[query as usize] && right[query as usize]==second[query as usize]);
    } else { unreachable!(); }
    kani::cover!(a==0 && b==512 && c==d,"full dirty span plus repeated empty mark keeps one identity");
    kani::cover!(a==8 && b==16 && c==32 && d==40 && state.dirty.len()==2,"repeated and distinct resident marks remain unique");
}
