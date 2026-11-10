#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Measurement {
    pub checksum: u64,
    pub found: u64,
    pub body_instructions: u64,
    pub exact_lookups: u64,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct HllReport {
    pub estimate: f64,
    pub nominal_relative_error: f64,
    pub zero_registers: u32,
    pub saturated: bool,
    pub body_instructions: u64,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct OperationReport {
    pub checksum: u64,
    pub accepted: u64,
    pub rejected: u64,
    pub verified: u64,
    pub temporary_blocks: u64,
    pub body_instructions: u64,
}
