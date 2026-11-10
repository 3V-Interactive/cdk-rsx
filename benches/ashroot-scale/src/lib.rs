//! Schema/code-size scaling fixture with all selected tables reachable.
#![recursion_limit="2048"]
#![cfg_attr(not(target_family="wasm"),allow(dead_code))]
mod api;
#[cfg(any(feature="api10",feature="api100"))]
#[path="generated_api.rs"]
mod api_scale;
mod config;
mod rows;
mod schema;
mod operations;
mod dispatch { include!("generated_dispatch.rs"); }
mod root;
const INPUT:cdk_rsx::wire::Limits=cdk_rsx::wire::Limits{bytes:4096,allocation:16384,nodes:1024,depth:16};
const OUTPUT:cdk_rsx::wire::Limits=cdk_rsx::wire::Limits{bytes:1<<20,allocation:4<<20,nodes:1<<16,depth:32};
#[cdk_rsx::query(response_limits=OUTPUT)]
fn info()->api::Info{root::info()}
#[cdk_rsx::query(request_limits=INPUT,response_limits=OUTPUT)]
fn get(table:u16,key:u64)->Option<api::Row>{root::read(|app|app.get(table,key))}
#[cdk_rsx::query(request_limits=INPUT,response_limits=OUTPUT)]
fn page(table:u16,after:Option<u64>,limit:u16)->Vec<api::Row>{root::read(|app|app.page(table,after,limit))}
#[cdk_rsx::query(request_limits=INPUT,response_limits=OUTPUT)]
fn score(table:u16,after:Option<(u64,u64)>,limit:u16)->Vec<api::Entry>{root::read(|app|app.score(table,after,limit))}
#[cdk_rsx::query(request_limits=INPUT,response_limits=OUTPUT)]
fn indexes(table:u16)->Vec<api::IndexStatus>{root::read(|app|app.indexes(table))}
#[cdk_rsx::query(response_limits=OUTPUT)]
fn inspect()->Vec<api::TableStatus>{root::read(|app|app.inspect())}
#[cdk_rsx::update(request_limits=INPUT,response_limits=OUTPUT)]
fn run(request:api::Request)->api::Outcome{
    let start=api::counter();let mut result=root::with(|app|app.run(request));
    core::hint::black_box(&result);result.frame_instructions=api::counter().saturating_sub(start);result
}
