//! Frozen executable source and local-work interpretation for graph two.
use cdk_rsx_takt::{Context, Definition, Step};
pub const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
    "cold-migration/definition/v2",
    &[include_str!("v2.rs")],
    &[crate::configuration::v1::CONTRACT],
);
pub struct Flow;
impl Definition for Flow {
    type Data = u128;
    type Error = u32;
    const ID: &'static str = "probe.cold-migration";
    const VERSION: u32 = 2;
    const START: u32 = 10;
    const SIGNATURE: Option<[u8; 32]> = Some(cdk_rsx_memory_abi::semantic_source(
        "cold-migration/graph/v2",
        &["10:Wait(input-7)->11;11:Succeed(input*2)"],
    ));
    const LOCAL_UPGRADE_SOURCE: Option<[u8; 32]> = Some(CONTRACT);
    fn step(&self, node: u32, input: &u128, _: &Context) -> Step<u128, u32> {
        if node == 10 {
            Step::Wait {
                until: u64::try_from(input - 7).unwrap(),
                next: Some(11),
                data: *input,
            }
        } else {
            Step::Succeed(input * 2)
        }
    }
}

pub fn input(at: u64) -> u128 {
    u128::from(at) + 7
}
