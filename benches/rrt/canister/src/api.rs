pub use crate::flows::Workflow;
use cdk_rsx::Principal;
use cdk_rsx::wire::Nat;

#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Start {
    pub run: Nat,
    pub job: Nat,
    pub left: Principal,
    pub right: Principal,
    pub child: Principal,
    pub units: Nat,
    #[serde(rename = "delayMillis")]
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
