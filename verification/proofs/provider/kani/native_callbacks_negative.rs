#[kani::proof]
#[kani::unwind(10)]
fn negative_actual_callback_admits_runtime() {
    let image = fixture();
    image.with_retained_region(|cap| {
        assert!(cap.get(2 * PAGE..2 * PAGE + 1).is_some(),
                "NEGATIVE_CONTROL_NATIVE_CALLBACK_RUNTIME_ADMITTED");
        Ok(())
    }).unwrap();
}
#[kani::proof]
#[kani::unwind(10)]
fn negative_actual_callback_admits_control() {
    let mut image = fixture();
    image.with_retained_region_mut(|mut cap| {
        assert!(cap.get_mut(ROOT_BYTES..ROOT_BYTES + 1).is_some(),
                "NEGATIVE_CONTROL_NATIVE_CALLBACK_CONTROL_ADMITTED");
        Ok(())
    }).unwrap();
}
#[kani::proof]
#[kani::unwind(10)]
fn negative_actual_callback_changes_neighbor() {
    let mut image = fixture();
    image.with_retained_region_mut(|mut cap| {
        cap.get_mut(PAGE..PAGE + 1).unwrap()[0] = 0x17;
        Ok(())
    }).unwrap();
    assert!(image.bytes[2 * PAGE] != INITIAL,
            "NEGATIVE_CONTROL_NATIVE_CALLBACK_RUNTIME_NEIGHBOR_CHANGED");
}

#[kani::proof]
#[kani::unwind(10)]
fn negative_actual_callback_admits_free_hole() {
    let image = fixture();
    image.with_retained_region(|cap| {
        assert!(cap.get(4 * PAGE..4 * PAGE + 1).is_some(),
                "NEGATIVE_CONTROL_NATIVE_CALLBACK_FREE_HOLE_ADMITTED");
        Ok(())
    }).unwrap();
}
