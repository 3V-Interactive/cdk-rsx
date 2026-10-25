#![allow(dead_code, unused_imports)]
// Compile the exact current memory source; no copied layout declarations.
#[path = "../../../../crates/cdk-rsx-takt/src/memory/v1.rs"]
mod v1;
use cdk_rsx_store::{Native, Persistent, codec::BoundedBytes};
#[derive(Clone, Persistent, Native)]
struct Medium {
    remaining: u64,
    words: [u64; 32],
    bytes: BoundedBytes<128>,
}
fn row<D: Native + cdk_rsx_store::Codec>(name: &str) {
    println!(
        "{name},{},{},{},{},{}",
        size_of::<D::Slot>(),
        size_of::<<v1::Task<D, u32> as Native>::Slot>(),
        size_of::<<v1::Node<D, u32> as Native>::Slot>(),
        size_of::<<v1::Execution<D, u32> as Native>::Slot>(),
        size_of::<<v1::StoredOutcome<D, u32> as Native>::Slot>()
    );
}
fn main() {
    println!("case,data_slot,task_slot,node_slot,execution_slot,outcome_slot");
    row::<u64>("tiny");
    row::<Medium>("medium");
    row::<[u64; 128]>("fallback");
}
