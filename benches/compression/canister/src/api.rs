use cdk_rsx::wire::bytes::ByteBuf;

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Setup {
    pub ok: bool,
    pub error: String,
    pub fixture_id: u64,
    pub batch: u16,
    pub output_slots: u16,
    pub output_bytes: u64,
    pub scratch_bytes: u64,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Report {
    pub ok: bool,
    pub error: String,
    pub control: bool,
    pub logical_operations: u16,
    pub verified_outputs: u16,
    pub full_cohort_checked: bool,
    pub logical_input_bytes: u64,
    pub written: Vec<u32>,
    pub body_instructions: u64,
    pub prelude_instructions: u64,
    pub check_instructions: u64,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Footprint {
    pub heap_capacity_bytes: u64,
    pub runtime_pages: u64,
    pub store_pages: u64,
    pub control_pages: u64,
    pub active_fixture: bool,
    pub logical_input_bytes: u64,
    pub output_slots: u16,
    pub output_bytes: u64,
    pub scratch_bytes: u64,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Probe {
    pub raw: ByteBuf,
    pub encoded: ByteBuf,
    pub input_offset: u8,
    pub output_offset: u8,
    pub capacity: u32,
    pub compress: bool,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct ProbeResult {
    pub compressed: ByteBuf,
    pub decoded: ByteBuf,
    pub decode_ok: bool,
    pub guards_ok: bool,
}
