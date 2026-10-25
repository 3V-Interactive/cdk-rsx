use cdk_rsx::{
    WireType,
    serde::{Deserialize, Serialize},
};
#[derive(Serialize, Deserialize, WireType, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(crate = "cdk_rsx::serde")]
pub struct EdgeInput {
    pub source: u64,
    pub target: u64,
    pub relation: u32,
    pub weight: u32,
}
#[derive(Serialize, Deserialize, WireType, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(crate = "cdk_rsx::serde")]
pub struct EdgeChange {
    pub remove: bool,
    pub edge: EdgeInput,
}
#[derive(Serialize, Deserialize, WireType, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Key {
    pub relation: u32,
    pub target: u64,
}
#[derive(Serialize, Deserialize, WireType, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Edge {
    pub target: u64,
    pub relation: u32,
    pub weight: u32,
}
#[derive(Serialize, Deserialize, WireType, Debug, PartialEq, Eq)]
#[serde(crate = "cdk_rsx::serde")]
pub struct State {
    pub collection_policy: [u8; 32],
    pub kind: u8,
    pub vertices: u64,
    pub edges: u64,
    pub revision: u64,
    pub blocks: u64,
    pub root_blocks: u64,
    pub reverse: bool,
    pub bfs_pending: bool,
}
#[derive(Serialize, Deserialize, WireType, Debug, PartialEq, Eq, Default)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Measurement {
    pub body_instructions: u64,
    pub reads: u64,
    pub writes: u64,
    pub read_bytes: u64,
    pub write_bytes: u64,
}
#[derive(Serialize, Deserialize, WireType, Debug, PartialEq, Eq)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Changed {
    pub previous: Vec<Option<u32>>,
    pub revision: u64,
    pub measurement: Measurement,
}
#[derive(Serialize, Deserialize, WireType, Debug, PartialEq, Eq)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Lookups {
    pub values: Vec<Option<u32>>,
    pub revision: u64,
    pub measurement: Measurement,
}
#[derive(Serialize, Deserialize, WireType, Debug, PartialEq, Eq)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Neighbors {
    pub edges: Vec<Edge>,
    pub has_more: bool,
    pub revision: u64,
    pub measurement: Measurement,
}
#[derive(Serialize, Deserialize, WireType, Debug, PartialEq, Eq)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Scans {
    pub checksum: u64,
    pub edges: u32,
    pub pages: u32,
    pub revision: u64,
    pub measurement: Measurement,
}
#[derive(Serialize, Deserialize, WireType, Debug, PartialEq, Eq)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Traversal {
    pub status: u8,
    pub distance: Option<u64>,
    pub work: u32,
    pub batches: u32,
    pub edges_loaded: u32,
    pub edges_examined: u32,
    pub visited: u32,
    pub frontier: u32,
    pub measurement: Measurement,
}

#[derive(Serialize, Deserialize, WireType, Debug, PartialEq, Eq)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Common {
    pub target: u64,
    pub relation: u32,
    pub left_weight: u32,
    pub right_weight: u32,
}
#[derive(Serialize, Deserialize, WireType, Debug, PartialEq, Eq)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Intersection {
    pub entries: Vec<Common>,
    pub complete: bool,
    pub work: u32,
    pub batches: u32,
    pub edges_loaded: u32,
    pub measurement: Measurement,
}
