use crate::{
    Address, CompletionKind, Settings,
    scheduler::{Lease, Permit, Readiness, Scheduler},
    wire::*,
};
use crate::{Error, Result};
use cdk_rsx::Principal;
use cdk_rsx_store::{
    Access, Detached, ModuleMemory, ModuleRef, Scope, binding::Memory, binding::MemoryView,
};
pub mod memory;
#[cfg(feature = "tripwire")]
pub mod tripwire;
use cdk_rsx_collections::nyxus::{Map as BTreeMap, Queue as VecDeque, Rc, Vec as NyxusVec};
use memory::v1::{
    self, Completion, Incoming, Indexes, Lane, PayloadBytes, Peer, PeerKey, Publication,
    RouteText as SharedString, SavedOption, SavedOrigin, State,
};
pub use memory::v1::{Metrics, SharedFrame, SharedOutcome, SharedPayload, Stats};
use std::ops::Deref;
use std::{cell::RefCell, collections::BTreeMap as TransientMap, rc::Rc as ServiceRc};
type Alarm = (u64, u64);
type Wake = ServiceRc<dyn for<'s> Fn(&Scope<'s>, Address)>;
pub(crate) const BATCH_BASE_BYTES: u64 = 256;

/// A workflow-owned address whose first reply is still in Reactor's inbox.
pub struct QueuedReply {
    pub address: Address,
    pub producer: Principal,
    pub route: String,
}

/// Byte ownership accepted at a transport ingress. Saved retained owners are
/// cloned/moved directly; transient DTOs are copied once into the retained domain.
pub trait IntoBytes {
    fn into_bytes(self) -> PayloadBytes;
}
impl IntoBytes for PayloadBytes {
    fn into_bytes(self) -> PayloadBytes {
        self
    }
}
#[cfg(feature = "tripwire")]
impl IntoBytes for cdk_rsx_collections::nyxus::SharedSlice<u8> {
    fn into_bytes(self) -> PayloadBytes {
        PayloadBytes::from(self)
    }
}
impl IntoBytes for NyxusVec<u8> {
    fn into_bytes(self) -> PayloadBytes {
        PayloadBytes::copy_from_slice(&self)
    }
}
impl IntoBytes for Vec<u8> {
    fn into_bytes(self) -> PayloadBytes {
        PayloadBytes::copy_from_slice(&self)
    }
}
impl IntoBytes for &[u8] {
    fn into_bytes(self) -> PayloadBytes {
        PayloadBytes::copy_from_slice(self)
    }
}
fn nyxus_route(route: &str) -> SharedString {
    SharedString::from(route)
}
impl From<Origin> for SavedOrigin {
    fn from(origin: Origin) -> Self {
        Self {
            caller: origin.caller,
            issuer: origin.issuer,
            operation: {
                #[cfg(feature = "tripwire")]
                {
                    origin.operation.into_bytes()
                }
                #[cfg(not(feature = "tripwire"))]
                {
                    NyxusVec::from_transient(origin.operation)
                }
            },
        }
    }
}
impl SavedOrigin {
    #[cfg(not(feature = "tripwire"))]
    pub(crate) fn wire_parts(&self) -> (Principal, Principal, &[u8]) {
        (self.caller, self.issuer, self.operation.as_slice())
    }

    fn snapshot(&self) -> Origin {
        Origin {
            caller: self.caller,
            issuer: self.issuer,
            operation: self.operation.to_vec(),
        }
    }
}
impl SharedOutcome {
    fn to_owned(&self) -> Outcome {
        match self {
            Self::Reply(b) => Outcome::Reply(b.as_ref().to_vec()),
            Self::Expired => Outcome::Expired,
        }
    }
}
impl From<Outcome> for SharedOutcome {
    fn from(o: Outcome) -> Self {
        match o {
            Outcome::Reply(b) => Self::Reply(b.into_bytes()),
            Outcome::Expired => Self::Expired,
        }
    }
}
impl From<Frame> for SharedFrame {
    fn from(f: Frame) -> Self {
        let wire_bytes = f.wire_bound();
        Self {
            sequence: f.sequence,
            required_reader: f.required_reader,
            wire_bytes,
            payload: match f.payload {
                Payload::Request {
                    origin,
                    id,
                    route,
                    body,
                    expires_at,
                } => SharedPayload::Request {
                    origin: Rc::new(origin.into()),
                    id,
                    route: nyxus_route(&route),
                    body: body.into_bytes(),
                    expires_at: expires_at.into(),
                },
                Payload::Response { id, route, outcome } => SharedPayload::Response {
                    id,
                    route: nyxus_route(&route),
                    outcome: outcome.into(),
                },
                Payload::Notify {
                    origin,
                    route,
                    body,
                } => SharedPayload::Notify {
                    origin: Rc::new(origin.into()),
                    route: nyxus_route(&route),
                    body: body.into_bytes(),
                },
                Payload::Event { id, body } => SharedPayload::Event {
                    id,
                    body: body.into_bytes(),
                },
            },
        }
    }
}
#[cfg(not(feature = "tripwire"))]
impl From<FrameRef<'_>> for SharedFrame {
    fn from(frame: FrameRef<'_>) -> Self {
        let wire_bytes = frame.wire_bound();
        Self {
            sequence: frame.sequence,
            required_reader: frame.required_reader,
            wire_bytes,
            payload: match frame.payload {
                PayloadRef::Request {
                    origin,
                    id,
                    route,
                    body,
                    expires_at,
                } => SharedPayload::Request {
                    origin: Rc::new(SavedOrigin {
                        caller: origin.caller,
                        issuer: origin.issuer,
                        operation: origin.operation.iter().copied().collect(),
                    }),
                    id,
                    route: nyxus_route(route),
                    body: body.into_bytes(),
                    expires_at: expires_at.into(),
                },
                PayloadRef::Response { id, route, outcome } => SharedPayload::Response {
                    id,
                    route: nyxus_route(route),
                    outcome: match outcome {
                        OutcomeRef::Reply(bytes) => SharedOutcome::Reply(bytes.into_bytes()),
                        OutcomeRef::Expired => SharedOutcome::Expired,
                    },
                },
                PayloadRef::Notify {
                    origin,
                    route,
                    body,
                } => SharedPayload::Notify {
                    origin: Rc::new(SavedOrigin {
                        caller: origin.caller,
                        issuer: origin.issuer,
                        operation: origin.operation.iter().copied().collect(),
                    }),
                    route: nyxus_route(route),
                    body: body.into_bytes(),
                },
                PayloadRef::Event { id, body } => SharedPayload::Event {
                    id,
                    body: body.into_bytes(),
                },
            },
        }
    }
}
impl SharedFrame {
    #[cfg(not(feature = "tripwire"))]
    pub(crate) fn wire_bound(&self) -> u64 {
        self.wire_bytes
    }

    fn to_owned(&self) -> Frame {
        Frame {
            sequence: self.sequence,
            required_reader: self.required_reader,
            payload: match &self.payload {
                SharedPayload::Request {
                    origin,
                    id,
                    route,
                    body,
                    expires_at,
                } => Payload::Request {
                    origin: origin.snapshot(),
                    id: *id,
                    route: route.to_string(),
                    body: body.as_ref().to_vec(),
                    expires_at: expires_at.snapshot(),
                },
                SharedPayload::Response { id, route, outcome } => Payload::Response {
                    id: *id,
                    route: route.to_string(),
                    outcome: outcome.to_owned(),
                },
                SharedPayload::Notify {
                    origin,
                    route,
                    body,
                } => Payload::Notify {
                    origin: origin.snapshot(),
                    route: route.to_string(),
                    body: body.as_ref().to_vec(),
                },
                SharedPayload::Event { id, body } => Payload::Event {
                    id: *id,
                    body: body.as_ref().to_vec(),
                },
            },
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct SharedSegment {
    pub priority: Priority,
    pub frames: Vec<SharedFrame>,
}
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct SharedBatch {
    pub version: u32,
    pub segments: Vec<SharedSegment>,
}
impl From<Batch> for SharedBatch {
    fn from(b: Batch) -> Self {
        Self {
            version: b.version,
            segments: b
                .segments
                .into_iter()
                .map(|s| SharedSegment {
                    priority: s.priority,
                    frames: s.frames.into_iter().map(SharedFrame::from).collect(),
                })
                .collect(),
        }
    }
}
impl SharedBatch {
    /// Native transport fixtures can materialize the ordinary receive DTO.
    /// The IC path borrows these same immutable frames without this copy.
    pub fn to_batch(&self) -> Batch {
        Batch {
            version: self.version,
            segments: self
                .segments
                .iter()
                .map(|s| Segment {
                    priority: s.priority,
                    frames: s.frames.iter().map(SharedFrame::to_owned).collect(),
                })
                .collect(),
        }
    }
}
#[derive(Clone, Copy)]
pub(crate) enum TransportKind {
    Receive,
    Send,
    Publish,
}
pub struct Runtime {
    pub canister: Principal,
    pub reader_version: u32,
    pub scheduler: Scheduler,
    indexes: Memory<v1::RuntimeMemory>,
    watches: RefCell<TransientMap<u64, Wake>>,
    leases: RefCell<[Option<Lease>; 3]>,
    bound: std::cell::Cell<bool>,
}
fn store<T>(result: cdk_rsx_store::Result<T>) -> T {
    result.unwrap_or_else(|error| cdk_rsx::trap(format!("Reactor memory: {error:?}")))
}
struct Scoped<'a, A: Access, M: ModuleMemory> {
    memory: MemoryView<'a, A, M>,
}
impl<A: Access, M: ModuleMemory> Scoped<'_, A, M> {
    fn borrow(&self) -> cdk_rsx_store::Data<'_, M::Data> {
        store(self.memory.read())
    }
}
impl<M: ModuleMemory> Scoped<'_, Scope<'_>, M> {
    fn borrow_mut(&self) -> cdk_rsx_store::DataMut<'_, M::Data> {
        store(self.memory.write())
    }
}
pub struct RuntimeView<'a, A: Access> {
    service: &'a Runtime,
    indexes: Scoped<'a, A, v1::RuntimeMemory>,
}
impl<A: Access> Deref for RuntimeView<'_, A> {
    type Target = Runtime;
    fn deref(&self) -> &Runtime {
        self.service
    }
}
#[cdk_rsx::service_view(view = RuntimeView<'a, A>)]
impl Runtime {
    pub fn bind(
        access: &impl Access,
        reference: ModuleRef<v1::RuntimeMemory>,
        canister: Principal,
        reader_version: u32,
        scheduler: Scheduler,
    ) -> Result<ServiceRc<Self>> {
        if reader_version == 0 {
            return Err(Error::InvalidInput(
                "Reactor reader version must be positive",
            ));
        }
        let indexes = Memory::bind(reference, &memory::RUNTIME_KEY);
        {
            let saved = indexes.view(access).read()?;
            if saved.canister != canister {
                return Err(Error::InvalidInput("saved Reactor identity differs"));
            }
            if reader_version < saved.reader_version {
                return Err(Error::InvalidInput(
                    "Reactor reader version cannot decrease",
                ));
            }
        }
        Ok(ServiceRc::new(Self {
            canister,
            reader_version,
            scheduler,
            indexes,
            watches: RefCell::new(TransientMap::new()),
            leases: RefCell::new(std::array::from_fn(|_| None)),
            bound: std::cell::Cell::new(false),
        }))
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> RuntimeView<'a, A> {
        RuntimeView {
            service: self,
            indexes: Scoped {
                memory: self.indexes.view(access),
            },
        }
    }
    /// Called only after a read-frame drain check by the root/controller.
    pub fn shutdown(&self) -> Result<()> {
        if !self.watches.borrow().is_empty() {
            return Err(Error::InvalidInput("Reactor watches remain"));
        }
        let leases = std::mem::take(&mut *self.leases.borrow_mut());
        let watches = std::mem::take(&mut *self.watches.borrow_mut());
        drop((leases, watches));
        Ok(())
    }
    pub(crate) fn clear_watches(&self) {
        let watches = std::mem::take(&mut *self.watches.borrow_mut());
        drop(watches);
    }
    pub(crate) fn add_lease(&self, kind: TransportKind, lease: Lease) {
        self.leases.borrow_mut()[kind as usize] = Some(lease);
    }
}
impl<A: Access> RuntimeView<'_, A> {
    fn has_outbound_or_event_work(saved: &Indexes) -> bool {
        !saved.in_flight.is_empty()
            || saved.outgoing != 0
            || saved.subscriptions != 0
            || saved.recipients != 0
    }

    pub(crate) fn assert_reader_upgrade_ready(&self) -> Result<()> {
        let saved = self.indexes.borrow();
        if Self::has_outbound_or_event_work(&saved)
            || saved.ready.iter().any(|queue| !queue.is_empty())
            || saved.delayed.iter().any(|queue| !queue.is_empty())
            || !self.watches.borrow().is_empty()
        {
            return Err(Error::InvalidInput(
                "Reactor reader upgrade requires idle transport with only future-reader inbox work",
            ));
        }
        Ok(())
    }

    pub fn assert_drained(&self) -> Result<()> {
        let saved = self.indexes.borrow();
        if Self::has_outbound_or_event_work(&saved)
            || saved.incoming != 0
            || !self.watches.borrow().is_empty()
        {
            return Err(Error::InvalidInput(
                "Reactor shutdown requires drained addressed transport",
            ));
        }
        Ok(())
    }

    pub(crate) fn readiness(&self, kind: TransportKind, now: u64) -> Result<Readiness> {
        Ok(match kind {
            TransportKind::Receive => self.incoming_readiness(now),
            TransportKind::Send => self.outgoing_readiness(now),
            TransportKind::Publish => self.publication_readiness(),
        })
    }
    fn changed(&self, kind: TransportKind, now: u64) {
        let lease = self.leases.borrow()[kind as usize].clone();
        if let Some(lease) = lease {
            lease.publish(store_common(self.readiness(kind, now)), now);
        }
    }
    fn first_receive(&self, p: Priority) -> Option<(Alarm, IncomingKey)> {
        let i = self.indexes.borrow();
        let a = i.ready[p.rank()].front().copied();
        let b = i.delayed[p.rank()].first_key_value().map(|(a, k)| (*a, *k));
        match (a, b) {
            (Some(a), Some(b)) => Some(if a.0 <= b.0 { a } else { b }),
            (a, b) => a.or(b),
        }
    }
    pub fn incoming_readiness(&self, now: u64) -> Readiness {
        let mut r = Readiness {
            backlog: self.indexes.borrow().incoming,
            ..Readiness::default()
        };
        for p in Priority::ALL {
            if let Some((a, _)) = self.first_receive(p) {
                if a.0 <= now && r.priority.is_none() {
                    r.priority = Some(p);
                }
                if a.0 > now {
                    r.deadline = Some(r.deadline.map_or(a.0, |old| old.min(a.0)));
                }
            }
        }
        r
    }
    pub fn outgoing_readiness(&self, now: u64) -> Readiness {
        let i = self.indexes.borrow();
        let mut r = Readiness {
            backlog: i.outgoing,
            ..Readiness::default()
        };
        for p in Priority::ALL {
            if !self.scheduler.can_acquire(p, 2) {
                continue;
            }
            if let Some((a, _)) = i.sends[p.rank()].first_key_value() {
                if a.0 <= now && r.priority.is_none() {
                    r.priority = Some(p);
                }
                if a.0 > now {
                    r.deadline = Some(r.deadline.map_or(a.0, |old| old.min(a.0)));
                }
            }
        }
        r
    }
    pub fn publication_readiness(&self) -> Readiness {
        let n = self.indexes.borrow().recipients;
        Readiness {
            priority: (n > 0).then_some(Priority::Control),
            deadline: None,
            backlog: n,
        }
    }
    pub fn metrics(&self) -> Metrics {
        self.indexes.borrow().metrics
    }
}
impl RuntimeView<'_, Scope<'_>> {
    fn alarm(&self, at: u64) -> Alarm {
        let mut i = self.indexes.borrow_mut();
        let n = i.ticket;
        i.ticket = n.checked_add(1).expect("Reactor alarm overflow");
        (at, n)
    }
    fn receive_at(&self, key: IncomingKey, due: u64, ready: bool) {
        let alarm = self.alarm(due);
        let mut i = self.indexes.borrow_mut();
        if ready {
            i.ready[key.priority.rank()].push_back((alarm, key));
        } else {
            i.delayed[key.priority.rank()].insert(alarm, key);
        }
    }
}
/// Bound services contain no persistent owners; all state is rooted by modules.
pub struct Reactor {
    settings: Settings,
    runtime: ServiceRc<Runtime>,
    state: Memory<v1::ReactorMemory>,
}
pub struct ReactorView<'a, A: Access> {
    service: &'a Reactor,
    state: Scoped<'a, A, v1::ReactorMemory>,
    runtime: RuntimeView<'a, A>,
}
impl<A: Access> Deref for ReactorView<'_, A> {
    type Target = Reactor;
    fn deref(&self) -> &Reactor {
        self.service
    }
}
impl<A: Access> Copy for ReactorView<'_, A> {}
impl<A: Access> Clone for ReactorView<'_, A> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<A: Access, M: ModuleMemory> Copy for Scoped<'_, A, M> {}
impl<A: Access, M: ModuleMemory> Clone for Scoped<'_, A, M> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<A: Access> Copy for RuntimeView<'_, A> {}
impl<A: Access> Clone for RuntimeView<'_, A> {
    fn clone(&self) -> Self {
        *self
    }
}
fn store_common<T>(result: Result<T>) -> T {
    result.unwrap_or_else(|error| cdk_rsx::trap(format!("Reactor invariant: {error:?}")))
}
pub fn new_runtime_memory<'s>(
    scope: &Scope<'s>,
    canister: Principal,
    reader_version: u32,
) -> Result<Detached<'s, v1::RuntimeMemory>> {
    if reader_version == 0 {
        return Err(Error::InvalidInput(
            "Reactor reader version must be positive",
        ));
    }
    Ok(scope.create(&memory::RUNTIME_KEY, Indexes::new(canister, reader_version))?)
}
pub fn new_reactor_memory<'s>(
    scope: &Scope<'s>,
    settings: Settings,
) -> Result<Detached<'s, v1::ReactorMemory>> {
    settings.validate()?;
    Ok(scope.create(&memory::REACTOR_KEY, State::new(settings))?)
}
/// Owned shared packet and callback permit; no borrowed state crosses await.
pub struct Exchange {
    pub destination: Principal,
    pub batch: SharedBatch,
    pub timeout_millis: u32,
    permit: Permit,
    finished: bool,
}
/// The static projection keeps the authored view's query capability:
/// ```
/// use cdk_rsx_reactor::Reactor;
/// use cdk_rsx_store::{ReadScope, binding::Service};
/// fn read(reactor: &Reactor, access: &ReadScope<'_>) -> cdk_rsx_reactor::Result<bool> {
///     Service::view(reactor, access).authorized(cdk_rsx::Principal::anonymous())
/// }
/// ```
/// ```compile_fail
/// use cdk_rsx_reactor::Reactor;
/// use cdk_rsx_store::{ReadScope, binding::Service};
/// fn query(reactor: &Reactor, access: &ReadScope<'_>) {
///     Service::view(reactor, access).add_peer(cdk_rsx::Principal::anonymous(), 0).unwrap();
/// }
/// ```
/// A projected view still cannot leave its actor frame:
/// ```compile_fail
/// use cdk_rsx_reactor::Reactor;
/// use cdk_rsx_store::{Actor, ModuleMemory, binding::Service};
/// fn escape<M: ModuleMemory>(actor: &Actor<M>, reactor: &Reactor) {
///     let _view = actor.read(|scope, _| Ok(Service::view(reactor, scope))).unwrap();
/// }
/// ```
#[cdk_rsx::service_view(view = ReactorView<'a, A>)]
impl Reactor {
    pub fn bind(
        access: &impl Access,
        reference: ModuleRef<v1::ReactorMemory>,
        settings: Settings,
        runtime: ServiceRc<Runtime>,
    ) -> Result<ServiceRc<Self>> {
        settings.validate()?;
        if settings.scheduler != runtime.scheduler.settings() {
            return Err(Error::InvalidInput(
                "shared scheduler settings differ from Reactor",
            ));
        }
        let state = Memory::bind(reference, &memory::REACTOR_KEY);
        if state.view(access).read()?.settings != settings {
            return Err(Error::InvalidInput("saved Reactor settings differ"));
        }
        if runtime.bound.replace(true) {
            return Err(Error::InvalidInput("Reactor runtime already bound"));
        }
        Ok(ServiceRc::new(Self {
            settings,
            runtime,
            state,
        }))
    }
    pub fn runtime_handle(&self) -> ServiceRc<Runtime> {
        self.runtime.clone()
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> ReactorView<'a, A> {
        ReactorView {
            service: self,
            state: Scoped {
                memory: self.state.view(access),
            },
            runtime: self.runtime.view(access),
        }
    }
}
impl<A: Access> ReactorView<'_, A> {
    /// Check a paused controller's inbox against the composing owner's exact
    /// saved addresses. Every completion must still be awaiting its one reply.
    /// The caller separately proves workflow identity and callback quiescence.
    pub fn check_queued_reply_upgrade(&self, replies: &[QueuedReply]) -> Result<()> {
        let watches = self.runtime.watches.borrow();
        if watches.len() != replies.len()
            || replies.iter().any(|reply| !watches.contains_key(&reply.address.id))
        {
            return Err(Error::InvalidInput("queued-reply KEEP has unmatched watches"));
        }
        self.check_queued_replies(replies.iter())
    }

    fn check_queued_replies<'a>(&self, replies: impl Iterator<Item = &'a QueuedReply>) -> Result<()> {
        let state = self.state.borrow();
        let indexes = self.runtime.indexes.borrow();
        if RuntimeView::<A>::has_outbound_or_event_work(&indexes) {
            return Err(Error::InvalidInput("Reactor has outstanding outbound or event work"));
        }
        let mut awaiting = TransientMap::new();
        for reply in replies {
            let completion = state.completions.get(&reply.address.id);
            if reply.address.canister != self.runtime.canister
                || !completion.is_some_and(|c| {
                    c.kind == CompletionKind::Response
                        && c.producer == reply.producer
                        && c.route.as_ref().is_some_and(|route| route.as_str() == reply.route)
                        && c.value.is_none()
                        && !c.fenced
                })
                || awaiting.insert(reply.address.id, reply).is_some()
            {
                return Err(Error::InvalidInput("queued-reply KEEP has unmatched completion owners"));
            }
        }
        if state.active_calls != 0
            || !state.publications.is_empty()
            || !state.topics.is_empty()
            || state.completions.len() != awaiting.len()
            || indexes.incoming != awaiting.len() as u64
        {
            return Err(Error::InvalidInput("queued-reply KEEP requires one inbox reply per address"));
        }
        for (peer, state) in state.peers.iter() {
            for (lane, queue) in state.lanes.iter().enumerate() {
                for (_, entry) in queue.incoming.iter() {
                    let SharedPayload::Response {
                        id,
                        route,
                        outcome: SharedOutcome::Reply(_),
                    } = &entry.frame.payload else {
                        return Err(Error::InvalidInput("queued-reply KEEP has unrelated inbox work"));
                    };
                    if lane != Priority::Control.rank()
                        || entry.blocked
                        || entry.frame.required_reader > self.runtime.reader_version
                        || !awaiting.remove(id).is_some_and(|reply| {
                            reply.producer == peer.0 && route.as_str() == reply.route
                        })
                    {
                        return Err(Error::InvalidInput("queued-reply KEEP has an unmatched inbox reply"));
                    }
                }
            }
        }
        if !awaiting.is_empty() {
            return Err(Error::InvalidInput("queued-reply KEEP has missing inbox replies"));
        }
        Ok(())
    }

    /// Opt-in cold KEEP boundary for frames retained by an older reader.
    /// The host must separately drain business work. Addressed results, outgoing
    /// work, subscriptions and physical calls still require full drain.
    pub fn assert_reader_upgrade_ready(&self) -> Result<()> {
        self.runtime.assert_reader_upgrade_ready()?;
        let state = self.state.borrow();
        if !state.completions.is_empty()
            || state.active_calls != 0
            || !state.publications.is_empty()
        {
            return Err(Error::InvalidInput("Reactor has pending addressed state"));
        }
        for (_, peer) in state.peers.iter() {
            for lane in &peer.lanes {
                if lane.incoming.iter().any(|(_, entry)| {
                    entry.blocked || entry.frame.required_reader <= self.runtime.reader_version
                }) {
                    return Err(Error::InvalidInput(
                        "Reactor reader upgrade requires only future-reader inbox work",
                    ));
                }
            }
        }
        Ok(())
    }

    /// Cold lifecycle gate including completed-but-unclaimed addresses and
    /// publication records, in addition to runtime watches and in-flight calls.
    pub fn assert_drained(&self) -> Result<()> {
        self.runtime.assert_drained()?;
        let state = self.state.borrow();
        if !state.completions.is_empty()
            || state.active_calls != 0
            || !state.publications.is_empty()
        {
            return Err(Error::InvalidInput("Reactor has pending addressed state"));
        }
        Ok(())
    }
    pub fn runtime_handle(&self) -> ServiceRc<Runtime> {
        self.service.runtime.clone()
    }
    pub fn authorized(&self, peer: Principal) -> Result<bool> {
        Ok(self.state.borrow().peers.contains_key(peer.as_slice()))
    }
    pub fn peers(&self) -> Result<Vec<Principal>> {
        Ok(self.state.borrow().peer_order.to_vec())
    }
    pub fn settings(&self) -> Result<Settings> {
        Ok(self.settings)
    }
    pub fn origin(&self, caller: Principal, operation: Vec<u8>) -> Origin {
        Origin {
            caller,
            issuer: self.runtime.canister,
            operation,
        }
    }
    pub fn shared_result(&self, address: Address) -> Result<Option<SharedOutcome>> {
        if address.canister != self.runtime.canister {
            return Ok(None);
        }
        Ok(self
            .state
            .borrow()
            .completions
            .get(&address.id)
            .and_then(|c| c.value.snapshot()))
    }
    pub fn result(&self, address: Address) -> Result<Option<Outcome>> {
        Ok(self
            .shared_result(address)?
            .as_ref()
            .map(SharedOutcome::to_owned))
    }
    pub fn stats(&self) -> Result<Stats> {
        let s = self.state.borrow();
        let i = self.runtime.indexes.borrow();
        Ok(Stats {
            peers: s.peers.len() as u64,
            incoming: i.incoming,
            outgoing: i.outgoing,
            completions: s.completions.len() as u64,
            active_calls: s.active_calls,
            peak_active_calls: i.peak,
            attempts: i.attempts,
            processed: i.processed,
            subscriptions: i.subscriptions,
            publications: s.publications.len() as u64,
            recipients: i.recipients,
        })
    }
    pub fn inbox(&self, after: Option<IncomingKey>, limit: usize) -> Result<InboxPage> {
        let s = self.state.borrow();
        let limit = limit.clamp(1, 128);
        let mut entries = Vec::new();
        let start = after.map_or(std::ops::Bound::Unbounded, |a| {
            std::ops::Bound::Included(PeerKey(a.sender))
        });
        for (sender, peer) in s.peers.range((start, std::ops::Bound::Unbounded)) {
            for p in Priority::ALL {
                for (&sequence, e) in &peer.lanes[p.rank()].incoming {
                    let key = IncomingKey {
                        sender: sender.0,
                        priority: p,
                        sequence,
                    };
                    if after.is_some_and(|a| key <= a) {
                        continue;
                    }
                    if entries.len() == limit {
                        return Ok(InboxPage {
                            next: entries.last().map(|e: &InboxEntry| e.key),
                            entries,
                        });
                    }
                    let waiting = (e.frame.required_reader > self.runtime.reader_version)
                        .then_some(e.frame.required_reader);
                    entries.push(InboxEntry {
                        key,
                        blocked: e.blocked,
                        waiting_for_upgrade: waiting,
                        due: (!e.blocked && waiting.is_none()).then_some(e.due),
                    });
                }
            }
        }
        Ok(InboxPage {
            entries,
            next: None,
        })
    }
}
impl ReactorView<'_, Scope<'_>> {
    /// Call once during cold restoration, before starting the controller.
    /// Advancing this capability promises that installed handlers still accept
    /// the exact retained contracts; it does not convert positional Wire schemas.
    /// Existing readiness, blocked entries, deadlines, bytes and cursors survive.
    pub fn restore_reader(&self, now: u64) -> Result<u64> {
        let previous = self.runtime.indexes.borrow().reader_version;
        if previous == self.runtime.reader_version {
            return Ok(0);
        }
        let mut promoted = 0;
        {
            let state = self.state.borrow();
            for (sender, peer) in state.peers.iter() {
                for priority in Priority::ALL {
                    for (sequence, entry) in peer.lanes[priority.rank()].incoming.iter() {
                        if !entry.blocked
                            && previous < entry.frame.required_reader
                            && entry.frame.required_reader <= self.runtime.reader_version
                        {
                            self.runtime.receive_at(
                                IncomingKey {
                                    sender: sender.0,
                                    priority,
                                    sequence: *sequence,
                                },
                                entry.due,
                                false,
                            );
                            promoted += 1;
                        }
                    }
                }
            }
        }
        self.runtime.indexes.borrow_mut().reader_version = self.runtime.reader_version;
        self.runtime.changed(TransportKind::Receive, now);
        Ok(promoted)
    }

    fn index_peer(&self, destination: Principal) -> Result<()> {
        let s = self.state.borrow();
        let peer = s.peers.get(destination.as_slice()).ok_or(Error::NotFound)?;
        for p in Priority::ALL {
            let mut i = self.runtime.indexes.borrow_mut();
            if let Some(old) = i.send_keys.remove(&(destination, p)) {
                i.sends[p.rank()].remove(&old);
            }
            let due = (!i.in_flight.contains(&destination)
                && !peer.lanes[p.rank()].outgoing.is_empty())
            .then_some(peer.contact_due.max(peer.lanes[p.rank()].due));
            drop(i);
            if let Some(due) = due {
                let alarm = self.runtime.alarm(due);
                let mut i = self.runtime.indexes.borrow_mut();
                i.sends[p.rank()].insert(alarm, destination);
                i.send_keys.insert((destination, p), alarm);
            }
        }
        Ok(())
    }
    pub fn add_peer(&self, peer: Principal, now: u64) -> Result<bool> {
        let mut s = self.state.borrow_mut();
        if s.peers.contains_key(peer.as_slice()) {
            return Ok(false);
        }
        let retry = self.settings.retry_millis;
        s.peers.insert(
            PeerKey(peer),
            Peer {
                lanes: std::array::from_fn(|_| Lane {
                    next_sequence: 1,
                    accepted: 0,
                    acknowledged: 0,
                    due: now,
                    retry_millis: retry,
                    outgoing: VecDeque::new(),
                    incoming: BTreeMap::new(),
                }),
                contact_due: now,
                contact_retry_millis: retry,
            },
        );
        s.peer_order.push(peer);
        Ok(true)
    }
    fn queue(
        &self,
        destination: Principal,
        priority: Priority,
        reader: u32,
        payload: Payload,
        now: u64,
    ) -> Result<()> {
        self.queue_shared(
            destination,
            priority,
            SharedFrame::from(Frame {
                sequence: 0,
                required_reader: reader,
                payload,
            }),
            now,
        )
    }
    fn queue_shared(
        &self,
        destination: Principal,
        priority: Priority,
        mut frame: SharedFrame,
        now: u64,
    ) -> Result<()> {
        let empty = {
            let mut s = self.state.borrow_mut();
            let peer = s
                .peers
                .get_mut(destination.as_slice())
                .ok_or(Error::InvalidInput(
                    "committed destination is not a Reactor peer",
                ))?;
            let lane = &mut peer.lanes[priority.rank()];
            let next = lane.next_sequence.checked_add(1).ok_or(Error::Overflow)?;
            let empty = lane.outgoing.is_empty();
            frame.sequence = lane.next_sequence;
            lane.outgoing.push_back(frame);
            lane.next_sequence = next;
            if empty {
                lane.due = now;
                lane.retry_millis = self.settings.retry_millis;
            }
            empty
        };
        self.runtime.indexes.borrow_mut().outgoing += 1;
        if empty {
            self.index_peer(destination)?;
            self.runtime.changed(TransportKind::Send, now);
        }
        Ok(())
    }
    fn admits_frame(&self, wire_bytes: u64) -> bool {
        BATCH_BASE_BYTES + wire_bytes <= u64::from(self.settings.max_batch_bytes)
    }
    fn new_completion(
        &self,
        producer: Principal,
        kind: CompletionKind,
        route: Option<&str>,
    ) -> Result<Address> {
        let mut s = self.state.borrow_mut();
        if !s.peers.contains_key(producer.as_slice()) {
            return Err(Error::InvalidInput(
                "completion producer is not a Reactor peer",
            ));
        }
        let id = s.next_completion;
        let next = id.checked_add(1).ok_or(Error::Overflow)?;
        s.completions.insert(
            id,
            Completion {
                producer,
                kind,
                route: route.map(nyxus_route).into(),
                value: SavedOption::None,
                fenced: false,
            },
        );
        s.next_completion = next;
        Ok(Address {
            canister: self.runtime.canister,
            id,
        })
    }
    pub fn open(&self, producer: Principal, kind: CompletionKind) -> Result<Address> {
        self.new_completion(producer, kind, None)
    }
    pub fn request_encoded_until(
        &self,
        destination: Principal,
        priority: WorkPriority,
        origin: Origin,
        route: &str,
        reader: u32,
        bytes: impl IntoBytes,
        expires_at: Option<u64>,
        now: u64,
    ) -> Result<std::result::Result<Address, SendError>> {
        if !self.authorized(destination)? {
            return Ok(Err(SendError::UnknownPeer));
        }
        let body = bytes.into_bytes();
        let wire_bytes = FRAME_BASE_BYTES
            + route.len() as u64
            + body.len() as u64
            + origin.operation.len() as u64;
        if !self.admits_frame(wire_bytes) {
            return Ok(Err(SendError::TooLarge));
        }
        let address = self.new_completion(destination, CompletionKind::Response, Some(route))?;
        self.queue_shared(
            destination,
            priority.into(),
            SharedFrame {
                sequence: 0,
                required_reader: reader,
                payload: SharedPayload::Request {
                    origin: Rc::new(origin.into()),
                    id: address.id,
                    route: nyxus_route(&route),
                    body,
                    expires_at: expires_at.into(),
                },
                wire_bytes,
            },
            now,
        )?;
        Ok(Ok(address))
    }
    pub fn notify_encoded(
        &self,
        destination: Principal,
        priority: WorkPriority,
        origin: Origin,
        route: &str,
        reader: u32,
        bytes: impl IntoBytes,
        now: u64,
    ) -> Result<std::result::Result<(), SendError>> {
        if !self.authorized(destination)? {
            return Ok(Err(SendError::UnknownPeer));
        }
        let body = bytes.into_bytes();
        let wire_bytes = FRAME_BASE_BYTES
            + route.len() as u64
            + body.len() as u64
            + origin.operation.len() as u64;
        if !self.admits_frame(wire_bytes) {
            return Ok(Err(SendError::TooLarge));
        }
        self.queue_shared(
            destination,
            priority.into(),
            SharedFrame {
                sequence: 0,
                required_reader: reader,
                payload: SharedPayload::Notify {
                    origin: Rc::new(origin.into()),
                    route: nyxus_route(&route),
                    body,
                },
                wire_bytes,
            },
            now,
        )?;
        Ok(Ok(()))
    }
    pub fn notify_with_event(
        &self,
        destination: Principal,
        priority: WorkPriority,
        origin: Origin,
        route: &str,
        encode: impl FnOnce(Address) -> Result<Vec<u8>>,
        now: u64,
    ) -> Result<std::result::Result<Address, SendError>> {
        if !self.authorized(destination)? {
            return Ok(Err(SendError::UnknownPeer));
        }
        let candidate = Address {
            canister: self.runtime.canister,
            id: self.state.borrow().next_completion,
        };
        let body = encode(candidate)?;
        if self.state.borrow().next_completion != candidate.id {
            return Err(Error::InvalidInput("event input builder mutated Reactor"));
        }
        let payload = Payload::Notify {
            origin,
            route: route.into(),
            body,
        };
        if !self.admits_frame(frame_bound(&payload)) {
            return Ok(Err(SendError::TooLarge));
        }
        let address = self.new_completion(destination, CompletionKind::Event, None)?;
        self.queue(
            destination,
            priority.into(),
            self.runtime.reader_version,
            payload,
            now,
        )?;
        Ok(Ok(address))
    }
    pub fn take_shared_result(&self, address: Address) -> Result<Option<SharedOutcome>> {
        if address.canister != self.runtime.canister {
            return Ok(None);
        }
        let value = {
            let mut s = self.state.borrow_mut();
            match s
                .completions
                .get_mut(&address.id)
                .and_then(|c| c.value.take())
            {
                Some(v) => {
                    s.completions.remove(&address.id);
                    Some(v)
                }
                None => None,
            }
        };
        if value.is_some() {
            self.runtime.watches.borrow_mut().remove(&address.id);
        }
        Ok(value)
    }
    pub fn take_result(&self, address: Address) -> Result<Option<Outcome>> {
        Ok(self
            .take_shared_result(address)?
            .as_ref()
            .map(SharedOutcome::to_owned))
    }
    pub fn fence(&self, address: Address) -> Result<bool> {
        if address.canister != self.runtime.canister {
            return Ok(false);
        }
        let mut s = self.state.borrow_mut();
        let Some(c) = s.completions.get_mut(&address.id) else {
            return Ok(false);
        };
        if c.value.is_some() {
            s.completions.remove(&address.id);
        } else {
            c.fenced = true;
        }
        drop(s);
        self.runtime.watches.borrow_mut().remove(&address.id);
        Ok(true)
    }
    pub fn watch(&self, address: Address, wake: Wake) -> Result<()> {
        if address.canister != self.runtime.canister {
            return Err(Error::InvalidInput("cannot watch foreign completion"));
        }
        let ready = {
            let s = self.state.borrow();
            let c = s.completions.get(&address.id).ok_or(Error::NotFound)?;
            if c.fenced {
                return Ok(());
            }
            c.value.is_some()
        };
        self.runtime
            .watches
            .borrow_mut()
            .insert(address.id, wake.clone());
        if ready {
            wake(self.state.memory.scope(), address);
        }
        Ok(())
    }
    /// Rebind all owners after restore and before starting the IC controller.
    /// Reply processing keeps the original Reactor inbox order.
    pub fn restore_queued_reply_watches(&self, replies: Vec<(QueuedReply, Wake)>) -> Result<()> {
        if !self.runtime.watches.borrow().is_empty() {
            return Err(Error::InvalidInput("queued-reply KEEP watches are already bound"));
        }
        self.check_queued_replies(replies.iter().map(|(reply, _)| reply))?;
        for (reply, wake) in replies {
            self.watch(reply.address, wake)?;
        }
        Ok(())
    }
    // Completion IDs are allocated once. A duplicate or mismatched result
    // cannot become a valid delivery by waiting in the inbox.
    fn deposit(
        &self,
        sender: Principal,
        id: u64,
        kind: CompletionKind,
        route: Option<&str>,
        outcome: SharedOutcome,
    ) {
        {
            let mut s = self.state.borrow_mut();
            let Some(c) = s.completions.get_mut(&id) else {
                return;
            };
            if c.producer != sender
                || c.kind != kind
                || c.route.as_ref().is_some_and(|r| Some(r.as_str()) != route)
            {
                return;
            }
            if c.fenced {
                s.completions.remove(&id);
                drop(s);
                self.runtime.watches.borrow_mut().remove(&id);
                return;
            }
            if c.value.is_some() {
                return;
            }
            c.value = SavedOption::Some(outcome);
        }
        let wake = self.runtime.watches.borrow().get(&id).cloned();
        if let Some(wake) = wake {
            wake(
                self.state.memory.scope(),
                Address {
                    canister: self.runtime.canister,
                    id,
                },
            );
        }
    }
    /// Store an accepted prefix first; handlers run in later synchronous turns.
    pub fn receive(
        &self,
        sender: Principal,
        batch: BatchRef<'_>,
        now: u64,
        instructions: impl FnMut() -> u64,
    ) -> Result<Acknowledgement> {
        self.runtime.indexes.borrow_mut().metrics.received_batches += 1;
        if !self.authorized(sender)? {
            return Ok(Acknowledgement::Rejected(Rejection::Unauthorized));
        }
        if batch.version != WIRE_VERSION || batch.segment_count() > 3 {
            return Ok(Acknowledgement::Rejected(Rejection::Version));
        }
        #[cfg(feature = "tripwire")]
        {
            batch.with_materialized(|batch| {
                self.receive_materialized(sender, batch, now, instructions)
            })
        }
        #[cfg(not(feature = "tripwire"))]
        self.receive_materialized(sender, batch, now, instructions)
    }
    fn receive_materialized(
        &self,
        sender: Principal,
        batch: BatchRef<'_>,
        now: u64,
        mut instructions: impl FnMut() -> u64,
    ) -> Result<Acknowledgement> {
        let mut count = 0usize;
        let mut bytes = BATCH_BASE_BYTES;
        let mut seen = 0u8;
        for segment in &batch.segments {
            let bit = 1 << segment.priority.rank();
            if seen & bit != 0 {
                return Ok(Acknowledgement::Rejected(Rejection::Version));
            }
            seen |= bit;
            count += segment.frames.len();
            #[cfg(feature = "tripwire")]
            {
                bytes = bytes.saturating_add(segment.frames.wire_bound());
            }
            #[cfg(not(feature = "tripwire"))]
            for frame in &segment.frames {
                bytes = bytes.saturating_add(frame.wire_bound());
            }
        }
        if count == 0
            || count > self.settings.max_batch_items as usize
            || bytes > u64::from(self.settings.max_batch_bytes)
        {
            return Ok(Acknowledgement::Rejected(Rejection::TooLarge));
        }
        // IC segment order is not priority order. Sort only the at-most-three headers.
        let mut segments = batch.segments;
        segments.sort_unstable_by_key(|s| s.priority);
        let mut prefixes = Vec::with_capacity(segments.len());
        #[cfg(feature = "tripwire")]
        let mut packet = tripwire::RetainedPacket::new();
        #[cfg(feature = "tripwire")]
        let mut remaining_bytes =
            (bytes - BATCH_BASE_BYTES) as usize - FRAME_BASE_BYTES as usize * count;
        for segment in segments {
            let priority = segment.priority;
            #[cfg(feature = "tripwire")]
            let last = segment.frames.last_sequence();
            #[cfg(not(feature = "tripwire"))]
            let last = segment.frames.last().map(|f| f.sequence);
            for frame in segment.frames {
                #[cfg(feature = "tripwire")]
                let (frame_wire_bytes, frame_remaining) = {
                    let remaining = remaining_bytes;
                    let wire_bytes = frame.wire_bound();
                    remaining_bytes -= wire_bytes as usize - FRAME_BASE_BYTES as usize;
                    (wire_bytes, remaining)
                };
                let accepted = self
                    .state
                    .borrow()
                    .peers
                    .get(sender.as_slice())
                    .ok_or(Error::NotFound)?
                    .lanes[priority.rank()]
                .accepted;
                if frame.sequence > accepted {
                    if instructions() >= self.settings.scheduler.instruction_budget
                        || accepted.checked_add(1) != Some(frame.sequence)
                    {
                        break;
                    }
                    let sequence = frame.sequence;
                    let supported = frame.required_reader <= self.runtime.reader_version;
                    crate::profile::measure(crate::profile::Phase::PrefixStorage, || {
                        let e = Incoming {
                            frame: {
                                #[cfg(feature = "tripwire")]
                                {
                                    packet.frame(frame, frame_wire_bytes, frame_remaining)?
                                }
                                #[cfg(not(feature = "tripwire"))]
                                {
                                    frame.into()
                                }
                            },
                            due: now,
                            blocked: false,
                            retry_millis: self.settings.retry_millis,
                        };
                        let mut s = self.state.borrow_mut();
                        let lane = &mut s
                            .peers
                            .get_mut(sender.as_slice())
                            .expect("authorized peer")
                            .lanes[priority.rank()];
                        lane.incoming.insert(sequence, e);
                        lane.accepted = sequence;
                        Ok::<_, Error>(())
                    })?;
                    {
                        let mut i = self.runtime.indexes.borrow_mut();
                        i.incoming += 1;
                        i.metrics.accepted_frames += 1;
                    }
                    if supported {
                        self.runtime.receive_at(
                            IncomingKey {
                                sender,
                                priority,
                                sequence,
                            },
                            now,
                            true,
                        );
                    }
                } else {
                    self.runtime.indexes.borrow_mut().metrics.duplicate_frames += 1;
                }
            }
            let accepted = self
                .state
                .borrow()
                .peers
                .get(sender.as_slice())
                .expect("authorized peer")
                .lanes[priority.rank()]
            .accepted;
            prefixes.push(Prefix {
                priority,
                accepted: last.map_or(accepted, |last| accepted.min(last)),
            });
        }
        self.runtime.changed(TransportKind::Receive, now);
        Ok(Acknowledgement::Accepted(prefixes))
    }
    /// Native fixture projection; production receives only borrowed Wire DTOs.
    #[cfg(test)]
    pub(crate) fn receive_fixture(
        &self,
        sender: Principal,
        batch: Batch,
        now: u64,
        instructions: impl FnMut() -> u64,
    ) -> Result<Acknowledgement> {
        self.receive(sender, BatchRef::from(&batch), now, instructions)
    }
    /// No heap borrow survives a user handler or completion wake. Later and Blocked
    /// handlers must perform no effects; the same immutable input can run again.
    /// An oversized reply traps before enqueue so the IC can roll back the turn.
    pub fn process_one(
        &self,
        priority: Priority,
        now: u64,
        mut route: impl FnMut(Context, &str, &[u8]) -> Result<Decision<Vec<u8>>>,
    ) -> Result<bool> {
        let Some((alarm, key)) = self.runtime.first_receive(priority) else {
            return Ok(false);
        };
        if alarm.0 > now {
            return Ok(false);
        }
        let frame = {
            let s = self.state.borrow();
            s.peers
                .get(key.sender.as_slice())
                .ok_or(Error::NotFound)?
                .lanes[priority.rank()]
            .incoming
            .get(&key.sequence)
            .ok_or(Error::NotFound)?
            .frame
            .clone()
        };
        {
            let mut i = self.runtime.indexes.borrow_mut();
            if i.ready[priority.rank()]
                .front()
                .is_some_and(|v| v.0 == alarm)
            {
                i.ready[priority.rank()].pop_front();
            } else {
                i.delayed[priority.rank()].remove(&alarm);
            }
        }
        let mut request_done = false;
        let mut notify_done = false;
        let decision = match &frame.payload {
            SharedPayload::Response { id, route, outcome } => {
                if priority == Priority::Control {
                    self.deposit(
                        key.sender,
                        *id,
                        CompletionKind::Response,
                        Some(route),
                        outcome.clone(),
                    );
                }
                Decision::Reply(())
            }
            SharedPayload::Event { id, body } => {
                if priority == Priority::Control {
                    self.deposit(
                        key.sender,
                        *id,
                        CompletionKind::Event,
                        None,
                        SharedOutcome::Reply(body.clone()),
                    );
                }
                Decision::Reply(())
            }
            SharedPayload::Request {
                origin,
                id,
                route: route_name,
                body,
                expires_at,
            } => {
                if priority == Priority::Control {
                    Decision::Blocked
                } else {
                    let expired = expires_at.as_ref().is_some_and(|at| now >= *at);
                    let result = if expired {
                        Decision::Reply(None)
                    } else {
                        match route(
                            Context {
                                peer: key.sender,
                                origin: origin.snapshot(),
                                priority,
                                request: Some(Address {
                                    canister: key.sender,
                                    id: *id,
                                }),
                            },
                            route_name,
                            body,
                        )? {
                            Decision::Reply(bytes) => Decision::Reply(Some(bytes)),
                            Decision::Later => Decision::Later,
                            Decision::Blocked => Decision::Blocked,
                        }
                    };
                    match result {
                        Decision::Reply(reply) => {
                            let mut wire_bytes = FRAME_BASE_BYTES + route_name.len() as u64;
                            let outcome = if let Some(bytes) = reply {
                                wire_bytes += bytes.len() as u64;
                                if !self.admits_frame(wire_bytes) {
                                    cdk_rsx::trap("Reactor handler reply exceeds batch byte limit");
                                }
                                SharedOutcome::Reply(bytes.into_bytes())
                            } else {
                                // The admitted request already fit with this route.
                                SharedOutcome::Expired
                            };
                            self.queue_shared(
                                key.sender,
                                Priority::Control,
                                SharedFrame {
                                    sequence: 0,
                                    required_reader: self.runtime.reader_version,
                                    payload: SharedPayload::Response {
                                        id: *id,
                                        route: route_name.clone(),
                                        outcome,
                                    },
                                    wire_bytes,
                                },
                                now,
                            )?;
                            request_done = !expired;
                            Decision::Reply(())
                        }
                        Decision::Later => Decision::Later,
                        Decision::Blocked => Decision::Blocked,
                    }
                }
            }
            SharedPayload::Notify {
                origin,
                route: route_name,
                body,
            } => {
                if priority == Priority::Control {
                    Decision::Blocked
                } else {
                    match route(
                        Context {
                            peer: key.sender,
                            origin: origin.snapshot(),
                            priority,
                            request: None,
                        },
                        route_name,
                        body,
                    )? {
                        Decision::Reply(_) => {
                            notify_done = true;
                            Decision::Reply(())
                        }
                        Decision::Later => Decision::Later,
                        Decision::Blocked => Decision::Blocked,
                    }
                }
            }
        };
        let mut s = self.state.borrow_mut();
        let lane = &mut s
            .peers
            .get_mut(key.sender.as_slice())
            .ok_or(Error::NotFound)?
            .lanes[priority.rank()];
        match decision {
            Decision::Reply(()) => {
                lane.incoming.remove(&key.sequence);
                let mut i = self.runtime.indexes.borrow_mut();
                i.incoming -= 1;
                i.processed += 1;
                i.metrics.processed_requests += u64::from(request_done);
                i.metrics.processed_notifications += u64::from(notify_done);
            }
            Decision::Later => {
                let e = lane
                    .incoming
                    .get_mut(&key.sequence)
                    .ok_or(Error::NotFound)?;
                e.due = later(now, e.retry_millis);
                e.retry_millis = backoff(e.retry_millis, self.settings);
                self.runtime.receive_at(key, e.due, false);
            }
            Decision::Blocked => {
                lane.incoming
                    .get_mut(&key.sequence)
                    .ok_or(Error::NotFound)?
                    .blocked = true;
            }
        }
        drop(s);
        self.runtime.changed(TransportKind::Receive, now);
        Ok(true)
    }
    pub fn resume(&self, key: IncomingKey, now: u64) -> Result<bool> {
        {
            let mut s = self.state.borrow_mut();
            let Some(peer) = s.peers.get_mut(key.sender.as_slice()) else {
                return Ok(false);
            };
            let Some(e) = peer.lanes[key.priority.rank()]
                .incoming
                .get_mut(&key.sequence)
            else {
                return Ok(false);
            };
            if !e.blocked || e.frame.required_reader > self.runtime.reader_version {
                return Ok(false);
            }
            e.blocked = false;
            e.due = now;
            e.retry_millis = self.settings.retry_millis;
        }
        self.runtime.receive_at(key, now, true);
        self.runtime.changed(TransportKind::Receive, now);
        Ok(true)
    }
    pub fn prepare_exchange(&self, priority: Priority, now: u64) -> Result<Option<Exchange>> {
        let Some((alarm, destination)) = self.runtime.indexes.borrow().sends[priority.rank()]
            .first_key_value()
            .map(|(a, p)| (*a, *p))
        else {
            return Ok(None);
        };
        if alarm.0 > now {
            return Ok(None);
        }
        let ordinary = self.runtime.scheduler.can_acquire(Priority::Interactive, 2);
        let Some(permit) = self.runtime.scheduler.acquire(priority, 2) else {
            return Ok(None);
        };
        let mut segments = Vec::with_capacity(3);
        let mut count = 0usize;
        let mut bytes = BATCH_BASE_BYTES;
        let item_limit = self.settings.max_batch_items as usize;
        let byte_limit = u64::from(self.settings.max_batch_bytes);
        {
            let s = self.state.borrow();
            let peer = s.peers.get(destination.as_slice()).ok_or(Error::NotFound)?;
            for p in Priority::ALL {
                let lane = &peer.lanes[p.rank()];
                if (ordinary || p == Priority::Control) && lane.due <= now {
                    let mut frames = Vec::new();
                    for saved in lane.outgoing.iter().take(item_limit - count) {
                        let next_bytes = bytes.saturating_add(saved.wire_bytes);
                        if next_bytes > byte_limit && count != 0 {
                            break;
                        }
                        frames.push(saved.clone());
                        bytes = next_bytes;
                        count += 1;
                    }
                    if !frames.is_empty() {
                        segments.push(SharedSegment {
                            priority: p,
                            frames,
                        });
                    }
                }
            }
        }
        if count == 0 {
            return Ok(None);
        }
        let active = {
            let mut s = self.state.borrow_mut();
            s.active_calls = s.active_calls.checked_add(1).ok_or(Error::Overflow)?;
            s.active_calls
        };
        {
            let mut i = self.runtime.indexes.borrow_mut();
            i.in_flight.insert(destination);
            i.attempts += 1;
            i.peak = i.peak.max(active);
            i.metrics.sent_batches += 1;
            for segment in &segments {
                for frame in &segment.frames {
                    match &frame.payload {
                        SharedPayload::Request { .. } => i.metrics.sent_requests += 1,
                        SharedPayload::Response { .. } => i.metrics.sent_results += 1,
                        SharedPayload::Notify { .. } => i.metrics.sent_notifications += 1,
                        SharedPayload::Event { .. } => i.metrics.sent_events += 1,
                    }
                }
            }
        }
        self.index_peer(destination)?;
        self.runtime.changed(TransportKind::Send, now);
        Ok(Some(Exchange {
            destination,
            batch: SharedBatch {
                version: WIRE_VERSION,
                segments,
            },
            timeout_millis: self.settings.call_timeout_millis,
            permit,
            finished: false,
        }))
    }
    pub fn finish_exchange(
        &self,
        exchange: &mut Exchange,
        ack: Option<Acknowledgement>,
        now: u64,
    ) -> Result<()> {
        if exchange.finished
            || !self
                .runtime
                .indexes
                .borrow()
                .in_flight
                .contains(&exchange.destination)
        {
            return Err(Error::InvalidInput("stale Reactor exchange"));
        }
        let mut s = self.state.borrow_mut();
        let peer = s
            .peers
            .get_mut(exchange.destination.as_slice())
            .ok_or(Error::NotFound)?;
        if let Some(ack) = ack {
            self.runtime.indexes.borrow_mut().metrics.acknowledgements += 1;
            peer.contact_due = now;
            peer.contact_retry_millis = self.settings.retry_millis;
            for segment in &exchange.batch.segments {
                let lane = &mut peer.lanes[segment.priority.rank()];
                let mut progress = false;
                if let Acknowledgement::Accepted(prefixes) = &ack {
                    for prefix in prefixes {
                        let last = segment
                            .frames
                            .last()
                            .ok_or(Error::Corrupt("empty outgoing segment"))?
                            .sequence;
                        if prefix.priority == segment.priority
                            && prefix.accepted >= lane.acknowledged
                            && prefix.accepted <= last
                        {
                            let removed = crate::profile::measure(
                                crate::profile::Phase::AcknowledgementRemoval,
                                || {
                                    let mut removed = 0;
                                    while lane
                                        .outgoing
                                        .front()
                                        .is_some_and(|f| f.sequence <= prefix.accepted)
                                    {
                                        lane.outgoing.pop_front();
                                        removed += 1;
                                    }
                                    removed
                                },
                            );
                            self.runtime.indexes.borrow_mut().outgoing -= removed;
                            progress |= removed != 0;
                            lane.acknowledged = prefix.accepted;
                        }
                    }
                }
                if progress {
                    lane.due = now;
                    lane.retry_millis = self.settings.retry_millis;
                } else {
                    lane.due = later(now, lane.retry_millis);
                    lane.retry_millis = backoff(lane.retry_millis, self.settings);
                }
            }
        } else {
            self.runtime.indexes.borrow_mut().metrics.call_failures += 1;
            peer.contact_due = later(now, peer.contact_retry_millis);
            peer.contact_retry_millis = backoff(peer.contact_retry_millis, self.settings);
        }
        s.active_calls = s
            .active_calls
            .checked_sub(1)
            .ok_or(Error::Corrupt("Reactor active calls"))?;
        drop(s);
        self.runtime
            .indexes
            .borrow_mut()
            .in_flight
            .remove(&exchange.destination);
        self.index_peer(exchange.destination)?;
        exchange.finished = true;
        exchange.permit.release();
        self.runtime.changed(TransportKind::Send, now);
        Ok(())
    }
    pub fn subscribe(&self, topic: &[u8], address: Address) -> Result<bool> {
        check_topic(topic)?;
        let mut s = self.state.borrow_mut();
        if !s.peers.contains_key(address.canister.as_slice()) {
            return Ok(false);
        }
        if s.topics
            .entry(topic.iter().copied().collect())
            .or_default()
            .insert(address)
        {
            self.runtime.indexes.borrow_mut().subscriptions += 1;
        }
        Ok(true)
    }
    pub fn unsubscribe(&self, topic: &[u8], address: Address) -> Result<()> {
        check_topic(topic)?;
        let mut s = self.state.borrow_mut();
        let Some(bucket) = s.topics.get_mut(topic) else {
            return Ok(());
        };
        if bucket.remove(&address) {
            self.runtime.indexes.borrow_mut().subscriptions -= 1;
            if bucket.is_empty() {
                s.topics.remove(topic);
            }
        }
        Ok(())
    }
    /// Captures a recipient bucket without visiting recipients in a commit listener.
    /// An oversized event returns `Error::Bounds` before consuming subscriptions.
    pub fn publish(&self, topic: &[u8], payload: Vec<u8>) -> Result<()> {
        check_topic(topic)?;
        let mut s = self.state.borrow_mut();
        if !s.topics.contains_key(topic) {
            return Ok(());
        }
        if !self.admits_frame(FRAME_BASE_BYTES + payload.len() as u64) {
            return Err(Error::Bounds);
        }
        let id = s.next_publication;
        let next = id.checked_add(1).ok_or(Error::Overflow)?;
        let recipients = s.topics.remove(topic).expect("checked topic");
        let count = recipients.len() as u64;
        s.publications.insert(
            id,
            Publication {
                body: payload.into_bytes(),
                required_reader: self.runtime.reader_version,
                recipients,
            },
        );
        s.next_publication = next;
        drop(s);
        {
            let mut i = self.runtime.indexes.borrow_mut();
            i.subscriptions -= count;
            i.recipients += count;
        }
        self.runtime.changed(TransportKind::Publish, 0);
        Ok(())
    }
    pub fn fanout_one(&self, now: u64) -> Result<bool> {
        let (id, address, body, reader) = {
            let mut s = self.state.borrow_mut();
            let Some((&id, p)) = s.publications.first_key_value() else {
                return Ok(false);
            };
            let Some(address) = p.recipients.first().copied() else {
                s.publications.remove(&id);
                return Ok(true);
            };
            (id, address, p.body.clone(), p.required_reader)
        };
        let wire_bytes = FRAME_BASE_BYTES + body.len() as u64;
        self.queue_shared(
            address.canister,
            Priority::Control,
            SharedFrame {
                sequence: 0,
                payload: SharedPayload::Event {
                    id: address.id,
                    body,
                },
                required_reader: reader,
                wire_bytes,
            },
            now,
        )?;
        {
            let mut s = self.state.borrow_mut();
            let p = s.publications.get_mut(&id).ok_or(Error::NotFound)?;
            p.recipients.remove(&address);
            if p.recipients.is_empty() {
                s.publications.remove(&id);
            }
        }
        self.runtime.indexes.borrow_mut().recipients -= 1;
        self.runtime.changed(TransportKind::Publish, now);
        Ok(true)
    }
}
/// Maximum encoded subscription key length, including any domain framing.
pub const MAX_TOPIC_BYTES: usize = 512;

fn check_topic(topic: &[u8]) -> Result<()> {
    if topic.len() > MAX_TOPIC_BYTES {
        return Err(Error::InvalidInput("Reactor topic exceeds 512 bytes"));
    }
    Ok(())
}
fn later(now: u64, millis: u32) -> u64 {
    now.saturating_add(u64::from(millis) * 1_000_000)
}
fn backoff(delay: u32, settings: Settings) -> u32 {
    settings
        .max_retry_millis
        .min(delay.saturating_add(1.max(delay / 2)))
}

#[cfg(test)]
mod heap_tests {
    use super::*;
    use cdk_rsx_store::{Actor, ChildSlot, MemoryKey, PhysicalModule, Store};
    struct TestMemory;
    cdk_rsx_store::module_children! {struct TestChildren{runtime:ChildSlot<v1::RuntimeMemory>,reactor:ChildSlot<v1::ReactorMemory>}}
    const TEST_KEY: MemoryKey<TestMemory> = unsafe { MemoryKey::new() };
    const TEST_ABI: cdk_rsx_memory_abi::Physical =
        cdk_rsx_memory_abi::physical::<PhysicalModule<TestMemory>>();
    unsafe impl ModuleMemory for TestMemory {
        type Data = ();
        type Children = TestChildren;
        const CONTRACT: [u8; 32] =
            cdk_rsx_memory_abi::semantic_source("reactor.native.test-root.v1", &[]);
        fn physical_contract() -> [u8; 32] {
            TEST_ABI.digest()
        }
    }
    struct Harness {
        actor: Actor<TestMemory>,
        reactor: ServiceRc<Reactor>,
    }
    impl Harness {
        fn bind(actor: Actor<TestMemory>) -> Self {
            let reactor = actor
                .read(|scope, root| {
                    let children = root.children(scope, &TEST_KEY)?;
                    let runtime_ref = children.runtime.reference(scope)?.unwrap();
                    let reactor_ref = children.reactor.reference(scope)?.unwrap();
                    let saved = runtime_ref.read(scope, &memory::RUNTIME_KEY)?;
                    let settings = reactor_ref.read(scope, &memory::REACTOR_KEY)?.settings;
                    let rt = store_common(Runtime::bind(
                        scope,
                        runtime_ref,
                        saved.canister,
                        saved.reader_version,
                        Scheduler::new(settings.scheduler).unwrap(),
                    ));
                    Ok(store_common(Reactor::bind(
                        scope,
                        reactor_ref,
                        settings,
                        rt,
                    )))
                })
                .unwrap();
            Self { actor, reactor }
        }
        fn with<R>(
            &self,
            f: impl for<'a, 's> FnOnce(ReactorView<'a, Scope<'s>>) -> Result<R>,
        ) -> Result<R> {
            self.actor
                .with(|scope, _| Ok(f(self.reactor.view(scope))))?
        }
    }
    fn actor(id: u8) -> Harness {
        let settings = Settings::default();
        let store = Store::default();
        let actor = store
            .install(&TEST_KEY, |scope| {
                let root = scope.create(&TEST_KEY, ())?;
                let children = root.reference().children(scope, &TEST_KEY)?;
                children.runtime.attach(
                    scope,
                    store_common(memory::new_runtime(scope, Principal::from_slice(&[id]), 1)),
                )?;
                children
                    .reactor
                    .attach(scope, store_common(memory::new(scope, settings)))?;
                drop(children);
                Ok(root)
            })
            .unwrap();
        Harness::bind(actor)
    }
    fn origin(r: &ReactorView<'_, impl Access>) -> Origin {
        r.origin(Principal::anonymous(), vec![4, 5, 6])
    }

    #[cfg(feature = "tripwire")]
    #[test]
    fn received_chunk_owners_follow_queue_entries_and_release_after_processing() -> Result<()> {
        let h = actor(1);
        let peer = Principal::from_slice(&[2]);
        let saved = h.with(|r| {
            r.add_peer(peer, 0)?;
            let batch = Batch {
                version: WIRE_VERSION,
                segments: vec![Segment {
                    priority: Priority::Interactive,
                    frames: (1..=2)
                        .map(|sequence| Frame {
                            sequence,
                            required_reader: 1,
                            payload: Payload::Notify {
                                origin: origin(&r),
                                route: "é.route".into(),
                                body: vec![sequence as u8; 1024],
                            },
                        })
                        .collect(),
                }],
            };
            r.receive_fixture(peer, batch, 0, || 0)?;
            let state = r.state.borrow();
            let incoming = &state.peers.get(peer.as_slice()).unwrap().lanes
                [Priority::Interactive.rank()]
            .incoming;
            let first = &incoming.get(&1).unwrap().frame;
            let second = &incoming.get(&2).unwrap().frame;
            let SharedPayload::Notify {
                origin: first_origin,
                body: first_body,
                ..
            } = &first.payload
            else {
                panic!("notify")
            };
            let SharedPayload::Notify {
                body: second_body, ..
            } = &second.payload
            else {
                panic!("notify")
            };
            assert!(PayloadBytes::shares_owner(first_body, second_body));
            assert!(PayloadBytes::shares_owner(
                first_body,
                &first_origin.operation
            ));
            assert!(!PayloadBytes::ptr_eq(first_body, second_body));
            Ok(first_body.clone())
        })?;
        let before = PayloadBytes::strong_count(&saved);
        h.with(|r| {
            assert!(r.process_one(Priority::Interactive, 0, |_, route, body| {
                assert_eq!(route, "é.route");
                assert_eq!(body, [1; 1024]);
                Ok(Decision::Reply(vec![]))
            })?);
            Ok(())
        })?;
        assert!(PayloadBytes::strong_count(&saved) < before);
        assert!(PayloadBytes::strong_count(&saved) > 1);
        h.with(|r| {
            assert!(r.process_one(Priority::Interactive, 0, |_, _, body| {
                assert_eq!(body, [2; 1024]);
                Ok(Decision::Reply(vec![]))
            })?);
            assert_eq!(r.stats()?.incoming, 0);
            Ok(())
        })?;
        assert_eq!(PayloadBytes::strong_count(&saved), 1);
        assert_eq!(saved.as_slice(), [1; 1024]);
        Ok(())
    }

    #[cfg(feature = "tripwire")]
    #[test]
    fn tripwire_admission_fetches_neither_unauthorized_duplicate_nor_budget_suffix_bytes()
    -> Result<()> {
        struct Copies<'a> {
            bytes: &'a [u8],
            payload_start: usize,
            reads: RefCell<Vec<std::ops::Range<usize>>>,
        }
        impl cdk_rsx::tripwire::Source for Copies<'_> {
            fn len(&self) -> usize {
                self.bytes.len()
            }
            fn copy_range(
                &self,
                offset: usize,
                out: &mut [u8],
            ) -> std::result::Result<(), cdk_rsx::tripwire::Error> {
                let end = offset
                    .checked_add(out.len())
                    .ok_or(cdk_rsx::tripwire::Error::Bounds)?;
                out.copy_from_slice(
                    self.bytes
                        .get(offset..end)
                        .ok_or(cdk_rsx::tripwire::Error::Bounds)?,
                );
                if offset >= self.payload_start {
                    self.reads.borrow_mut().push(offset..end);
                }
                Ok(())
            }
        }
        let h = actor(1);
        let peer = Principal::from_slice(&[2]);
        let batch = h.with(|r| {
            Ok(Batch {
                version: WIRE_VERSION,
                segments: vec![Segment {
                    priority: Priority::Interactive,
                    frames: (1..=2)
                        .map(|sequence| Frame {
                            sequence,
                            required_reader: 1,
                            payload: Payload::Notify {
                                origin: origin(&r),
                                route: "route".into(),
                                body: vec![sequence as u8; 7],
                            },
                        })
                        .collect(),
                }],
            })
        })?;
        let payload_bytes: usize = batch.segments[0]
            .frames
            .iter()
            .map(|frame| frame.wire_bound() as usize - 512)
            .sum();
        let first_bytes = payload_bytes / 2;
        let bytes = tripwire::encode_batch(&SharedBatch::from(batch));
        let source = Copies {
            payload_start: bytes.len() - payload_bytes,
            bytes: &bytes,
            reads: RefCell::new(vec![]),
        };
        let receive = |budget: &mut dyn FnMut() -> u64| {
            h.with(|r| {
                tripwire::BatchPacket::with_source(&source, MAX_WIRE_BYTES, |packet| {
                    r.receive(peer, BatchRef::from_packet(packet).unwrap(), 0, budget)
                })
                .unwrap()
            })
        };
        assert_eq!(
            receive(&mut || 0)?,
            Acknowledgement::Rejected(Rejection::Unauthorized)
        );
        assert!(source.reads.borrow().is_empty());
        h.with(|r| r.add_peer(peer, 0))?;
        let mut checks = 0;
        assert_eq!(
            receive(&mut || {
                checks += 1;
                if checks == 1 { 0 } else { u64::MAX }
            })?,
            Acknowledgement::Accepted(vec![Prefix {
                priority: Priority::Interactive,
                accepted: 1
            }])
        );
        assert_eq!(checks, 2);
        assert_eq!(
            source
                .reads
                .borrow()
                .iter()
                .map(|range| range.len())
                .sum::<usize>(),
            first_bytes
        );
        assert!(
            source
                .reads
                .borrow()
                .iter()
                .all(|range| range.end <= source.payload_start + first_bytes)
        );
        source.reads.borrow_mut().clear();
        assert_eq!(
            receive(&mut || 0)?,
            Acknowledgement::Accepted(vec![Prefix {
                priority: Priority::Interactive,
                accepted: 2
            }])
        );
        assert_eq!(
            source
                .reads
                .borrow()
                .iter()
                .map(|range| range.len())
                .sum::<usize>(),
            first_bytes
        );
        assert!(
            source
                .reads
                .borrow()
                .iter()
                .all(|range| range.start >= source.payload_start + first_bytes)
        );
        source.reads.borrow_mut().clear();
        receive(&mut || panic!("duplicates never consume the admission budget"))?;
        assert!(source.reads.borrow().is_empty());
        Ok(())
    }

    #[cfg(feature = "tripwire")]
    #[test]
    fn compressed_envelope_authentication_and_version_reject_before_payload_reads() -> Result<()> {
        use cdk_rsx::tripwire::{Error as SourceError, Source};
        struct HeaderOnly<'a> {
            bytes: &'a [u8],
            reads: std::cell::Cell<usize>,
        }
        impl Source for HeaderOnly<'_> {
            fn len(&self) -> usize {
                self.bytes.len()
            }
            fn copy_range(
                &self,
                offset: usize,
                output: &mut [u8],
            ) -> std::result::Result<(), SourceError> {
                if offset + output.len() > tripwire::EnvelopePacket::FIXED_LEN {
                    self.reads.set(self.reads.get() + 1);
                }
                output.copy_from_slice(
                    self.bytes
                        .get(offset..offset + output.len())
                        .ok_or(SourceError::Bounds)?,
                );
                Ok(())
            }
        }
        let h = actor(1);
        let peer = Principal::from_slice(&[2]);
        // Its deliberately invalid block would fail if decompression were reached.
        let mut bytes = tripwire::EnvelopePacketArgs {
            version: WIRE_VERSION,
            segment_count: 0,
            codec: 1,
            uncompressed_len: 1_000_000,
            data: &[255; 128],
        }
        .encode()
        .unwrap();
        let receive = |bytes: &[u8], expected| -> Result<()> {
            let source = HeaderOnly {
                bytes,
                reads: std::cell::Cell::new(0),
            };
            let ack = h.with(|r| {
                tripwire::EnvelopePacket::with_source(
                    &source,
                    tripwire::MAX_ENVELOPE_BYTES,
                    |packet| r.receive(peer, BatchRef::from_envelope(packet).unwrap(), 0, || 0),
                )
                .unwrap()
            })?;
            assert_eq!(ack, Acknowledgement::Rejected(expected));
            assert_eq!(source.reads.get(), 0);
            Ok(())
        };
        receive(&bytes, Rejection::Unauthorized)?;
        h.with(|r| r.add_peer(peer, 0))?;
        bytes[..4].copy_from_slice(&(WIRE_VERSION + 1).to_le_bytes());
        receive(&bytes, Rejection::Version)?;
        bytes[..4].copy_from_slice(&WIRE_VERSION.to_le_bytes());
        bytes[4] = 4;
        receive(&bytes, Rejection::Version)
    }

    #[cfg(feature = "tripwire")]
    #[test]
    fn compressed_prefix_copies_only_admitted_frames_and_retries_remaining_bytes() -> Result<()> {
        struct NoSliceSource<'a>(&'a [u8]);
        impl cdk_rsx::tripwire::Source for NoSliceSource<'_> {
            fn len(&self) -> usize {
                self.0.len()
            }
            fn copy_range(
                &self,
                offset: usize,
                output: &mut [u8],
            ) -> std::result::Result<(), cdk_rsx::tripwire::Error> {
                let end = offset
                    .checked_add(output.len())
                    .ok_or(cdk_rsx::tripwire::Error::Bounds)?;
                output.copy_from_slice(
                    self.0
                        .get(offset..end)
                        .ok_or(cdk_rsx::tripwire::Error::Bounds)?,
                );
                Ok(())
            }
        }
        let h = actor(1);
        let peer = Principal::from_slice(&[2]);
        let input = h.with(|r| {
            r.add_peer(peer, 0)?;
            Ok(Batch {
                version: WIRE_VERSION,
                segments: vec![Segment {
                    priority: Priority::Interactive,
                    frames: (1..=2)
                        .map(|sequence| Frame {
                            sequence,
                            required_reader: 1,
                            payload: Payload::Notify {
                                origin: origin(&r),
                                route: "prefix".into(),
                                body: vec![sequence as u8; if sequence == 1 { 1 } else { 512_000 }],
                            },
                        })
                        .collect(),
                }],
            })
        })?;
        let mut bytes = tripwire::encode_envelope(&SharedBatch::from(input));
        let exact_retry = bytes.clone();
        let mut checks = 0;
        let ack = h.with(|r| {
            tripwire::EnvelopePacket::with_source(
                &NoSliceSource(&bytes),
                tripwire::MAX_ENVELOPE_BYTES,
                |packet| {
                    r.receive(peer, BatchRef::from_envelope(packet).unwrap(), 0, || {
                        checks += 1;
                        if checks == 1 { 0 } else { u64::MAX }
                    })
                },
            )
            .unwrap()
        })?;
        assert_eq!(
            ack,
            Acknowledgement::Accepted(vec![Prefix {
                priority: Priority::Interactive,
                accepted: 1
            }])
        );
        assert_eq!(checks, 2);
        bytes.fill(255);
        bytes.clear();
        // The joint compressed/decoded temporary workspace has been dropped.
        // The surviving small frame owns only RetainedPacket's admitted copy.
        let saved = h.with(|r| {
            assert_eq!(r.stats()?.incoming, 1);
            let state = r.state.borrow();
            let incoming = &state.peers.get(peer.as_slice()).unwrap().lanes
                [Priority::Interactive.rank()]
            .incoming;
            assert!(incoming.get(&2).is_none());
            let SharedPayload::Notify { body, .. } = &incoming.get(&1).unwrap().frame.payload
            else {
                panic!("notify")
            };
            assert_eq!(body.as_slice(), [1]);
            Ok(body.clone())
        })?;
        h.with(|r| {
            assert!(r.process_one(Priority::Interactive, 0, |_, _, body| {
                assert_eq!(body, [1]);
                Ok(Decision::Reply(vec![]))
            })?);
            Ok(())
        })?;
        assert_eq!(PayloadBytes::strong_count(&saved), 1);
        let ack = h.with(|r| {
            tripwire::EnvelopePacket::with_source(
                &NoSliceSource(&exact_retry),
                tripwire::MAX_ENVELOPE_BYTES,
                |packet| r.receive(peer, BatchRef::from_envelope(packet).unwrap(), 0, || 0),
            )
            .unwrap()
        })?;
        assert_eq!(
            ack,
            Acknowledgement::Accepted(vec![Prefix {
                priority: Priority::Interactive,
                accepted: 2
            }])
        );
        h.with(|r| {
            assert_eq!(r.stats()?.incoming, 1);
            assert!(r.process_one(Priority::Interactive, 0, |_, _, body| {
                assert_eq!(body, vec![2; 512_000]);
                Ok(Decision::Reply(vec![]))
            })?);
            assert_eq!(r.stats()?.incoming, 0);
            Ok(())
        })
    }

    #[test]
    fn request_and_retry_share_exact_admitted_bytes_and_free_after_ack() -> Result<()> {
        let h = actor(1);
        h.with(|a| {
            let b = Principal::from_slice(&[2]);
            a.add_peer(b, 0)?;
            let bytes = vec![7; 65537].into_bytes();
            a.request_encoded_until(
                b,
                WorkPriority::Interactive,
                origin(&a),
                "exact",
                1,
                bytes.clone(),
                None,
                0,
            )?
            .unwrap();
            let mut ex = a.prepare_exchange(Priority::Interactive, 0)?.unwrap();
            let SharedPayload::Request {
                origin: saved_origin,
                body,
                route,
                ..
            } = &ex.batch.segments[0].frames[0].payload
            else {
                unreachable!()
            };
            assert!(PayloadBytes::ptr_eq(body, &bytes));
            let saved_route = route.clone();
            let origin = Rc::downgrade(saved_origin);
            let header = ex.batch.segments[0].frames[0].to_owned();
            a.finish_exchange(&mut ex, None, 0)?;
            drop(ex);
            assert!(PayloadBytes::strong_count(&bytes) > 1);
            let due = a.runtime.outgoing_readiness(0).deadline.unwrap();
            let mut retry = a.prepare_exchange(Priority::Interactive, due)?.unwrap();
            let frame = &retry.batch.segments[0].frames[0];
            assert_eq!(frame.to_owned(), header);
            let SharedPayload::Request {
                origin: retry_origin,
                body,
                route,
                ..
            } = &frame.payload
            else {
                unreachable!()
            };
            assert!(Rc::ptr_eq(&origin.upgrade().unwrap(), retry_origin));
            assert!(PayloadBytes::ptr_eq(body, &bytes));
            assert!(SharedString::ptr_eq(route, &saved_route));
            a.finish_exchange(
                &mut retry,
                Some(Acknowledgement::Accepted(vec![Prefix {
                    priority: Priority::Interactive,
                    accepted: 1,
                }])),
                due,
            )?;
            drop(retry);
            assert_eq!(PayloadBytes::strong_count(&bytes), 1);
            assert!(origin.upgrade().is_none());
            assert_eq!(a.stats()?.outgoing, 0);
            Ok(())
        })
    }
    #[test]
    fn publication_rejects_before_capture_and_all_recipients_share_admitted_bytes() -> Result<()> {
        let h = actor(1);
        h.with(|r| {
            let a = Principal::from_slice(&[2]);
            let b = Principal::from_slice(&[3]);
            r.add_peer(a, 0)?;
            r.add_peer(b, 0)?;
            for peer in [a, b] {
                r.subscribe(
                    b"topic",
                    Address {
                        canister: peer,
                        id: 5,
                    },
                )?;
            }
            let limit = r.settings.max_batch_bytes as usize - BATCH_BASE_BYTES as usize - 512;
            let oversized = vec![9; limit + 1];
            r.publish(b"no subscribers", oversized.clone())?;
            assert_eq!(r.publish(b"topic", oversized), Err(Error::Bounds));
            assert_eq!(r.stats()?.subscriptions, 2);
            assert_eq!(r.stats()?.publications, 0);
            let bytes = vec![9; limit];
            r.publish(b"topic", bytes.clone())?;
            assert!(r.fanout_one(0)?);
            assert!(r.fanout_one(0)?);
            assert_eq!(r.stats()?.recipients, 0);
            let mut a = r.prepare_exchange(Priority::Control, 0)?.unwrap();
            let mut b = r.prepare_exchange(Priority::Control, 0)?.unwrap();
            let SharedPayload::Event { body: ba, .. } = &a.batch.segments[0].frames[0].payload
            else {
                unreachable!()
            };
            let SharedPayload::Event { body: bb, .. } = &b.batch.segments[0].frames[0].payload
            else {
                unreachable!()
            };
            assert!(PayloadBytes::ptr_eq(ba, bb));
            assert_eq!(ba.as_slice(), bytes.as_slice());
            let original = a.batch.clone();
            r.finish_exchange(
                &mut a,
                Some(Acknowledgement::Rejected(Rejection::TooLarge)),
                0,
            )?;
            r.finish_exchange(&mut b, None, 0)?;
            assert_eq!(r.stats()?.outgoing, 2);
            let due = r.runtime.outgoing_readiness(0).deadline.unwrap();
            let mut retry = r.prepare_exchange(Priority::Control, due)?.unwrap();
            assert_eq!(retry.batch, original);
            r.finish_exchange(&mut retry, None, due)?;
            assert_eq!(r.stats()?.outgoing, 2);
            assert_eq!(r.runtime.scheduler.stats().callback_units, 0);
            Ok(())
        })
    }
    #[test]
    fn handler_and_completion_wake_can_reenter_without_refcell_borrows() -> Result<()> {
        let h = actor(1);
        h.with(|r| {
            let peer = Principal::from_slice(&[2]);
            r.add_peer(peer, 0)?;
            let address = r.open(peer, CompletionKind::Event)?;
            let weak = ServiceRc::downgrade(&h.reactor);
            let taken = ServiceRc::new(std::cell::Cell::new(false));
            let taken_wake = taken.clone();
            r.watch(
                address,
                ServiceRc::new(move |scope, a| {
                    let service = weak.upgrade().unwrap();
                    let r = service.view(scope);
                    assert!(r.take_shared_result(a).unwrap().is_some());
                    r.open(peer, CompletionKind::Event).unwrap();
                    taken_wake.set(true);
                }),
            )?;
            r.receive_fixture(
                peer,
                Batch {
                    version: 1,
                    segments: vec![Segment {
                        priority: Priority::Control,
                        frames: vec![Frame {
                            sequence: 1,
                            required_reader: 1,
                            payload: Payload::Event {
                                id: address.id,
                                body: vec![8],
                            },
                        }],
                    }],
                },
                0,
                || 0,
            )?;
            r.process_one(Priority::Control, 0, |_, _, _| unreachable!())?;
            assert!(taken.get());
            r.receive_fixture(
                peer,
                Batch {
                    version: 1,
                    segments: vec![Segment {
                        priority: Priority::Interactive,
                        frames: vec![Frame {
                            sequence: 1,
                            required_reader: 1,
                            payload: Payload::Notify {
                                origin: origin(&r),
                                route: "echo".into(),
                                body: vec![8],
                            },
                        }],
                    }],
                },
                0,
                || 0,
            )?;
            r.process_one(Priority::Interactive, 0, |_, _, body| {
                r.notify_encoded(
                    peer,
                    WorkPriority::Interactive,
                    origin(&r),
                    "nested",
                    1,
                    body.to_vec(),
                    0,
                )?
                .unwrap();
                Ok(Decision::Reply(vec![]))
            })?;
            assert_eq!(r.stats()?.incoming, 0);
            assert_eq!(r.stats()?.outgoing, 1);
            Ok(())
        })
    }
    #[test]
    fn newer_reader_stays_stored_unpolled_and_survives_service_rebinding() -> Result<()> {
        let h = actor(1);
        let peer = Principal::from_slice(&[2]);
        h.with(|r| {
            r.add_peer(peer, 0)?;
            r.receive_fixture(
                peer,
                Batch {
                    version: 1,
                    segments: vec![Segment {
                        priority: Priority::Interactive,
                        frames: vec![Frame {
                            sequence: 1,
                            required_reader: 2,
                            payload: Payload::Notify {
                                origin: origin(&r),
                                route: "new".into(),
                                body: vec![8],
                            },
                        }],
                    }],
                },
                0,
                || 0,
            )?;
            assert_eq!(r.runtime.incoming_readiness(u64::MAX).priority, None);
            assert_eq!(r.stats()?.incoming, 1);
            assert_eq!(r.inbox(None, 10)?.entries[0].waiting_for_upgrade, Some(2));
            Ok(())
        })?;
        let store = h.actor.store().clone();
        drop(h);
        let rebound = Harness::bind(store.open(&TEST_KEY)?);
        rebound.with(|r| {
            assert_eq!(r.stats()?.incoming, 1);
            assert!(r.authorized(peer)?);
            assert_eq!(r.runtime.incoming_readiness(u64::MAX).priority, None);
            assert_eq!(r.inbox(None, 10)?.entries[0].waiting_for_upgrade, Some(2));
            Ok(())
        })?;
        let fresh = actor(1);
        fresh.with(|r| {
            assert_eq!(r.stats()?, Stats::default());
            assert!(!r.authorized(peer)?);
            Ok(())
        })
    }
    fn bind_reader(actor: Actor<TestMemory>, reader_version: u32) -> Result<Harness> {
        let reactor = actor.read(|scope, root| {
            let children = root.children(scope, &TEST_KEY)?;
            let runtime_ref = children.runtime.reference(scope)?.unwrap();
            let reactor_ref = children.reactor.reference(scope)?.unwrap();
            let canister = Memory::bind(runtime_ref, &memory::RUNTIME_KEY)
                .view(scope)
                .read()?
                .canister;
            let settings = Memory::bind(reactor_ref, &memory::REACTOR_KEY)
                .view(scope)
                .read()?
                .settings;
            Ok((|| -> Result<_> {
                let runtime = Runtime::bind(
                    scope,
                    runtime_ref,
                    canister,
                    reader_version,
                    Scheduler::new(settings.scheduler)?,
                )?;
                Reactor::bind(scope, reactor_ref, settings, runtime)
            })())
        })??;
        Ok(Harness { actor, reactor })
    }

    #[test]
    fn compatible_reader_restoration_promotes_exact_frames_once_and_rejects_downgrade() -> Result<()>
    {
        let old = actor(1);
        let peer = Principal::from_slice(&[2]);
        let batch = Batch {
            version: 1,
            segments: vec![Segment {
                priority: Priority::Interactive,
                frames: (1..=2)
                    .map(|sequence| Frame {
                        sequence,
                        required_reader: sequence as u32 + 1,
                        payload: Payload::Notify {
                            origin: Origin {
                                caller: Principal::anonymous(),
                                issuer: peer,
                                operation: vec![0, 255, 7],
                            },
                            route: "frozen.notify.v1".into(),
                            body: vec![0, 255, sequence as u8],
                        },
                    })
                    .collect(),
            }],
        };
        old.with(|r| {
            r.add_peer(peer, 0)?;
            assert_eq!(
                r.receive_fixture(peer, batch.clone(), 37, || 0)?,
                Acknowledgement::Accepted(vec![Prefix {
                    priority: Priority::Interactive,
                    accepted: 2,
                }])
            );
            assert!(r.assert_drained().is_err());
            r.assert_reader_upgrade_ready()?;
            assert_eq!(r.runtime.incoming_readiness(u64::MAX).priority, None);
            assert!(!r.resume(
                IncomingKey {
                    sender: peer,
                    priority: Priority::Interactive,
                    sequence: 1
                },
                90
            )?);
            Ok(())
        })?;
        let saved_store = old.actor.store().clone();
        drop(old);
        let new = bind_reader(saved_store.open(&TEST_KEY)?, 2)?;
        new.with(|r| {
            assert_eq!(r.restore_reader(100)?, 1);
            assert_eq!(r.restore_reader(100)?, 0);
            let inbox = r.inbox(None, 10)?;
            assert_eq!(inbox.entries[0].due, Some(37));
            assert_eq!(inbox.entries[0].waiting_for_upgrade, None);
            assert_eq!(inbox.entries[1].waiting_for_upgrade, Some(3));
            assert_eq!(r.runtime.incoming_readiness(36).deadline, Some(37));
            assert!(r.assert_reader_upgrade_ready().is_err());
            let mut delivered = 0;
            assert!(
                r.process_one(Priority::Interactive, 100, |context, route, body| {
                    assert_eq!(context.peer, peer);
                    let Payload::Notify { origin, .. } = &batch.segments[0].frames[0].payload
                    else {
                        unreachable!()
                    };
                    assert_eq!(&context.origin, origin);
                    assert_eq!(route, "frozen.notify.v1");
                    assert_eq!(body, [0, 255, 1]);
                    delivered += 1;
                    Ok(Decision::Reply(vec![]))
                })?
            );
            assert_eq!(delivered, 1);
            assert!(!r.process_one(Priority::Interactive, 100, |_, _, _| unreachable!())?);
            assert_eq!(
                r.receive_fixture(peer, batch.clone(), 100, || 0)?,
                Acknowledgement::Accepted(vec![Prefix {
                    priority: Priority::Interactive,
                    accepted: 2,
                }])
            );
            assert_eq!(r.stats()?.incoming, 1);
            assert_eq!(r.stats()?.processed, 1);
            r.assert_reader_upgrade_ready()?;
            Ok(())
        })?;
        drop(new);
        assert!(matches!(
            bind_reader(saved_store.open(&TEST_KEY)?, 1),
            Err(Error::InvalidInput(
                "Reactor reader version cannot decrease"
            ))
        ));
        let third = bind_reader(saved_store.open(&TEST_KEY)?, 3)?;
        third.with(|r| {
            assert_eq!(r.restore_reader(200)?, 1);
            assert!(r.process_one(Priority::Interactive, 200, |_, _, body| {
                assert_eq!(body, [0, 255, 2]);
                Ok(Decision::Reply(vec![]))
            })?);
            assert_eq!(r.stats()?.processed, 2);
            assert_eq!(r.stats()?.incoming, 0);
            r.assert_drained()
        })
    }

    #[test]
    fn reader_upgrade_boundary_rejects_ready_blocked_and_addressed_work() -> Result<()> {
        let h = actor(1);
        let peer = Principal::from_slice(&[2]);
        h.with(|r| {
            r.add_peer(peer, 0)?;
            r.receive_fixture(
                peer,
                Batch {
                    version: 1,
                    segments: vec![Segment {
                        priority: Priority::Interactive,
                        frames: vec![Frame {
                            sequence: 1,
                            required_reader: 1,
                            payload: Payload::Notify {
                                origin: origin(&r),
                                route: "blocked".into(),
                                body: vec![8],
                            },
                        }],
                    }],
                },
                0,
                || 0,
            )?;
            assert!(r.assert_reader_upgrade_ready().is_err());
            r.process_one(Priority::Interactive, 0, |_, _, _| Ok(Decision::Blocked))?;
            assert_eq!(r.runtime.incoming_readiness(u64::MAX).priority, None);
            assert!(r.assert_reader_upgrade_ready().is_err());
            r.resume(
                IncomingKey {
                    sender: peer,
                    priority: Priority::Interactive,
                    sequence: 1,
                },
                0,
            )?;
            r.process_one(Priority::Interactive, 0, |_, _, _| {
                Ok(Decision::Reply(vec![]))
            })?;
            r.assert_reader_upgrade_ready()?;
            r.open(peer, CompletionKind::Event)?;
            assert!(r.assert_reader_upgrade_ready().is_err());
            Ok(())
        })
    }
}
