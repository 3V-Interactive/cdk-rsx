#[kani::proof]
#[kani::unwind(4)]
fn negative_moved_key_retires_with_old_source(){
 let key:u8=kani::any();let (_,_,drops)=move_index_only(key);
 kani::cover!(key==255,"false source retirement claim follows actual owning key movement");
 assert!(drops==1,"NEGATIVE_CONTROL_NESTED_KEY_RETIRED");
}
#[kani::proof]
#[kani::unwind(2)]
fn negative_checked_target_drop_is_omitted(){
 let value:u8=kani::any();let drops=retire_target(value);
 kani::cover!(value==255,"false target-drop omission claim follows actual typed owner retirement");
 assert!(drops==0,"NEGATIVE_CONTROL_NESTED_TARGET_DROP");
}
