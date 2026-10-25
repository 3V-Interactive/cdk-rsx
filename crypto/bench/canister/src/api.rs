//! Public Wire records; counters are exact unsigned integers.
#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
#[serde(crate = "cdk_rsx::serde")]
pub struct CaseInfo { pub id: String, pub description: String }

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

#[derive(Clone, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType, Debug)]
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
    pub body_instructions: u64,
}
