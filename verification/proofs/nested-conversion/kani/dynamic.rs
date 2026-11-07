#[kani::proof]
#[kani::unwind(4)]
fn actual_dynamic_target_dispatch_research(){
 let value:u8=kani::any();dynamic_join(value);
 kani::cover!(value==255,"original dynamic pending target dispatch reaches maximum payload");
}
