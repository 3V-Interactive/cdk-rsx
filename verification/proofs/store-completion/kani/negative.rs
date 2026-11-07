#[kani::proof]
#[kani::unwind(4)]
fn negative_read_context_stays_active() {
    let scalar: u8 = kani::any();
    let ordinary_error: bool = kani::any();
    let gone = read_context(scalar,ordinary_error);
    kani::cover!(scalar == 255 && ordinary_error, "false active claim follows actual ordinary Err cleanup");
    assert!(!gone, "NEGATIVE_CONTROL_STORE_COMPLETION_ACTIVE");
}

#[kani::proof]
#[kani::unwind(4)]
fn negative_provider_owner_survives() {
    let scalar: u8 = kani::any();
    let drops = dual_cleanup(scalar);
    kani::cover!(scalar == 255, "false provider lifetime claim follows actual dual owning cleanup");
    assert!(drops == 0, "NEGATIVE_CONTROL_STORE_COMPLETION_PROVIDER_DROP");
}
