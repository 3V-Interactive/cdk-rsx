#[derive(
    cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug, PartialEq,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Measurement {
    pub checksum: u64,
    pub found: u32,
    pub estimate: f64,
    pub auxiliary: f64,
    pub work: u32,
    pub state: u8,
    pub body_instructions: u64,
    pub stable_reads: u64,
    pub stable_writes: u64,
    pub stable_read_bytes: u64,
    pub stable_write_bytes: u64,
}
#[derive(
    cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug, PartialEq,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct State {
    pub seeded: u32,
    pub frozen: bool,
    pub extra_live: bool,
    pub static_epoch: u64,
    pub blocks: [u64; 13],
    pub total_blocks: u64,
    pub memento_count: u64,
    pub breadcrumb_count: u64,
    pub dd_count: u64,
    pub omni_count: u64,
    pub graph_pending: u32,
    pub graph_revision: u64,
    pub rateless_received: u32,
    pub rateless_recovered: u32,
    pub rateless_state: u8,
}
#[derive(
    cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug, PartialEq,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct SignedId {
    pub id: u64,
    pub sign: i64,
}
