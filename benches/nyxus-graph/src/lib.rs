//! Complete useful work over a private, root-owned native Nyxus graph.
pub mod api;
mod diagnostics;
mod lab;
pub mod root;
const LIMITS: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 32768,
    allocation: 65536,
    nodes: 4096,
    depth: 12,
};
#[cdk_rsx::query(request_limits=LIMITS,response_limits=LIMITS)]
fn status() -> api::State {
    root::read(|app| app.lab().status())
}
#[cdk_rsx::update(request_limits=LIMITS,response_limits=LIMITS)]
fn reset(vertices: u64, reverse: bool, trap: bool) -> api::State {
    root::with(|app| app.lab().reset(vertices, reverse, trap))
}
#[cdk_rsx::update(request_limits=LIMITS,response_limits=LIMITS)]
fn seed(shape: u8, begin: u64, count: u32) -> api::State {
    root::with(|app| app.lab().seed(shape, begin, count))
}
#[cdk_rsx::update(request_limits=LIMITS,response_limits=LIMITS)]
fn run(kind: u8, seed: u32, amount: u16, hops: u32, budget: u64) -> api::Work {
    root::with(|app| app.lab().run(kind, seed, amount, hops, budget))
}
#[cdk_rsx::update(request_limits=LIMITS,response_limits=LIMITS)]
fn neighbors(
    vertex: u64,
    incoming: bool,
    relation: Option<u32>,
    after: Option<api::Key>,
    limit: u16,
) -> api::Page {
    root::with(|app| {
        app.lab()
            .neighbors(vertex, incoming, relation, after, limit)
    })
}
#[cdk_rsx::update(request_limits=LIMITS,response_limits=LIMITS)]
fn grow(vertices: u64) -> api::State {
    root::with(|app| app.lab().grow(vertices))
}
#[cdk_rsx::update(request_limits=LIMITS,response_limits=LIMITS)]
fn mutate_trap() {
    root::with(|app| app.lab().mutate_trap())
}
