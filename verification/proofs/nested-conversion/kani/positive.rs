#[kani::proof]
#[kani::unwind(36)]
fn actual_child_map_adopts_the_exact_owning_index(){
 let value:u8=kani::any();let key:u8=kani::any();
 adopt_index(value,key);
 kani::cover!(value==255 && key==255,"maximum owning key and parent value reach actual ChildMap adoption");
}
