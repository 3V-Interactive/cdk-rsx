// Actual byte transport is checked at an arbitrary in-bounds row/child point.
// Every payload byte is independently symbolic. No output image is assumed.
fn opening<const K:usize,const V:usize>(leaf:bool,index:usize) {
    let neighbor=neighbor(); let outside=*neighbor;
    let old=Map::<W<K>,W<V>>::DEGREE-1;
    let mut changed=node::<K,V>(old,leaf); let before=changed.clone();
    Map::<W<K>,W<V>>::open_entry(&mut changed,index);
    assert!((changed.count==old+1 && changed.leaf==leaf),"OPEN_SHAPE");
    assert!((changed.bytes.len()==Map::<W<K>,W<V>>::encoded_size(old+1,leaf)),"OPEN_EXACT_LENGTH");
    assert!((changed.bytes[0]==(old+1) as u8 && changed.bytes[1]==0),"OPEN_COUNT_HEADER");
    let q=probe(old); let moved=if q<index {q}else{q+1};
    assert!(((key::<K,V>(&changed,moved)==key::<K,V>(&before,q))),"OPEN_ALL_OLD_KEYS");
    assert!(((value::<K,V>(&changed,moved)==value::<K,V>(&before,q))),"OPEN_ALL_OLD_VALUES");
    if !leaf {
        let q=probe(old+1); let moved=if q<=index {q}else{q+1};
        assert!(((child::<K,V>(&changed,moved)==child::<K,V>(&before,q))),"OPEN_ALL_OLD_CHILDREN");
    }
    let header=2+probe(6);
    assert!((changed.bytes[header]==before.bytes[header]),"OPEN_HEADER_FRAME");
    let q=probe(16);
    assert!(neighbor[q]==outside[q],"OPEN_NEIGHBOR_FRAME");
}
fn closing<const K:usize,const V:usize>(old:usize,leaf:bool,index:usize,removed_child:usize) {
    let neighbor=neighbor(); let outside=*neighbor;
    let mut changed=node::<K,V>(old,leaf); let before=changed.clone();
    Map::<W<K>,W<V>>::close_entry(&mut changed,index,removed_child);
    assert!((changed.count==old-1 && changed.leaf==leaf),"CLOSE_SHAPE");
    assert!((changed.bytes.len()==Map::<W<K>,W<V>>::encoded_size(old-1,leaf)),"CLOSE_EXACT_LENGTH");
    assert!((changed.bytes[0]==(old-1) as u8 && changed.bytes[1]==0),"CLOSE_COUNT_HEADER");
    if old>1 {
        let q=probe(old-1); let source=if q<index {q}else{q+1};
        assert!(((key::<K,V>(&changed,q)==key::<K,V>(&before,source))),"CLOSE_ALL_SURVIVING_KEYS");
        assert!(((value::<K,V>(&changed,q)==value::<K,V>(&before,source))),"CLOSE_ALL_SURVIVING_VALUES");
    }
    if !leaf {
        let q=probe(old); let source=if q<removed_child {q}else{q+1};
        assert!(((child::<K,V>(&changed,q)==child::<K,V>(&before,source))),"CLOSE_ALL_SURVIVING_CHILDREN");
    }
    let header=2+probe(6);
    assert!((changed.bytes[header]==before.bytes[header]),"CLOSE_HEADER_FRAME");
    let q=probe(16);
    assert!(neighbor[q]==outside[q],"CLOSE_NEIGHBOR_FRAME");
}
#[cfg_attr(kani,kani::proof)]
#[cfg_attr(kani,kani::unwind(1024))]
fn open_branch_front_wide() {opening::<2,3>(false,0);}
#[cfg_attr(kani,kani::proof)]
#[cfg_attr(kani,kani::unwind(1024))]
fn open_branch_middle_zero() {opening::<3,0>(false,7);}
#[cfg_attr(kani,kani::proof)]
#[cfg_attr(kani,kani::unwind(1024))]
fn open_leaf_end_zero() {opening::<3,0>(true,15);}
#[cfg_attr(kani,kani::proof)]
#[cfg_attr(kani,kani::unwind(1024))]
fn close_branch_last_wide() {closing::<2,3>(16,false,15,16);}
#[cfg_attr(kani,kani::proof)]
#[cfg_attr(kani,kani::unwind(1024))]
fn close_branch_front_zero() {closing::<3,0>(16,false,0,0);}
#[cfg_attr(kani,kani::proof)]
#[cfg_attr(kani,kani::unwind(1024))]
fn close_empty_parent_branch() {closing::<2,3>(1,false,0,1);}
#[cfg_attr(kani,kani::proof)]
#[cfg_attr(kani,kani::unwind(1024))]
fn phase_reachable() {
    let mut changed=node::<2,3>(15,false);
    Map::<W<2>,W<3>>::open_entry(&mut changed,0);
    assert!((changed.count==16),"PHASE_REACHABLE_COUNT");
    #[cfg(kani)] kani::cover!(changed.count==16,"REACHABLE_OPEN_PHASE");
}
fn main() {}
