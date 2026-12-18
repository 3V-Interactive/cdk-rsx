//! Motoko coordinated-admission parity on root-owned native engines.
use cdk_rsx_reactor::Result;
use cdk_rsx_reactor::{
    Priority as Lane, Reactor,
    wire::{Payload, SendError},
};
use cdk_rsx_reactor::{
    ReactorView,
    memory::v1::{ReactorMemory, RuntimeMemory as TransportMemory},
};
use cdk_rsx_store::{Actor, ChildSlot, MemoryKey, ModuleMemory, ReadScope, Scope, Store};
use cdk_rsx_takt::*;
use cdk_rsx_takt::{
    memory::v1::{RuntimeMemory, Workflow},
    runtime::RuntimeView,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
struct Root;
cdk_rsx_store::module_children! { struct Children {
    runtime: ChildSlot<RuntimeMemory>,
    workflow: ChildSlot<Workflow<u64,u32>>,
    transport: ChildSlot<TransportMemory>,
    reactor: ChildSlot<ReactorMemory>,
} }
const ROOT: MemoryKey<Root> = unsafe { MemoryKey::new() };
const PHYSICAL: cdk_rsx_memory_abi::Physical =
    cdk_rsx_memory_abi::physical::<cdk_rsx_store::PhysicalModule<Root>>();
unsafe impl ModuleMemory for Root {
    type Data = ();
    type Children = Children;
    const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "takt/coordinated-inline-test-root/v1",
        &[include_str!("coordinated_inline.rs")],
        &[
            RuntimeMemory::CONTRACT,
            <Workflow<u64, u32>>::CONTRACT,
            TransportMemory::CONTRACT,
            ReactorMemory::CONTRACT,
        ],
    );
    fn physical_contract() -> [u8; 32] {
        PHYSICAL.digest()
    }
}
struct Services {
    engine: Engine<u64, u32>,
    reactor: Rc<Reactor>,
    runtime: Rc<Runtime>,
}
struct App<'a, 's> {
    engine: &'a Engine<u64, u32>,
    reactor: &'a Rc<Reactor>,
    runtime: &'a Rc<Runtime>,
    scope: &'a Scope<'s>,
}
impl<'a, 's> App<'a, 's> {
    fn engine(&self) -> EngineView<'a, Scope<'s>, u64, u32> {
        self.engine.view(self.scope)
    }
    fn reactor(&self) -> ReactorView<'a, Scope<'s>> {
        self.reactor.view(self.scope)
    }
    fn runtime(&self) -> RuntimeView<'a, Scope<'s>> {
        self.runtime.view(self.scope)
    }
}
struct Harness(Services, Store, Actor<Root>);
impl Harness {
    fn new(settings: Settings, global: RuntimeSettings) -> Result<Self> {
        let store = Store::default();
        let id = Principal::from_slice(&[1, 1]);
        let actor = store.install(&ROOT, |scope| {
            let root = scope.create(&ROOT, ())?;
            let c = root.reference().children(scope, &ROOT)?;
            c.runtime.attach(scope, RuntimeMemory::create(scope)?)?;
            c.workflow.attach(scope, Workflow::create(scope)?)?;
            c.transport.attach(
                scope,
                cdk_rsx_reactor::new_runtime_memory(scope, id, 1).expect("valid runtime"),
            )?;
            c.reactor.attach(
                scope,
                cdk_rsx_reactor::new_reactor_memory(scope, Default::default())
                    .expect("valid settings"),
            )?;
            drop(c);
            Ok(root)
        })?;
        let (r, w, t, p) = actor.read(|scope, root| {
            let c = root.children(scope, &ROOT)?;
            Ok((
                c.runtime.reference(scope)?.unwrap(),
                c.workflow.reference(scope)?.unwrap(),
                c.transport.reference(scope)?.unwrap(),
                c.reactor.reference(scope)?.unwrap(),
            ))
        })?;
        let scheduler = cdk_rsx_reactor::scheduler::Scheduler::new(Default::default())?;
        let runtime = Runtime::bind(r, global, scheduler.clone())?;
        let reactor = actor.read(|scope, _| {
            Ok((|| -> Result<_> {
                let transport = cdk_rsx_reactor::Runtime::bind(scope, t, id, 1, scheduler)?;
                Reactor::bind(scope, p, Default::default(), transport)
            })())
        })??;
        Ok(Self(
            Services {
                engine: Engine::bind(w, 1, settings, runtime.clone())?,
                reactor,
                runtime,
            },
            store,
            actor,
        ))
    }
    fn run<R>(&mut self, f: impl FnOnce(&App<'_, '_>) -> Result<R>) -> Result<R> {
        self.2.with(|scope, _| {
            Ok(f(&App {
                engine: &self.0.engine,
                reactor: &self.0.reactor,
                runtime: &self.0.runtime,
                scope,
            }))
        })?
    }
}

fn peer() -> Principal {
    Principal::from_slice(&[2, 1])
}
fn mapper(error: SendError) -> u32 {
    match error {
        SendError::UnknownPeer => 77,
        SendError::TooLarge => 88,
    }
}
struct Flow {
    prepared: Cell<u32>,
    native: bool,
    priority: Priority,
    safe_until: Option<u64>,
}
impl Flow {
    fn new() -> Self {
        Self {
            prepared: Cell::new(0),
            native: false,
            priority: Priority::Interactive,
            safe_until: None,
        }
    }
}
impl Definition for Flow {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "tests.coordinated-inline";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    fn kind(&self, _: u32) -> NodeKind {
        NodeKind::Remote
    }
    fn policy(&self, _: u32) -> TaskPolicy {
        TaskPolicy {
            safety: Safety::Idempotent,
            timeout_millis: 1,
            on_exhausted: Exhausted::Pause,
            ..Default::default()
        }
    }
    fn safe_until(&self, _: u32, _: &u64) -> Option<u64> {
        self.safe_until
    }
    fn step(&self, _: u32, input: &u64, _: &Context) -> Step<u64, u32> {
        self.prepared.set(self.prepared.get() + 1);
        Step::Remote {
            request: Request {
                canister: peer(),
                caller: Principal::from_slice(&[7, 1]),
                route: "effect".into(),
                reader_version: 1,
                args: input.to_le_bytes().to_vec().into(),
                expires_at: Some(9_000_000),
                transport: if self.native {
                    Transport::NativeUpdate
                } else {
                    Transport::Reactor
                },
                priority: self.priority,
            },
            next: None,
        }
    }
    fn reply(&self, _: u32, input: &u64, _: &[u8], _: &Context) -> Reply<u64, u32> {
        Reply::Ok(*input)
    }
    // Deliberately differs from the attached mapper. Inline transport failures
    // must preserve the exact mapper passed to the existing driver API.
    fn send_error(&self, _: u32, _: SendError) -> Option<u32> {
        Some(999)
    }
}
fn ticket(node: &NodeSnapshot<u64, u32>) -> CallTicket {
    CallTicket {
        context: Context {
            key: node.operation_key.unwrap(),
            attempt: node.attempt,
            now: 0,
            call_timeout_millis: 10_000,
            next_event: None,
        },
        request: node.request.clone().unwrap().into(),
    }
}

#[test]
fn newly_prepared_coordinated_request_is_saved_and_addressed_during_admission() -> Result<()> {
    let mut h = Harness::new(Settings::default(), RuntimeSettings::default())?;
    let flow = Flow::new();
    h.run(|a| {
        a.engine()
            .bind_coordinated(a.reactor.clone(), Rc::new(|_| {}), mapper)?;
        a.reactor().add_peer(peer(), 0)?;
        let id = a.engine().send(&flow, 42, 0, 1)?.unwrap();
        let saved = a.engine().snapshot(id)?.unwrap();
        let node = &saved.nodes[0];
        assert_eq!(node.phase, Phase::Calling);
        assert_eq!(node.attempt, 1);
        assert_eq!(
            node.request.as_ref().unwrap().args.as_ref(),
            &42u64.to_le_bytes()
        );
        let external = node.external.unwrap();
        assert_eq!(a.runtime().stats()?.logical_calls, 1);
        assert_eq!(a.runtime().stats()?.physical_calls, 0);
        assert_eq!(a.reactor().stats()?.outgoing, 1);
        assert_eq!(a.reactor().stats()?.active_calls, 0); // no physical send yet
        assert!(matches!(a.engine().run_one(&flow, 0)?, Run::Idle));
        let exchange = a.reactor().prepare_exchange(Lane::Interactive, 0)?.unwrap();
        let batch = exchange.batch.to_batch();
        let frame = &batch.segments[0].frames[0];
        let key = node.operation_key.unwrap();
        let operation = [
            key.namespace.to_le_bytes().as_slice(),
            key.execution.to_le_bytes().as_slice(),
            key.node.to_le_bytes().as_slice(),
            key.visit.to_le_bytes().as_slice(),
        ]
        .concat();
        assert_eq!(frame.required_reader, 1);
        match &frame.payload {
            Payload::Request {
                origin,
                id,
                route,
                body,
                expires_at,
            } => {
                assert_eq!(origin.operation, operation);
                assert_eq!(origin.caller, Principal::from_slice(&[7, 1]));
                assert_eq!(*id, external.id);
                assert_eq!(route, "effect");
                assert_eq!(body, &42u64.to_le_bytes());
                assert_eq!(*expires_at, Some(9_000_000));
            }
            _ => panic!("wrong queued payload"),
        }
        assert_eq!(flow.prepared.get(), 1);
        Ok(())
    })
}

#[test]
fn older_coordinated_fifo_is_never_bypassed_by_new_admission() -> Result<()> {
    let mut h = Harness::new(Settings::default(), RuntimeSettings::default())?;
    let flow = Flow::new();
    h.run(|a| {
        // An existing queue may be restored before a new driver is attached.
        let older = a.engine().send(&flow, 10, 0, 1)?.unwrap();
        a.engine()
            .bind_coordinated(a.reactor.clone(), Rc::new(|_| {}), mapper)?;
        a.reactor().add_peer(peer(), 0)?;
        let newer = a.engine().send(&flow, 20, 0, 1)?.unwrap();
        assert_eq!(a.reactor().stats()?.outgoing, 0);
        assert_eq!(
            a.engine().snapshot(newer)?.unwrap().nodes[0].phase,
            Phase::QueuedCall
        );
        for expected in [older, newer] {
            let Run::Call(ticket) = a.engine().run_one(&flow, 0)? else {
                panic!("FIFO call")
            };
            assert_eq!(ticket.context.key.execution, expected);
            a.engine()
                .launch_reactor(&a.reactor(), &ticket, Rc::new(|_, _| {}), mapper, 0)?;
        }
        assert_eq!(a.reactor().stats()?.outgoing, 2);
        assert_eq!(flow.prepared.get(), 2);
        Ok(())
    })
}

#[test]
fn engine_and_shared_logical_limits_defer_new_coordinated_calls() -> Result<()> {
    for engine_limited in [false, true] {
        let mut settings = Settings::default();
        let mut global = RuntimeSettings::default();
        if engine_limited {
            settings.max_concurrent = 1;
        } else {
            global.max_concurrent = 1;
        }
        let mut h = Harness::new(settings, global)?;
        let flow = Flow::new();
        h.run(|a| {
            a.engine()
                .bind_coordinated(a.reactor.clone(), Rc::new(|_| {}), mapper)?;
            a.reactor().add_peer(peer(), 0)?;
            let active = a.engine().send(&flow, 10, 0, 1)?.unwrap();
            let queued = a.engine().send(&flow, 20, 0, 1)?.unwrap();
            assert_eq!(
                a.engine().snapshot(active)?.unwrap().nodes[0].phase,
                Phase::Calling
            );
            assert_eq!(
                a.engine().snapshot(queued)?.unwrap().nodes[0].phase,
                Phase::QueuedCall
            );
            assert_eq!(a.runtime().stats()?.logical_calls, 1);
            assert_eq!(a.runtime().stats()?.physical_calls, 0);
            assert_eq!(a.reactor().stats()?.outgoing, 1);
            assert!(matches!(a.engine().run_one(&flow, 0)?, Run::Idle));
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn inline_coordinated_start_keeps_fifo_lane_preference_and_physical_accounting() -> Result<()> {
    let mut global = RuntimeSettings::default();
    global.max_concurrent = 1;
    global.max_physical = 1;
    let mut h = Harness::new(Settings::default(), global)?;
    let flow = Flow::new();
    let mut native = Flow::new();
    native.native = true;
    h.run(|a| {
        a.engine()
            .bind_coordinated(a.reactor.clone(), Rc::new(|_| {}), mapper)?;
        a.reactor().add_peer(peer(), 0)?;
        let native_id = a.engine().send(&native, 10, 0, 1)?.unwrap();
        let inline = a.engine().send(&flow, 11, 0, 1)?.unwrap();
        let queued = a.engine().send(&flow, 13, 0, 1)?.unwrap();
        let node = &a.engine().snapshot(inline)?.unwrap().nodes[0];
        let completed = ticket(node);
        assert!(a.engine().reply(&completed, Reply::Ok(11), 0)?);
        // Motoko only toggles lane preference when selecting from its queues.
        let Run::Call(ticket) = a.engine().run_one(&flow, 0)? else {
            panic!("coordinated FIFO first")
        };
        assert_eq!(ticket.context.key.execution, queued);
        assert_eq!(ticket.request.transport(), Transport::Reactor);
        assert_eq!(a.runtime().stats()?.physical_calls, 0);
        assert!(a.engine().reply(&ticket, Reply::Ok(13), 0)?);
        let Run::Call(ticket) = a.engine().run_one(&flow, 0)? else {
            panic!("native FIFO next")
        };
        assert_eq!(ticket.context.key.execution, native_id);
        assert_eq!(ticket.request.transport(), Transport::NativeUpdate);
        assert_eq!(a.runtime().stats()?.physical_calls, 1);
        assert!(a.engine().physical_exit(&ticket)?);
        assert_eq!(a.runtime().stats()?.physical_calls, 0);
        Ok(())
    })
}

#[test]
fn immediate_and_deferred_send_failures_use_the_same_explicit_mapper() -> Result<()> {
    for inline in [false, true] {
        let mut h = Harness::new(Settings::default(), RuntimeSettings::default())?;
        let flow = Flow::new();
        h.run(|a| {
            if inline {
                a.engine()
                    .bind_coordinated(a.reactor.clone(), Rc::new(|_| {}), mapper)?;
            }
            // No peer: this is the typed synchronous UnknownPeer path.
            let id = a.engine().send(&flow, 10, 0, 1)?.unwrap();
            if !inline {
                let Run::Call(ticket) = a.engine().run_one(&flow, 0)? else {
                    panic!("deferred call")
                };
                a.engine()
                    .launch_reactor(&a.reactor(), &ticket, Rc::new(|_, _| {}), mapper, 0)?;
            }
            assert_eq!(a.runtime().stats()?.logical_calls, 0);
            assert_eq!(a.runtime().stats()?.physical_calls, 0);
            assert_eq!(a.reactor().stats()?.outgoing, 0);
            for _ in 0..4 {
                if matches!(a.engine().run_one(&flow, 0)?, Run::Idle) {
                    break;
                }
            }
            assert_eq!(
                a.engine().snapshot(id)?.unwrap().status,
                Status::Failed(Failure::App(77))
            );
            assert_eq!(flow.prepared.get(), 1);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn unresolved_inline_timeout_keeps_exact_address_request_and_attempt() -> Result<()> {
    let mut h = Harness::new(Settings::default(), RuntimeSettings::default())?;
    let flow = Flow::new();
    h.run(|a| {
        a.engine()
            .bind_coordinated(a.reactor.clone(), Rc::new(|_| {}), mapper)?;
        a.reactor().add_peer(peer(), 0)?;
        let id = a.engine().send(&flow, 10, 0, 1)?.unwrap();
        let before = a.engine().snapshot(id)?.unwrap();
        assert!(a.engine().run_due(1_000_000)?);
        let after = a.engine().snapshot(id)?.unwrap();
        assert_eq!(after.nodes[0].phase, Phase::Blocked(BlockReason::Unknown));
        assert_eq!(after.nodes[0].external, before.nodes[0].external);
        assert_eq!(after.nodes[0].operation_key, before.nodes[0].operation_key);
        assert_eq!(after.nodes[0].attempt, 1);
        assert_eq!(after.nodes[0].request, before.nodes[0].request);
        assert!(after.nodes[0].uncertain);
        assert_eq!(a.runtime().stats()?.logical_calls, 0);
        assert_eq!(a.runtime().stats()?.physical_calls, 0);
        for _ in 0..4 {
            assert!(matches!(a.engine().run_one(&flow, 1_000_000)?, Run::Idle));
        }
        assert_eq!(flow.prepared.get(), 1);
        assert_eq!(a.reactor().stats()?.outgoing, 1);
        Ok(())
    })
}

#[test]
fn maintenance_request_starts_inline_but_native_request_stays_deferred() -> Result<()> {
    let mut h = Harness::new(Settings::default(), RuntimeSettings::default())?;
    let mut maintenance = Flow::new();
    maintenance.priority = Priority::Maintenance;
    let mut native = Flow::new();
    native.native = true;
    h.run(|a| {
        a.engine()
            .bind_coordinated(a.reactor.clone(), Rc::new(|_| {}), mapper)?;
        a.reactor().add_peer(peer(), 0)?;
        let id = a.engine().send(&maintenance, 10, 0, 1)?.unwrap();
        let native_id = a.engine().send(&native, 20, 0, 1)?.unwrap();
        assert_eq!(
            a.engine().snapshot(id)?.unwrap().nodes[0].phase,
            Phase::Calling
        );
        assert_eq!(
            a.engine().snapshot(native_id)?.unwrap().nodes[0].phase,
            Phase::QueuedCall
        );
        assert!(
            a.reactor()
                .prepare_exchange(Lane::Interactive, 0)?
                .is_none()
        );
        assert!(
            a.reactor()
                .prepare_exchange(Lane::Maintenance, 0)?
                .is_some()
        );
        assert_eq!(a.runtime().stats()?.logical_calls, 1);
        assert_eq!(a.runtime().stats()?.physical_calls, 0);
        Ok(())
    })
}

#[test]
fn synchronous_error_uses_remaining_inline_budget_without_pulling_unrelated_work() -> Result<()> {
    let mut h = Harness::new(Settings::default(), RuntimeSettings::default())?;
    let flow = Flow::new();
    h.run(|a| {
        let unrelated = a.engine().send(&flow, 99, 0, 0)?.unwrap();
        a.engine()
            .bind_coordinated(a.reactor.clone(), Rc::new(|_| {}), mapper)?;
        let id = a.engine().send(&flow, 10, 0, 2)?.unwrap();
        assert_eq!(
            a.engine().snapshot(id)?.unwrap().status,
            Status::Failed(Failure::App(77))
        );
        assert_eq!(
            a.engine().snapshot(unrelated)?.unwrap().nodes[0].phase,
            Phase::Ready
        );
        assert_eq!(flow.prepared.get(), 1);
        assert_eq!(a.runtime().stats()?.logical_calls, 0);
        Ok(())
    })
}

struct StartupHost {
    harness: Rc<RefCell<Harness>>,
    namespace: u64,
    fail: Cell<bool>,
}
impl driver::Host for StartupHost {
    fn namespace(&self) -> u64 {
        self.namespace
    }
    fn bind(&self, wake: driver::Wake) -> Result<()> {
        self.harness.borrow_mut().run(|a| {
            a.engine()
                .bind_coordinated(a.reactor.clone(), wake, mapper)?;
            Ok(())
        })?;
        if self.fail.get() {
            Err(cdk_rsx_reactor::Error::Busy)
        } else {
            Ok(())
        }
    }
    fn readiness(
        &self,
        _: &ReadScope<'_>,
        _: u64,
    ) -> cdk_rsx_reactor::scheduler::Readiness<cdk_rsx_reactor::WorkPriority> {
        Default::default()
    }
    fn step(
        &self,
        _: &Scope<'_>,
        _: u64,
        _: driver::Wake,
    ) -> Result<(
        cdk_rsx_reactor::scheduler::Readiness<cdk_rsx_reactor::WorkPriority>,
        Option<driver::Launch>,
    )> {
        Ok((Default::default(), None))
    }
    fn receive(&self, _: &Scope<'_>, _: driver::Target, _: u64) -> Result<bool> {
        Ok(true)
    }
    fn native_reply(
        &self,
        _: &Scope<'_>,
        _: &CallTicket,
        _: Option<Vec<u8>>,
        _: u64,
    ) -> Result<()> {
        Ok(())
    }
}
#[test]
fn failed_start_removes_only_its_binding_and_duplicate_start_keeps_prior_binding() -> Result<()> {
    let harness = Rc::new(RefCell::new(Harness::new(
        Settings::default(),
        RuntimeSettings::default(),
    )?));
    let runtime = harness.borrow().0.runtime.clone();
    let store = harness.borrow().1.clone();
    let namespace = harness.borrow().0.engine.namespace()?;
    let host = Rc::new(StartupHost {
        harness: harness.clone(),
        namespace,
        fail: Cell::new(true),
    });
    assert!(matches!(
        driver::start(store.clone(), host.clone(), runtime.clone()),
        Err(cdk_rsx_reactor::Error::Busy)
    ));
    host.fail.set(false);
    let _lease = driver::start(store.clone(), host.clone(), runtime.clone())?; // aborted startup did not leave an orphan
    assert!(matches!(
        driver::start(store.clone(), host.clone(), runtime.clone()),
        Err(cdk_rsx_reactor::Error::AlreadyExists)
    ));
    let flow = Flow::new();
    harness.borrow_mut().run(|a| {
        a.reactor().add_peer(peer(), 0)?;
        let id = a.engine().send(&flow, 10, 0, 1)?.unwrap();
        assert_eq!(
            a.engine().snapshot(id)?.unwrap().nodes[0].phase,
            Phase::Calling
        );
        assert_eq!(a.reactor().stats()?.outgoing, 1); // prior registration survives
        Ok(())
    })
}

struct LateRejection(Flow);
impl Definition for LateRejection {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "test.late.reply";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    fn kind(&self, n: u32) -> NodeKind {
        if n == 0 {
            NodeKind::Remote
        } else {
            NodeKind::Control
        }
    }
    fn policy(&self, n: u32) -> TaskPolicy {
        TaskPolicy {
            safety: Safety::Reconcile,
            ..self.0.policy(n)
        }
    }
    fn step(&self, n: u32, d: &u64, c: &Context) -> Step<u64, u32> {
        if n == 0 {
            self.0.step(n, d, c)
        } else {
            assert_eq!(n, 1);
            assert_eq!(*d, 110);
            Step::Fail(78)
        }
    }
    fn reply(&self, _: u32, _: &u64, b: &[u8], _: &Context) -> Reply<u64, u32> {
        if b == [1] {
            Reply::Resolved(Known::Err(77))
        } else {
            Reply::Err(77)
        }
    }
    fn catch(&self, n: u32, d: &u64, f: &Failure<u32>) -> Option<(u32, u64)> {
        if n == 0 && matches!(f, Failure::App(77)) {
            Some((1, *d + 100))
        } else {
            None
        }
    }
}
#[test]
fn late_resolved_error_clears_uncertainty_and_reaches_catch() -> Result<()> {
    use cdk_rsx_reactor::wire::{Acknowledgement, Batch, BatchRef, Frame, Outcome, Segment};
    for resolved in [false, true] {
        let mut h = Harness::new(Settings::default(), RuntimeSettings::default())?;
        let flow = LateRejection(Flow::new());
        h.run(|a| {
            let receive = Rc::new(Cell::new(None));
            let complete = receive.clone();
            a.engine().bind_coordinated(
                a.reactor.clone(),
                Rc::new(move |t| complete.set(Some(t))),
                mapper,
            )?;
            a.reactor().add_peer(peer(), 0)?;
            let id = a.engine().send(&flow, 10, 0, 1)?.unwrap();
            let start = a.engine().snapshot(id)?.unwrap();
            let first = ticket(&start.nodes[0]);
            let address = start.nodes[0].external.unwrap();
            assert!(a.engine().run_due(1_000_000)?);
            let timed = a.engine().snapshot(id)?.unwrap();
            assert!(timed.nodes[0].uncertain);
            assert_eq!(timed.nodes[0].phase, Phase::Blocked(BlockReason::Unknown));
            assert_eq!(
                a.engine().resume(first.context.key, 1_000_000)?,
                Err(Problem::Pending)
            );
            let batch = Batch {
                version: 1,
                segments: vec![Segment {
                    priority: Lane::Control,
                    frames: vec![Frame {
                        sequence: 1,
                        required_reader: 1,
                        payload: Payload::Response {
                            id: address.id,
                            route: "effect".into(),
                            outcome: Outcome::Reply(vec![u8::from(resolved)]),
                        },
                    }],
                }],
            };
            assert!(matches!(
                a.reactor()
                    .receive(peer(), BatchRef::from(&batch), 1_100_000, || 0)?,
                Acknowledgement::Accepted(_)
            ));
            assert!(
                a.reactor()
                    .process_one(Lane::Control, 1_100_000, |_, _, _| panic!(
                        "misrouted reply"
                    ))?
            );
            let target = receive.get().unwrap();
            assert_eq!(target.key, first.context.key);
            assert_eq!(target.attempt, 1);
            let received = a
                .engine()
                .receive_address(&flow, &a.reactor(), target, 1_100_000)?;
            assert_eq!(received, resolved);
            let after = a.engine().snapshot(id)?.unwrap();
            assert_eq!(after.nodes[0].uncertain, !resolved);
            assert!(after.nodes[0].external.is_none());
            assert_eq!(a.runtime().stats()?.logical_calls, 0);
            if resolved {
                assert_eq!(after.nodes[0].phase, Phase::Received);
                assert!(!a.engine().reply(&first, Reply::Ok(999), 1_100_000)?);
                assert!(matches!(
                    a.engine().run_one(&flow, 1_100_000)?,
                    Run::Progress
                ));
                assert!(matches!(
                    a.engine().run_one(&flow, 1_100_000)?,
                    Run::Progress
                ));
                assert_eq!(
                    a.engine().snapshot(id)?.unwrap().status,
                    Status::Failed(Failure::App(78))
                );
            } else {
                assert_eq!(after.nodes[0].phase, Phase::Blocked(BlockReason::Unknown));
                assert_eq!(
                    a.engine().resume(first.context.key, 1_100_000)?,
                    Err(Problem::UnsafeRetry)
                );
            }
            Ok(())
        })?;
    }
    Ok(())
}
