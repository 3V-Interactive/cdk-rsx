pub use crate::flows::Workflow;
use cdk_rsx::Principal;
use cdk_rsx::wire::{Nat, evolve::Fixed};

#[derive(Clone, Debug, cdk_rsx::wire::upstream::Wire)]
#[wire(crate = "::cdk_rsx::wire::upstream")]
pub struct Start {
    pub run: Nat,
    pub job: Nat,
    pub left: Fixed<Principal>,
    pub right: Fixed<Principal>,
    pub child: Fixed<Principal>,
    pub units: Nat,
    #[wire(rename = "delayMillis")]
    pub delay_millis: Nat,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub enum Admission {
    #[serde(rename = "ok")]
    Ok(Nat),
    #[serde(rename = "err")]
    Err(cdk_rsx_takt::Problem),
}

/// An accepted ingress receipt is distinct from a workflow execution ID.
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub enum RequestStatus {
    Pending,
    Started {
        workflow: Workflow,
        execution: Nat,
        #[serde(rename = "receivedAt")]
        received_at: u64,
    },
    Rejected(cdk_rsx_takt::Problem),
}
