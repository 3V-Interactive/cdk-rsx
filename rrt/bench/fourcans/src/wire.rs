//! Internal peer and block DTOs use ic-wire; public counters share bounded Wire.
use cdk_rsx::Principal;
use cdk_rsx::wire::{Int, Nat};
pub use cdk_rsx_rechain::idempotency::Metadata;
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Open,
    Reserve,
    Deliver,
    Close,
    Audit,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Command {
    pub kind: Kind,
    pub run: Nat,
    pub job: Nat,
    pub units: Nat,
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub topic: Vec<u8>,
    pub metadata: Metadata,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Action {
    pub caller: Principal,
    pub timestamp: Int,
    pub command: Option<Command>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransactionError {
    DuplicateOf(Nat),
    TooOld,
    CreatedInFuture {
        ledger_time: Int,
    },
    TransactionExpired {
        ledger_time: Int,
    },
    CreatedAtTimeRequired,
    InvalidIdentity(String),
    IdempotencyCapacityExceeded {
        #[serde(rename = "maxRecords")]
        max_records: Nat,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BusinessError {
    Unauthorized,
    InvalidUnits,
    Unavailable,
    Transaction(TransactionError),
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LibraryError {
    StorageFull,
    StorageUnavailable,
    TransactionTooLarge {
        #[serde(rename = "actualBytes")]
        actual_bytes: Nat,
        #[serde(rename = "maxBytes")]
        max_bytes: Nat,
    },
    PayloadEncodingFailed(String),
    RecordTransformFailed(String),
    ReadTransformFailed(String),
    BlindingKeyUnavailable,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DispatchError {
    App(BusinessError),
    Rechain(LibraryError),
}
pub type DispatchResult = core::result::Result<Nat, DispatchError>;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Metrics {
    pub instructions: u64,
    #[serde(rename = "elapsedNanos")]
    pub elapsed_nanos: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DispatchOutput {
    pub result: DispatchResult,
    pub caller: Principal,
    pub metrics: Option<Metrics>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ObserveInput {
    pub run: Nat,
    pub job: Nat,
    pub slot: Nat,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ObserveOutput {
    pub total: Nat,
    pub caller: Principal,
    pub metrics: Option<Metrics>,
}
/// Shared memo contracts: borrowed during encoding and owned during decoding.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Memo<'a> {
    pub workflow: std::borrow::Cow<'a, str>,
    pub run: u64,
    pub job: u64,
    pub kind: Kind,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FanoutMemo<'a> {
    pub workflow: std::borrow::Cow<'a, str>,
    pub run: u64,
    pub job: u64,
    pub slot: u64,
    pub observations: u64,
    #[serde(rename = "observedTotal")]
    pub observed_total: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RelayMemo<'a> {
    pub workflow: std::borrow::Cow<'a, str>,
    pub run: u64,
    pub job: u64,
    pub hop: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Counts {
    pub open: cdk_rsx::wire::Nat,
    pub reserve: cdk_rsx::wire::Nat,
    pub deliver: cdk_rsx::wire::Nat,
    pub close: cdk_rsx::wire::Nat,
    pub audit: cdk_rsx::wire::Nat,
}
