//! Bounded paper-collection endpoints over one privately owned Minima authority.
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
    bytes: 8192,
    allocation: 16384,
    nodes: 1024,
    depth: 8,
};

#[cdk_rsx::update(request_limits = INPUT, response_limits = OUTPUT)]
fn noop() {}
#[cdk_rsx::update(request_limits = INPUT, response_limits = OUTPUT)]
fn seed(start: u32, count: u16) -> api::Measurement {
    root::with(|app| app.lab().seed(start, count))
}
#[cdk_rsx::update(request_limits = INPUT, response_limits = OUTPUT)]
fn freeze() -> api::Measurement {
    root::with(|app| app.lab().freeze())
}
#[cdk_rsx::update(request_limits = INPUT, response_limits = OUTPUT)]
fn measure(kind: u8, mode: u8, start: u64, count: u16) -> api::Measurement {
    root::with(|app| app.lab().measure(kind, mode, start, count))
}
#[cdk_rsx::query(request_limits = INPUT, response_limits = OUTPUT)]
fn status() -> api::State {
    root::read(|app| app.lab().status())
}
#[cdk_rsx::update(request_limits = INPUT, response_limits = OUTPUT)]
fn rateless_reset() {
    root::with(|app| app.lab().rateless_reset())
}
#[cdk_rsx::query(request_limits = INPUT, response_limits = OUTPUT)]
fn rateless_difference() -> Vec<api::SignedId> {
    root::read(|app| app.lab().rateless_difference())
}
#[cdk_rsx::update(request_limits = INPUT, response_limits = OUTPUT)]
fn graph_flush(groups: u16) -> api::Measurement {
    root::with(|app| app.lab().graph_flush(groups))
}
#[cdk_rsx::update(request_limits = INPUT, response_limits = OUTPUT)]
fn mutate(trap: bool) {
    root::with(|app| app.lab().mutate(trap))
}
#[cdk_rsx::update(request_limits = INPUT, response_limits = OUTPUT)]
fn rebuild_static(trap: bool) {
    root::with(|app| app.lab().rebuild_static(trap))
}
#[cdk_rsx::query(request_limits = INPUT, response_limits = OUTPUT)]
fn phobic_indices(start: u32, count: u16) -> Vec<u64> {
    root::read(|app| app.lab().phobic_indices(start, count))
}

#[cdk_rsx::update(request_limits=INPUT,response_limits=OUTPUT)]
fn refine_probe() -> Vec<u64> {
    root::with(|app| app.lab().refine_probe())
}
#[cdk_rsx::query(request_limits=INPUT,response_limits=OUTPUT)]
fn probe_status() -> Vec<u64> {
    root::read(|app| app.lab().probe_status())
}

#[cdk_rsx::update(request_limits=INPUT,response_limits=OUTPUT)]
fn delete_roundtrip() -> [u64; 6] {
    root::with(|app| app.lab().delete_roundtrip())
}
#[cdk_rsx::update(request_limits=INPUT,response_limits=OUTPUT)]
fn reject_build() -> [u64; 3] {
    root::with(|app| app.lab().reject_build())
}
