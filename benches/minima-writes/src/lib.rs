//! Matched complete write lifecycles, including preparation, checks and Drop.
pub mod api;
mod lab;
pub mod root;
const INPUT: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 128,
    allocation: 512,
    nodes: 32,
    depth: 8,
};
const OUTPUT: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 2048,
    allocation: 4096,
    nodes: 128,
    depth: 8,
};
#[cdk_rsx::update(request_limits=INPUT,response_limits=OUTPUT)]
fn noop() {}
#[cdk_rsx::update(request_limits=INPUT,response_limits=OUTPUT)]
fn exercise(kind: u8, mode: u8, count: u16, start: u64) -> api::Report {
    root::with(|app| app.lab().exercise(kind, mode, count, start))
}
#[cdk_rsx::update(request_limits=INPUT,response_limits=OUTPUT)]
fn mark(value: u64, trap: bool) {
    root::with(|app| app.lab().mark(value, trap))
}
#[cdk_rsx::query(request_limits=INPUT,response_limits=OUTPUT)]
fn status() -> api::State {
    root::read(|app| app.lab().status())
}
