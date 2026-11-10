//! Fixed bounded Wire protocol shared by every scale point and engine.
#[cdk_rsx::dto]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info {
    pub tables: u16,
    pub base_indexes: u8,
    pub foreign_indexes: u16,
    pub repeated: bool,
    pub engine: String,
    pub version: u8,
    pub schema_digest: u64,
    pub public_methods:u16,
    pub named_dtos:u16,
    pub extra_methods:u16,
}
#[cdk_rsx::dto]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    pub seed: u64,
    pub score: u64,
    pub parent: Option<u64>,
}
#[cdk_rsx::dto]
#[derive(Clone, Copy, Debug, Default)]
pub struct Request {
    pub operation: u8,
    pub table: u16,
    pub key: u64,
    pub input: Input,
    pub count: u16,
    /// 0: absent; 1: fixed input.parent; 2: each inserted primary ID.
    pub parent_mode: u8,
    pub row_limit: u32,
    pub edge_limit: u32,
}
#[cdk_rsx::dto]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    pub id: u64,
    pub seed: u64,
    pub score: u64,
    pub country: u32,
    pub name: String,
    pub parent: Option<u64>,
    pub revision: u64,
    /// Digest covers every fixed row field, including nested family data.
    pub digest: u64,
}
#[cdk_rsx::dto]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Entry { pub score: u64, pub id: u64 }
#[cdk_rsx::dto]
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub code: u8,
    pub count: u64,
    pub digest: u64,
    pub api_instructions: u64,
    pub frame_instructions: u64,
}
#[cdk_rsx::dto]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TableStatus {
    pub table: u16,
    pub rows: u64,
    pub digest: u64,
    pub parent_table: Option<u16>,
    pub rule: u8,
    pub indexes: u8,
    pub row_family: u8,
}
#[cdk_rsx::dto]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexStatus { pub position:u8,pub entries:u64,pub digest:u64 }
pub mod op {
    pub const EMPTY: u8 = 0;
    pub const INSERT: u8 = 1;
    pub const REPLACE: u8 = 2;
    pub const UPSERT: u8 = 3;
    pub const REMOVE: u8 = 4;
    pub const INSERT_MANY: u8 = 5;
    pub const UPDATE_PARENT: u8 = 6;
    pub const CLEAR_ALL: u8 = 7;
}
pub fn counter() -> u64 {
    #[cfg(target_family = "wasm")] { cdk_rsx::api::performance_counter(0) }
    #[cfg(not(target_family = "wasm"))] { 0 }
}
pub fn code(error: cdk_rsx_ashroot::Error) -> u8 {
    use cdk_rsx_ashroot::Error;
    match error {
        Error::DuplicatePrimary => 1,
        Error::MissingRow => 2,
        Error::InvalidKey => 3,
        Error::Unique { .. } => 4,
        Error::MissingParent { .. } => 5,
        Error::Restricted { .. } => 6,
        Error::Limit => 7,
        _ => 255,
    }
}
pub fn mix(digest: &mut u64, value: u64) {
    *digest = digest.wrapping_mul(0x100000001b3).wrapping_add(value);
}
pub fn input(request: &Request, offset: u64) -> cdk_rsx_ashroot::Result<Input> {
    let mut input = request.input;
    input.seed = input.seed.checked_add(offset).ok_or(cdk_rsx_ashroot::Error::Limit)?;
    input.score = input.score.wrapping_add(offset);
    input.parent = match request.parent_mode {
        0 => None,
        1 => input.parent,
        2 => Some(request.key.checked_add(offset).ok_or(cdk_rsx_ashroot::Error::Limit)?),
        _ => return Err(cdk_rsx_ashroot::Error::InvalidKey),
    };
    Ok(input)
}
