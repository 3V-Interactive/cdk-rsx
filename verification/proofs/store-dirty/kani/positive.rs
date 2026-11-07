#[kani::proof]
#[kani::unwind(4)]
fn actual_public_write_guard_decodes_miss_and_holds_native_loan(){
    let value:u8=kani::any();let (dirty,reads)=guard_miss(value);
    assert!(!dirty && reads==1,"completed guarded edit flushes once after one actual miss decode");
    kani::cover!(value==255,"maximum guarded edit and native-loan history is reachable");
}
