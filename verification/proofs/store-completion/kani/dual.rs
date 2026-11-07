#[kani::proof]
#[kani::unwind(4)]
fn actual_dual_erased_owner_cleanup() {
    let scalar: u8 = kani::any();
    dual_cleanup(scalar);
    kani::cover!(scalar == 255, "maximum row reaches both erased owner destructors");
}
