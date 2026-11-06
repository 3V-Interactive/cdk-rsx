#[kani::proof]
#[kani::unwind(66)]
fn selected_repeated_mark_preserves_unique_resident_dirty_index() {
    let first:[u64;64]=kani::any();let second:[u64;64]=kani::any();
    let (mut index,mut left,right)=local_seed(first,second,false);
    let mut right=right;
    let a:u16=kani::any();let b:u16=kani::any();let c:u16=kani::any();let d:u16=kani::any();
    kani::assume(a<b && b<=512 && c<=d && d<=512);
    let query:u8=kani::any();kani::assume(query<64);
    let p0=left.buffer.pointer();let p1=right.buffer.pointer();
    assert!(coherent_core(&index,Some(&left),Some(&right),None) && index.dirty.is_empty());
    selected_mark_dirty(&mut index,&mut left,0,512,512);
    assert!(coherent_core(&index,Some(&left),Some(&right),None) && index.dirty.is_empty());
    selected_mark_dirty(&mut index,&mut left,0,a as usize,b as usize);
    selected_mark_dirty(&mut index,&mut left,0,c as usize,d as usize);
    let expected=if c==d {(a as usize,b as usize)} else {(a.min(c) as usize,b.max(d) as usize)};
    assert!(index.dirty.as_slice()==[0] && left.dirty_position.get()==0);
    assert!(left.range()==Some(expected));
    assert!(coherent_core(&index,Some(&left),Some(&right),None));
    selected_mark_dirty(&mut index,&mut right,512,24,32);selected_mark_dirty(&mut index,&mut right,512,40,40);
    assert!(index.dirty.as_slice()==[0,512] && right.dirty_position.get()==1);
    assert!(right.range()==Some((24,32)) && coherent_core(&index,Some(&left),Some(&right),None));
    assert!(left.buffer.pointer()==p0 && right.buffer.pointer()==p1);
    assert!(Rc::strong_count(&left)==1 && Rc::strong_count(&right)==1);
    if let (Buffer::Scoped(left),Buffer::Scoped(right))=(&left.buffer,&right.buffer) {
        assert!(left[query as usize]==first[query as usize] && right[query as usize]==second[query as usize]);
    } else { unreachable!(); }
    kani::cover!(a==0 && b==512 && c==d,"full dirty span plus repeated empty mark keeps one identity");
    kani::cover!(a==8 && b==16 && c==32 && d==40 && index.dirty.len()==2,"repeated and distinct resident marks remain unique");
}
