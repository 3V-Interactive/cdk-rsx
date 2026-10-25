//! Actual-IC qualification of generated bound-field access.
pub mod child;
pub mod probe;
pub mod root;

#[cdk_rsx::query]
fn measure(nonce: u64) -> Vec<u64> {
    let _ = nonce;
    let before = cdk_rsx::api::performance_counter(0);
    let values = root::read(|probe| probe.values());
    let instructions = cdk_rsx::api::performance_counter(0) - before;
    std::iter::once(instructions).chain(values).collect()
}

#[cdk_rsx::query]
fn measure_dynamic(nonce: u64) -> Vec<u64> {
    let _ = nonce;
    let before = cdk_rsx::api::performance_counter(0);
    let values = root::read(|probe| probe.dynamic_values());
    let instructions = cdk_rsx::api::performance_counter(0) - before;
    std::iter::once(instructions).chain(values).collect()
}

#[cdk_rsx::query]
fn measure_scalar(nonce: u64, dynamic: bool) -> Vec<u64> {
    let _ = nonce;
    let (instructions, value) = if dynamic {
        let before = cdk_rsx::api::performance_counter(0);
        let value = root::read(|probe| probe.dynamic_scalar());
        let instructions = cdk_rsx::api::performance_counter(0) - before;
        (instructions, value)
    } else {
        let before = cdk_rsx::api::performance_counter(0);
        let value = root::read(|probe| probe.scalar());
        let instructions = cdk_rsx::api::performance_counter(0) - before;
        (instructions, value)
    };
    vec![instructions, value]
}

#[cdk_rsx::query]
fn measure_handle(nonce: u64, dynamic: bool) -> Vec<u64> {
    let _ = nonce;
    let instructions = if dynamic {
        let before = cdk_rsx::api::performance_counter(0);
        root::read(|probe| probe.dynamic_handle());
        cdk_rsx::api::performance_counter(0) - before
    } else {
        let before = cdk_rsx::api::performance_counter(0);
        root::read(|probe| probe.handle());
        cdk_rsx::api::performance_counter(0) - before
    };
    // Success marker, not a resource identity or a Cell payload value.
    vec![instructions, 1]
}

/// An update intentionally persists whatever transient read cache fills permit.
#[cdk_rsx::update]
fn warm() -> Vec<u64> {
    root::read(|probe| probe.values())
}

#[cdk_rsx::update]
fn replace_scalars(seed: u64) {
    assert!(seed <= u64::MAX - 4);
    root::with(|probe| probe.replace_scalars(seed));
}

#[cdk_rsx::update]
fn replace_handle(seed: u64) {
    assert!(seed <= u64::MAX - 4);
    root::with(|probe| probe.replace_handle(seed));
}

#[cdk_rsx::update]
fn replace(seed: u64) -> Vec<u64> {
    assert!(seed <= u64::MAX - 4);
    root::with(|probe| probe.replace(seed))
}

#[cdk_rsx::update]
fn replace_trap(seed: u64) {
    assert!(seed <= u64::MAX - 4);
    // Read after mutation within the frame, then trap after its finalization.
    root::with(|probe| probe.replace(seed));
    cdk_rsx::api::trap("intentional bound-field-cache rollback");
}

#[cdk_rsx::update]
fn set_cell(value: u64) {
    root::with(|probe| probe.set_cell(value));
}
