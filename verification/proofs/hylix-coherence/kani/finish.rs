#[kani::proof]
#[kani::unwind(66)]
fn actual_finish_writes_each_admitted_interval_once_and_clears_dirty() {
    let mut first=[0u64;64];first[1]=kani::any();let mut second=[0u64;64];second[3]=kani::any();
    let state=resident_seed(first,second,true);assert!(coherent(&state,None));
    let p0=state.segments[&0].buffer.pointer();let p1=state.segments[&512].buffer.pointer();
    let mut working=working_seed(state,None);
    assert!(working.finish().is_ok());
    let state=working.state.borrow();let image=working.memory.borrow();
    assert!(image.count==2 && image.writes==[(536,8),(8,8)]);
    assert!(state.dirty.is_empty() && coherent(&state,None));
    assert!(state.segments[&0].range().is_none() && state.segments[&512].range().is_none());
    assert!(!working.active() && !working.writable() && working.views.get()==0);
    assert!(state.segments.len()==2 && state.segments[&0].buffer.pointer()==p0 && state.segments[&512].buffer.pointer()==p1);
    assert!(Rc::strong_count(&state.segments[&0])==1 && Rc::strong_count(&state.segments[&512])==1);
    let q:u16=kani::any();kani::assume(q<1024);let q=q as usize;
    if let (Buffer::Scoped(left),Buffer::Scoped(right))=(&state.segments[&0].buffer,&state.segments[&512].buffer) {
        assert!(left[q%64]==first[q%64] && right[q%64]==second[q%64]);
    } else { unreachable!(); }
    let expected=if (8..16).contains(&q) {state.segments[&0].bytes()[q]}
        else if (536..544).contains(&q) {state.segments[&512].bytes()[q-512]} else {0};
    assert!(image.bytes[q]==expected);
    kani::cover!(q==8 && image.bytes[q]!=0,"first admitted dirty interval is published");
    kani::cover!(q==543 && image.bytes[q]!=0,"second dirty interval tail is published once");
    kani::cover!(q==1023 && image.bytes[q]==0,"unrelated provider tail is framed");
}
