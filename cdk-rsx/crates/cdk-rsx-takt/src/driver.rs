//! Shared Reactor scheduling for typed workflows. Application code owns neither
//! a reply queue nor an async launch cache; only short typed root callbacks.
use crate::Result;
use crate::{CallTicket, HandlerFuture, Key, Runtime};
use cdk_rsx_reactor::{
    Address, QueuedReply, Reactor, WorkPriority,
    scheduler::{Lease, Readiness, Step},
};
use cdk_rsx_store::{ReadScope, Scope, Store};
use std::{
    cell::RefCell,
    collections::{BTreeSet, VecDeque},
    rc::{Rc, Weak},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Target {
    pub key: Key,
    pub attempt: u32,
    pub address: Address,
}
pub type Wake = Rc<dyn Fn(Target)>;
pub(crate) type PendingReply = (Target, QueuedReply);
pub(crate) type ReplyUpgrade<'a> = (&'a Reactor, &'a mut Vec<PendingReply>);

pub(crate) fn reactor_wake(
    wake: Wake,
    key: Key,
    attempt: u32,
) -> Rc<dyn for<'s> Fn(&Scope<'s>, Address)> {
    Rc::new(move |_, address| wake(Target { key, attempt, address }))
}

/// Infrastructure callbacks bind an engine to its immutable graph definition.
pub trait Host: 'static {
    fn namespace(&self) -> u64;
    /// Install process-local completion routing before admission can run.
    fn bind(&self, _wake: Wake) -> Result<()> {
        Ok(())
    }
    /// Cold upgrade check. Custom hosts must explicitly establish their own
    /// local-work persistence proof before opting into suspended upgrades.
    fn local_upgrade(&self, _scope: &ReadScope<'_>) -> Result<u32> {
        Err(crate::Error::InvalidInput(
            "driver has no local-work upgrade contract",
        ))
    }
    #[doc(hidden)]
    fn queued_reply_upgrade(
        &self,
        scope: &ReadScope<'_>,
        _reactor: &Reactor,
        _replies: &mut Vec<(Target, QueuedReply)>,
    ) -> Result<u32> {
        self.local_upgrade(scope)
    }
    fn readiness(&self, scope: &ReadScope<'_>, now: u64) -> Readiness<WorkPriority>;
    fn step(
        &self,
        scope: &Scope<'_>,
        now: u64,
        wake: Wake,
    ) -> Result<(Readiness<WorkPriority>, Option<Launch>)>;
    /// Returns false when a due deadline used this visit instead. The driver
    /// retains the exact completion and its dedup entry for the next visit.
    fn receive(&self, scope: &Scope<'_>, target: Target, now: u64) -> Result<bool>;
    fn native_reply(
        &self,
        scope: &Scope<'_>,
        ticket: &CallTicket,
        bytes: Option<Vec<u8>>,
        now: u64,
    ) -> Result<()>;
}
/// Owned launch data leaves the engine before the SDK polls any future.
pub enum Launch {
    Native(CallTicket),
    Handler(HandlerLaunch),
}
pub struct HandlerLaunch {
    future: HandlerFuture,
    finish: Box<dyn Fn() -> Result<()>>,
}
impl HandlerLaunch {
    pub fn new(future: HandlerFuture, finish: impl Fn() -> Result<()> + 'static) -> Self {
        Self {
            future,
            finish: Box::new(finish),
        }
    }
}
fn callback<R>(store: &Store, run: impl for<'s> FnOnce(&Scope<'s>) -> Result<R>) -> Result<R> {
    store.with(|scope| Ok(run(scope)))?
}
struct HandlerGuard {
    finish: Option<Box<dyn Fn() -> Result<()>>>,
    driver: Weak<Driver>,
}
impl HandlerGuard {
    fn finish(&mut self) {
        if let Some(finish) = self.finish.take() {
            finish().unwrap_or_else(|e| {
                cdk_rsx::trap(format!("Takt handler finalization failed: {e:?}"))
            });
            if let Some(driver) = self.driver.upgrade() {
                if let Some(lease) = driver.lease.borrow().as_ref() {
                    lease.changed();
                }
            }
        }
    }
}
impl Drop for HandlerGuard {
    fn drop(&mut self) {
        self.finish();
    }
}
struct Driver {
    store: Store,
    host: Rc<dyn Host>,
    incoming: RefCell<(VecDeque<Target>, BTreeSet<Target>)>,
    lease: RefCell<Option<Lease<WorkPriority>>>,
    weak: RefCell<Weak<Driver>>,
}
struct NativeGuard {
    store: Store,
    host: Rc<dyn Host>,
    ticket: Option<CallTicket>,
    driver: Weak<Driver>,
}
impl Drop for NativeGuard {
    fn drop(&mut self) {
        if let Some(ticket) = self.ticket.take() {
            callback(&self.store, |scope| {
                self.host
                    .native_reply(scope, &ticket, None, cdk_rsx::api::time())
            })
            .unwrap_or_else(|e| cdk_rsx::trap(format!("Takt cleanup failure: {e:?}")));
            if let Some(d) = self.driver.upgrade() {
                if let Some(lease) = d.lease.borrow().as_ref() {
                    lease.changed();
                }
            }
        }
    }
}
impl Driver {
    fn local_upgrade(&self, scope: &ReadScope<'_>, upgrade: Option<ReplyUpgrade<'_>>) -> Result<u32> {
        let incoming = self.incoming.borrow();
        if !incoming.0.is_empty() || !incoming.1.is_empty() {
            return Err(crate::Error::InvalidInput(
                "local-work KEEP has addressed completions",
            ));
        }
        match upgrade {
            Some((reactor, replies)) => self.host.queued_reply_upgrade(scope, reactor, replies),
            None => self.host.local_upgrade(scope),
        }
    }
    fn wake(&self) -> Wake {
        let weak = self.weak.borrow().clone();
        Rc::new(move |target| {
            if let Some(d) = weak.upgrade() {
                let mut q = d.incoming.borrow_mut();
                if q.1.insert(target) {
                    q.0.push_back(target);
                }
                drop(q);
                if let Some(lease) = d.lease.borrow().as_ref() {
                    lease.changed();
                }
            }
        })
    }
    fn readiness(&self, scope: &ReadScope<'_>, now: u64) -> Readiness<WorkPriority> {
        let mut state = self.host.readiness(scope, now);
        if !self.incoming.borrow().0.is_empty() {
            state.priority = Some(WorkPriority::Interactive);
        }
        state
    }
    fn step(&self, scope: &Scope<'_>, now: u64) -> Result<Step<WorkPriority>> {
        let next = self.incoming.borrow().0.front().copied();
        if let Some(target) = next {
            if self.host.receive(scope, target, now)? {
                let mut q = self.incoming.borrow_mut();
                q.0.pop_front();
                q.1.remove(&target);
            }
            Ok(Step::done(self.readiness(&scope.read_only(), now)))
        } else {
            let (mut state, launch) = self.host.step(scope, now, self.wake())?;
            let launched = launch.is_some();
            match launch {
                Some(Launch::Native(ticket)) => {
                    let host = self.host.clone();
                    let store = self.store.clone();
                    let weak = self.weak.borrow().clone();
                    cdk_rsx::futures::spawn_migratory(async move {
                        let mut guard = NativeGuard {
                            store: store.clone(),
                            host: host.clone(),
                            ticket: Some(ticket),
                            driver: weak.clone(),
                        };
                        let reply = {
                            let ticket = guard.ticket.as_ref().expect("native callback ticket");
                            let seconds =
                                ticket.context.call_timeout_millis.saturating_add(999) / 1000;
                            cdk_rsx::call::Call::bounded_wait(
                                ticket.request.canister(),
                                ticket.request.route(),
                            )
                            .change_timeout(seconds.max(1))
                            .with_raw_args(ticket.request.args())
                            // Native workflow routes own their raw response protocol.
                            .with_response_limits(cdk_rsx::wire::LARGE_PAYLOAD_LIMITS)
                            .await
                        };
                        let bytes = reply.ok().map(|r| r.into_bytes());
                        let ticket = guard.ticket.take().expect("native callback ticket");
                        callback(&store, |scope| {
                            host.native_reply(scope, &ticket, bytes, cdk_rsx::api::time())
                        })
                        .unwrap_or_else(|e| cdk_rsx::trap(format!("Takt callback failure: {e:?}")));
                        if let Some(d) = weak.upgrade() {
                            if let Some(lease) = d.lease.borrow().as_ref() {
                                lease.changed();
                            }
                        }
                    });
                }
                Some(Launch::Handler(HandlerLaunch { future, finish })) => {
                    let driver = self.weak.borrow().clone();
                    cdk_rsx::futures::spawn_migratory(async move {
                        let mut guard = HandlerGuard {
                            finish: Some(finish),
                            driver,
                        };
                        future.await;
                        guard.finish();
                    });
                }
                None => {}
            }
            // Host::step publishes its final state inside the existing scope.
            // Spawning queues futures without polling them; only an addressed
            // completion queued synchronously can add readiness here.
            if !self.incoming.borrow().0.is_empty() {
                state.priority = Some(WorkPriority::Interactive);
            }
            Ok(Step {
                readiness: state,
                launched,
            })
        }
    }
}
/// Registration for this process lifetime.
/// The same Runtime and Reactor scheduler are shared by every installed graph.
pub fn start(
    store: Store,
    host: Rc<dyn Host>,
    runtime: Rc<Runtime>,
) -> Result<Lease<WorkPriority>> {
    let d = Rc::new(Driver {
        store,
        host,
        incoming: RefCell::new((VecDeque::new(), BTreeSet::new())),
        lease: RefCell::new(None),
        weak: RefCell::new(Weak::new()),
    });
    *d.weak.borrow_mut() = Rc::downgrade(&d);
    let namespace = d.host.namespace();
    let wake = d.wake();
    if let Err(error) = d.host.bind(wake.clone()) {
        runtime.unbind_coordinated(namespace, &wake);
        return Err(error);
    }
    let r = d.clone();
    let s = d.clone();
    let local = Rc::downgrade(&d);
    let lease = runtime
        .register_driver(
            namespace,
            move |scope, now| r.readiness(scope, now),
            move |scope, now| s.step(scope, now),
            move |scope, upgrade| {
                local
                    .upgrade()
                    .ok_or(crate::Error::InvalidInput("local-work driver is detached"))?
                    .local_upgrade(scope, upgrade)
            },
        )
        .inspect_err(|_| runtime.unbind_coordinated(namespace, &wake))?;
    *d.lease.borrow_mut() = Some(lease.clone());
    Ok(lease)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct DueHost {
        due: Cell<u32>,
        seen: RefCell<Vec<Target>>,
    }
    impl Host for DueHost {
        fn namespace(&self) -> u64 {
            1
        }
        fn readiness(&self, _: &ReadScope<'_>, _: u64) -> Readiness<WorkPriority> {
            Readiness::default()
        }
        fn step(
            &self,
            _: &Scope<'_>,
            _: u64,
            _: Wake,
        ) -> Result<(Readiness<WorkPriority>, Option<Launch>)> {
            panic!("queued completions must precede ordinary interpreter work")
        }
        fn receive(&self, _: &Scope<'_>, target: Target, _: u64) -> Result<bool> {
            self.seen.borrow_mut().push(target);
            let due = self.due.get();
            self.due.set(due.saturating_sub(1));
            Ok(due == 0)
        }
        fn native_reply(
            &self,
            _: &Scope<'_>,
            _: &CallTicket,
            _: Option<Vec<u8>>,
            _: u64,
        ) -> Result<()> {
            panic!("no physical launch in this test")
        }
    }
    #[test]
    fn due_visits_retain_completion_order_and_dedup_until_consumed() -> Result<()> {
        let host = Rc::new(DueHost {
            due: Cell::new(2),
            seen: RefCell::new(Vec::new()),
        });
        let store = Store::default();
        let driver = Rc::new(Driver {
            store: store.clone(),
            host: host.clone(),
            incoming: RefCell::new((VecDeque::new(), BTreeSet::new())),
            lease: RefCell::new(None),
            weak: RefCell::new(Weak::new()),
        });
        *driver.weak.borrow_mut() = Rc::downgrade(&driver);
        let first = Target {
            key: Key {
                namespace: 1,
                execution: 2,
                node: 3,
                visit: 4,
                version: 1,
            },
            attempt: 1,
            address: Address {
                canister: cdk_rsx::Principal::anonymous(),
                id: 5,
            },
        };
        let second = Target {
            address: Address {
                id: 6,
                ..first.address
            },
            ..first
        };
        let wake = driver.wake();
        wake(first);
        wake(second);
        for _ in 0..2 {
            let step = callback(&store, |scope| driver.step(scope, 10))?;
            assert_eq!(step.readiness.priority, Some(WorkPriority::Interactive));
            assert!(!step.launched);
            wake(first); // repeated watchers cannot append another copy
            assert_eq!(driver.incoming.borrow().0.len(), 2);
            assert_eq!(driver.incoming.borrow().1.len(), 2);
        }
        callback(&store, |scope| driver.step(scope, 10))?;
        assert_eq!(driver.incoming.borrow().0.front(), Some(&second));
        let step = callback(&store, |scope| driver.step(scope, 10))?;
        assert_eq!(step.readiness, Readiness::default());
        assert!(!step.launched);
        assert_eq!(*host.seen.borrow(), vec![first, first, first, second]);
        assert!(driver.incoming.borrow().1.is_empty());
        wake(first); // consumption also releases the transient dedup entry
        assert_eq!(driver.incoming.borrow().0.len(), 1);
        Ok(())
    }
}

/// Bind one service factory to the shared scheduler. Its borrowed definition
/// is projected into each existing frame and never stored in a callback future.
pub fn attach<F>(
    store: Store,
    engine: Rc<crate::Engine<F::Data, F::Error>>,
    definition: F,
    reactor: Rc<cdk_rsx_reactor::Reactor>,
    send_error: fn(cdk_rsx_reactor::wire::SendError) -> F::Error,
) -> Result<Lease<WorkPriority>>
where
    F: crate::DefinitionFactory + 'static,
{
    let runtime = engine.runtime_handle();
    start(
        store.clone(),
        Rc::new(WorkflowHost {
            store,
            engine,
            definition,
            reactor,
            send_error,
        }),
        runtime,
    )
}
struct WorkflowHost<F: crate::DefinitionFactory> {
    store: Store,
    engine: Rc<crate::Engine<F::Data, F::Error>>,
    definition: F,
    reactor: Rc<cdk_rsx_reactor::Reactor>,
    send_error: fn(cdk_rsx_reactor::wire::SendError) -> F::Error,
}
impl<F: crate::DefinitionFactory + 'static> WorkflowHost<F> {
    fn upgrade_signature(&self) -> Result<Option<[u8; 32]>> {
        if <F::View<'_, '_> as crate::Definition>::LOCAL_UPGRADE_SOURCE.is_some() {
            self.engine.bind_definition::<F::View<'_, '_>>()
        } else {
            Ok(None)
        }
    }
}
impl<F: crate::DefinitionFactory + 'static> Host for WorkflowHost<F> {
    fn namespace(&self) -> u64 {
        self.engine.namespace().expect("workflow namespace")
    }
    fn bind(&self, wake: Wake) -> Result<()> {
        self.engine.bind_definition::<F::View<'_, '_>>()?;
        self.engine
            .bind_coordinated(self.reactor.clone(), wake, self.send_error)
    }
    fn local_upgrade(&self, scope: &ReadScope<'_>) -> Result<u32> {
        self.reactor.view(scope).assert_drained()?;
        self.engine
            .view(scope)
            .local_upgrade(<F::View<'_, '_> as crate::Definition>::VERSION, self.upgrade_signature()?)
    }
    fn queued_reply_upgrade(
        &self,
        scope: &ReadScope<'_>,
        reactor: &Reactor,
        replies: &mut Vec<(Target, QueuedReply)>,
    ) -> Result<u32> {
        if !std::ptr::eq(self.reactor.as_ref(), reactor) {
            return Err(crate::Error::InvalidInput("queued-reply KEEP uses another Reactor binding"));
        }
        self.engine.view(scope).pending_upgrade(
            <F::View<'_, '_> as crate::Definition>::VERSION,
            self.upgrade_signature()?,
            Some(replies),
        )
    }
    fn readiness(&self, access: &ReadScope<'_>, now: u64) -> Readiness<WorkPriority> {
        cdk_rsx_reactor::profile::scoped(
            cdk_rsx_reactor::profile::Operation::WorkflowReadiness,
            |profile| {
                profile.body(|| {
                    self.engine
                        .view(access)
                        .readiness(now)
                        .expect("workflow readiness")
                })
            },
        )
    }
    fn step(
        &self,
        access: &Scope<'_>,
        now: u64,
        wake: Wake,
    ) -> Result<(Readiness<WorkPriority>, Option<Launch>)> {
        cdk_rsx_reactor::profile::scoped(
            cdk_rsx_reactor::profile::Operation::WorkflowStep,
            |profile| {
                profile.body(|| {
                    let engine = self.engine.view(access);
                    let definition = self.definition.view(access);
                    let command = cdk_rsx_reactor::profile::measure(
                        cdk_rsx_reactor::profile::Phase::WorkflowCommand,
                        || engine.run_one(&definition, now),
                    )?;
                    let launch = match command {
                        crate::Run::Call(ticket) => {
                            if ticket.request.transport() == crate::Transport::Reactor {
                                let key = ticket.context.key;
                                let attempt = ticket.context.attempt;
                                engine.launch_reactor(
                                    &self.reactor.view(access),
                                    &ticket,
                                    reactor_wake(wake, key, attempt),
                                    self.send_error,
                                    now,
                                )?;
                                None
                            } else {
                                Some(Launch::Native(ticket))
                            }
                        }
                        crate::Run::Handler(ticket) => {
                            let received = Rc::new(std::cell::Cell::new(false));
                            let reply_received = received.clone();
                            let bound = self.engine.clone();
                            let store = self.store.clone();
                            let reply_ticket = ticket.clone();
                            let sink = Rc::new(move |reply| {
                                if !reply_received.replace(true) {
                                    callback(&store, |scope| {
                                        bound.view(scope).handler_reply(
                                            &reply_ticket,
                                            reply,
                                            cdk_rsx::api::time(),
                                        )
                                    })
                                    .unwrap_or_else(|e| {
                                        cdk_rsx::trap(format!("Takt handler reply: {e}"))
                                    });
                                }
                            });
                            let future = engine.prepare_handler(&definition, &ticket, sink)?;
                            let bound = self.engine.clone();
                            let store = self.store.clone();
                            let finish = move || {
                                callback(&store, |scope| {
                                    let engine = bound.view(scope);
                                    if !received.replace(true) {
                                        engine.handler_reply(
                                            &ticket,
                                            crate::Reply::Unknown,
                                            cdk_rsx::api::time(),
                                        )?;
                                    }
                                    engine.handler_exit(&ticket)?;
                                    Ok(())
                                })
                            };
                            Some(Launch::Handler(HandlerLaunch::new(future, finish)))
                        }
                        crate::Run::Idle | crate::Run::Progress => None,
                    };
                    Ok((engine.readiness(now)?, launch))
                })
            },
        )
    }
    fn receive(&self, access: &Scope<'_>, target: Target, now: u64) -> Result<bool> {
        cdk_rsx_reactor::profile::scoped(
            cdk_rsx_reactor::profile::Operation::WorkflowCompletion,
            |profile| {
                profile.body(|| {
                    let engine = self.engine.view(access);
                    if engine.run_due(now)? {
                        return Ok(false);
                    }
                    engine.receive_address(
                        &self.definition.view(access),
                        &self.reactor.view(access),
                        target,
                        now,
                    )?;
                    Ok(true)
                })
            },
        )
    }
    fn native_reply(
        &self,
        access: &Scope<'_>,
        ticket: &CallTicket,
        bytes: Option<Vec<u8>>,
        now: u64,
    ) -> Result<()> {
        cdk_rsx_reactor::profile::scoped(
            cdk_rsx_reactor::profile::Operation::WorkflowNativeReply,
            |profile| {
                profile.body(|| {
                    let engine = self.engine.view(access);
                    match bytes {
                        Some(bytes) => {
                            engine.receive(&self.definition.view(access), ticket, &bytes, now)?;
                        }
                        None => {
                            engine.reply(ticket, crate::Reply::Unknown, now)?;
                        }
                    }
                    engine.physical_exit(ticket)?;
                    Ok(())
                })
            },
        )
    }
}
