//! Namespace for graph two when it coexists with graph one.
pub const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
    "cold-migration/coexisting-configuration/v2",
    &[include_str!("v2.rs")],
    &[crate::configuration::v1::CONTRACT],
);
pub const NAMESPACE: u64 = 42;
