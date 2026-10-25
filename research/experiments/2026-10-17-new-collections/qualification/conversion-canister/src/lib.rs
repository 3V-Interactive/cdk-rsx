//! Actual-IC qualification of type-changing collection conversions.
pub mod catalog;
pub mod root;

pub(crate) const BUILD_REVISION: u32 = if cfg!(feature = "revision-two") { 2 } else { 1 };

#[cdk_rsx::update]
fn populate() {
    root::with(|catalog| catalog.populate());
}

#[cdk_rsx::query]
fn verify() -> Vec<u64> {
    root::read(|catalog| catalog.verify())
}

#[cdk_rsx::update]
fn mutate() {
    root::with(|catalog| catalog.mutate());
}

#[cdk_rsx::query]
fn placement_is_stable() -> bool {
    root::read(|catalog| catalog.placement_is_stable())
}

#[cdk_rsx::query]
fn build_revision() -> u32 {
    BUILD_REVISION
}

#[cdk_rsx::update]
fn ordered_prepare() {
    root::with(|catalog| catalog.ordered_prepare());
}

#[cdk_rsx::query]
fn ordered_values() -> Vec<(u64, u64, u64)> {
    root::read(|catalog| catalog.ordered_values())
}

#[cdk_rsx::query]
fn ordered_profile() -> Vec<u64> {
    root::read(|catalog| catalog.ordered_profile())
}

#[cdk_rsx::update]
fn ordered_mutate(seed: u64) {
    root::with(|catalog| catalog.ordered_mutate(seed));
}

#[cdk_rsx::update]
fn ordered_mutate_trap(seed: u64) {
    root::with(|catalog| catalog.ordered_mutate(seed));
    cdk_rsx::api::trap("intentional ordered object rollback");
}
