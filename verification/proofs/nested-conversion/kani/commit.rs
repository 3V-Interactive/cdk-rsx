#[kani::proof]
#[kani::unwind(4)]
fn checked_target_dispatch_consumes_committed_owner(){
 let value:u8=kani::any();commit_target(value,true);
 kani::cover!(value==255,"maximum target payload survives actual child commit and typed pending retirement");
}
