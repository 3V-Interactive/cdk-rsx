#[cfg_attr(kani,kani::proof)]
#[cfg_attr(kani,kani::unwind(1024))]
fn old_first_child_does_not_stay_at_zero() {
    let mut parent=node::<2,3>(1,false); children::<2,3>(&mut parent,&[2,3]);
    let left=node::<2,3>(16,false); let right=node::<2,3>(15,false);
    let before=right.clone();
    let mut image=Image::fresh(parent.clone(),left,right.clone(),node::<2,3>(1,true));
    let (_,after)=Map::<W<2>,W<3>>::strengthen_child(&mut image,Block::id(1),&mut parent,1,right).unwrap();
    assert!(((child::<2,3>(&after,0))==(child::<2,3>(&before,0))),"NEGATIVE_ROTATION_FIRST_CHILD_STAYS_ZERO");
}
fn main() {}
