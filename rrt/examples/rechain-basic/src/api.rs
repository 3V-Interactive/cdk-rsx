//! Public and peer Wire contracts remain separate from persisted memory.
use cdk_rsx::wire::Nat;
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Object {
    pub id: Nat,
    #[serde(rename = "blockId")]
    pub block_id: Nat,
    pub name: String,
}
pub use crate::actions::Action;
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub enum Error {
    ZeroIncrement,
    EmptyName,
    ObjectAlreadyExists(Nat),
    Dcid(cdk_rsx_dcid::Error),
}
pub type CreateResult = Result<Object, cdk_rsx_rechain::DispatchError<Error>>;

/// Runtime diagnostics use the counters this implementation actually measures.
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct SchedulerStats {
    pub drivers: Nat,
    pub ready: Nat,
    #[serde(rename = "callbackUnits")]
    pub callback_units: Nat,
    pub permits: Nat,
    pub turns: Nat,
    pub steps: Nat,
    #[serde(rename = "instructionYields")]
    pub instruction_yields: Nat,
    #[serde(rename = "instructionBudget")]
    pub instruction_budget: u64,
}
