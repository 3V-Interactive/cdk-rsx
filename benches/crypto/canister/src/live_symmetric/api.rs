//! Fresh authenticated-open carriers. Bulk bytes use the existing Wire byte API.
use cdk_rsx::wire::{Limits, bytes::ByteBuf};

pub const MAX_RECORDS: usize = 500;
pub const MAX_WIRE_BYTES: usize = 2 * 1024 * 1024;
// Native Serde encoding charges four nodes per visited value. The method's
// outer argument tuple adds one value. ByteBuf is one value, regardless of len.
// Record request: tuple + request + config +4 scalars +keys +records +5*N.
pub const RECORD_NODES: usize = 4 * (9 + 5 * MAX_RECORDS);
// Packed request: tuple + request + config +4 scalars +5 byte buffers
// +2 length vectors +2*N scalar lengths.
pub const PACKED_NODES: usize = 4 * (14 + 2 * MAX_RECORDS);
// Existing decoder charges8*(visited Value size + borrowed/owned byte length).
// Every visited DTO/value below fits256 bytes on both supported64-bit hosts.
// Thus this covers the complete byte cap even for node-limited malformed input,
// without assuming that the application1..500 count check already ran.
const fn limits(nodes: usize) -> Limits {
    Limits {
        bytes: MAX_WIRE_BYTES,
        allocation: MAX_WIRE_BYTES + 8 * (MAX_WIRE_BYTES + nodes * 256),
        nodes,
        depth: 16,
    }
}
pub const RECORD_REQUEST: Limits = limits(RECORD_NODES);
pub const PACKED_REQUEST: Limits = limits(PACKED_NODES);
pub const OPEN_RESPONSE: Limits = limits(RECORD_NODES);
pub const OPEN_RECORD_RESPONSE: Limits = Limits {
    // Reply preparation and two visits to the envelope, stats, and rows.
    nodes: 1 + 8 * (27 + 3 * MAX_RECORDS),
    ..OPEN_RESPONSE
};

#[derive(
    Clone, Copy, Debug, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct OpenConfig {
    /// 0:ChaCha20-Poly1305,1:XChaCha20-Poly1305,2/3:AES-128/256-GCM,
    /// 4/5:AES-128/256-GCM-SIV,6:final Ascon-AEAD128.
    pub algorithm: u8,
    /// 0:pinned reference;1:current optimized;2:ChaCha cohort;3:cohort+paired Poly1305.
    pub backend: u8,
    /// 0:decoded buffer in place;1:per-record clone;2:one shared scratch buffer.
    pub buffer_mode: u8,
    /// Diagnostic byte observation + wipe only; never reports authentication.
    pub control: bool,
}

#[derive(
    Clone, Debug, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct OpenRecord {
    pub nonce: ByteBuf,
    pub aad: ByteBuf,
    pub body: ByteBuf,
    pub tag: ByteBuf,
}
#[derive(
    Clone, Debug, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct RecordRequest {
    pub config: OpenConfig,
    /// Exactly one key, or one key per record, flattened without aliases/cache.
    pub keys: ByteBuf,
    pub records: Vec<OpenRecord>,
}
#[derive(
    Clone, Debug, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct PackedRequest {
    pub config: OpenConfig,
    pub keys: ByteBuf,
    pub nonces: ByteBuf,
    pub tags: ByteBuf,
    pub aad: ByteBuf,
    pub bodies: ByteBuf,
    pub body_lengths: Vec<u32>,
    pub aad_lengths: Vec<u32>,
}

#[derive(Debug, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct OpenStats {
    pub ok: bool,
    pub error: String,
    pub config: OpenConfig,
    pub logical_operations: u16,
    /// Endpoint-owned Cipher objects (cohort internals are reported separately).
    pub key_contexts_built: u16,
    pub key_contexts_dropped: u16,
    pub within_call_key_reuses: u16,
    pub cohort_calls: u16,
    pub cohort_key_inputs: u16,
    pub cohort_workspace_allocations: u16,
    pub cohort_workspace_bytes: u64,
    /// Uniform groups eligible for the Wasm SIMD path; does not claim native SIMD.
    pub cohort_uniform_groups: u16,
    /// Explicit body scratch allocations; excludes ordinary Wire decoding.
    pub scratch_allocations: u16,
    pub scratch_bytes: u64,
    pub copied_body_bytes: u64,
    pub ciphertext_bytes: u64,
    pub aad_bytes: u64,
    pub body_instructions: u64,
}
impl OpenStats {
    pub fn new(config: OpenConfig) -> Self {
        Self {
            ok: false,
            error: String::new(),
            config,
            logical_operations: 0,
            key_contexts_built: 0,
            key_contexts_dropped: 0,
            within_call_key_reuses: 0,
            cohort_calls: 0,
            cohort_key_inputs: 0,
            cohort_workspace_allocations: 0,
            cohort_workspace_bytes: 0,
            cohort_uniform_groups: 0,
            scratch_allocations: 0,
            scratch_bytes: 0,
            copied_body_bytes: 0,
            ciphertext_bytes: 0,
            aad_bytes: 0,
            body_instructions: 0,
        }
    }
}
#[derive(Debug, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct OpenOutput {
    pub authenticated: bool,
    pub body: ByteBuf,
}
#[derive(Debug, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct RecordReport {
    pub stats: OpenStats,
    pub outputs: Vec<OpenOutput>,
}
#[derive(Debug, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct PackedReport {
    pub stats: OpenStats,
    /// One byte per record:0 rejected/control,1 authenticated.
    pub authenticated: ByteBuf,
    pub body_lengths: Vec<u32>,
    pub plaintext: ByteBuf,
}

const _: () = {
    assert!(core::mem::size_of::<RecordRequest>() <= 256);
    assert!(core::mem::size_of::<PackedRequest>() <= 256);
    assert!(core::mem::size_of::<RecordReport>() <= 256);
    assert!(core::mem::size_of::<PackedReport>() <= 256);
    assert!(core::mem::size_of::<OpenStats>() <= 256);
    assert!(core::mem::size_of::<OpenRecord>() <= 256);
    assert!(core::mem::size_of::<OpenOutput>() <= 256);
};
