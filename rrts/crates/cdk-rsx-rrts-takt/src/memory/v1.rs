//! Fresh complete Hylix Takt state. No historical layout reader is kept.
//!
//! Every owned domain allocation uses stable memory. Explicit tags avoid relying on Rust's
//! Option/enum niche choices in the physical certificate. Shared byte/child
//! arrays use the source-owned SharedSlice<T> allocation recipe; elements and
//! immutable sharing remain direct, without a separate Vec header allocation.
use cdk_rsx::Principal;
use cdk_rsx_collections::hylix::SharedCellIdentity;
use cdk_rsx_common::hylix::{
    HylixValue, Identity, Map, Payload, Queue, Rc, Set, SharedSlice, String,
};

/// Frozen application payload interpretation, separate from executable graph
/// behavior. Implement in the application memory version with every declaration,
/// key/hash/drop interpretation dependency included in the source digest.
///
/// # Safety
/// CONTRACT must change when those saved declarations/interpretations change;
/// unchanged physical layouts alone do not establish semantic compatibility.
pub unsafe trait PayloadContract:
    serde::Serialize + serde::de::DeserializeOwned + Clone + 'static
{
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
#[cdk_rsx_store::memory(owner = crate::memory, data = State<D, E>, sources = [include_str!("cell.rs"), include_str!("node_table.rs")], dependencies = [D::CONTRACT, E::CONTRACT, cdk_rsx_common::hylix::CARRIER_POLICY], hylix)]
pub struct Workflow<D: PayloadContract, E: PayloadContract>;
impl<D: PayloadContract, E: PayloadContract> Workflow<D, E> {
    pub fn create<'s>(
        scope: &cdk_rsx_store::Scope<'s>,
    ) -> cdk_rsx_store::Result<cdk_rsx_store::Detached<'s, Self>> {
        cdk_rsx_store::hylix::create(scope, &Self::KEY, State::default())
    }
    pub(crate) fn bind(
        reference: cdk_rsx_store::ModuleRef<Self>,
    ) -> cdk_rsx_store::hylix::binding::Memory<Self> {
        cdk_rsx_store::hylix::binding::Memory::bind(reference, &Self::KEY)
    }
}

/// Shared Hylix interior cell. Temporary aliases add no persisted owner.
#[repr(transparent)]
#[derive(cdk_rsx_engine_hylix::Codec, HylixValue)]
pub(crate) struct Cell<T: HylixValue> {
    pub(super) value: cdk_rsx_collections::hylix::SharedCell<T>,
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
    HylixValue,
    cdk_rsx_memory_abi::Tagged,
    cdk_rsx_engine_hylix::Codec,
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
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    HylixValue,
    cdk_rsx_engine_hylix::Codec,
)]
pub struct Key {
    pub namespace: u64,
    pub execution: u64,
    pub node: u32,
    pub visit: u64,
    pub version: u32,
}
#[repr(u8)]
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    HylixValue,
    cdk_rsx_memory_abi::Tagged,
    cdk_rsx_engine_hylix::Codec,
)]
pub enum Safety {
    ReadOnly = 0,
    Idempotent = 1,
    Reconcile = 2,
}
#[repr(C, u8)]
#[derive(
    Clone, Debug, PartialEq, Eq, HylixValue, cdk_rsx_memory_abi::Tagged, cdk_rsx_engine_hylix::Codec,
)]
pub enum Failure<E> {
    App(E) = 0,
    Unknown = 1,
    Timeout = 2,
    Capacity = 3,
}
#[repr(u8)]
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    HylixValue,
    cdk_rsx_memory_abi::Tagged,
    cdk_rsx_engine_hylix::Codec,
)]
pub enum BlockReason {
    Unknown = 0,
    Timeout = 1,
    RetryExhausted = 2,
    StorageLimit = 3,
}
#[repr(C, u8)]
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    HylixValue,
    cdk_rsx_memory_abi::Tagged,
    cdk_rsx_engine_hylix::Codec,
)]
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
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    HylixValue,
    cdk_rsx_memory_abi::Tagged,
    cdk_rsx_engine_hylix::Codec,
)]
pub enum Transport {
    Reactor = 0,
    NativeUpdate = 1,
    NativeQuery = 2,
}
#[repr(u8)]
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    HylixValue,
    cdk_rsx_memory_abi::Tagged,
    cdk_rsx_engine_hylix::Codec,
)]
pub enum Priority {
    Interactive = 0,
    Maintenance = 1,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct ExternalAddress {
    pub canister: Principal,
    pub id: u64,
}
#[repr(u8)]
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    HylixValue,
    cdk_rsx_memory_abi::Tagged,
    cdk_rsx_engine_hylix::Codec,
)]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct TraceEvent {
    pub sequence: u64,
    pub at: u64,
    pub key: Key,
    pub kind: EventKind,
    pub attempt: u32,
}

/// The exact prepared remote request, captured once before effect publication.
#[repr(C)]
#[derive(Debug, PartialEq, Eq, HylixValue, cdk_rsx_engine_hylix::Codec)]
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
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, HylixValue, cdk_rsx_engine_hylix::Codec,
)]
pub(crate) struct Work {
    pub execution: u64,
    pub node: u32,
    pub visit: u64,
}
#[repr(C)]
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, HylixValue, cdk_rsx_engine_hylix::Codec,
)]
pub(crate) struct WakeKey {
    pub at: u64,
    pub ticket: u64,
}
#[repr(C, u8)]
#[derive(
    Clone, Copy, Debug, HylixValue, cdk_rsx_memory_abi::Tagged, cdk_rsx_engine_hylix::Codec,
)]
pub(crate) enum Wake {
    Node(Work) = 0,
    Expire(u64) = 1,
}
#[repr(C)]
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, HylixValue, cdk_rsx_engine_hylix::Codec,
)]
pub(crate) struct CallIdentity {
    pub key: Key,
    pub attempt: u32,
}
#[repr(C)]
#[derive(Clone, Copy, HylixValue, cdk_rsx_engine_hylix::Codec)]
pub(crate) struct Parent {
    pub node: u32,
    pub branch: u32,
}
#[repr(C, u8)]
#[derive(HylixValue, cdk_rsx_memory_abi::Tagged, cdk_rsx_engine_hylix::Codec)]
pub(crate) enum SharedOutcome<D: PayloadContract, E: PayloadContract> {
    Ok(Payload<D>) = 0,
    Err(Failure<Payload<E>>) = 1,
}
#[repr(C, u8)]
#[derive(HylixValue, cdk_rsx_memory_abi::Tagged, cdk_rsx_engine_hylix::Codec)]
pub(crate) enum SharedStatus<D: PayloadContract, E: PayloadContract> {
    Running = 0,
    Succeeded(Payload<D>) = 1,
    Failed(Failure<Payload<E>>) = 2,
}
#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub(crate) struct Task<D: PayloadContract, E: PayloadContract> {
    pub key: Key,
    pub input: Payload<D>,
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
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub(crate) struct Node<D: PayloadContract, E: PayloadContract> {
    pub id: u32,
    pub parent: StoredOption<Parent>,
    pub step: u32,
    pub data: Payload<D>,
    pub visit: u64,
    pub visit_finished: bool,
    pub phase: Phase,
    pub task: StoredOption<Task<D, E>>,
    pub wake: StoredOption<WakeKey>,
    pub queued: bool,
    pub continuation: StoredOption<u32>,
    pub producer: StoredOption<Principal>,
    pub children: StoredOption<SharedSlice<u32>>,
    pub results: StoredOption<Cell<Map<u32, SharedOutcome<D, E>>>>,
    pub remaining: u32,
}
/// Sorted live nodes only. IDs remain the full monotonic execution-local u32;
/// neither their magnitude nor removed IDs determine allocation size.
#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub(crate) struct NodeTable<D: PayloadContract, E: PayloadContract> {
    pub(super) entries: cdk_rsx_common::hylix::Vec<Node<D, E>>,
}
pub(crate) type Nodes<D, E> = Cell<NodeTable<D, E>>;
#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub(crate) struct Execution<D: PayloadContract, E: PayloadContract> {
    pub id: u64,
    pub version: u32,
    pub signature: StoredOption<[u8; 32]>,
    pub input: Payload<D>,
    pub created_at: u64,
    pub nodes: Nodes<D, E>,
    pub status: SharedStatus<D, E>,
    pub finished_at: StoredOption<u64>,
    pub expiry: StoredOption<WakeKey>,
    pub next_node: u32,
    pub history: StoredOption<Cell<Queue<TraceEvent>>>,
    pub history_capacity: usize,
    pub trace_sequence: u64,
    pub trace_generation: u64,
}
#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct State<D: PayloadContract, E: PayloadContract> {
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
impl<D: PayloadContract, E: PayloadContract> Default for State<D, E> {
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct RuntimeStats {
    pub pending: u32,
    pub logical_calls: u32,
    pub physical_calls: u32,
}
#[repr(C)]
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    HylixValue,
    cdk_rsx::WireType,
    serde::Serialize,
    cdk_rsx_engine_hylix::Codec,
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
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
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
#[cdk_rsx_store::memory(owner = crate::memory, data = RuntimeState, key = associated, sources = [include_str!("cell.rs"), include_str!("node_table.rs")], hylix, dependencies = [cdk_rsx_common::hylix::CARRIER_POLICY])]
pub struct RuntimeMemory;
impl RuntimeMemory {
    pub fn create<'s>(
        scope: &cdk_rsx_store::Scope<'s>,
    ) -> cdk_rsx_store::Result<cdk_rsx_store::Detached<'s, Self>> {
        cdk_rsx_store::hylix::create(scope, &Self::KEY, RuntimeState::default())
    }
    pub(crate) fn bind(
        reference: cdk_rsx_store::ModuleRef<Self>,
    ) -> cdk_rsx_store::hylix::binding::Memory<Self> {
        cdk_rsx_store::hylix::binding::Memory::bind(reference, &Self::KEY)
    }
}

// Snapshots below copy only typed descriptors and scalar fields. They neither
// serialize a row nor create counted owning edges. Like the carriers' unsafe
// snapshot_handle, they are confined to trusted synchronous engine operations.
impl<D: PayloadContract, E: PayloadContract> SharedOutcome<D, E> {
    pub(crate) unsafe fn snapshot_handle(&self) -> Self {
        match self {
            Self::Ok(value) => Self::Ok(unsafe { value.snapshot_handle() }),
            Self::Err(failure) => Self::Err(unsafe { snapshot_failure(failure) }),
        }
    }
    fn owner(&self) -> Option<OutcomeOwner> {
        match self {
            Self::Ok(value) => Some(OutcomeOwner::Data(value.identity())),
            Self::Err(Failure::App(value)) => Some(OutcomeOwner::Error(value.identity())),
            Self::Err(_) => None,
        }
    }
    fn retire_changed(self, current: Option<OutcomeOwner>) {
        if self.owner().is_some_and(|owner| Some(owner) != current) {
            cdk_rsx_common::hylix::retire(self);
        }
    }
}
impl<D: PayloadContract, E: PayloadContract> SharedStatus<D, E> {
    unsafe fn snapshot_handle(&self) -> Self {
        match self {
            Self::Running => Self::Running,
            Self::Succeeded(value) => Self::Succeeded(unsafe { value.snapshot_handle() }),
            Self::Failed(failure) => Self::Failed(unsafe { snapshot_failure(failure) }),
        }
    }
    fn owner(&self) -> Option<OutcomeOwner> {
        match self {
            Self::Succeeded(value) => Some(OutcomeOwner::Data(value.identity())),
            Self::Failed(Failure::App(value)) => Some(OutcomeOwner::Error(value.identity())),
            _ => None,
        }
    }
    fn retire_changed(self, current: Option<OutcomeOwner>) {
        if self.owner().is_some_and(|owner| Some(owner) != current) {
            cdk_rsx_common::hylix::retire(self);
        }
    }
}
unsafe fn snapshot_failure<E: PayloadContract>(
    failure: &Failure<Payload<E>>,
) -> Failure<Payload<E>> {
    match failure {
        Failure::App(value) => Failure::App(unsafe { value.snapshot_handle() }),
        Failure::Unknown => Failure::Unknown,
        Failure::Timeout => Failure::Timeout,
        Failure::Capacity => Failure::Capacity,
    }
}
pub(crate) fn share_failure<E: PayloadContract>(
    failure: &Failure<Payload<E>>,
) -> Failure<Payload<E>> {
    match failure {
        Failure::App(value) => Failure::App(value.share()),
        Failure::Unknown => Failure::Unknown,
        Failure::Timeout => Failure::Timeout,
        Failure::Capacity => Failure::Capacity,
    }
}

/// Nonowning allocation identities captured before replacing a Hylix row.
/// Payload tags stay explicit: equal bytes or a different interpretation never
/// substitute for a transfer of the same typed owning field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutcomeOwner {
    Data(Identity),
    Error(Identity),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TaskOwners {
    input: Identity,
    reply: Option<OutcomeOwner>,
    request: Option<Identity>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NodeOwners {
    data: Identity,
    task: Option<TaskOwners>,
    children: Option<Identity>,
    results: Option<SharedCellIdentity>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ExecutionOwners {
    input: Identity,
    nodes: SharedCellIdentity,
    status: Option<OutcomeOwner>,
    history: Option<SharedCellIdentity>,
}
impl<D: PayloadContract, E: PayloadContract> Task<D, E> {
    unsafe fn snapshot_handle(&self) -> Self {
        Self {
            key: self.key,
            input: unsafe { self.input.snapshot_handle() },
            safety: self.safety,
            safe_until: self.safe_until,
            retries: self.retries,
            attempt: self.attempt,
            uncertain: self.uncertain,
            reply: self
                .reply
                .as_ref()
                .map(|reply| unsafe { reply.snapshot_handle() })
                .into(),
            request: self
                .request
                .as_ref()
                .map(|request| unsafe { request.snapshot_handle() })
                .into(),
            handler: self.handler,
            external: self.external,
            next: self.next,
            resolved_through: self.resolved_through,
        }
    }
    fn owners(&self) -> TaskOwners {
        TaskOwners {
            input: self.input.identity(),
            reply: self.reply.as_ref().and_then(SharedOutcome::owner),
            request: self.request.as_ref().map(Rc::identity),
        }
    }
    /// Dispose only the owning fields removed by this concrete row edit. The
    /// unchanged fields transfer to its replacement without refcount churn.
    fn retire_changed(self, current: TaskOwners) {
        if self.input.identity() != current.input {
            cdk_rsx_common::hylix::retire(self.input);
        }
        if let Some(reply) = self.reply.into_option() {
            reply.retire_changed(current.reply);
        }
        if let Some(request) = self.request.into_option() {
            if Some(request.identity()) != current.request {
                cdk_rsx_common::hylix::retire(request);
            }
        }
    }
}
impl<D: PayloadContract, E: PayloadContract> Node<D, E> {
    /// # Safety
    /// This copies an existing row's descriptors without retaining its edges.
    /// Keep the result transient or transfer the original row's owning fields.
    pub(crate) unsafe fn snapshot_handle(&self) -> Self {
        Self {
            id: self.id,
            parent: self.parent,
            step: self.step,
            data: unsafe { self.data.snapshot_handle() },
            visit: self.visit,
            visit_finished: self.visit_finished,
            phase: self.phase,
            task: self
                .task
                .as_ref()
                .map(|task| unsafe { task.snapshot_handle() })
                .into(),
            wake: self.wake,
            queued: self.queued,
            continuation: self.continuation,
            producer: self.producer,
            children: self
                .children
                .as_ref()
                .map(|children| unsafe { children.snapshot_handle() })
                .into(),
            results: self
                .results
                .as_ref()
                .map(|results| unsafe { results.snapshot_handle() })
                .into(),
            remaining: self.remaining,
        }
    }
    pub(crate) fn owners(&self) -> NodeOwners {
        NodeOwners {
            data: self.data.identity(),
            task: self.task.as_ref().map(Task::owners),
            children: self.children.as_ref().map(SharedSlice::identity),
            results: self.results.as_ref().map(Cell::identity),
        }
    }
    pub(crate) fn retire_changed(self, current: NodeOwners) {
        if self.data.identity() != current.data {
            cdk_rsx_common::hylix::retire(self.data);
        }
        match (self.task, current.task) {
            (StoredOption::Some(old), Some(current)) => old.retire_changed(current),
            (StoredOption::Some(old), None) => cdk_rsx_common::hylix::retire(old),
            (StoredOption::None, _) => {}
        }
        if let Some(children) = self.children.into_option() {
            if Some(children.identity()) != current.children {
                cdk_rsx_common::hylix::retire(children);
            }
        }
        if let Some(results) = self.results.into_option() {
            if Some(results.identity()) != current.results {
                cdk_rsx_common::hylix::retire(results);
            }
        }
    }
    /// A node can create and consume a local reply in the same turn. Dispose
    /// those temporary owners before clearing fields; the saved predecessor
    /// remains owned by the Hylix row until its commit replaces it.
    pub(crate) fn retire_unsaved_task(&self, saved: Option<&Self>) {
        if let Some(task) = self.task.as_ref() {
            // SAFETY: retirement transfers only the unpublished edges. The
            // saved row keeps the edges whose identities still match.
            let task = unsafe { task.snapshot_handle() };
            if let Some(previous) = saved.and_then(|node| node.task.as_ref()) {
                task.retire_changed(previous.owners());
            } else {
                cdk_rsx_common::hylix::retire(task);
            }
        }
    }
}
impl<D: PayloadContract, E: PayloadContract> Execution<D, E> {
    /// # Safety
    /// This is a transient alias; only explicit sharing adds another owner.
    pub(crate) unsafe fn snapshot_handle(&self) -> Self {
        Self {
            id: self.id,
            version: self.version,
            signature: self.signature,
            input: unsafe { self.input.snapshot_handle() },
            created_at: self.created_at,
            nodes: unsafe { self.nodes.snapshot_handle() },
            status: unsafe { self.status.snapshot_handle() },
            finished_at: self.finished_at,
            expiry: self.expiry,
            next_node: self.next_node,
            history: self
                .history
                .as_ref()
                .map(|history| unsafe { history.snapshot_handle() })
                .into(),
            history_capacity: self.history_capacity,
            trace_sequence: self.trace_sequence,
            trace_generation: self.trace_generation,
        }
    }
    pub(crate) fn owners(&self) -> ExecutionOwners {
        ExecutionOwners {
            input: self.input.identity(),
            nodes: self.nodes.identity(),
            status: self.status.owner(),
            history: self.history.as_ref().map(Cell::identity),
        }
    }
    pub(crate) fn retire_changed(self, current: ExecutionOwners) {
        if self.input.identity() != current.input {
            cdk_rsx_common::hylix::retire(self.input);
        }
        if self.nodes.identity() != current.nodes {
            cdk_rsx_common::hylix::retire(self.nodes);
        }
        self.status.retire_changed(current.status);
        if let Some(history) = self.history.into_option() {
            if Some(history.identity()) != current.history {
                cdk_rsx_common::hylix::retire(history);
            }
        }
    }
}

#[cfg(test)]
#[path = "ownership_tests.rs"]
mod ownership_tests;
