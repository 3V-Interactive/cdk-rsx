#[kani::proof]
#[kani::unwind(4)]
fn actual_public_write_guard_decodes_miss_and_holds_native_loan(){
    let value: u8 = kani::any();
    let (dirty, reads) = guard_miss(value, keep_dirty);
    assert!(dirty && reads==1,"guarded edit stays dirty after one actual miss decode");
    kani::cover!(value==255,"maximum guarded edit and native-loan history is reachable");
}

#[kani::proof]
#[kani::unwind(4)]
fn actual_guarded_edit_joins_dirty_flush_and_clean_retry(){
    let value: u8 = kani::any();
    let (dirty, reads) = guard_miss(value, flush_after_guard);
    assert!(!dirty && reads==1,"source flush consumes the dirty guarded edit after one real miss decode");
    kani::cover!(value==255,"maximum actual guarded-edit flush is reachable");
}

#[kani::proof]
#[kani::unwind(4)]
fn actual_miss_error_releases_native_loan_and_allows_retry(){
    let value:u8=kani::any();failing_miss_and_retry(value);
    kani::cover!(value==255,"actual storage miss refusal and successful retry are reachable");
}
