//! Mixed retained/transient placement fixture, not an application policy.
mod lab;
pub mod root;
#[cfg(feature = "scratch-lifecycle")]
mod scratch;
#[derive(
    cdk_rsx::serde::Serialize,
    cdk_rsx::serde::Deserialize,
    cdk_rsx::WireType,
    Clone,
    Debug,
    PartialEq,
    Eq,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Snapshot {
    pub hot: u64,
    pub cold: u64,
    pub cache_hot: u64,
    pub cache_cold: u64,
    pub rows: u64,
    pub revision: u64,
}
#[cdk_rsx::update]
fn seed(count: u32, width: u32, hot: u8, cold: u8) {
    assert!((1..=2048).contains(&count) && (1..=256).contains(&width));
    root::with(|app| app.lab().seed(count, width, hot, cold));
}
#[cdk_rsx::update]
fn refill_cache(count: u32, width: u32) {
    assert!((1..=2048).contains(&count) && (1..=256).contains(&width));
    lab::refill_cache(count, width);
}
#[cdk_rsx::update]
fn read(start: u32, count: u32) -> u64 {
    assert!(count <= 256);
    root::read(|app| app.lab().read(start, count))
}
#[cdk_rsx::query]
fn query_read(start: u32, count: u32) -> u64 {
    assert!(count <= 256);
    root::read(|app| app.lab().read(start, count))
}
#[cdk_rsx::update]
fn mixed(start: u32, count: u32, pressure: bool) -> u64 {
    assert!(count <= 256);
    root::with(|app| app.lab().mixed(start, count, pressure))
}
#[cdk_rsx::update]
fn churn(rounds: u32, opposite: u8, reinsert: u8) -> u64 {
    assert!(rounds <= 32);
    root::with(|app| app.lab().churn(rounds, opposite, reinsert))
}
#[cdk_rsx::update]
fn clone_rows(start: u32, count: u32, priority: u8) -> u64 {
    assert!(count <= 128);
    root::read(|app| app.lab().clone_rows(start, count, priority))
}
#[cdk_rsx::update]
fn trap_after_churn() {
    cdk_rsx::with_allocation_priority(cdk_rsx::WritePriority(17), || {
        root::with(|app| app.lab().churn(4, 255, 0));
        cdk_rsx::trap("affinity rollback probe");
    });
}
#[cdk_rsx::query]
fn priority() -> u8 {
    cdk_rsx_platform::allocation::allocation_priority().0
}
#[cdk_rsx::query]
fn snapshot() -> Snapshot {
    root::read(|app| app.lab().snapshot())
}
#[cdk_rsx::query]
fn layout() -> Vec<u64> {
    root::read(|app| app.lab().layout())
}
#[cdk_rsx::query]
fn pages() -> Vec<u64> {
    #[cfg(target_family = "wasm")]
    {
        let stats = cdk_rsx_platform::shared_page_stats();
        vec![
            stats.runtime_pages as u64,
            stats.store_pages as u64,
            stats.control_pages as u64,
            stats.committed_pages as u64,
        ]
    }
    #[cfg(not(target_family = "wasm"))]
    {
        vec![]
    }
}
