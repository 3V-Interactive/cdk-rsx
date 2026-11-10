//! Public Wire records; counters are exact unsigned integers.
#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct CaseInfo {
    pub id: String,
    pub description: String,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Setup {
    pub ok: bool,
    pub error: String,
    pub fixture_id: u64,
    pub batch: u16,
    pub group_len: u16,
    pub logical_input_bytes: u64,
    pub prepare_instructions: u64,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Report {
    pub ok: bool,
    pub error: String,
    pub fixture_id: u64,
    pub batch: u16,
    pub group_len: u16,
    pub iterations: u16,
    pub first_iteration: u64,
    pub checksum: u64,
    pub checksums: Vec<u64>,
    pub prelude_instructions: u64,
    pub warmup_instructions: u64,
    pub body_instructions: u64,
    pub check_instructions: u64,
    pub entry_counter: u64,
    pub end_counter: u64,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Footprint {
    pub heap_capacity_bytes: u64,
    pub runtime_pages: u64,
    pub store_pages: u64,
    pub control_pages: u64,
    pub active_fixtures: u8,
    pub active_live_keys: u16,
    pub logical_input_bytes: u64,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct LivePrepared {
    pub ok: bool,
    pub error: String,
    pub key_id: u64,
    pub body_instructions: u64,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct LiveVerified {
    pub ok: bool,
    pub verified: bool,
    pub error: String,
    pub body_instructions: u64,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct LiveItem {
    pub key_index: u16,
    pub digest: [u8; 32],
    pub signature: Vec<u8>,
    pub hint: Option<[u8; 32]>,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct LiveBulkVerified {
    pub ok: bool,
    pub error: String,
    pub control: bool,
    pub logical_operations: u16,
    pub verified: Vec<bool>,
    /// 0: verification returned a verdict; 1: wrong inverse; 2: other malformed input.
    pub item_errors: Vec<u8>,
    pub body_instructions: u64,
}

#[derive(
    Clone, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct FreshEcdsaItem {
    pub public_key: Vec<u8>,
    pub digest: [u8; 32],
    pub signature: Vec<u8>,
    pub hint: Option<[u8; 32]>,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct FreshEcdsaReport {
    pub ok: bool,
    pub error: String,
    pub control: bool,
    pub backend: u8,
    pub logical_operations: u16,
    pub verified: Vec<bool>,
    /// 0: verdict;1: wrong inverse;2: malformed crypto input;3: hint required.
    pub item_errors: Vec<u8>,
    pub native_tables_built: u16,
    pub within_call_key_reuses: u16,
    pub batch_workspace_capacity: u16,
    pub batch_workspace_bytes: u64,
    pub batch_completed_tiles: u16,
    pub batch_error_index: Option<u16>,
    /// 0:none;1:wrong inverse;2:other atomic admission failure.
    pub batch_error_code: u8,
    pub fallback_used: bool,
    pub body_instructions: u64,
}

#[derive(
    Clone, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct FreshSchnorrItem {
    pub public_x: [u8; 32],
    pub message: [u8; 32],
    pub signature: Vec<u8>,
    pub public_y: Option<[u8; 32]>,
    pub nonce_y: Option<[u8; 32]>,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct FreshSchnorrReport {
    pub ok: bool,
    pub error: String,
    pub control: bool,
    pub backend: u8,
    pub logical_operations: u16,
    /// Aggregate success marks every row accepted under the batch policy;
    /// individual_checks says when exact single-row verification was performed.
    pub verified: Vec<bool>,
    /// 0:equation verdict;1:invalid/missing coordinate hint;2:crypto input.
    pub item_errors: Vec<u8>,
    pub aggregate_attempts: u16,
    pub aggregate_accepted: Option<bool>,
    /// 0:none;1:coordinate hint;2:crypto input;3:shape/workspace/other.
    pub aggregate_error_code: u8,
    pub aggregate_error_index: Option<u16>,
    pub individual_checks: u16,
    pub fallback_used: bool,
    pub supplied_public_hints: u16,
    pub supplied_nonce_hints: u16,
    pub prior_call_preparation: bool,
    pub workspace_terms: u16,
    pub workspace_encodings: u16,
    pub workspace_buckets: u16,
    /// Requested aggregate backing and explicit independent SIMD scratch;
    /// excludes input/descriptor/output buffers, compiler frames and allocator metadata.
    pub workspace_bytes: u64,
    pub body_instructions: u64,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct RadixQueryReport<Accepted = Vec<FreshSchnorrItem>> {
    pub ok: bool,
    pub error: String,
    /// Runs the identical independent filter while omitting proof generation.
    pub filter_only: bool,
    /// 0: reference column MSMs; 1: default four-column SIMD prover.
    pub prover_mode: u8,
    pub digit_bits: u8,
    pub challenge_bits: u16,
    pub window_bits: u8,
    pub columns: u16,
    pub coefficient_bits: u16,
    pub logical_operations: u16,
    pub individual_checks: u16,
    pub aggregate_attempts: u16,
    pub accepted: Accepted,
    pub rejected_indices: Vec<u16>,
    /// One entry per incoming record: 0 equation verdict, 1 hint, 2 input.
    pub item_errors: Vec<u8>,
    pub proof: cdk_rsx::wire::bytes::ByteBuf,
    pub proof_generated: bool,
    pub proof_bytes: u32,
    pub prior_call_preparation: bool,
    pub filter_workspace_bytes: u64,
    pub workspace_terms: u16,
    pub workspace_checks: u16,
    pub workspace_encodings: u16,
    pub workspace_affines: u16,
    pub workspace_buckets: u16,
    /// Explicit proof scratch; excludes descriptors, input/output, and frames.
    pub workspace_bytes: u64,
    pub filter_instructions: u64,
    pub proof_instructions: u64,
    pub body_instructions: u64,
}

pub type PackedRadixQueryReport = RadixQueryReport<cdk_rsx::wire::bytes::ByteBuf>;

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct RadixVerifyReport {
    /// Admission/protocol errors are distinct from a well-formed false verdict.
    pub ok: bool,
    pub error: String,
    pub verified: bool,
    pub digit_bits: u8,
    pub challenge_bits: u16,
    pub window_bits: u8,
    pub columns: u16,
    pub coefficient_bits: u16,
    pub logical_operations: u16,
    pub proof_bytes: u32,
    pub certificate_attempts: u16,
    pub individual_checks: u16,
    pub prior_call_preparation: bool,
    pub workspace_terms: u16,
    pub workspace_checks: u16,
    pub workspace_encodings: u16,
    pub workspace_affines: u16,
    pub workspace_buckets: u16,
    /// Explicit original/check terms and SIMD backing, allocated in this call.
    pub workspace_bytes: u64,
    pub body_instructions: u64,
}
