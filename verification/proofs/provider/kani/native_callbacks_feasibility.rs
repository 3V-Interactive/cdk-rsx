// Diagnostic isolation only. These harnesses do not grant a capability law.
#[kani::proof]
#[kani::unwind(10)]
fn actual_native_initialization_frontend() {
    let image = actual_fixture();
    assert!(image.sparse && image.bytes.len() == IMAGE_BYTES);
}

#[kani::proof]
#[kani::unwind(10)]
fn actual_native_bounds_frontend() {
    let image = fixture();
    assert!(image.bounds().contains(PAGE..PAGE + 1));
    assert!(!image.bounds().contains(2 * PAGE..2 * PAGE + 1));
}
