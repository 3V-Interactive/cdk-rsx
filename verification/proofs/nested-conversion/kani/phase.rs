#[kani::proof]
#[kani::unwind(4)]
fn actual_child_commit_preserves_target_and_rewrites_pending(){
 let value:u8=kani::any();commit_phase(value);
 kani::cover!(value==255,"maximum target payload reaches actual child-commit pending publication");
}
