#[kani::proof]
#[kani::unwind(40)]
fn actual_emitted_restore_publishes_only_after_callback_success() {
    let fail:bool=kani::any();
    reset(fail,true);
    let result=__cdk_rsx_restore_root();
    kani::cover!(fail && result.is_err(),"late callback error is reachable after app installation");
    kani::cover!(!fail && result.is_ok(),"successful target publication is reachable");
    assert!(APP.get(),"CALLBACK_INSTALLED_APP");
    assert!(result.is_err()==fail,"CALLBACK_RESULT_PROPAGATES");
    assert!(PUBLISHED.get()==!fail,"TARGET_PUBLISHED_IFF_CALLBACK_SUCCESS");
    assert!(TRACE.get()==if fail {12} else {1214},"ADMISSION_CALLBACK_RECHECK_PUBLICATION_ORDER");
}
#[kani::proof]
#[kani::unwind(40)]
fn negative_callback_error_publishes_target() {
    reset(true,true);
    assert!(__cdk_rsx_restore_root().is_err());
    assert!(PUBLISHED.get(),"NEGATIVE_CALLBACK_ERROR_PUBLISHED");
}
#[kani::proof]
#[kani::unwind(40)]
fn negative_emitted_restore_discards_callback_error() {
    reset(true,true);
    let result=__cdk_rsx_restore_root();
    assert!(APP.get(),"BODY_CALLBACK_INSTALLED_APP");
    assert!(result.is_err(),"NEGATIVE_EMITTED_RESTORE_LOST_CALLBACK_ERROR");
}
