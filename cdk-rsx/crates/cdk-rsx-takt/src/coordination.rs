//! Child scheduling and committed-event delivery on the shared heap Reactor.
use crate::{Context, Key, Known, Outcome, Problem, ReactorContext};
use crate::{Error, Result};
use cdk_rsx::Principal;
use cdk_rsx_reactor::{
    Address, Decision, Reactor, WorkPriority,
    scheduler::{Driver, Lease, Readiness, Scheduler},
};
use cdk_rsx_store::{Access, ReadScope, Scope};
use serde::{Deserialize, Serialize};
use std::ops::Deref;
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    marker::PhantomData,
    rc::{Rc, Weak},
};
pub const ROUTE: &str = "takt.schedule";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Topic {
    pub chain: u8,
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub key: Vec<u8>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireAddress {
    pub canister: Principal,
    pub id: u64,
}
impl From<Address> for WireAddress {
    fn from(v: Address) -> Self {
        Self {
            canister: v.canister,
            id: v.id.into(),
        }
    }
}
impl TryFrom<WireAddress> for Address {
    type Error = ();
    fn try_from(v: WireAddress) -> std::result::Result<Self, ()> {
        Ok(Self {
            canister: v.canister,
            id: v.id,
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub workflow: String,
    pub version: u32,
    pub input: Vec<u8>,
    pub topic: Topic,
    pub target: WireAddress,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub chain: u8,
    pub block: u64,
    pub topic: Vec<u8>,
    pub payload: Vec<u8>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventAddress {
    pub namespace: u64,
    pub execution: u64,
    pub node: u32,
    pub visit: u64,
    pub version: u32,
}
impl From<Key> for EventAddress {
    fn from(k: Key) -> Self {
        Self {
            namespace: k.namespace.into(),
            execution: k.execution.into(),
            node: k.node.into(),
            visit: k.visit.into(),
            version: k.version.into(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub target: EventAddress,
    pub chain: u8,
    pub block: u64,
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub topic: Vec<u8>,
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub payload: Vec<u8>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Publication {
    pub key: Vec<u8>,
    pub payload: Vec<u8>,
}
#[cfg(feature = "tripwire-workload")]
mod tripwire;
#[cfg(not(feature = "tripwire-workload"))]
mod wire;
#[cfg(feature = "tripwire-workload")]
use self::{
    decode as decode_notice, decode as decode_request, encode as encode_notice,
    encode as encode_request,
};
#[cfg(feature = "tripwire-workload")]
pub use cdk_rsx_reactor::tripwire_codec::{Decode as MessageDecode, Encode as MessageEncode};
#[cfg(not(feature = "tripwire-workload"))]
use wire::{decode_notice, decode_request, encode_notice, encode_request};
#[cfg(not(feature = "tripwire-workload"))]
pub trait MessageEncode: Serialize {}
#[cfg(not(feature = "tripwire-workload"))]
impl<T: Serialize + ?Sized> MessageEncode for T {}
#[cfg(not(feature = "tripwire-workload"))]
pub trait MessageDecode: serde::de::DeserializeOwned {}
#[cfg(not(feature = "tripwire-workload"))]
impl<T: serde::de::DeserializeOwned> MessageDecode for T {}
#[cfg(feature = "tripwire-workload")]
fn encode<T: MessageEncode>(value: T) -> Result<Vec<u8>> {
    cdk_rsx_reactor::tripwire_codec::encode(&value)
}
#[cfg(not(feature = "tripwire-workload"))]
fn encode<T: MessageEncode>(value: T) -> Result<Vec<u8>> {
    cdk_rsx::wire::encode(&value, cdk_rsx_reactor::wire::PAYLOAD_LIMITS)
        .map_err(|_| Error::InvalidInput("coordination Wire encoding"))
}
#[cfg(feature = "tripwire-workload")]
fn decode<T: MessageDecode>(bytes: &[u8]) -> Option<T> {
    cdk_rsx_reactor::tripwire_codec::decode(bytes).ok()
}
#[cfg(not(feature = "tripwire-workload"))]
fn decode<T: MessageDecode>(bytes: &[u8]) -> Option<T> {
    cdk_rsx::wire::decode(bytes, cdk_rsx_reactor::wire::PAYLOAD_LIMITS).ok()
}

// Topic keys and operation identities are fixed byte domains owned by Takt.
// The message codec supplies their bounded core followed by an empty block.
fn encode_identity<T: MessageEncode>(value: T) -> Result<Vec<u8>> {
    let bytes = encode(value)?;
    #[cfg(not(feature = "tripwire-workload"))]
    let bytes = {
        let mut bytes = bytes;
        assert_eq!(bytes.pop(), Some(0), "empty identity extensions");
        bytes
    };
    Ok(bytes)
}

fn subscription_key(topic: &Topic) -> Option<Vec<u8>> {
    encode_identity(topic)
        .ok()
        .filter(|bytes| bytes.len() <= cdk_rsx_reactor::MAX_TOPIC_BYTES)
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub destination: Principal,
    pub caller: Principal,
    pub workflow: String,
    pub version: u32,
    pub input: Vec<u8>,
    pub topic: Topic,
    pub priority: WorkPriority,
}
pub struct Client<I> {
    pub workflow: &'static str,
    pub version: u32,
    marker: PhantomData<fn(I)>,
}
impl<I> Copy for Client<I> {}
impl<I> Clone for Client<I> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<I> Client<I> {
    pub const fn new(workflow: &'static str, version: u32) -> Self {
        Self {
            workflow,
            version,
            marker: PhantomData,
        }
    }
}
impl<I: MessageEncode> Client<I> {
    pub fn encode(&self, input: &I) -> Result<Vec<u8>> {
        encode(input)
    }
    pub fn plan(
        &self,
        destination: Principal,
        caller: Principal,
        input: &I,
        topic: Topic,
        priority: WorkPriority,
    ) -> Result<Plan> {
        Ok(Plan {
            destination,
            caller,
            workflow: self.workflow.into(),
            version: self.version,
            input: self.encode(input)?,
            topic,
            priority,
        })
    }
}
pub struct Child<'a, I, E> {
    pub request: Box<dyn Fn(&I) -> Plan + 'a>,
    pub error: Box<dyn Fn(cdk_rsx_reactor::wire::SendError) -> E + 'a>,
}
/// Concrete receiver descriptor; generated code supplies typed authorization,
/// topic projection and a scoped send closure, which may map wire to local input.
pub struct Receiver<I> {
    pub workflow: &'static str,
    pub version: u32,
    marker: PhantomData<fn(I)>,
}
impl<I> Receiver<I> {
    pub const fn new(workflow: &'static str, version: u32) -> Self {
        Self {
            workflow,
            version,
            marker: PhantomData,
        }
    }
}
impl<I: MessageEncode + MessageDecode> Receiver<I> {
    pub fn receive(
        &self,
        reactor: &cdk_rsx_reactor::ReactorView<'_, Scope<'_>>,
        context: cdk_rsx_reactor::Context,
        request: Request,
        authorize: impl FnOnce(&cdk_rsx_reactor::Context, &I) -> bool,
        topic: impl FnOnce(&I) -> Topic,
        send: impl FnOnce(I) -> Outcome<u64>,
    ) -> Result<Decision<()>> {
        if request.workflow != self.workflow
            || request.version != self.version
            || request.target.canister != context.peer
        {
            return Ok(Decision::Blocked);
        }
        let Some(input) = decode::<I>(&request.input) else {
            return Ok(Decision::Blocked);
        };
        if !authorize(&context, &input) || request.topic != topic(&input) {
            return Ok(Decision::Blocked);
        }
        let Ok(target) = Address::try_from(request.target) else {
            return Ok(Decision::Blocked);
        };
        let Some(topic) = subscription_key(&request.topic) else {
            return Ok(Decision::Blocked);
        };
        if !reactor.subscribe(&topic, target)? {
            return Ok(Decision::Blocked);
        }
        match send(input)? {
            Ok(_) => Ok(Decision::Reply(())),
            Err(problem) => {
                reactor.unsubscribe(&topic, target)?;
                Ok(if problem == Problem::Busy {
                    Decision::Later
                } else {
                    Decision::Blocked
                })
            }
        }
    }
    pub fn dispatch(
        &self,
        reactor: &cdk_rsx_reactor::ReactorView<'_, Scope<'_>>,
        context: cdk_rsx_reactor::Context,
        bytes: &[u8],
        authorize: impl FnOnce(&cdk_rsx_reactor::Context, &I) -> bool,
        topic: impl FnOnce(&I) -> Topic,
        send: impl FnOnce(I) -> Outcome<u64>,
    ) -> Result<Decision<Vec<u8>>> {
        let Some(request) = decode_request(bytes) else {
            return Ok(Decision::Blocked);
        };
        match self.receive(reactor, context, request, authorize, topic, send)? {
            Decision::Reply(()) => Ok(Decision::Reply(encode(())?)),
            Decision::Later => Ok(Decision::Later),
            Decision::Blocked => Ok(Decision::Blocked),
        }
    }
}
#[derive(Default)]
struct Ready {
    due: BTreeSet<(u64, u64)>,
    keys: BTreeMap<u64, u64>,
}
pub struct Runtime {
    scheduler: Scheduler,
    ready: RefCell<Ready>,
    lease: RefCell<Option<Lease>>,
}
impl Runtime {
    /// Detach process-local event readiness only when no original address waits.
    pub fn shutdown(&self) -> Result<()> {
        {
            let ready = self.ready.borrow();
            if !ready.keys.is_empty() || !ready.due.is_empty() {
                return Err(Error::InvalidInput(
                    "coordination shutdown requires drained events",
                ));
            }
        }
        let lease = self.lease.borrow_mut().take();
        let ready = std::mem::take(&mut *self.ready.borrow_mut());
        drop((lease, ready));
        Ok(())
    }

    pub fn new(scheduler: Scheduler) -> Rc<Self> {
        Rc::new(Self {
            scheduler,
            ready: RefCell::new(Ready::default()),
            lease: RefCell::new(None),
        })
    }
    fn queue(&self, id: u64, at: u64) {
        let mut r = self.ready.borrow_mut();
        if let Some(old) = r.keys.insert(id, at) {
            r.due.remove(&(old, id));
        }
        r.due.insert((at, id));
        drop(r);
        let lease = self.lease.borrow().clone();
        if let Some(lease) = lease {
            lease.changed();
        }
    }
    fn watch(self: &Rc<Self>) -> Rc<dyn for<'s> Fn(&Scope<'s>, Address)> {
        let weak = Rc::downgrade(self);
        Rc::new(move |_, a| {
            if let Some(r) = weak.upgrade() {
                r.queue(a.id, 0);
            }
        })
    }
    pub fn readiness(&self, now: u64) -> Readiness {
        let r = self.ready.borrow();
        let at = r.due.first().map(|x| x.0);
        Readiness {
            priority: at
                .filter(|at| *at <= now)
                .map(|_| cdk_rsx_reactor::Priority::Control),
            deadline: at.filter(|at| *at > now),
            backlog: r.keys.len() as u64,
        }
    }
}
#[derive(Clone, Copy)]
struct Binding {
    target: Key,
    producer: Principal,
    address: Address,
}
pub struct Coordinator {
    bindings: RefCell<BTreeMap<u64, Binding>>,
    pub reactor: Rc<Reactor>,
    runtime: Rc<Runtime>,
}
/// Borrowed coordination services on the same frame as their Reactor.
pub struct CoordinatorView<'a, A: Access> {
    coordinator: &'a Coordinator,
    reactor: cdk_rsx_reactor::ReactorView<'a, A>,
}
impl<A: Access> Deref for CoordinatorView<'_, A> {
    type Target = Coordinator;
    fn deref(&self) -> &Coordinator {
        self.coordinator
    }
}
impl<A: Access> ReactorBinding for CoordinatorView<'_, A> {
    fn context(&self) -> ReactorContext {
        self.coordinator.context()
    }
}
pub trait ReactorBinding {
    fn context(&self) -> ReactorContext;
}
impl ReactorBinding for ReactorContext {
    fn context(&self) -> ReactorContext {
        *self
    }
}
pub trait Coordination: ReactorBinding {
    fn schedule<I: Clone, E>(
        &self,
        context: &Context,
        child: &Child<'_, I, E>,
        input: &I,
        expected_producer: Principal,
    ) -> Result<Known<I, E>>;
}
impl ReactorBinding for Coordinator {
    fn context(&self) -> ReactorContext {
        let rt = self.reactor.runtime_handle();
        ReactorContext {
            reader_version: rt.reader_version,
            priority: crate::Priority::Interactive,
            caller: rt.canister,
        }
    }
}
impl<T: ReactorBinding + ?Sized> ReactorBinding for Rc<T> {
    fn context(&self) -> ReactorContext {
        (**self).context()
    }
}
impl<T: Coordination + ?Sized> Coordination for Rc<T> {
    fn schedule<I: Clone, E>(
        &self,
        context: &Context,
        child: &Child<'_, I, E>,
        input: &I,
        producer: Principal,
    ) -> Result<Known<I, E>> {
        (**self).schedule(context, child, input, producer)
    }
}
impl<T: ReactorBinding + ?Sized> ReactorBinding for &T {
    fn context(&self) -> ReactorContext {
        (**self).context()
    }
}
impl<T: Coordination + ?Sized> Coordination for &T {
    fn schedule<I: Clone, E>(
        &self,
        context: &Context,
        child: &Child<'_, I, E>,
        input: &I,
        producer: Principal,
    ) -> Result<Known<I, E>> {
        (**self).schedule(context, child, input, producer)
    }
}
impl Coordination for CoordinatorView<'_, Scope<'_>> {
    fn schedule<I: Clone, E>(
        &self,
        context: &Context,
        child: &Child<'_, I, E>,
        input: &I,
        producer: Principal,
    ) -> Result<Known<I, E>> {
        let target = context.next_event.ok_or(Error::InvalidInput(
            "ScheduleWorkflow must lead directly to AwaitEvent",
        ))?;
        let plan = (child.request)(input);
        if plan.destination != producer {
            return Err(Error::InvalidInput(
                "child producer differs from event source",
            ));
        }
        Ok(
            match self.enqueue(context.key, target, plan, context.now)? {
                Ok(()) => Known::Ok(input.clone()),
                Err(e) => Known::Err((child.error)(e)),
            },
        )
    }
}
#[cdk_rsx::service_view(view = CoordinatorView<'a, A>)]
impl Coordinator {
    /// Outstanding event addresses pin the original binding and cannot be dropped.
    pub fn shutdown(&self) -> Result<()> {
        if !self.bindings.borrow().is_empty() {
            return Err(Error::InvalidInput(
                "coordinator shutdown requires drained event bindings",
            ));
        }
        self.runtime.shutdown()
    }

    pub fn new(reactor: Rc<Reactor>, runtime: Rc<Runtime>) -> Rc<Self> {
        Rc::new(Self {
            bindings: RefCell::new(BTreeMap::new()),
            reactor,
            runtime,
        })
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> CoordinatorView<'a, A> {
        CoordinatorView {
            coordinator: self,
            reactor: self.reactor.view(access),
        }
    }
    pub fn pending(&self) -> Result<u64> {
        Ok(self.bindings.borrow().len() as u64)
    }
    pub fn runtime_handle(&self) -> Rc<Runtime> {
        self.runtime.clone()
    }
}
impl CoordinatorView<'_, Scope<'_>> {
    pub fn enqueue(
        &self,
        operation: Key,
        target: Key,
        plan: Plan,
        now: u64,
    ) -> Result<std::result::Result<(), cdk_rsx_reactor::wire::SendError>> {
        if subscription_key(&plan.topic).is_none() {
            return Ok(Err(cdk_rsx_reactor::wire::SendError::TooLarge));
        }
        let origin = self
            .reactor
            .origin(plan.caller, encode_identity(EventAddress::from(operation))?);
        let result = self.reactor.notify_with_event(
            plan.destination,
            plan.priority,
            origin,
            ROUTE,
            |address| {
                encode_request(Request {
                    workflow: plan.workflow,
                    version: plan.version.into(),
                    input: plan.input,
                    topic: plan.topic,
                    target: address.into(),
                })
            },
            now,
        )?;
        match result {
            Err(e) => Ok(Err(e)),
            Ok(address) => {
                self.bindings.borrow_mut().insert(
                    address.id,
                    Binding {
                        target,
                        producer: plan.destination,
                        address,
                    },
                );
                self.reactor.watch(address, self.runtime.watch())?;
                Ok(Ok(()))
            }
        }
    }
    /// Synchronous post-commit listeners queue every notification. There is no
    /// delivery admission quota and no callback is invoked while state is held.
    pub fn publish(
        &self,
        chain: u8,
        block: u64,
        publications: impl IntoIterator<Item = Publication>,
    ) -> Result<()> {
        for p in publications {
            let topic = encode_identity(Topic {
                chain,
                key: p.key.clone(),
            })?;
            let notice = encode_notice(Notice {
                chain,
                block: block.into(),
                topic: p.key,
                payload: p.payload,
            })?;
            self.reactor.publish(&topic, notice)?;
        }
        Ok(())
    }
    pub fn resume(&self, id: u64, now: u64) -> Result<bool> {
        if !self.bindings.borrow().contains_key(&id) {
            return Ok(false);
        }
        self.runtime.queue(id, now);
        Ok(true)
    }
    pub fn process_one(
        &self,
        now: u64,
        signal: impl FnOnce(Key, Principal, &[u8]) -> Outcome<()>,
    ) -> Result<bool> {
        let due = {
            let mut r = self.runtime.ready.borrow_mut();
            let Some(&(at, id)) = r.due.first() else {
                return Ok(false);
            };
            if at > now {
                return Ok(false);
            }
            r.due.remove(&(at, id));
            r.keys.remove(&id);
            id
        };
        let binding = self.bindings.borrow().get(&due).copied();
        let Some(binding) = binding else {
            return Ok(true);
        };
        let Some(cdk_rsx_reactor::SharedOutcome::Reply(bytes)) =
            self.reactor.shared_result(binding.address)?
        else {
            return Ok(true);
        };
        let Some(notice): Option<Notice> = decode_notice(&bytes) else {
            return Ok(true);
        };
        let event = encode(Event {
            target: binding.target.into(),
            chain: notice.chain,
            block: notice.block,
            topic: notice.topic,
            payload: notice.payload,
        })?;
        match signal(binding.target, binding.producer, &event)? {
            Ok(()) => {
                self.reactor.take_shared_result(binding.address)?;
                self.bindings.borrow_mut().remove(&due);
            }
            Err(Problem::Pending | Problem::Busy) => {
                self.runtime.queue(due, now.saturating_add(1_000_000))
            }
            Err(_) => {}
        }
        Ok(true)
    }
}
pub trait Host: 'static {
    fn step(&self, scope: &Scope<'_>, now: u64) -> Result<()>;
}
struct ControlDriver {
    host: Rc<dyn Host>,
    runtime: Weak<Runtime>,
}
impl Driver for ControlDriver {
    fn owner(&self) -> bool {
        self.runtime.strong_count() > 0
    }
    fn readiness(&self, _: &ReadScope<'_>, now: u64) -> Readiness {
        self.runtime
            .upgrade()
            .map_or_else(Readiness::default, |rt| rt.readiness(now))
    }
    fn step(
        &self,
        scope: &Scope<'_>,
        _: cdk_rsx_reactor::Priority,
        now: u64,
    ) -> Result<cdk_rsx_reactor::scheduler::Step> {
        let Some(rt) = self.runtime.upgrade() else {
            return Ok(cdk_rsx_reactor::scheduler::Step::done(Readiness::default()));
        };
        self.host.step(scope, now)?;
        Ok(cdk_rsx_reactor::scheduler::Step::done(rt.readiness(now)))
    }
}
pub fn start(host: Rc<dyn Host>, runtime: Rc<Runtime>) -> Result<()> {
    if runtime.lease.borrow().is_some() {
        return Err(Error::AlreadyExists);
    }
    let lease = runtime.scheduler.register(
        Rc::new(ControlDriver {
            host,
            runtime: Rc::downgrade(&runtime),
        }),
        false,
    );
    *runtime.lease.borrow_mut() = Some(lease);
    Ok(())
}

impl CoordinatorView<'_, Scope<'_>> {
    /// Queue a delivery check for the exact AwaitEvent visit after recovery.
    /// This scans outstanding bindings only on explicit request. A missing
    /// visit returns false and ambiguous bindings are left untouched. A true
    /// result confirms scheduling, not acceptance. No child is sent again.
    pub fn resume_for_visit(&self, target: Key, now: u64) -> Result<bool> {
        let id = {
            let bindings = self.bindings.borrow();
            let mut matches = bindings
                .iter()
                .filter_map(|(&id, binding)| (binding.target == target).then_some(id));
            let Some(id) = matches.next() else {
                return Ok(false);
            };
            if matches.next().is_some() {
                return Err(Error::InvalidInput(
                    "multiple child bindings for workflow visit",
                ));
            }
            id
        };
        self.runtime.queue(id, now);
        Ok(true)
    }
}
