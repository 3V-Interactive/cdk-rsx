#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Snapshot {
    pub migration: u64,
    pub minima: MinimaSnapshot,
    pub hylix: HylixSnapshot,
}

#[cdk_rsx::dto]
#[derive(Debug, PartialEq, Eq)]
pub struct ObsoleteGenerations {
    pub live: u32,
    pub stale: u32,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct MinimaSnapshot {
    pub schema: u64,
    pub values: Vec<u64>,
    pub owner: Vec<u8>,
    pub current_slot: Vec<u8>,
    pub previous_slot: Vec<u8>,
    pub previous_valid: bool,
    pub slot_value: u64,
    pub revision: u64,
    pub payload_blocks: u64,
    pub allocated_blocks: u64,
    pub physical_bytes: u64,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct HylixSnapshot {
    pub schema: u64,
    pub keys: Vec<u64>,
    pub values: Vec<u64>,
    pub blob: Vec<u8>,
    pub carriers: Vec<u8>,
    pub nested: Vec<Vec<u8>>,
    pub nested_carriers: Vec<Vec<u8>>,
    pub added: Vec<u64>,
    pub revision: u64,
}
