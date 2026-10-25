//! Shared Reactor scheduling for typed workflows. Application code owns neither
//! a reply queue nor an async launch cache; only short typed root callbacks.
use crate::{CallTicket, HandlerFuture, Key, Runtime};
use hrrt_common::Result;
use hrrt_reactor::{
    Address, WorkPriority,
    scheduler::{Lease, Readiness, Step},
};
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
/// Infrastructure callbacks bind an engine to its immutable graph definition.
pub trait Host: 'static {
    fn namespace(&self) -> u64;
    /// Install process-local completion routing before admission can run.
    fn bind(&self, _wake: Wake) -> Result<()> {
        Ok(())
    }
    fn readiness(&self, now: u64) -> Readiness<WorkPriority>;
    fn step(&self, now: u64, wake: Wake) -> Result<(Readiness<WorkPriority>, Option<Launch>)>;
    /// Returns false when a due deadline used this visit instead. The driver
    /// retains the exact completion and its dedup entry for the next visit.
    fn receive(&self, target: Target, now: u64) -> Result<bool>;
    fn native_reply(&self, ticket: &CallTicket, bytes: Option<Vec<u8>>, now: u64) -> Result<()>;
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
struct HandlerGuard {
    finish: Option<Box<dyn Fn() -> Result<()>>>,
    driver: Weak<Driver>,
}
impl HandlerGuard {
    fn finish(&mut self) {
        if let Some(finish) = self.finish.as_ref() {
            finish().unwrap_or_else(|e| {
                cdk_rsx::trap(format!("Takt handler finalization failed: {e:?}"))
            });
            self.finish.take();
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
    host: Rc<dyn Host>,
    incoming: RefCell<(VecDeque<Target>, BTreeSet<Target>)>,
    lease: RefCell<Option<Lease<WorkPriority>>>,
    weak: RefCell<Weak<Driver>>,
}
struct NativeGuard {
    host: Rc<dyn Host>,
    ticket: Option<CallTicket>,
    driver: Weak<Driver>,
}
impl Drop for NativeGuard {
    fn drop(&mut self) {
        if let Some(ticket) = self.ticket.take() {
            self.host
                .native_reply(&ticket, None, cdk_rsx::api::time())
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
    fn readiness(&self, now: u64) -> Readiness<WorkPriority> {
        let mut state = self.host.readiness(now);
        if !self.incoming.borrow().0.is_empty() {
            state.priority = Some(WorkPriority::Interactive);
        }
        state
    }
    fn step(&self, now: u64) -> Result<Step<WorkPriority>> {
        let next = self.incoming.borrow().0.front().copied();
        if let Some(target) = next {
            if self.host.receive(target, now)? {
                let mut q = self.incoming.borrow_mut();
                q.0.pop_front();
                q.1.remove(&target);
            }
            Ok(Step::done(self.readiness(now)))
        } else {
            let (mut state, launch) = self.host.step(now, self.wake())?;
            let launched = launch.is_some();
            match launch {
                Some(Launch::Native(ticket)) => {
                    let host = self.host.clone();
                    let weak = self.weak.borrow().clone();
                    cdk_rsx::futures::spawn_migratory(async move {
                        let mut guard = NativeGuard {
                            host: host.clone(),
                            ticket: Some(ticket),
                            driver: weak.clone(),
                        };
                        let ticket = guard.ticket.as_ref().expect("native callback ticket");
                        let seconds = ticket.context.call_timeout_millis.saturating_add(999) / 1000;
                        let reply = cdk_rsx::call::Call::bounded_wait(
                            ticket.request.canister,
                            ticket.request.route.as_str(),
                        )
                        .change_timeout(seconds.max(1))
                        .with_raw_args(ticket.request.args.as_ref())
                        .await;
                        let bytes = reply.ok().map(|r| r.into_bytes());
                        host.native_reply(ticket, bytes, cdk_rsx::api::time())
                            .unwrap_or_else(|e| {
                                cdk_rsx::trap(format!("Takt callback failure: {e:?}"))
                            });
                        guard.ticket = None;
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
pub fn start(host: Rc<dyn Host>, runtime: Rc<Runtime>) -> Result<Lease<WorkPriority>> {
    let d = Rc::new(Driver {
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
    let lease = runtime
        .register(
            namespace,
            move |now| r.readiness(now),
            move |now| s.step(now),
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
        fn readiness(&self, _: u64) -> Readiness<WorkPriority> {
            Readiness::default()
        }
        fn step(&self, _: u64, _: Wake) -> Result<(Readiness<WorkPriority>, Option<Launch>)> {
            panic!("queued completions must precede ordinary interpreter work")
        }
        fn receive(&self, target: Target, _: u64) -> Result<bool> {
            self.seen.borrow_mut().push(target);
            let due = self.due.get();
            self.due.set(due.saturating_sub(1));
            Ok(due == 0)
        }
        fn native_reply(&self, _: &CallTicket, _: Option<Vec<u8>>, _: u64) -> Result<()> {
            panic!("no physical launch in this test")
        }
    }
    #[test]
    fn due_visits_retain_completion_order_and_dedup_until_consumed() -> Result<()> {
        let host = Rc::new(DueHost {
            due: Cell::new(2),
            seen: RefCell::new(Vec::new()),
        });
        let driver = Rc::new(Driver {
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
            let step = driver.step(10)?;
            assert_eq!(step.readiness.priority, Some(WorkPriority::Interactive));
            assert!(!step.launched);
            wake(first); // repeated watchers cannot append another copy
            assert_eq!(driver.incoming.borrow().0.len(), 2);
            assert_eq!(driver.incoming.borrow().1.len(), 2);
        }
        driver.step(10)?;
        assert_eq!(driver.incoming.borrow().0.front(), Some(&second));
        let step = driver.step(10)?;
        assert_eq!(step.readiness, Readiness::default());
        assert!(!step.launched);
        assert_eq!(*host.seen.borrow(), vec![first, first, first, second]);
        assert!(driver.incoming.borrow().1.is_empty());
        wake(first); // consumption also releases the transient dedup entry
        assert_eq!(driver.incoming.borrow().0.len(), 1);
        Ok(())
    }
}

/// Bind a typed engine and generated immutable definition to the shared Reactor
/// scheduler. Definitions own cheap service references, never borrowed state.
pub fn attach<F>(
    engine: Rc<crate::Engine<F::Data, F::Error>>,
    definition: F,
    reactor: Rc<hrrt_reactor::Reactor>,
    send_error: fn(hrrt_reactor::wire::SendError) -> F::Error,
) -> Result<Lease<WorkPriority>>
where
    F: crate::Definition + 'static,
    F::Data: 'static,
    F::Error: 'static,
{
    let runtime = engine.runtime_handle();
    start(
        Rc::new(WorkflowHost {
            engine,
            definition,
            reactor,
            send_error,
        }),
        runtime,
    )
}
struct WorkflowHost<F: crate::Definition> {
    engine: Rc<crate::Engine<F::Data, F::Error>>,
    definition: F,
    reactor: Rc<hrrt_reactor::Reactor>,
    send_error: fn(hrrt_reactor::wire::SendError) -> F::Error,
}
impl<F> Host for WorkflowHost<F>
where
    F: crate::Definition + 'static,
    F::Data: 'static,
    F::Error: 'static,
{
    fn namespace(&self) -> u64 {
        self.engine.namespace().expect("workflow namespace")
    }
    fn bind(&self, wake: Wake) -> Result<()> {
        self.engine
            .bind_coordinated(self.reactor.clone(), wake, self.send_error)
    }
    fn readiness(&self, now: u64) -> Readiness<WorkPriority> {
        hrrt_reactor::profile::scoped(
            hrrt_reactor::profile::Operation::WorkflowReadiness,
            |scope| scope.body(|| self.engine.readiness(now).expect("workflow readiness")),
        )
    }
    fn step(&self, now: u64, wake: Wake) -> Result<(Readiness<WorkPriority>, Option<Launch>)> {
        hrrt_reactor::profile::scoped(hrrt_reactor::profile::Operation::WorkflowStep, |scope| {
            scope.body(|| {
                let command = hrrt_reactor::profile::measure(
                    hrrt_reactor::profile::Phase::WorkflowCommand,
                    || self.engine.run_one(&self.definition, now),
                )?;
                let launch = match command {
                    crate::Run::Call(ticket) => {
                        if ticket.request.transport == crate::Transport::Reactor {
                            let key = ticket.context.key;
                            let attempt = ticket.context.attempt;
                            self.engine.launch_reactor(
                                &self.reactor,
                                &ticket,
                                Rc::new(move |address| {
                                    wake(Target {
                                        key,
                                        attempt,
                                        address,
                                    })
                                }),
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
                        let engine = self.engine.clone();
                        let reply_ticket = ticket.clone();
                        let sink = Rc::new(move |reply| {
                            if !reply_received.replace(true) {
                                engine
                                    .handler_reply(&reply_ticket, reply, cdk_rsx::api::time())
                                    .unwrap_or_else(|e| {
                                        cdk_rsx::trap(format!("Takt handler reply: {e}"))
                                    });
                            }
                        });
                        let future =
                            self.engine
                                .prepare_handler(&self.definition, &ticket, sink)?;
                        let engine = self.engine.clone();
                        let finish = move || {
                            if !received.replace(true) {
                                engine.handler_reply(
                                    &ticket,
                                    crate::Reply::Unknown,
                                    cdk_rsx::api::time(),
                                )?;
                            }
                            engine.handler_exit(&ticket)?;
                            Ok(())
                        };
                        Some(Launch::Handler(HandlerLaunch::new(future, finish)))
                    }
                    crate::Run::Idle | crate::Run::Progress => None,
                };
                Ok((self.engine.readiness(now)?, launch))
            })
        })
    }
    fn receive(&self, target: Target, now: u64) -> Result<bool> {
        hrrt_reactor::profile::scoped(
            hrrt_reactor::profile::Operation::WorkflowCompletion,
            |scope| {
                scope.body(|| {
                    if self.engine.run_due(now)? {
                        return Ok(false);
                    }
                    self.engine
                        .receive_address(&self.definition, &self.reactor, target, now)?;
                    Ok(true)
                })
            },
        )
    }
    fn native_reply(&self, ticket: &CallTicket, bytes: Option<Vec<u8>>, now: u64) -> Result<()> {
        hrrt_reactor::profile::scoped(
            hrrt_reactor::profile::Operation::WorkflowNativeReply,
            |scope| {
                scope.body(|| {
                    match bytes {
                        Some(bytes) => {
                            self.engine.receive(&self.definition, ticket, &bytes, now)?;
                        }
                        None => {
                            self.engine.reply(ticket, crate::Reply::Unknown, now)?;
                        }
                    }
                    self.engine.physical_exit(ticket)?;
                    Ok(())
                })
            },
        )
    }
}
