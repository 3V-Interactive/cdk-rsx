#[kani::proof]
#[kani::unwind(4)]
fn actual_child_commit_rewrites_target_pending_destructor(){
 let value:u8=kani::any();commit_target(value);
 kani::cover!(value==255,"maximum target payload survives actual child commit and typed pending retirement");
}
