//! Statically compiled graph contracts. No functions or registry names are retained in graph records.
use crate::memory::current::SavedRequest;
pub use crate::memory::current::{
    BlockReason, EventKind, ExternalAddress, Failure, Key, PayloadContract, Phase, Priority,
    Safety, TraceEvent, Transport,
};
pub use cdk_rsx::Principal;
use cdk_rsx_common::PayloadSize;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub canister: Principal,
    pub caller: Principal,
    pub route: String,
    pub reader_version: u32,
    pub args: Rc<[u8]>,
    pub expires_at: Option<u64>,
    pub transport: Transport,
    pub priority: Priority,
}
impl Request {
    /// Capture before publishing the first effect. Subsequent attempts share the
    /// resulting retained Rc; they do not recapture or refresh request metadata.
    pub(crate) fn retain(self) -> SavedRequest {
        SavedRequest {
            canister: self.canister,
            caller: self.caller,
            route: self.route.into(),
            reader_version: self.reader_version,
            args: cdk_rsx_collections::nyxus::SharedSlice::copy_from_slice(&self.args),
            expires_at: self.expires_at.into(),
            transport: self.transport,
            priority: self.priority,
        }
    }
}
impl SavedRequest {
    /// An inspection DTO; the transport consumes saved fields directly instead.
    pub(crate) fn snapshot(&self) -> Request {
        Request {
            canister: self.canister,
            caller: self.caller,
            route: self.route.as_str().to_owned(),
            reader_version: self.reader_version,
            args: Rc::from(self.args.as_slice()),
            expires_at: self.expires_at.into_option(),
            transport: self.transport,
            priority: self.priority,
        }
    }
}
impl PayloadSize for Request {
    fn payload_bytes(&self) -> usize {
        // Source request admission layout: eight framed fields, fixed
        // principals, two enum tags, and the optional absolute expiry.
        173usize
            .saturating_add(self.route.len())
            .saturating_add(self.args.len())
            .saturating_add(if self.expires_at.is_some() { 8 } else { 0 })
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Known<D, E> {
    Ok(D),
    Err(E),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply<D, E> {
    Ok(D),
    Err(E),
    Unknown,
    Resolved(Known<D, E>),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status<D, E> {
    Running,
    DefinitionChanged,
    Succeeded(D),
    Failed(Failure<E>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub max_pending: u32,
    pub max_concurrent: u32,
    pub max_nodes: u32,
    pub max_results: u32,
    pub result_retention_nanos: u64,
    pub max_data_bytes: u32,
    pub max_error_bytes: u32,
    pub trace_events: u32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            max_pending: 64,
            max_concurrent: 10,
            max_nodes: 32,
            max_results: 64,
            result_retention_nanos: 3_600_000_000_000,
            max_data_bytes: 16384,
            max_error_bytes: 1024,
            trace_events: 0,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuntimeSettings {
    pub max_pending: u32,
    pub max_concurrent: u32,
    pub max_physical: u32,
}
impl Default for RuntimeSettings {
    fn default() -> Self {
        Self {
            max_pending: 256,
            max_concurrent: 10,
            max_physical: 40,
        }
    }
}
pub type NodeId = u32;
pub type ExecutionId = u64;
/// All runtime times are absolute IC nanoseconds, never wall-clock durations.
pub type Timestamp = u64;

#[derive(Clone, Copy, Debug)]
pub struct Context {
    pub key: Key,
    pub attempt: u32,
    pub now: Timestamp,
    pub call_timeout_millis: u32,
    pub next_event: Option<Key>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Control,
    Local,
    Remote,
    Await,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Backoff {
    pub interval_millis: u64,
    pub multiplier: u32,
    pub max_delay_millis: u64,
    pub max_retries: u32,
}
impl Backoff {
    pub const fn delay_nanos(self, used: u32) -> u64 {
        let mut delay = self.interval_millis;
        let mut count = 0;
        while count < used && delay < self.max_delay_millis && self.multiplier > 1 {
            delay = delay.saturating_mul(self.multiplier as u64);
            count += 1;
        }
        if delay > self.max_delay_millis {
            delay = self.max_delay_millis;
        }
        delay.saturating_mul(1_000_000)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exhausted {
    Fail,
    Pause,
}
#[derive(Clone, Copy, Debug)]
pub struct TaskPolicy {
    pub safety: Safety,
    pub timeout_millis: u64,
    pub call_timeout_millis: u32,
    pub on_exhausted: Exhausted,
}
impl Default for TaskPolicy {
    fn default() -> Self {
        Self {
            safety: Safety::Reconcile,
            timeout_millis: 30_000,
            call_timeout_millis: 10_000,
            on_exhausted: Exhausted::Fail,
        }
    }
}

pub enum Step<D, E> {
    Next {
        node: NodeId,
        data: D,
    },
    Succeed(D),
    Fail(E),
    Local {
        reply: Known<D, E>,
        next: Option<NodeId>,
    },
    Handler {
        next: Option<NodeId>,
    },
    Remote {
        request: Request,
        next: Option<NodeId>,
    },
    RemoteReply {
        reply: Reply<D, E>,
        next: Option<NodeId>,
    },
    Wait {
        until: Timestamp,
        next: Option<NodeId>,
        data: D,
    },
    Await {
        producer: Principal,
        next: Option<NodeId>,
    },
    Parallel {
        branches: Vec<(NodeId, D)>,
        next: Option<NodeId>,
    },
}

/// Generated definitions call typed application functions in numeric match arms.
/// Implementations may borrow scoped services; neither this value nor its
/// closures survive a message. Business state is accessed only through services.
pub type ReplySink<D, E> = std::rc::Rc<dyn Fn(Reply<D, E>)>;
pub type HandlerFuture = std::pin::Pin<Box<dyn std::future::Future<Output = ()> + 'static>>;

pub trait Definition {
    type Data: PayloadContract + PayloadSize + Clone;
    type Error: PayloadContract + PayloadSize + Clone;
    const ID: &'static str;
    const VERSION: u32;
    /// Build-time fingerprint of the function-free executable graph.
    const SIGNATURE: Option<[u8; 32]> = None;
    /// Explicit opt-in source/interpretation contract for local-work KEEP.
    /// Pin the complete step/reply/policy dependency closure and active cfg,
    /// including external business helpers that can affect pending execution.
    /// The root catalog must include this contract. A graph fingerprint alone
    /// does not pin function bodies. None keeps the ordinary full-drain policy.
    const LOCAL_UPGRADE_SOURCE: Option<[u8; 32]> = None;
    const START: NodeId;
    /// Optional pure, truthful payload bounds, fixed by the compiled definition.
    /// Function pointers let the engine bind the same contract for callbacks
    /// without retaining a scoped definition or allocating an erased closure.
    const DATA_BYTES: Option<fn(&Self::Data) -> usize> = None;
    const ERROR_BYTES: Option<fn(&Self::Error) -> usize> = None;
    fn kind(&self, _node: NodeId) -> NodeKind {
        NodeKind::Control
    }
    fn step(
        &self,
        node: NodeId,
        input: &Self::Data,
        context: &Context,
    ) -> Step<Self::Data, Self::Error>;
    fn policy(&self, _node: NodeId) -> TaskPolicy {
        TaskPolicy::default()
    }
    fn safe_until(&self, _node: NodeId, _input: &Self::Data) -> Option<Timestamp> {
        None
    }
    /// First matching rule owns its budget; an exhausted rule does not fall
    /// through to a later rule. At most sixteen rules are generated per node.
    fn retry_rule(&self, _node: NodeId, _failure: &Failure<Self::Error>) -> Option<(u8, Backoff)> {
        None
    }
    fn catch(
        &self,
        _node: NodeId,
        _input: &Self::Data,
        _failure: &Failure<Self::Error>,
    ) -> Option<(NodeId, Self::Data)> {
        None
    }
    fn reply(
        &self,
        _node: NodeId,
        _input: &Self::Data,
        _bytes: &[u8],
        _context: &Context,
    ) -> Reply<Self::Data, Self::Error> {
        Reply::Unknown
    }
    /// Construct an owned future; invoke the sink only when that future is polled.
    /// Reporting an early reply never ends the physical handler lifetime.
    fn handler(
        &self,
        _node: NodeId,
        _input: Self::Data,
        _context: Context,
        _reply: ReplySink<Self::Data, Self::Error>,
    ) -> Option<HandlerFuture> {
        None
    }
    fn event_source(&self, _node: NodeId, _input: &Self::Data) -> Option<Principal> {
        None
    }
    fn send_error(
        &self,
        _node: NodeId,
        _error: cdk_rsx_reactor::wire::SendError,
    ) -> Option<Self::Error> {
        None
    }
    fn event(
        &self,
        _node: NodeId,
        _input: &Self::Data,
        _producer: Principal,
        _bytes: &[u8],
    ) -> Option<Self::Data> {
        None
    }
    fn join(&self, _node: NodeId, input: &Self::Data, _branches: &[Self::Data]) -> Self::Data {
        input.clone()
    }
    /// The static target is used to allocate the successor visit address before
    /// a ScheduleWorkflow operation publishes its child request.
    fn next_event(&self, _node: NodeId) -> bool {
        false
    }
}

pub(crate) const fn definition_signature<F: Definition>() -> (Option<[u8; 32]>, [u8; 32]) {
    match (F::SIGNATURE, F::LOCAL_UPGRADE_SOURCE) {
        (signature, None) => (signature, [0; 32]),
        (Some(graph), Some(source)) => {
            let identity = cdk_rsx_memory_abi::semantic_contract(
                "takt/local-upgrade-definition/v1",
                &[],
                &[graph, source],
            );
            (Some(identity), identity)
        }
        (None, Some(_)) => panic!("local-work KEEP source contract requires a graph signature"),
    }
}

/// Bind-once services project one borrowed graph definition into the caller's
/// existing frame. The view ends before a handler future leaves the engine.
pub trait DefinitionFactory {
    type Data: PayloadContract + PayloadSize + Clone;
    type Error: PayloadContract + PayloadSize + Clone;
    type View<'a, 's>: Definition<Data = Self::Data, Error = Self::Error>
    where
        Self: 'a,
        's: 'a;
    fn view<'a, 's>(&'a self, scope: &'a cdk_rsx_store::Scope<'s>) -> Self::View<'a, 's>;
}
// Pure definitions need no service projection or allocation.
impl<F: Definition> DefinitionFactory for F {
    type Data = F::Data;
    type Error = F::Error;
    type View<'a, 's>
        = &'a F
    where
        F: 'a,
        's: 'a;
    fn view<'a, 's>(&'a self, _: &'a cdk_rsx_store::Scope<'s>) -> Self::View<'a, 's> {
        self
    }
}
impl<F: Definition + ?Sized> Definition for &F {
    type Data = F::Data;
    type Error = F::Error;
    const ID: &'static str = F::ID;
    const VERSION: u32 = F::VERSION;
    const SIGNATURE: Option<[u8; 32]> = F::SIGNATURE;
    const LOCAL_UPGRADE_SOURCE: Option<[u8; 32]> = F::LOCAL_UPGRADE_SOURCE;
    const START: NodeId = F::START;
    const DATA_BYTES: Option<fn(&Self::Data) -> usize> = F::DATA_BYTES;
    const ERROR_BYTES: Option<fn(&Self::Error) -> usize> = F::ERROR_BYTES;
    fn kind(&self, node: NodeId) -> NodeKind {
        (**self).kind(node)
    }
    fn step(
        &self,
        node: NodeId,
        input: &Self::Data,
        context: &Context,
    ) -> Step<Self::Data, Self::Error> {
        (**self).step(node, input, context)
    }
    fn policy(&self, node: NodeId) -> TaskPolicy {
        (**self).policy(node)
    }
    fn safe_until(&self, node: NodeId, input: &Self::Data) -> Option<Timestamp> {
        (**self).safe_until(node, input)
    }
    fn retry_rule(&self, node: NodeId, failure: &Failure<Self::Error>) -> Option<(u8, Backoff)> {
        (**self).retry_rule(node, failure)
    }
    fn catch(
        &self,
        node: NodeId,
        input: &Self::Data,
        failure: &Failure<Self::Error>,
    ) -> Option<(NodeId, Self::Data)> {
        (**self).catch(node, input, failure)
    }
    fn reply(
        &self,
        node: NodeId,
        input: &Self::Data,
        bytes: &[u8],
        context: &Context,
    ) -> Reply<Self::Data, Self::Error> {
        (**self).reply(node, input, bytes, context)
    }
    fn handler(
        &self,
        node: NodeId,
        input: Self::Data,
        context: Context,
        sink: ReplySink<Self::Data, Self::Error>,
    ) -> Option<HandlerFuture> {
        (**self).handler(node, input, context, sink)
    }
    fn event_source(&self, node: NodeId, input: &Self::Data) -> Option<Principal> {
        (**self).event_source(node, input)
    }
    fn send_error(
        &self,
        node: NodeId,
        error: cdk_rsx_reactor::wire::SendError,
    ) -> Option<Self::Error> {
        (**self).send_error(node, error)
    }
    fn event(
        &self,
        node: NodeId,
        input: &Self::Data,
        producer: Principal,
        bytes: &[u8],
    ) -> Option<Self::Data> {
        (**self).event(node, input, producer, bytes)
    }
    fn join(&self, node: NodeId, input: &Self::Data, branches: &[Self::Data]) -> Self::Data {
        (**self).join(node, input, branches)
    }
    fn next_event(&self, node: NodeId) -> bool {
        (**self).next_event(node)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub enum Problem {
    Busy,
    PayloadTooLarge,
    Missing,
    Pending,
    StaleKey,
    NotBlocked,
    UnsafeRetry,
    InvalidEvent,
    DefinitionChanged,
    PendingCalls,
    PendingAddress,
}
pub type Outcome<T> = cdk_rsx_common::Result<Result<T, Problem>>;

#[derive(Clone, Copy, Debug)]
pub enum Delay {
    Millis(u64),
    Until(u64),
}
impl Delay {
    pub fn deadline(self, now: u64) -> u64 {
        match self {
            Self::Millis(ms) => now.saturating_add(ms.saturating_mul(1_000_000)),
            Self::Until(at) => at,
        }
    }
}
pub struct Event<I, O> {
    pub source: fn(&I) -> Principal,
    pub receive: fn(&I, &[u8]) -> Option<O>,
}
#[derive(Clone, Copy, Debug)]
pub struct ParticipantContract {
    pub id: &'static str,
    pub safety: Safety,
    pub evidence: Evidence,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence {
    Receipt,
    ReadOnly,
    Reconcile,
}
impl ParticipantContract {
    pub const fn validate(self) {
        assert!(
            !self.id.is_empty(),
            "participant contract ID cannot be empty"
        );
        if matches!(self.evidence, Evidence::ReadOnly) {
            assert!(
                matches!(self.safety, Safety::ReadOnly),
                "read evidence cannot authorize mutation"
            );
        }
    }
}

/// A concrete carrier projection, checked by generated Rust at every graph edge.
pub struct Port<D, I> {
    pub put: fn(I) -> D,
    pub get: for<'a> fn(&'a D) -> Option<&'a I>,
}
impl<D, I> Copy for Port<D, I> {}
impl<D, I> Clone for Port<D, I> {
    fn clone(&self) -> Self {
        *self
    }
}
pub enum RemotePreparation<O, E> {
    Request(Request),
    Reply(Reply<O, E>),
}
pub trait RemoteOperation<D, E> {
    const SAFETY: Safety;
    type Input: Clone;
    type Output: Clone;
    fn input(&self) -> Port<D, Self::Input>;
    fn output(&self) -> Port<D, Self::Output>;
    fn prepare(&self, context: &Context, input: &Self::Input)
    -> RemotePreparation<Self::Output, E>;
    fn reply(&self, input: &Self::Input, bytes: &[u8], context: &Context)
    -> Reply<Self::Output, E>;
    fn safe_until(&self, _input: &Self::Input) -> Option<u64> {
        None
    }
}
pub fn map_reply<I, O, E>(reply: Reply<I, E>, output: impl FnOnce(I) -> O) -> Reply<O, E> {
    match reply {
        Reply::Ok(value) => Reply::Ok(output(value)),
        Reply::Err(error) => Reply::Err(error),
        Reply::Unknown => Reply::Unknown,
        Reply::Resolved(Known::Ok(value)) => Reply::Resolved(Known::Ok(output(value))),
        Reply::Resolved(Known::Err(error)) => Reply::Resolved(Known::Err(error)),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InspectionField {
    pub name: String,
    pub text: String,
}

/// Transient typed plans become one immutable, encoded request before sending.
pub enum RemotePlan<A, O, E> {
    Call { canister: Principal, args: A },
    Reply(Reply<O, E>),
}
pub enum DispatchPlan<A, O, E> {
    Dispatch {
        action: A,
        on_success: Box<dyn FnOnce(u64) -> O>,
    },
    Done(O),
    Reject(E),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MethodKind {
    Update,
    Query,
}
/// Function-pointer invariance keeps the Wire request/reply types attached to
/// the method selected by generated Rust. No method registry is consulted.
pub struct Endpoint<I, O> {
    pub method: &'static str,
    pub kind: MethodKind,
    _types: core::marker::PhantomData<fn(I) -> O>,
}
impl<I, O> Endpoint<I, O> {
    pub const fn new(method: &'static str, kind: MethodKind) -> Self {
        Self {
            method,
            kind,
            _types: core::marker::PhantomData,
        }
    }
}
impl<I, O> Copy for Endpoint<I, O> {}
impl<I, O> Clone for Endpoint<I, O> {
    fn clone(&self) -> Self {
        *self
    }
}
#[derive(Clone, Copy, Debug)]
pub struct ReactorContext {
    pub reader_version: u32,
    pub priority: Priority,
    pub caller: Principal,
}
pub trait LocalOperation<D, E> {
    type Input: Clone;
    type Output: Clone;
    fn input(&self) -> Port<D, Self::Input>;
    fn output(&self) -> Port<D, Self::Output>;
    fn run(&self, context: &Context, input: &Self::Input) -> Known<Self::Output, E>;
    fn safe_until(&self, _input: &Self::Input) -> Option<u64> {
        None
    }
}

#[cfg(feature = "tripwire-workload")]
pub use cdk_rsx_common::tripwire::{decode as decode_message, encode as encode_message};

/// Headerless Wire value inside an authenticated, route-bound Reactor frame.
#[cfg(not(feature = "tripwire-workload"))]
pub fn encode_message<T: serde::Serialize + ?Sized>(
    value: &T,
) -> Result<Vec<u8>, cdk_rsx::wire::Error> {
    cdk_rsx::wire::encode(value, cdk_rsx_reactor::wire::PAYLOAD_LIMITS)
}
#[cfg(not(feature = "tripwire-workload"))]
pub fn decode_message<T: serde::de::DeserializeOwned>(
    bytes: &[u8],
) -> Result<T, cdk_rsx::wire::Error> {
    cdk_rsx::wire::decode(bytes, cdk_rsx_reactor::wire::PAYLOAD_LIMITS)
}

pub trait ReadOperation<D> {
    type Input: Clone;
    type Output: Clone;
    fn input(&self) -> Port<D, Self::Input>;
    fn output(&self) -> Port<D, Self::Output>;
    fn run(&self, input: &Self::Input) -> Self::Output;
}
pub trait TransformOperation<D>: ReadOperation<D> {}
impl<D, T: ReadOperation<D>> TransformOperation<D> for T {}

#[derive(Clone, Copy)]
pub struct RetryPolicy<E> {
    pub when: fn(&E) -> bool,
    pub backoff: Backoff,
}
#[derive(Clone, Copy)]
pub struct Policy<E> {
    pub task: TaskPolicy,
    pub retry: Option<RetryPolicy<E>>,
}

impl From<Priority> for cdk_rsx_reactor::WorkPriority {
    fn from(p: Priority) -> Self {
        match p {
            Priority::Interactive => Self::Interactive,
            Priority::Maintenance => Self::Maintenance,
        }
    }
}
