//! Complete V1 retained Reactor transport and scheduling state.
//! Public Wire DTOs remain separate, transient values with the same field order.
use cdk_rsx::Principal;
use cdk_rsx_collections::nyxus::{Map, NyxusData, Queue, Rc, Set, SharedString, Vec};
use serde::{Deserialize, Serialize};
#[cfg(not(feature = "tripwire"))]
pub type PayloadBytes = cdk_rsx_collections::nyxus::SharedSlice<u8>;

/// Immutable sharing of the exact retained allocation filled at Tripwire ingress.
#[cfg(feature = "tripwire")]
#[repr(C, u8)]
#[derive(Clone, Debug, PartialEq, Eq, NyxusData, cdk_rsx_memory_abi::Tagged)]
pub enum PayloadBytes {
    Shared(cdk_rsx_collections::nyxus::SharedSlice<u8>) = 0,
    Direct(Rc<Vec<u8>>) = 1,
}
#[cfg(feature = "tripwire")]
impl PayloadBytes {
    pub fn from_vec(bytes: Vec<u8>) -> Self {
        Self::Direct(Rc::new(bytes))
    }
    pub fn copy_from_slice(bytes: &[u8]) -> Self {
        Self::Shared(cdk_rsx_collections::nyxus::SharedSlice::copy_from_slice(
            bytes,
        ))
    }
    pub fn as_slice(&self) -> &[u8] {
        match self {
            Self::Shared(v) => v.as_slice(),
            Self::Direct(v) => v.as_slice(),
        }
    }
    pub fn ptr_eq(left: &Self, right: &Self) -> bool {
        match (left, right) {
            (Self::Shared(a), Self::Shared(b)) => {
                cdk_rsx_collections::nyxus::SharedSlice::ptr_eq(a, b)
            }
            (Self::Direct(a), Self::Direct(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
    pub fn strong_count(value: &Self) -> usize {
        match value {
            Self::Shared(v) => cdk_rsx_collections::nyxus::SharedSlice::strong_count(v),
            Self::Direct(v) => Rc::strong_count(v),
        }
    }
    pub fn shares_slice(&self, other: &cdk_rsx_collections::nyxus::SharedSlice<u8>) -> bool {
        matches!(self,Self::Shared(v) if cdk_rsx_collections::nyxus::SharedSlice::ptr_eq(v,other))
    }
}
#[cfg(feature = "tripwire")]
impl std::ops::Deref for PayloadBytes {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        self.as_slice()
    }
}
#[cfg(feature = "tripwire")]
impl AsRef<[u8]> for PayloadBytes {
    fn as_ref(&self) -> &[u8] {
        self.as_slice()
    }
}

#[repr(C, u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData, cdk_rsx_memory_abi::Tagged)]
pub enum SavedOption<T: NyxusData> {
    None = 0,
    Some(T) = 1,
}
impl<T: NyxusData> Default for SavedOption<T> {
    fn default() -> Self {
        Self::None
    }
}
impl<T: NyxusData> SavedOption<T> {
    pub fn as_ref(&self) -> Option<&T> {
        match self {
            Self::None => None,
            Self::Some(value) => Some(value),
        }
    }
    pub fn as_mut(&mut self) -> Option<&mut T> {
        match self {
            Self::None => None,
            Self::Some(value) => Some(value),
        }
    }
    pub fn is_some(&self) -> bool {
        matches!(self, Self::Some(_))
    }
    pub fn is_none(&self) -> bool {
        !self.is_some()
    }
    pub fn take(&mut self) -> Option<T> {
        std::mem::replace(self, Self::None).into_option()
    }
    pub fn into_option(self) -> Option<T> {
        match self {
            Self::None => None,
            Self::Some(value) => Some(value),
        }
    }
    pub fn snapshot(&self) -> Option<T>
    where
        T: Clone,
    {
        self.as_ref().cloned()
    }
}
impl<T: NyxusData> From<Option<T>> for SavedOption<T> {
    fn from(value: Option<T>) -> Self {
        match value {
            None => Self::None,
            Some(value) => Self::Some(value),
        }
    }
}
// Serialize the ordinary Option contract, not this carrier's Rust enum layout.
impl<T: NyxusData + Serialize> Serialize for SavedOption<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.as_ref().serialize(serializer)
    }
}

#[repr(u8)]
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    cdk_rsx::WireType,
    Serialize,
    Deserialize,
    NyxusData,
    cdk_rsx_memory_abi::Tagged,
)]
pub enum Priority {
    Control = 0,
    Interactive = 1,
    Maintenance = 2,
}
impl Priority {
    pub const ALL: [Self; 3] = [Self::Control, Self::Interactive, Self::Maintenance];
    pub const fn rank(self) -> usize {
        self as usize
    }
}
#[repr(C)]
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, cdk_rsx::WireType, Serialize, Deserialize, NyxusData,
)]
pub struct Address {
    pub canister: Principal,
    pub id: u64,
}
impl Ord for Address {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.canister
            .as_slice()
            .cmp(other.canister.as_slice())
            .then(self.id.cmp(&other.id))
    }
}
impl PartialOrd for Address {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData, cdk_rsx_memory_abi::Tagged)]
pub enum CompletionKind {
    Response = 0,
    Event = 1,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData)]
pub struct IncomingKey {
    pub sender: Principal,
    pub priority: Priority,
    pub sequence: u64,
}
impl Ord for IncomingKey {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.sender
            .as_slice()
            .cmp(other.sender.as_slice())
            .then(self.priority.cmp(&other.priority))
            .then(self.sequence.cmp(&other.sequence))
    }
}
impl PartialOrd for IncomingKey {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData)]
pub struct SchedulerSettings {
    pub instruction_budget: u64,
    pub max_callbacks: u32,
    pub reserved_control: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData)]
pub struct Settings {
    pub scheduler: SchedulerSettings,
    pub max_batch_items: u32,
    pub max_batch_bytes: u32,
    pub call_timeout_millis: u32,
    pub retry_millis: u32,
    pub max_retry_millis: u32,
}

fn serialize_vec_bytes<S: serde::Serializer>(
    value: &Vec<u8>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_bytes(value.as_slice())
}
fn serialize_rc_bytes<S: serde::Serializer>(
    value: &PayloadBytes,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_bytes(value.as_slice())
}
#[repr(C)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, NyxusData)]
pub struct SavedOrigin {
    pub(in crate::transport) caller: Principal,
    pub(in crate::transport) issuer: Principal,
    #[serde(serialize_with = "serialize_vec_bytes")]
    pub(in crate::transport) operation: Vec<u8>,
}
#[repr(C, u8)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, NyxusData, cdk_rsx_memory_abi::Tagged)]
pub enum SharedOutcome {
    Reply(#[serde(serialize_with = "serialize_rc_bytes")] PayloadBytes) = 0,
    Expired = 1,
}
#[repr(C, u8)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, NyxusData, cdk_rsx_memory_abi::Tagged)]
pub enum SharedPayload {
    Request {
        id: u64,
        route: SharedString,
        #[serde(serialize_with = "serialize_rc_bytes")]
        body: PayloadBytes,
        expires_at: SavedOption<u64>,
    } = 0,
    Response {
        id: u64,
        route: SharedString,
        outcome: SharedOutcome,
    } = 1,
    Notify {
        route: SharedString,
        #[serde(serialize_with = "serialize_rc_bytes")]
        body: PayloadBytes,
    } = 2,
    Event {
        id: u64,
        #[serde(serialize_with = "serialize_rc_bytes")]
        body: PayloadBytes,
    } = 3,
}
#[repr(C)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, NyxusData)]
pub struct SharedFrame {
    pub sequence: u64,
    pub origin: Rc<SavedOrigin>,
    pub required_reader: u32,
    pub payload: SharedPayload,
    #[serde(skip)]
    pub(in crate::transport) wire_bytes: u64,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, NyxusData)]
pub struct Metrics {
    pub sent_batches: u64,
    pub received_batches: u64,
    pub acknowledgements: u64,
    pub call_failures: u64,
    pub sent_requests: u64,
    pub sent_results: u64,
    pub sent_notifications: u64,
    pub sent_events: u64,
    pub accepted_frames: u64,
    pub duplicate_frames: u64,
    pub processed_requests: u64,
    pub processed_notifications: u64,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, NyxusData)]
pub struct Stats {
    pub peers: u64,
    pub incoming: u64,
    pub outgoing: u64,
    pub completions: u64,
    pub active_calls: u32,
    pub peak_active_calls: u32,
    pub attempts: u64,
    pub processed: u64,
    pub subscriptions: u64,
    pub publications: u64,
    pub recipients: u64,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct Indexes {
    pub(in crate::transport) canister: Principal,
    pub(in crate::transport) reader_version: u32,
    pub(in crate::transport) ticket: u64,
    pub(in crate::transport) sends: [Map<Alarm, Principal>; 3],
    pub(in crate::transport) send_keys: Map<(Principal, Priority), Alarm>,
    pub(in crate::transport) ready: [Queue<(Alarm, IncomingKey)>; 3],
    pub(in crate::transport) delayed: [Map<Alarm, IncomingKey>; 3],
    pub(in crate::transport) in_flight: Set<Principal>,
    pub(in crate::transport) incoming: u64,
    pub(in crate::transport) outgoing: u64,
    pub(in crate::transport) subscriptions: u64,
    pub(in crate::transport) recipients: u64,
    pub(in crate::transport) attempts: u64,
    pub(in crate::transport) processed: u64,
    pub(in crate::transport) peak: u32,
    pub(in crate::transport) metrics: Metrics,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct Incoming {
    pub(in crate::transport) frame: SharedFrame,
    pub(in crate::transport) due: u64,
    pub(in crate::transport) blocked: bool,
    pub(in crate::transport) retry_millis: u32,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct Lane {
    pub(in crate::transport) next_sequence: u64,
    pub(in crate::transport) accepted: u64,
    pub(in crate::transport) acknowledged: u64,
    pub(in crate::transport) due: u64,
    pub(in crate::transport) retry_millis: u32,
    pub(in crate::transport) outgoing: Queue<SharedFrame>,
    pub(in crate::transport) incoming: Map<u64, Incoming>,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct Peer {
    pub(in crate::transport) lanes: [Lane; 3],
    pub(in crate::transport) contact_due: u64,
    pub(in crate::transport) contact_retry_millis: u32,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct Completion {
    pub(in crate::transport) producer: Principal,
    pub(in crate::transport) kind: CompletionKind,
    pub(in crate::transport) route: SavedOption<SharedString>,
    pub(in crate::transport) value: SavedOption<SharedOutcome>,
    pub(in crate::transport) fenced: bool,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct Publication {
    pub(in crate::transport) origin: Rc<SavedOrigin>,
    pub(in crate::transport) body: PayloadBytes,
    pub(in crate::transport) required_reader: u32,
    pub(in crate::transport) recipients: Set<Address>,
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData)]
pub struct PeerKey(pub(in crate::transport) Principal);
impl std::borrow::Borrow<[u8]> for PeerKey {
    fn borrow(&self) -> &[u8] {
        self.0.as_slice()
    }
}
impl Ord for PeerKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.as_slice().cmp(other.0.as_slice())
    }
}
impl PartialOrd for PeerKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
#[repr(C)]
#[derive(NyxusData)]
pub struct State {
    pub(in crate::transport) settings: Settings,
    pub(in crate::transport) peer_order: Vec<Principal>,
    pub(in crate::transport) peers: Map<PeerKey, Peer>,
    pub(in crate::transport) completions: Map<u64, Completion>,
    pub(in crate::transport) topics: Map<Vec<u8>, Set<Address>>,
    pub(in crate::transport) publications: Map<u64, Publication>,
    pub(in crate::transport) next_completion: u64,
    pub(in crate::transport) next_publication: u64,
    pub(in crate::transport) active_calls: u32,
}

pub type Alarm = (u64, u64);
impl Indexes {
    pub(in crate::transport) fn new(canister: Principal, reader_version: u32) -> Self {
        Self {
            canister,
            reader_version,
            ticket: 0,
            sends: std::array::from_fn(|_| Map::new()),
            send_keys: Map::new(),
            ready: std::array::from_fn(|_| Queue::new()),
            delayed: std::array::from_fn(|_| Map::new()),
            in_flight: Set::new(),
            incoming: 0,
            outgoing: 0,
            subscriptions: 0,
            recipients: 0,
            attempts: 0,
            processed: 0,
            peak: 0,
            metrics: Metrics::default(),
        }
    }
}
impl State {
    pub(in crate::transport) fn new(settings: Settings) -> Self {
        Self {
            settings,
            peer_order: Vec::new(),
            peers: Map::new(),
            completions: Map::new(),
            topics: Map::new(),
            publications: Map::new(),
            next_completion: 0,
            next_publication: 0,
            active_calls: 0,
        }
    }
}

#[cdk_rsx_store::memory(owner = crate::transport, data = Indexes, key = RUNTIME_KEY)]
pub struct RuntimeMemory;
#[cdk_rsx_store::memory(owner = crate::transport, data = State, key = REACTOR_KEY, dependencies = [cdk_rsx::wire::WIRE_POLICY])]
pub struct ReactorMemory;
