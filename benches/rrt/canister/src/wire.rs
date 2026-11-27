//! Internal peer and block DTOs use ic-wire; public counters share bounded Wire.
use cdk_rsx::Principal;
use cdk_rsx::wire::{Int, Nat};
pub use cdk_rsx_rechain::idempotency::Metadata;
use cdk_rsx_rechain::idempotency::MetadataRef;
use serde::{Deserialize, Serialize};
#[cfg(not(feature = "tripwire-workload"))]
pub(crate) mod reactor;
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
/// Validated arbitrary-width magnitude borrowed from its packet or typed owner.
#[derive(Clone, Copy, Debug)]
pub struct NatRef<'a>(&'a [u8]);
impl<'a> NatRef<'a> {
    pub fn from_le_bytes(bytes: &'a [u8]) -> cdk_rsx_reactor::Result<Self> {
        if bytes.last() == Some(&0) {
            return Err(cdk_rsx_reactor::Error::Codec("Tripwire Nat"));
        }
        Ok(Self(bytes))
    }
    pub fn as_le_bytes(self) -> &'a [u8] {
        self.0
    }
    pub fn try_to_u64(self) -> Option<u64> {
        let mut bytes = [0; 8];
        bytes.get_mut(..self.0.len())?.copy_from_slice(self.0);
        Some(u64::from_le_bytes(bytes))
    }
}
impl Serialize for NatRef<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_bytes(self.0)
    }
}
impl<'a> From<&'a Nat> for NatRef<'a> {
    fn from(value: &'a Nat) -> Self {
        Self(value.as_le_bytes())
    }
}
/// Stack-owned magnitudes for the workflow's existing u64 fields.
pub(crate) struct NatBytes([u8; 8]);
impl NatBytes {
    pub fn new(value: u64) -> Self {
        Self(value.to_le_bytes())
    }
    pub fn as_ref(&self) -> NatRef<'_> {
        let len = self
            .0
            .iter()
            .rposition(|byte| *byte != 0)
            .map_or(0, |at| at + 1);
        NatRef(&self.0[..len])
    }
}
#[derive(Clone, Copy, Debug, Serialize)]
pub struct CommandRef<'a> {
    pub kind: Kind,
    pub run: NatRef<'a>,
    pub job: NatRef<'a>,
    pub units: NatRef<'a>,
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub topic: &'a [u8],
    pub metadata: MetadataRef<'a>,
}
impl Command {
    pub fn as_ref(&self) -> CommandRef<'_> {
        CommandRef {
            kind: self.kind,
            run: (&self.run).into(),
            job: (&self.job).into(),
            units: (&self.units).into(),
            topic: &self.topic,
            metadata: self.metadata.as_ref(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Action {
    pub caller: Principal,
    pub timestamp: Int,
    pub command: Option<Command>,
}
#[derive(Clone, Copy, Serialize)]
pub struct IntRef<'a>(pub bool, pub NatRef<'a>);
#[derive(Clone, Copy, Serialize)]
pub struct ActionRef<'a> {
    pub caller: Principal,
    pub timestamp: IntRef<'a>,
    pub command: Option<CommandRef<'a>>,
}
impl Action {
    pub fn as_ref(&self) -> ActionRef<'_> {
        ActionRef {
            caller: self.caller,
            timestamp: IntRef(
                self.timestamp.is_negative(),
                self.timestamp.magnitude().into(),
            ),
            command: self.command.as_ref().map(Command::as_ref),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransactionError {
    DuplicateOf(Nat),
    TooOld,
    CreatedInFuture(LedgerTime),
    TransactionExpired(LedgerTime),
    CreatedAtTimeRequired,
    InvalidIdentity(String),
    IdempotencyCapacityExceeded(ReplayCapacity),
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    not(feature = "tripwire-workload"),
    derive(cdk_rsx::wire::upstream::Wire),
    wire(crate = "cdk_rsx::wire::upstream")
)]
pub struct LedgerTime {
    pub ledger_time: Int,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    not(feature = "tripwire-workload"),
    derive(cdk_rsx::wire::upstream::Wire),
    wire(crate = "cdk_rsx::wire::upstream")
)]
pub struct ReplayCapacity {
    #[cfg_attr(feature = "tripwire-workload", serde(rename = "maxRecords"))]
    #[cfg_attr(not(feature = "tripwire-workload"), wire(rename = "maxRecords"))]
    pub max_records: Nat,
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
    TransactionTooLarge(TransactionSize),
    PayloadEncodingFailed(String),
    RecordTransformFailed(String),
    ReadTransformFailed(String),
    BlindingKeyUnavailable,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    not(feature = "tripwire-workload"),
    derive(cdk_rsx::wire::upstream::Wire),
    wire(crate = "cdk_rsx::wire::upstream")
)]
pub struct TransactionSize {
    #[cfg_attr(feature = "tripwire-workload", serde(rename = "actualBytes"))]
    #[cfg_attr(not(feature = "tripwire-workload"), wire(rename = "actualBytes"))]
    pub actual_bytes: Nat,
    #[cfg_attr(feature = "tripwire-workload", serde(rename = "maxBytes"))]
    #[cfg_attr(not(feature = "tripwire-workload"), wire(rename = "maxBytes"))]
    pub max_bytes: Nat,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DispatchError {
    App(BusinessError),
    Rechain(LibraryError),
}
pub type DispatchResult = core::result::Result<Nat, DispatchError>;
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(
    not(feature = "tripwire-workload"),
    derive(cdk_rsx::wire::upstream::Wire),
    wire(crate = "cdk_rsx::wire::upstream")
)]
pub struct Metrics {
    pub instructions: u64,
    #[cfg_attr(feature = "tripwire-workload", serde(rename = "elapsedNanos"))]
    #[cfg_attr(not(feature = "tripwire-workload"), wire(rename = "elapsedNanos"))]
    pub elapsed_nanos: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DispatchOutput {
    pub result: DispatchResult,
    pub caller: Principal,
    pub metrics: Option<Metrics>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(
    not(feature = "tripwire-workload"),
    derive(cdk_rsx::wire::upstream::Wire),
    wire(crate = "cdk_rsx::wire::upstream")
)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrowed_command_and_action_preserve_exact_wire_contracts() {
        let limits = cdk_rsx_reactor::wire::PAYLOAD_LIMITS;
        for magnitude in [vec![], vec![1], vec![255; 80], vec![255; 256]] {
            for memo in [None, Some(vec![]), Some(vec![0, 255, 17])] {
                let command = Command {
                    kind: Kind::Audit,
                    run: Nat::from_le_bytes(magnitude.clone()).unwrap(),
                    job: Nat::from_le_bytes(magnitude.clone()).unwrap(),
                    units: Nat::from_le_bytes(magnitude.clone()).unwrap(),
                    topic: vec![7; 256],
                    metadata: Metadata {
                        memo,
                        created_at_time: Some(0),
                        expire_at: Some(u64::MAX),
                    },
                };
                assert_eq!(
                    cdk_rsx::wire::encode(&command.as_ref(), limits).unwrap(),
                    cdk_rsx::wire::encode(&command, limits).unwrap(),
                );
                for present in [false, true] {
                    let action = Action {
                        caller: Principal::from_slice(&[1; 29]),
                        timestamp: Int::new(!magnitude.is_empty(), command.run.clone()).unwrap(),
                        command: present.then(|| command.clone()),
                    };
                    assert_eq!(
                        cdk_rsx::wire::encode(&action.as_ref(), limits).unwrap(),
                        cdk_rsx::wire::encode(&action, limits).unwrap(),
                    );
                }
            }
        }
    }
}
