fn left_rotation<const K:usize,const V:usize>(leaf:bool) {
    let mut parent=node::<K,V>(1,false); children::<K,V>(&mut parent,&[2,3]);
    let minimum=Map::<W<K>,W<V>>::DEGREE-1;
    let left=node::<K,V>(minimum+1,leaf); let right=node::<K,V>(minimum,leaf);
    let outside=node::<K,V>(1,true);
    let before_parent=parent.clone(); let before_left=left.clone();
    let before_right=right.clone(); let before_outside=outside.clone();
    let mut image=Image::fresh(parent.clone(),left,right.clone(),outside);
    let (block,after)=Map::<W<K>,W<V>>::strengthen_child(&mut image,Block::id(1),&mut parent,1,right).unwrap();
    let saved_left=image.nodes[1].as_ref().unwrap();
    assert!(((block)==(Block::id(3))),"ROTATE_RETURNS_ORIGINAL_CHILD");
    assert!((((saved_left.count,after.count,parent.count))==((minimum,minimum+1,1))),"ROTATE_COUNTS");
    assert!(((key::<K,V>(&after,0))==(key::<K,V>(&before_parent,0))),"ROTATE_PARENT_KEY_DOWN");
    assert!(((value::<K,V>(&after,0))==(value::<K,V>(&before_parent,0))),"ROTATE_PARENT_VALUE_DOWN");
    {let i=probe(minimum);
        assert!(((key::<K,V>(&after,i+1))==(key::<K,V>(&before_right,i))),"ROTATE_OLD_KEY_SHIFTED");
        assert!(((value::<K,V>(&after,i+1))==(value::<K,V>(&before_right,i))),"ROTATE_OLD_VALUE_SHIFTED");
        assert!(((key::<K,V>(saved_left,i))==(key::<K,V>(&before_left,i))),"ROTATE_LEFT_KEY_FRAME");
        assert!(((value::<K,V>(saved_left,i))==(value::<K,V>(&before_left,i))),"ROTATE_LEFT_VALUE_FRAME");
    }
    assert!(((key::<K,V>(&parent,0))==(key::<K,V>(&before_left,minimum))),"ROTATE_LEFT_KEY_UP");
    assert!(((value::<K,V>(&parent,0))==(value::<K,V>(&before_left,minimum))),"ROTATE_LEFT_VALUE_UP");
    if !leaf {
        assert!(((child::<K,V>(&after,0))==(child::<K,V>(&before_left,minimum+1))),"ROTATE_LAST_CHILD_TRANSFER");
        {let i=probe(minimum+1);
            assert!(((child::<K,V>(&after,i+1))==(child::<K,V>(&before_right,i))),"ROTATE_OLD_CHILD_SHIFTED");
            assert!(((child::<K,V>(saved_left,i))==(child::<K,V>(&before_left,i))),"ROTATE_LEFT_CHILD_FRAME");
        }
    }
    assert!(((&after.bytes[2..8])==(&before_right.bytes[2..8])),"ROTATE_CHILD_HEADER_FRAME");
    assert!(((&parent.bytes[2..8])==(&before_parent.bytes[2..8])),"ROTATE_PARENT_HEADER_FRAME");
    let exterior=probe(before_outside.bytes.len());
    assert!(((image.nodes[3].as_ref().unwrap().bytes[exterior])==(before_outside.bytes[exterior])),"ROTATE_EXTERIOR_FRAME");
    assert!(((&saved_left.bytes[2..8])==(&before_left.bytes[2..8])),"ROTATE_LEFT_HEADER_FRAME");
    let at=probe(after.bytes.len());
    assert!(((image.nodes[2].as_ref().unwrap().bytes[at])==(after.bytes[at])),"ROTATE_CHILD_PUBLISHED_IMAGE");
    let at=probe(parent.bytes.len());
    assert!(((image.nodes[0].as_ref().unwrap().bytes[at])==(parent.bytes[at])),"ROTATE_PARENT_PUBLISHED_IMAGE");
    let at=probe(2);
    assert!(((child::<K,V>(&parent,at))==(child::<K,V>(&before_parent,at))),"ROTATE_PARENT_CHILDREN_FRAME");
    assert!(((image.released)==([false;4])),"ROTATE_RELEASES_NO_NODE");
}
fn merge_collapse<const K:usize,const V:usize>(leaf:bool,index:usize) {
    let mut parent=node::<K,V>(1,false); children::<K,V>(&mut parent,&[2,3]);
    let minimum=Map::<W<K>,W<V>>::DEGREE-1;
    let left=node::<K,V>(minimum,leaf); let right=node::<K,V>(minimum,leaf);
    let outside=node::<K,V>(1,true);
    let before_parent=parent.clone(); let before_left=left.clone(); let before_right=right.clone();
    let before_outside=outside.clone();
    let selected=if index==0 {left.clone()}else{right.clone()};
    let mut image=Image::fresh(parent.clone(),left,right,outside);
    let (block,after)=Map::<W<K>,W<V>>::strengthen_child(&mut image,Block::id(1),&mut parent,index,selected).unwrap();
    let mut map=Map::<W<K>,W<V>>{root:Block::id(1),len:(minimum*2+1) as u64,marker:PhantomData};
    // A supplied leaf-miss relation removes no row; this calls the actual
    // collapse body after the actual strengthen/merge has emptied the root.
    map.collapse_root(&mut image,&parent).unwrap();
    assert!(((block)==(Block::id(2))),"MERGE_RETURNS_LEFT_BLOCK");
    assert!((((parent.count,after.count))==((0,minimum*2+1))),"MERGE_COUNTS");
    assert!((((map.root,map.len))==((Block::id(2),(minimum*2+1) as u64))),"COLLAPSE_PRESERVES_MISS_LENGTH");
    {let i=probe(minimum);
        assert!(((key::<K,V>(&after,i))==(key::<K,V>(&before_left,i))),"MERGE_LEFT_KEY");
        assert!(((value::<K,V>(&after,i))==(value::<K,V>(&before_left,i))),"MERGE_LEFT_VALUE");
        assert!(((key::<K,V>(&after,minimum+1+i))==(key::<K,V>(&before_right,i))),"MERGE_RIGHT_KEY");
        assert!(((value::<K,V>(&after,minimum+1+i))==(value::<K,V>(&before_right,i))),"MERGE_RIGHT_VALUE");
    }
    assert!(((key::<K,V>(&after,minimum))==(key::<K,V>(&before_parent,0))),"MERGE_SEPARATOR_KEY");
    assert!(((value::<K,V>(&after,minimum))==(value::<K,V>(&before_parent,0))),"MERGE_SEPARATOR_VALUE");
    if !leaf {
        {let i=probe(minimum+1);
            assert!(((child::<K,V>(&after,i))==(child::<K,V>(&before_left,i))),"MERGE_LEFT_CHILD");
            assert!(((child::<K,V>(&after,minimum+1+i))==(child::<K,V>(&before_right,i))),"MERGE_RIGHT_CHILD");
        }
    }
    assert!(((&after.bytes[2..8])==(&before_left.bytes[2..8])),"MERGE_HEADER_FRAME");
    assert!(((image.released)==([true,false,true,false])),"MERGE_COLLAPSE_EXACT_RELEASES");
    assert!(image.nodes[0].is_none() && image.nodes[2].is_none(),"MERGE_COLLAPSE_REMOVES_RETIRED_NODES");
    let at=probe(after.bytes.len());
    assert!(((image.nodes[1].as_ref().unwrap().bytes[at])==(after.bytes[at])),"MERGE_PUBLISHES_EXACT_BYTES");
    let at=probe(before_outside.bytes.len());
    assert!(((image.nodes[3].as_ref().unwrap().bytes[at])==(before_outside.bytes[at])),"MERGE_EXTERIOR_FRAME");
}

#[cfg_attr(kani,kani::proof)]
#[cfg_attr(kani,kani::unwind(1024))]
fn rotation_branch_wide() {left_rotation::<2,3>(false);}
#[cfg_attr(kani,kani::proof)]
#[cfg_attr(kani,kani::unwind(1024))]
fn rotation_leaf_zero_value() {left_rotation::<3,0>(true);}
#[cfg_attr(kani,kani::proof)]
#[cfg_attr(kani,kani::unwind(1024))]
fn merge_branch_right_collapse() {merge_collapse::<2,3>(false,0);}
#[cfg_attr(kani,kani::proof)]
#[cfg_attr(kani,kani::unwind(1024))]
fn merge_branch_left_collapse() {merge_collapse::<3,0>(false,1);}
#[cfg_attr(kani,kani::proof)]
#[cfg_attr(kani,kani::unwind(1024))]
fn merge_leaf_collapse() {merge_collapse::<2,3>(true,0);}

#[cfg_attr(kani,kani::proof)]
#[cfg_attr(kani,kani::unwind(1024))]
fn reachable_branch_rotation() {
    let mut parent=node::<2,3>(1,false); children::<2,3>(&mut parent,&[2,3]);
    let left=node::<2,3>(16,false); let right=node::<2,3>(15,false); let exterior=node::<2,3>(1,true);
    let mut image=Image::fresh(parent.clone(),left,right.clone(),exterior);
    let (_,child)=Map::<W<2>,W<3>>::strengthen_child(&mut image,Block::id(1),&mut parent,1,right).unwrap();
    #[cfg(kani)] kani::cover!(child.count==16 && parent.count==1,"REACHABLE_BRANCH_ROTATION");
}

fn main() {
    rotation_branch_wide(); rotation_leaf_zero_value(); merge_branch_right_collapse();
    merge_branch_left_collapse(); merge_leaf_collapse(); reachable_branch_rotation();
}
