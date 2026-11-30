//! A typed Nyxus scores owner attached to one actor root.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
pub mod root;
pub mod scores;

#[cfg(feature = "wire-evolution")]
mod wire_example;

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn put(player: u64, score: u32) {
    root::with(|app| app.scores().put(player, score));
}
#[cdk_rsx::query]
fn get(player: u64) -> Option<u32> {
    root::read(|app| app.scores().get(player))
}
#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn remove(player: u64) -> bool {
    root::with(|app| app.scores().remove(player))
}
#[cdk_rsx::query]
fn count() -> u64 {
    root::read(|app| app.scores().count())
}

#[cfg(test)]
mod tests;
