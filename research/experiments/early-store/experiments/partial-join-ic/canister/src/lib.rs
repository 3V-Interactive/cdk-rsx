pub mod root;
pub mod probe;
use cdk_rsx::{query,update};
#[update(guard=cdk_rsx::guards::controller)]
fn start() -> u64 { root::with(|app|app.probe().start(cdk_rsx::api::time())) }
#[update(guard=cdk_rsx::guards::controller)]
fn run() { root::with(|app|app.probe().run(cdk_rsx::api::time())); }
#[query]
fn inspect() -> Option<probe::Snapshot> { root::read(|app|app.probe().inspect()) }
#[update(guard=cdk_rsx::guards::controller)]
fn forget() { root::with(|app|app.probe().forget()); }
#[update(guard=cdk_rsx::guards::controller)]
fn reclaim(budget:u32) -> (u64,bool) { let p=root::reclaim(budget.min(64) as usize); (p.work_units as u64,p.pending) }
#[query]
fn binary_revision() -> u32 { if cfg!(feature="replacement-binary") {2} else {1} }
#[query]
fn payload_slot_bytes() -> u32 { std::mem::size_of::<<probe::memory::v1::Payload as cdk_rsx_store::Native>::Slot>() as u32 }
