//! Bounded benchmark records; these are synthetic gate-only fixtures.
#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Setup {
    pub ok: bool,
    pub error: String,
    pub fixture_id: u64,
    pub batch: u16,
    pub prg_bytes: u32,
    pub prepare_instructions: u64,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Report {
    pub ok: bool,
    pub error: String,
    pub control: bool,
    pub batch: u16,
    pub checksum: u64,
    pub checksums: Vec<u64>,
    pub checked_outputs: u16,
    pub prelude_instructions: u64,
    pub body_instructions: u64,
    pub check_instructions: u64,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Footprint {
    pub active_fixture: bool,
    pub instrumentation: bool,
    pub heap_capacity_bytes: Option<u64>,
    pub wasm_pages: Option<u64>,
    pub runtime_pages: Option<u64>,
    pub store_pages: Option<u64>,
    pub control_pages: Option<u64>,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct EqualityProbe {
    pub alice: u8,
    pub bob: u8,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct ProbeResult {
    pub ok: bool,
    pub error: String,
    pub answers: Vec<bool>,
    pub label_checksums: Vec<u64>,
    pub structural_counts: Option<StructuralCounts>,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct StructuralCounts {
    pub alice_hashes: u64,
    pub bob_hashes: u64,
    pub alice_xors: u64,
    pub bob_xors: u64,
    pub alice_nots: u64,
    pub bob_nots: u64,
    pub alice_ands: u64,
    pub bob_ands: u64,
}

#[derive(
    Clone, Copy, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct XofCase {
    /// 0 ordinary hash,1 keyed hash,2 derive-key mode.
    pub mode: u8,
    pub message_len: u16,
    pub output_len: u16,
    pub position: u64,
    pub output_offset: u8,
    /// Zero fills once; nonzero fills through these sized chunks.
    pub chunk: u16,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct XofRecord {
    pub output: cdk_rsx::wire::bytes::ByteBuf,
    pub canaries_ok: bool,
    pub end_position: u64,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct XofProbe {
    pub ok: bool,
    pub error: String,
    pub records: Vec<XofRecord>,
}

#[derive(
    Clone, Copy, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct GamePrgCase {
    pub profile: u8,
    pub query: u64,
    pub purpose: u8,
    pub position: u64,
    pub output_len: u16,
    pub output_offset: u8,
    pub chunk: u16,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct GamePrgRecord {
    pub output: cdk_rsx::wire::bytes::ByteBuf,
    pub canaries_ok: bool,
    pub end_position: u64,
    pub accepted: bool,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct GamePrgProbe {
    pub ok: bool,
    pub error: String,
    pub records: Vec<GamePrgRecord>,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct AesCase {
    pub key: [u8; 16],
    pub input: [[u8; 16]; 4],
    pub blocks: u8,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct ByteProbe {
    pub ok: bool,
    pub error: String,
    pub outputs: Vec<cdk_rsx::wire::bytes::ByteBuf>,
}

/// A bounded call to the independent-query secret32 batch API.
#[derive(
    Clone, Copy, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct SecretBatchCase {
    pub profile: u8,
    pub first_query: u64,
    pub purpose: u8,
    pub count: u16,
    pub output_offset: u8,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct SecretBatchRecord {
    pub output: cdk_rsx::wire::bytes::ByteBuf,
    pub canaries_ok: bool,
    pub accepted: bool,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct SecretBatchProbe {
    pub ok: bool,
    pub error: String,
    pub records: Vec<SecretBatchRecord>,
}
