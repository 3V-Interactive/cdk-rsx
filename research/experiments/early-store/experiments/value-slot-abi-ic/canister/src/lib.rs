//! Negative physical-layout qualification, not a compatibility implementation.
mod probe;
pub mod root;
#[cdk_rsx::update]
fn set(seed: u64) {
    root::with(|app| app.probe().set(seed));
}
#[cdk_rsx::query]
fn snapshot() -> (u64, u64, bool, u64) {
    root::read(|app| app.probe().snapshot())
}
