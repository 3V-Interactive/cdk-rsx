//! Fresh complete Nyxus Takt state. No historical layout reader is kept.
//!
//! Every owned allocation uses Nyxus. Explicit tags avoid relying on Rust's
//! Option/enum niche choices in the physical certificate. Shared byte/child
//! arrays use the source-owned SharedSlice<T> allocation recipe; elements and
//! immutable sharing remain direct, without a separate Vec header allocation.
use cdk_rsx::Principal;
use cdk_rsx_collections::nyxus::{Map, NyxusData, Queue, Rc, Set, SharedSlice, String, Vec};
use std::cell::RefCell;

/// Frozen application payload interpretation, separate from executable graph
/// behavior. Implement in the application memory version with every declaration,
/// key/hash/drop interpretation dependency included in the source digest.
///
/// # Safety
/// CONTRACT must change when those saved declarations/interpretations change;
/// unchanged physical layouts alone do not establish semantic compatibility.
pub unsafe trait PayloadContract: NyxusData {
    const CONTRACT: [u8; 32];
}
macro_rules! scalar_contract {
    ($($ty:ty),* $(,)?) => {$ (
        // SAFETY: fixed primitive value interpretation has no hidden dependencies.
        unsafe impl PayloadContract for $ty {
            const CONTRACT:[u8;32] = cdk_rsx_memory_abi::semantic_source(concat!("takt/scalar/",stringify!($ty)), &[]);
        }
    )*};
}
scalar_contract!(
    (),
    bool,
    char,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    f32,
    f64
);

/// Opaque owner contract for one complete typed workflow memory.
#[cdk_rsx_store::memory(owner = crate::memory, data = State<D, E>, sources = [include_str!("cell.rs"), include_str!("node_table.rs")], dependencies = [D::CONTRACT, E::CONTRACT, cdk_rsx::wire::WIRE_POLICY])]
pub struct Workflow<D: PayloadContract, E: PayloadContract>;
impl<D: PayloadContract, E: PayloadContract> Workflow<D, E> {
    pub fn create<'s>(
        scope: &cdk_rsx_store::Scope<'s>,
    ) -> cdk_rsx_store::Result<cdk_rsx_store::Detached<'s, Self>> {
        scope.create(&Self::KEY, State::default())
    }
    pub(crate) fn bind(
        reference: cdk_rsx_store::ModuleRef<Self>,
    ) -> cdk_rsx_store::binding::Memory<Self> {
        cdk_rsx_store::binding::Memory::bind(reference, &Self::KEY)
    }
}

/// Private versioned cell layout. Capability-gated borrow methods and guards
/// live in `memory::cell`; the complete saved carrier stays in this version.
#[repr(transparent)]
pub(crate) struct Cell<T: NyxusData> {
    pub(super) value: RefCell<T>,
}
// SAFETY: admitted T is the only payload. The private raw cell is reachable only
// by the memory implementation, whose read/write guards require Access/Scope and
// retain the shared frame's counted Loan. No public DTO exposes Cell or guards.
// RefCell's actual borrow-flag/value layout is a physical certificate root.
unsafe impl<T: NyxusData> NyxusData for Cell<T> {
    const __NYXUS_POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
        "takt-owner-cell-v1",
        &[include_str!("v1.rs"), include_str!("cell.rs")],
    );
}

/// Persisted optional data with a source-controlled tag. Borrowed projections
/// return ordinary transient Options; they never reinterpret this enum's bytes.
#[repr(C, u8)]
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    NyxusData,
    cdk_rsx_memory_abi::Tagged,
)]
pub(crate) enum StoredOption<T> {
    #[default]
    None = 0,
    Some(T) = 1,
}
impl<T> StoredOption<T> {
    pub(crate) const fn is_some(&self) -> bool {
        matches!(self, Self::Some(_))
    }
    pub(crate) const fn is_none(&self) -> bool {
        !self.is_some()
    }
    pub(crate) const fn as_ref(&self) -> Option<&T> {
        match self {
            Self::None => None,
            Self::Some(value) => Some(value),
        }
    }
    pub(crate) const fn as_mut(&mut self) -> Option<&mut T> {
        match self {
            Self::None => None,
            Self::Some(value) => Some(value),
        }
    }
    pub(crate) fn as_deref(&self) -> Option<&T::Target>
    where
        T: std::ops::Deref,
    {
        self.as_ref().map(std::ops::Deref::deref)
    }
    pub(crate) fn into_option(self) -> Option<T> {
        match self {
            Self::None => None,
            Self::Some(value) => Some(value),
        }
    }
    pub(crate) fn map<U>(self, f: impl FnOnce(T) -> U) -> Option<U> {
        self.into_option().map(f)
    }
    pub(crate) fn is_none_or(self, f: impl FnOnce(T) -> bool) -> bool {
        self.into_option().is_none_or(f)
    }
    pub(crate) fn expect(self, message: &str) -> T {
        self.into_option().expect(message)
    }
    pub(crate) fn ok_or<E>(self, error: E) -> Result<T, E> {
        self.into_option().ok_or(error)
    }
    pub(crate) fn take(&mut self) -> Option<T> {
        std::mem::replace(self, Self::None).into_option()
    }
}
impl<T> From<Option<T>> for StoredOption<T> {
    fn from(value: Option<T>) -> Self {
        match value {
            None => Self::None,
            Some(value) => Self::Some(value),
        }
    }
}
impl<T> From<StoredOption<T>> for Option<T> {
    fn from(value: StoredOption<T>) -> Self {
        value.into_option()
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, NyxusData)]
pub struct Key {
    pub namespace: u64,
    pub execution: u64,
    pub node: u32,
    pub visit: u64,
    pub version: u32,
}
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData, cdk_rsx_memory_abi::Tagged)]
pub enum Safety {
    ReadOnly = 0,
    Idempotent = 1,
    Reconcile = 2,
}
#[repr(C, u8)]
#[derive(Clone, Debug, PartialEq, Eq, NyxusData, cdk_rsx_memory_abi::Tagged)]
pub enum Failure<E> {
    App(E) = 0,
    Unknown = 1,
    Timeout = 2,
    Capacity = 3,
}
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData, cdk_rsx_memory_abi::Tagged)]
pub enum BlockReason {
    Unknown = 0,
    Timeout = 1,
    RetryExhausted = 2,
    StorageLimit = 3,
}
#[repr(C, u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData, cdk_rsx_memory_abi::Tagged)]
pub enum Phase {
    Ready = 0,
    QueuedCall = 1,
    Calling = 2,
    Received = 3,
    RetryWait = 4,
    Waiting = 5,
    Awaiting = 6,
    Joining = 7,
    Blocked(BlockReason) = 8,
}
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData, cdk_rsx_memory_abi::Tagged)]
pub enum Transport {
    Reactor = 0,
    NativeUpdate = 1,
    NativeQuery = 2,
}
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData, cdk_rsx_memory_abi::Tagged)]
pub enum Priority {
    Interactive = 0,
    Maintenance = 1,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData)]
pub struct ExternalAddress {
    pub canister: Principal,
    pub id: u64,
}
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData, cdk_rsx_memory_abi::Tagged)]
pub enum EventKind {
    Entered = 0,
    AttemptStarted = 1,
    Received = 2,
    RetryScheduled = 3,
    Waiting = 4,
    Blocked = 5,
    Completed = 6,
    Failed = 7,
    Restored = 8,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData)]
pub struct TraceEvent {
    pub sequence: u64,
    pub at: u64,
    pub key: Key,
    pub kind: EventKind,
    pub attempt: u32,
}

/// The exact prepared remote request, captured once before effect publication.
#[repr(C)]
#[derive(Clone, Debug, PartialEq, Eq, NyxusData)]
pub(crate) struct SavedRequest {
    pub canister: Principal,
    pub caller: Principal,
    pub route: String,
    pub reader_version: u32,
    pub args: SharedSlice<u8>,
    pub expires_at: StoredOption<u64>,
    pub transport: Transport,
    pub priority: Priority,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, NyxusData)]
pub(crate) struct Work {
    pub execution: u64,
    pub node: u32,
    pub visit: u64,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, NyxusData)]
pub(crate) struct WakeKey {
    pub at: u64,
    pub ticket: u64,
}
#[repr(C, u8)]
#[derive(Clone, Copy, Debug, NyxusData, cdk_rsx_memory_abi::Tagged)]
pub(crate) enum Wake {
    Node(Work) = 0,
    Expire(u64) = 1,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, NyxusData)]
pub(crate) struct CallIdentity {
    pub key: Key,
    pub attempt: u32,
}
#[repr(C)]
#[derive(Clone, Copy, NyxusData)]
pub(crate) struct Parent {
    pub node: u32,
    pub branch: u32,
}
#[repr(C, u8)]
#[derive(Clone, NyxusData, cdk_rsx_memory_abi::Tagged)]
pub(crate) enum SharedOutcome<D: NyxusData, E: NyxusData> {
    Ok(Rc<D>) = 0,
    Err(Failure<Rc<E>>) = 1,
}
#[repr(C, u8)]
#[derive(Clone, NyxusData, cdk_rsx_memory_abi::Tagged)]
pub(crate) enum SharedStatus<D: NyxusData, E: NyxusData> {
    Running = 0,
    Succeeded(Rc<D>) = 1,
    Failed(Failure<Rc<E>>) = 2,
}
#[repr(C)]
#[derive(Clone, NyxusData)]
pub(crate) struct Task<D: NyxusData, E: NyxusData> {
    pub key: Key,
    pub input: Rc<D>,
    pub safety: Safety,
    pub safe_until: StoredOption<u64>,
    pub retries: [u32; 16],
    pub attempt: u32,
    pub uncertain: bool,
    pub reply: StoredOption<SharedOutcome<D, E>>,
    pub request: StoredOption<Rc<SavedRequest>>,
    pub handler: bool,
    pub external: StoredOption<ExternalAddress>,
    pub next: StoredOption<u32>,
    pub resolved_through: u32,
}
#[repr(C)]
#[derive(Clone, NyxusData)]
pub(crate) struct Node<D: NyxusData, E: NyxusData> {
    pub id: u32,
    pub parent: StoredOption<Parent>,
    pub step: u32,
    pub data: Rc<D>,
    pub visit: u64,
    pub visit_finished: bool,
    pub phase: Phase,
    pub task: StoredOption<Task<D, E>>,
    pub wake: StoredOption<WakeKey>,
    pub queued: bool,
    pub continuation: StoredOption<u32>,
    pub producer: StoredOption<Principal>,
    pub children: StoredOption<SharedSlice<u32>>,
    pub results: StoredOption<Rc<Cell<Map<u32, SharedOutcome<D, E>>>>>,
    pub remaining: u32,
}
/// Sorted live nodes only. IDs remain the full monotonic execution-local u32;
/// neither their magnitude nor removed IDs determine allocation size.
#[repr(C)]
#[derive(NyxusData)]
pub(crate) struct NodeTable<D: NyxusData, E: NyxusData> {
    pub(super) entries: Vec<Node<D, E>>,
}
pub(crate) type Nodes<D, E> = Rc<Cell<NodeTable<D, E>>>;
#[repr(C)]
#[derive(Clone, NyxusData)]
pub(crate) struct Execution<D: NyxusData, E: NyxusData> {
    pub id: u64,
    pub version: u32,
    pub signature: StoredOption<[u8; 32]>,
    pub input: Rc<D>,
    pub created_at: u64,
    pub nodes: Nodes<D, E>,
    pub status: SharedStatus<D, E>,
    pub finished_at: StoredOption<u64>,
    pub expiry: StoredOption<WakeKey>,
    pub next_node: u32,
    pub history: StoredOption<Rc<Cell<Queue<TraceEvent>>>>,
    pub history_capacity: usize,
    pub trace_sequence: u64,
    pub trace_generation: u64,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct State<D: NyxusData, E: NyxusData> {
    pub(crate) executions: Map<u64, Execution<D, E>>,
    pub(crate) results: Set<u64>,
    pub(crate) ready: Queue<Work>,
    pub(crate) calls: Queue<Work>,
    pub(crate) coordinated: Queue<Work>,
    pub(crate) wakes: Map<WakeKey, Wake>,
    pub(crate) physical: Set<CallIdentity>,
    pub(crate) prefer_coordinated: bool,
    pub(crate) next_id: u64,
    pub(crate) next_wake: u64,
    pub(crate) pending: u32,
    pub(crate) logical_calls: u32,
    pub(crate) active_calls: u32,
}
impl<D: NyxusData, E: NyxusData> Default for State<D, E> {
    fn default() -> Self {
        Self {
            executions: Map::new(),
            results: Set::new(),
            ready: Queue::new(),
            calls: Queue::new(),
            coordinated: Queue::new(),
            wakes: Map::new(),
            physical: Set::new(),
            prefer_coordinated: true,
            next_id: 0,
            next_wake: 0,
            pending: 0,
            logical_calls: 0,
            active_calls: 0,
        }
    }
}

/// Persisted shared accounting and diagnostic totals; callbacks/leases stay
/// transient in the Runtime service and are reconstructed after binding.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, NyxusData)]
pub struct RuntimeStats {
    pub pending: u32,
    pub logical_calls: u32,
    pub physical_calls: u32,
}
#[repr(C)]
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, NyxusData, cdk_rsx::WireType, serde::Serialize,
)]
pub struct WorkflowMetrics {
    pub entered: u64,
    pub completed: u64,
    pub failed: u64,
    pub attempts: u64,
    pub admitted: u64,
    pub succeeded: u64,
    pub failed_executions: u64,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct RuntimeState {
    pub(crate) counts: RuntimeStats,
    pub(crate) metrics: WorkflowMetrics,
    pub(crate) tracing: Map<u64, bool>,
}
impl Default for RuntimeState {
    fn default() -> Self {
        Self {
            counts: Default::default(),
            metrics: Default::default(),
            tracing: Map::new(),
        }
    }
}
/// Opaque owner contract for the one shared canister-wide Takt Runtime.
#[cdk_rsx_store::memory(owner = crate::memory, data = RuntimeState, key = associated, sources = [include_str!("cell.rs"), include_str!("node_table.rs")])]
pub struct RuntimeMemory;
impl RuntimeMemory {
    pub fn create<'s>(
        scope: &cdk_rsx_store::Scope<'s>,
    ) -> cdk_rsx_store::Result<cdk_rsx_store::Detached<'s, Self>> {
        scope.create(&Self::KEY, RuntimeState::default())
    }
    pub(crate) fn bind(
        reference: cdk_rsx_store::ModuleRef<Self>,
    ) -> cdk_rsx_store::binding::Memory<Self> {
        cdk_rsx_store::binding::Memory::bind(reference, &Self::KEY)
    }
}
