#[derive(
    cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug, PartialEq,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Report {
    pub checksum: u64,
    pub items: u32,
    pub verified: u32,
    pub work: u64,
    pub reserved_blocks: u64,
    pub body_instructions: u64,
    pub estimate: f64,
}
#[derive(
    cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug, PartialEq,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct State {
    pub calls: u64,
    pub last_checksum: u64,
    pub marker: u64,
    pub allocated_blocks: u64,
}
