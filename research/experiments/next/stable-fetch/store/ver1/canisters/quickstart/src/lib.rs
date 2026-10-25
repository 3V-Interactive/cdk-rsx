//! A complete cdk-rsx canister with a versioned root and persistent scores map.
pub mod root;
pub mod scores;

use cdk_rsx::{query, update};
#[update(guard = cdk_rsx::guards::controller)]
fn put(player: u64, score: u32) {
    root::with(|app| app.put(player, score));
}
#[query]
fn get(player: u64) -> Option<u32> {
    root::read(|app| app.get(player))
}
#[update(guard = cdk_rsx::guards::controller)]
fn remove(player: u64) -> bool {
    root::with(|app| app.remove(player))
}
#[query]
fn count() -> u64 {
    root::read(|app| app.count())
}
#[query]
fn build_revision() -> u32 {
    if cfg!(feature = "revision-two") { 2 } else { 1 }
}

#[cfg(test)]
mod tests;
