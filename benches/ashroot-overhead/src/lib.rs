//! Structural controls and matched public Ashroot operation measurements.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
#![feature(btree_cursors)]
#[cfg(all(feature = "hylix", feature = "minima"))]
compile_error!("select exactly one benchmark engine");
pub mod api;
pub mod components;
pub mod domain;
pub mod graph_input;
pub mod model;
mod root;

const INPUT: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 4 << 20,
    allocation: 16 << 20,
    nodes: 1 << 20,
    depth: 32,
};
const OUTPUT: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 4 << 20,
    allocation: 16 << 20,
    nodes: 1 << 20,
    depth: 32,
};

#[cdk_rsx::query(response_limits = OUTPUT)]
fn info() -> api::Info {
    api::Info {
        role: if cfg!(feature = "flat") {
            "flat"
        } else if cfg!(feature = "reference") {
            "reference"
        } else {
            "ashroot"
        }
        .into(),
        engine: if cfg!(feature = "hylix") {
            "hylix"
        } else if cfg!(feature = "minima") {
            "minima"
        } else {
            "nyxus"
        }
        .into(),
        version: if cfg!(feature = "v2") { 2 } else { 1 },
        tables: api::table_ids(),
    }
}
#[cdk_rsx::query(response_limits = OUTPUT)]
fn inspect() -> api::Snapshot {
    root::read(|app| app.inspect())
}
#[cdk_rsx::query(request_limits = INPUT, response_limits = OUTPUT)]
fn page(table: u8, after: Option<u64>, limit: u16) -> Vec<(u64, api::Row)> {
    root::read(|app| app.page(table, after, limit))
}
#[cdk_rsx::query(request_limits = INPUT, response_limits = OUTPUT)]
fn index_page(
    table: u8,
    index: u8,
    after: Option<(api::Key, u64)>,
    limit: u16,
) -> Vec<(api::Key, u64)> {
    root::read(|app| app.index_page(table, index, after, limit))
}
#[cdk_rsx::update(request_limits = INPUT, response_limits = OUTPUT)]
fn seed_range(table: u8, start: u64, count: u16) {
    root::with(|app| app.seed(table, start, count));
}
#[cdk_rsx::update(request_limits = INPUT, response_limits = OUTPUT)]
fn prepare(config: api::Config) {
    root::with(|app| app.prepare(config));
}
#[cdk_rsx::update(request_limits = INPUT, response_limits = OUTPUT)]
fn run(request: api::Request) -> api::Outcome {
    let start = api::counter();
    let mut out = root::with(|app| app.run(request));
    core::hint::black_box(&out);
    out.frame_instructions = api::counter().saturating_sub(start);
    out
}
