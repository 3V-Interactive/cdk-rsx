//! Bounded transient benchmark DTOs, separate from the private runtime owners.
use cdk_rsx::{
    WireType,
    serde::{Deserialize, Serialize},
};

#[derive(Serialize, Deserialize, WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct ProgramInfo {
    pub id: u8,
    pub name: String,
    pub runtime_name: String,
    pub suite_id: String,
    pub predicate: String,
    pub radius: Option<u8>,
    pub walls: Vec<[u8; 4]>,
    pub alice_bits: u16,
    pub bob_bits: u16,
    pub live_alice_bits: u16,
    pub live_bob_bits: u16,
    pub and_count: u32,
    pub xor_count: u32,
    pub and_depth: u32,
    pub wire_count: u32,
    pub needs_constant: bool,
    pub request_payload_bytes: u64,
    pub reply_payload_bytes: u64,
    pub request_framing_bytes: u64,
    pub reply_framing_bytes: u64,
}
#[derive(Serialize, Deserialize, WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Setup {
    pub ok: bool,
    pub error: String,
    pub fixture_id: u64,
    pub batch: u16,
    pub prepare_instructions: u64,
}
#[derive(Serialize, Deserialize, WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Report {
    pub ok: bool,
    pub error: String,
    pub control: bool,
    pub batch: u16,
    pub checksums: Vec<u64>,
    pub checked_outputs: u16,
    pub prelude_instructions: u64,
    pub body_instructions: u64,
    pub check_instructions: u64,
}
#[derive(Serialize, Deserialize, WireType, Debug)]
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
#[derive(Clone, Copy, Serialize, Deserialize, WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct ProbeCase {
    pub program: u8,
    pub alice: u8,
    pub bob: u8,
    pub query: u64,
}
#[derive(Serialize, Deserialize, WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Counts {
    pub alice_hashes: u64,
    pub bob_hashes: u64,
    pub alice_ands: u64,
    pub bob_ands: u64,
    pub alice_xors: u64,
    pub bob_xors: u64,
}
#[derive(Serialize, Deserialize, WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct ProbeRecord {
    pub request: cdk_rsx::wire::bytes::ByteBuf,
    pub reply: cdk_rsx::wire::bytes::ByteBuf,
    /// Public deterministic fixture labels, selected locally outside timers.
    /// This boundary does not execute an OT protocol.
    pub chosen_bob_labels: cdk_rsx::wire::bytes::ByteBuf,
    pub answer: bool,
    pub counts: Option<Counts>,
}
#[derive(Serialize, Deserialize, WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Probe {
    pub ok: bool,
    pub error: String,
    pub records: Vec<ProbeRecord>,
}
