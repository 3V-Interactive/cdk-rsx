//! Public request and response contracts use bounded IC Wire, independently
//! owned from the storage representation. Integer wire types match Motoko Nat.
use cdk_rsx::Principal;
use cdk_rsx::wire::{Int, Nat};
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct UserInput {
    pub id: Nat,
    pub principal: Principal,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct ChannelInput {
    pub id: Nat,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct MemberInput {
    pub user: Nat,
    pub channel: Nat,
    pub principal: Principal,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct SendInput {
    #[cfg(feature = "expiry-pilot")]
    pub expires_at: u64,
    pub sender: Nat,
    pub target: Nat,
    pub nonce: Nat,
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub body: Vec<u8>,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub enum Outcome {
    #[serde(rename = "ok")]
    Ok(Nat),
    #[serde(rename = "err")]
    Err(String),
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Message {
    pub sequence: Nat,
    pub sender: Nat,
    pub target: Nat,
    pub nonce: Nat,
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub body: Vec<u8>,
    pub timestamp: Int,
    #[serde(rename = "committedAt")]
    pub committed_at: Int,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub enum WorkflowStatus {
    Pending,
    Done {
        target: Nat,
        sequence: Nat,
    },
    Failed(String),
    Missing,
    #[cfg(feature = "expiry-pilot")]
    DeliveredWithoutCopy {
        target: Nat,
        sequence: Nat,
        reason: String,
    },
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct WindowInfo {
    pub next: Nat,
    pub retained: Nat,
    pub members: Nat,
}
