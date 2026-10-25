use cdk_rsx::{
    WireType,
    serde::{Deserialize, Serialize},
};
#[derive(Serialize, Deserialize, WireType, Debug, PartialEq, Eq)]
#[serde(crate = "cdk_rsx::serde")]
pub struct State {
    pub graph_policy: [u8; 32],
    pub vertices: u64,
    pub edges: u64,
    pub revision: u64,
    pub reverse: bool,
}
#[derive(Serialize, Deserialize, WireType, Debug, PartialEq, Eq)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Work {
    pub count: u64,
    pub checksum: u64,
    pub work: u64,
    pub complete: bool,
    pub previous_checksum: u64,
    pub scratch_bytes: u64,
    pub body_instructions: u64,
    pub revision: u64,
}
#[derive(Serialize, Deserialize, WireType, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Edge {
    pub target: u64,
    pub relation: u32,
    pub weight: u32,
}
#[derive(Serialize, Deserialize, WireType, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Key {
    pub relation: u32,
    pub target: u64,
}
#[derive(Serialize, Deserialize, WireType, Debug, PartialEq, Eq)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Page {
    pub edges: Vec<Edge>,
    pub has_more: bool,
    pub revision: u64,
}
