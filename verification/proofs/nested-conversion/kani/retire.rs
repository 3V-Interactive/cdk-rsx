#[kani::proof]
#[kani::unwind(4)]
fn checked_pending_target_retires_real_nonunit_owner(){
 let value:u8=kani::any();retire_target(value);
 kani::cover!(value==255,"maximum initialized target Box reaches checked typed pending retirement");
}
