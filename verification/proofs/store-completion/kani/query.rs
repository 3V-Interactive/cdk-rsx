#[kani::proof]
#[kani::unwind(4)]
fn actual_public_query_natural_cleanup() {
    let scalar: u8 = kani::any();
    let ordinary_error: bool = kani::any();
    query_completion(scalar, ordinary_error);
    kani::cover!(scalar == 255 && ordinary_error, "ordinary Err query naturally destroys the maximum snapshot");
    kani::cover!(scalar == 0 && !ordinary_error, "successful query naturally destroys the minimum snapshot");
}
