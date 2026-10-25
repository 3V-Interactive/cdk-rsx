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
    Err(hrrt_takt::Problem),
}
