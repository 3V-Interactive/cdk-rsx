//! Nested module ownership and synchronous service composition.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
pub mod api;
pub mod branches;
pub mod checkout;
pub mod inventory;
pub mod root;
pub mod settings;

#[cdk_rsx::update(guard=cdk_rsx::guards::controller)]
fn open_branch(branch: u64) -> bool {
    root::with(|app| app.branches().open(branch))
}
#[cdk_rsx::update(guard=cdk_rsx::guards::controller)]
fn close_branch(branch: u64) -> bool {
    root::with(|app| app.branches().close(branch))
}
#[cdk_rsx::query]
fn branches() -> Vec<u64> {
    root::read(|app| app.branches().ids())
}
#[cdk_rsx::update(guard=cdk_rsx::guards::controller)]
fn put(branch: u64, item: u64, price: u64, stock: u32) -> bool {
    root::with(|app| app.branches().put(branch, item, price, stock))
}
#[cdk_rsx::query]
fn item(branch: u64, item: u64) -> Option<api::Item> {
    root::read(|app| app.branches().get(branch, item))
}
#[cdk_rsx::update]
fn checkout(branch: u64, item: u64, units: u32) -> Option<u64> {
    root::with(|app| app.checkout().buy(branch, item, units))
}
#[cdk_rsx::update(guard=cdk_rsx::guards::controller)]
fn set_tax(basis_points: u32) -> bool {
    root::with(|app| app.settings().set_tax(basis_points))
}
#[cdk_rsx::query]
fn tax() -> u32 {
    root::read(|app| app.settings().tax())
}
#[cfg(test)]
mod tests;
