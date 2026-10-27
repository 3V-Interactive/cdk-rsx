//! Frozen executable source and local-work interpretation for graph one.
use cdk_rsx_takt::{Context, Definition, Step};
pub const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
    "cold-migration/definition/v1",
    &[include_str!("v1.rs")],
    &[crate::configuration::v1::CONTRACT],
);
pub struct Flow;
impl Definition for Flow {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "probe.cold-migration";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    const SIGNATURE: Option<[u8; 32]> = Some(cdk_rsx_memory_abi::semantic_source(
        "cold-migration/graph/v1",
        &["0:Wait(input)->1;1:Succeed(input)"],
    ));
    const LOCAL_UPGRADE_SOURCE: Option<[u8; 32]> = Some(CONTRACT);
    fn step(&self, node: u32, input: &u64, _: &Context) -> Step<u64, u32> {
        if node == 0 {
            Step::Wait {
                until: *input,
                next: Some(1),
                data: *input,
            }
        } else {
            Step::Succeed(*input)
        }
    }
}

pub fn input(at: u64) -> u64 {
    at
}
