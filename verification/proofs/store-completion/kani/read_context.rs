#[kani::proof]
#[kani::unwind(4)]
fn actual_read_context_natural_completion() {
    let scalar: u8 = kani::any();
    let ordinary_error: bool = kani::any();
    read_context(scalar,ordinary_error);
    kani::cover!(scalar == 255 && ordinary_error, "maximum ordinary Err read reaches actual nonempty Context destruction");
    kani::cover!(scalar == 0 && !ordinary_error, "minimum successful read reaches actual nonempty Context destruction");
}
