//! Complete V1 retained Reactor transport and scheduling state.
//! Public Wire DTOs remain separate, transient values with the same field order.
use cdk_rsx::Principal;
use serde::{Deserialize, Serialize};
use cdk_rsx_common::hylix::{Map, Queue, Rc, HylixValue, Set, SharedSlice, SharedString, Vec};

#[repr(C, u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, HylixValue, cdk_rsx_memory_abi::Tagged, cdk_rsx_engine_hylix::Codec)]
pub enum SavedOption<T: HylixValue> {
    None = 0,
    Some(T) = 1,
}
impl<T: HylixValue> Default for SavedOption<T> {
    fn default() -> Self {
        Self::None
    }
}
impl<T: HylixValue> SavedOption<T> {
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
impl<T: HylixValue> From<Option<T>> for SavedOption<T> {
    fn from(value: Option<T>) -> Self {
        match value {
            None => Self::None,
            Some(value) => Self::Some(value),
        }
    }
}
// Serialize the ordinary Option contract, not this carrier's Rust enum layout.
impl<T: HylixValue + Serialize> Serialize for SavedOption<T> {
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
    HylixValue,
    cdk_rsx_memory_abi::Tagged,
 cdk_rsx_engine_hylix::Codec)]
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
    Clone, Copy, Debug, PartialEq, Eq, cdk_rsx::WireType, Serialize, Deserialize, HylixValue,
 cdk_rsx_engine_hylix::Codec)]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, HylixValue, cdk_rsx_memory_abi::Tagged, cdk_rsx_engine_hylix::Codec)]
pub enum CompletionKind {
    Response = 0,
    Event = 1,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, HylixValue, cdk_rsx_engine_hylix::Codec)]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct SchedulerSettings {
    pub instruction_budget: u64,
    pub max_callbacks: u32,
    pub reserved_control: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Settings {
    pub scheduler: SchedulerSettings,
    pub max_batch_items: u32,
    pub max_batch_bytes: u32,
    pub call_timeout_millis: u32,
    pub retry_millis: u32,
    pub max_retry_millis: u32,
}

fn serialize_vec_bytes<S: serde::Serializer>(
    value: &SharedSlice<u8>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_bytes(value.as_slice())
}
fn serialize_rc_bytes<S: serde::Serializer>(
    value: &SharedSlice<u8>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_bytes(value.as_slice())
}
#[repr(C)]
#[derive(Debug, PartialEq, Eq, Serialize, HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct SavedOrigin {
    pub(in crate::transport) caller: Principal,
    pub(in crate::transport) issuer: Principal,
    #[serde(serialize_with = "serialize_vec_bytes")]
    pub(in crate::transport) operation: SharedSlice<u8>,
}
#[repr(C, u8)]
#[derive(Debug, PartialEq, Eq, Serialize, HylixValue, cdk_rsx_memory_abi::Tagged, cdk_rsx_engine_hylix::Codec)]
pub enum SharedOutcome {
    Reply(#[serde(serialize_with = "serialize_rc_bytes")] SharedSlice<u8>) = 0,
    Expired = 1,
}
#[repr(C, u8)]
#[derive(Debug, PartialEq, Eq, Serialize, HylixValue, cdk_rsx_memory_abi::Tagged, cdk_rsx_engine_hylix::Codec)]
pub enum SharedPayload {
    Request {
        id: u64,
        route: SharedString,
        #[serde(serialize_with = "serialize_rc_bytes")]
        body: SharedSlice<u8>,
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
        body: SharedSlice<u8>,
    } = 2,
    Event {
        id: u64,
        #[serde(serialize_with = "serialize_rc_bytes")]
        body: SharedSlice<u8>,
    } = 3,
}
#[repr(C)]
#[derive(Debug, PartialEq, Eq, Serialize, HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct SharedFrame {
    pub sequence: u64,
    pub origin: Rc<SavedOrigin>,
    pub required_reader: u32,
    pub payload: SharedPayload,
    #[serde(skip)]
    pub(in crate::transport) wire_bytes: u64,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, HylixValue, cdk_rsx_engine_hylix::Codec)]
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, HylixValue, cdk_rsx_engine_hylix::Codec)]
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
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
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
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Incoming {
    pub(in crate::transport) frame: SharedFrame,
    pub(in crate::transport) due: u64,
    pub(in crate::transport) blocked: bool,
    pub(in crate::transport) retry_millis: u32,
}
#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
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
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Peer {
    pub(in crate::transport) lanes: [Lane; 3],
    pub(in crate::transport) contact_due: u64,
    pub(in crate::transport) contact_retry_millis: u32,
}
#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Completion {
    pub(in crate::transport) producer: Principal,
    pub(in crate::transport) kind: CompletionKind,
    pub(in crate::transport) route: SavedOption<SharedString>,
    pub(in crate::transport) value: SavedOption<SharedOutcome>,
    pub(in crate::transport) fenced: bool,
}
#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Publication {
    pub(in crate::transport) origin: Rc<SavedOrigin>,
    pub(in crate::transport) body: SharedSlice<u8>,
    pub(in crate::transport) required_reader: u32,
    pub(in crate::transport) recipients: Set<Address>,
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, HylixValue, cdk_rsx_engine_hylix::Codec)]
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
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct State {
    pub(in crate::transport) settings: Settings,
    pub(in crate::transport) peer_order: Vec<Principal>,
    pub(in crate::transport) peers: Map<PeerKey, Peer>,
    pub(in crate::transport) completions: Map<u64, Completion>,
    pub(in crate::transport) topics: Map<SharedSlice<u8>, Set<Address>>,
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

#[cdk_rsx_store::memory(owner = crate::transport, data = Indexes, key = RUNTIME_KEY, hylix, dependencies = [cdk_rsx_common::hylix::CARRIER_POLICY])]
pub struct RuntimeMemory;
#[cdk_rsx_store::memory(owner = crate::transport, data = State, key = REACTOR_KEY, hylix, dependencies = [cdk_rsx_common::hylix::CARRIER_POLICY])]
pub struct ReactorMemory;





impl cdk_rsx_collections::hylix::Key<[u8]> for PeerKey {
 fn compare(&self,other:&[u8],_:&dyn cdk_rsx_engine_hylix::Storage)->std::cmp::Ordering { self.0.as_slice().cmp(other) }
}

impl SharedOutcome {
 pub(in crate::transport) fn share(&self)->Self { match self {Self::Reply(bytes)=>Self::Reply(bytes.share()),Self::Expired=>Self::Expired} }
}
