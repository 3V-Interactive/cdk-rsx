#[derive(
    cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug, PartialEq, Eq,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Stats {
    pub value: u64,
    pub doubled: u64,
    pub leaf: u64,
}

#[derive(
    cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug, PartialEq, Eq,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct RecordsSnapshot {
    pub keys: Vec<u64>,
    pub values: Vec<Vec<u8>>,
    pub owners: Vec<u64>,
    pub queue: Vec<Vec<u8>>,
    pub queue_owners: Vec<u64>,
    pub carrier: Vec<u8>,
    pub edits: u64,
    pub version: u64,
    pub watch: u64,
    pub watch_owners: u64,
}

/// Bounded inspection for migration populations too large for one query reply.
#[derive(
    cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug, PartialEq, Eq,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct RecordsSummary {
    pub entries: u64,
    pub pending: u64,
    pub edits: u64,
    pub version: u64,
    pub watch: u64,
    pub carrier: Vec<u8>,
}
