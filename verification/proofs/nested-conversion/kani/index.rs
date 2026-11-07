#[kani::proof]
#[kani::unwind(4)]
fn actual_post_owner_checks_move_exact_key_allocation(){
 let key:u8=kani::any();move_index_only(key);
 kani::cover!(key==255,"maximum owning key survives actual post-owner index transfer");
}
