//! Two namespaces each issue one call. Byte 0 selects addressed (bit 0),
//! reverse admission (1) and reverse delivery (2). In native mode bits 3..4
//! delay physical exits, bit 5 reverses recovery, and bits 6..7 independently
//! select Reconcile for each workflow. In addressed mode bits 3..6 replay
//! frames, reopen twice, run at the deadline and duplicate an address.
//! Bytes 1 and 2 select native success, unknown or timeout, then two input words.
//! The peer is synchronous and responds only with bounded Wire values. Store
//! reopen exercises the queued-reply checks and rebinds, without an IC controller.
use crate::input::Input;
use cdk_rsx_executor::dispatch;
use cdk_rsx_reactor::{
    self as transport, Acknowledgement, Batch, Outcome as Response, Priority as Lane, Reactor,
    memory::v1::{ReactorMemory, RuntimeMemory as TransportMemory},
    scheduler::Scheduler,
    wire::{Frame, PAYLOAD_LIMITS, Payload, Prefix, Segment, WIRE_VERSION},
};
use cdk_rsx_store::{Actor, ChildSlot, MemoryKey, ModuleMemory, Scope, Store};
use cdk_rsx_takt::{
    Backoff, BlockReason, CallTicket, Context, Definition, Engine, Error, Failure, Known, NodeKind,
    Phase, Principal, Priority, Problem, Reply, Request, Result, Run, Runtime, Safety, Status,
    Step, TaskPolicy, Transport, driver,
    memory::v1::{RuntimeMemory, Workflow},
};
use std::rc::Rc;

struct Root;
cdk_rsx_store::module_children! { struct Children {
    runtime: ChildSlot<RuntimeMemory>,
    first: ChildSlot<Workflow<u64,u32>>,
    second: ChildSlot<Workflow<u64,u32>>,
    transport: ChildSlot<TransportMemory>,
    reactor: ChildSlot<ReactorMemory>,
} }
// SAFETY: this private root key is used only for the fresh fixture's fixed
// layout. Reopening retains every child under the same owner and contract.
const KEY: MemoryKey<Root> = unsafe { MemoryKey::new() };
unsafe impl ModuleMemory for Root {
    type Data = ();
    type Children = Children;
    const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "fuzz/takt-calls/v1",
        &[include_str!("takt_calls.rs")],
        &[
            RuntimeMemory::CONTRACT,
            Workflow::<u64, u32>::CONTRACT,
            TransportMemory::CONTRACT,
            ReactorMemory::CONTRACT,
        ],
    );
    fn physical_contract() -> [u8; 32] {
        const { cdk_rsx_memory_abi::physical::<cdk_rsx_store::PhysicalModule<Root>>() }.digest()
    }
}

fn local() -> Principal {
    Principal::from_slice(&[1, 1])
}
fn peer() -> Principal {
    Principal::from_slice(&[2, 1])
}
fn payload(value: u64) -> Vec<u8> {
    cdk_rsx_wire::encode(&(value,), PAYLOAD_LIMITS).unwrap()
}
fn order(reverse: bool) -> [usize; 2] {
    if reverse { [1, 0] } else { [0, 1] }
}

struct Flow<const ADDRESSED: bool>(Safety);
impl<const ADDRESSED: bool> Definition for Flow<ADDRESSED> {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "fuzz.takt_calls";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    const SIGNATURE: Option<[u8; 32]> = Some(cdk_rsx_memory_abi::semantic_contract(
        "fuzz/takt/remote-terminal/v1",
        &["remote(effect) -> terminal"],
        &[],
    ));
    const LOCAL_UPGRADE_SOURCE: Option<[u8; 32]> = if ADDRESSED {
        Some(cdk_rsx_memory_abi::semantic_contract(
            "fuzz/takt/addressed/v1",
            &[include_str!("takt_calls.rs")],
            &[],
        ))
    } else {
        None
    };
    fn kind(&self, _: u32) -> NodeKind {
        NodeKind::Remote
    }
    fn step(&self, _: u32, input: &u64, _: &Context) -> Step<u64, u32> {
        Step::Remote {
            request: Request {
                canister: peer(),
                caller: local(),
                route: "effect".into(),
                reader_version: 1,
                args: payload(*input).into(),
                expires_at: None,
                priority: Priority::Interactive,
                transport: if ADDRESSED {
                    Transport::Reactor
                } else {
                    Transport::NativeUpdate
                },
            },
            next: None,
        }
    }
    fn policy(&self, _: u32) -> TaskPolicy {
        TaskPolicy {
            safety: self.0,
            timeout_millis: 1,
            ..Default::default()
        }
    }
    fn retry_rule(&self, _: u32, _: &Failure<u32>) -> Option<(u8, Backoff)> {
        (!ADDRESSED).then_some((
            0,
            Backoff {
                interval_millis: 1,
                multiplier: 1,
                max_delay_millis: 1,
                max_retries: 1,
            },
        ))
    }
    fn reply(&self, _: u32, _: &u64, bytes: &[u8], _: &Context) -> Reply<u64, u32> {
        Reply::Ok(cdk_rsx_wire::decode(bytes, PAYLOAD_LIMITS).unwrap())
    }
}

struct Host {
    actor: Actor<Root>,
    runtime: Rc<Runtime>,
    engines: [Rc<Engine<u64, u32>>; 2],
    reactor: Rc<Reactor>,
}

impl Host {
    fn new(addressed: bool) -> Result<Self> {
        let actor = Store::default().install(&KEY, |scope| {
            let root = scope.create(&KEY, ())?;
            let children = root.reference().children(scope, &KEY)?;
            children
                .runtime
                .attach(scope, RuntimeMemory::create(scope)?)?;
            children.first.attach(scope, Workflow::create(scope)?)?;
            children.second.attach(scope, Workflow::create(scope)?)?;
            children.transport.attach(
                scope,
                transport::new_runtime_memory(scope, local(), 1).unwrap(),
            )?;
            children.reactor.attach(
                scope,
                transport::new_reactor_memory(scope, Default::default()).unwrap(),
            )?;
            drop(children);
            Ok(root)
        })?;
        Self::bind(actor, addressed)
    }

    fn bind(actor: Actor<Root>, addressed: bool) -> Result<Self> {
        let (r, a, b, t, p) = actor.read(|scope, root| {
            let c = root.children(scope, &KEY)?;
            Ok((
                c.runtime.reference(scope)?.unwrap(),
                c.first.reference(scope)?.unwrap(),
                c.second.reference(scope)?.unwrap(),
                c.transport.reference(scope)?.unwrap(),
                c.reactor.reference(scope)?.unwrap(),
            ))
        })?;
        let scheduler = Scheduler::new(Default::default())?;
        let runtime = Runtime::bind(r, Default::default(), scheduler.clone())?;
        let reactor = actor.read(|scope, _| {
            let rt = transport::Runtime::bind(scope, t, local(), 1, scheduler).unwrap();
            Ok(Reactor::bind(scope, p, Default::default(), rt).unwrap())
        })?;
        let engines = [
            Rc::new(Engine::bind(a, 1, Default::default(), runtime.clone())?),
            Rc::new(Engine::bind(b, 2, Default::default(), runtime.clone())?),
        ];
        if addressed {
            for engine in &engines {
                driver::attach(
                    actor.store().clone(),
                    engine.clone(),
                    Flow::<true>(Safety::Idempotent),
                    reactor.clone(),
                    |_| 1,
                )?;
            }
        }
        Ok(Self {
            actor,
            runtime,
            engines,
            reactor,
        })
    }

    fn run<T>(&self, f: impl FnOnce(&Scope<'_>) -> Result<T>) -> Result<T> {
        self.actor.with(|scope, _| Ok(f(scope)))?
    }

    fn counts(&self, scope: &Scope<'_>, pending: u32, logical: u32, physical: u32) -> Result<()> {
        let stats = self.runtime.view(scope).stats()?;
        assert_eq!(
            (stats.pending, stats.logical_calls, stats.physical_calls),
            (pending, logical, physical)
        );
        let scheduler = self.runtime.scheduler().stats();
        assert_eq!(
            (scheduler.permits, scheduler.callback_units),
            (physical, 2 * physical)
        );
        Ok(())
    }

    fn reopen(self) -> Result<Self> {
        let store = self.actor.store().clone();
        self.runtime.scheduler().shutdown()?;
        drop(self);
        let host = Self::bind(store.open(&KEY)?, true)?;
        host.run(|scope| {
            host.runtime
                .restore_queued_reply_work(scope, &host.reactor)?;
            assert!(matches!(
                host.runtime.restore_queued_reply_work(scope, &host.reactor),
                Err(Error::InvalidInput(_))
            ));
            host.runtime
                .check_queued_reply_upgrade(&scope.read_only(), &host.reactor)
        })?;
        Ok(host)
    }
}

struct History {
    flags: u8,
    outcomes: [u8; 2],
    values: [u64; 2],
}

#[derive(Default)]
struct Observed {
    timeouts: u8,
    retries: u8,
    reconciled: u8,
    duplicate_frames: u8,
    restores: u8,
    deadline_deliveries: u8,
    refused_duplicate_owner: bool,
}

impl History {
    fn admission(&self) -> [usize; 2] {
        order(self.flags & 2 != 0)
    }
    fn delivery(&self) -> [usize; 2] {
        order(self.flags & 4 != 0)
    }

    fn native(&self, host: &Host, scope: &Scope<'_>, observed: &mut Observed) -> Result<()> {
        let flows = [64, 128].map(|mask| {
            Flow::<false>(if self.flags & mask != 0 {
                Safety::Reconcile
            } else {
                Safety::Idempotent
            })
        });
        let pump = |i: usize, now| -> Result<Option<CallTicket>> {
            let engine = host.engines[i].view(scope);
            for _ in 0..8 {
                match engine.run_one(&flows[i], now)? {
                    Run::Idle => return Ok(None),
                    Run::Call(ticket) => return Ok(Some(ticket)),
                    Run::Progress => (),
                    Run::Handler(_) => panic!("unexpected local handler"),
                }
            }
            panic!("native call failed to settle")
        };
        let mut tickets = [None, None];
        for i in self.admission() {
            assert_eq!(
                host.engines[i]
                    .view(scope)
                    .send(&flows[i], self.values[i], 0, 1)?,
                Ok(0)
            );
            let ticket = pump(i, 0)?.unwrap();
            assert_eq!(ticket.context.key.namespace, 1 + i as u64);
            assert_eq!(ticket.context.attempt, 1);
            assert_eq!(ticket.request.args(), payload(self.values[i]));
            tickets[i] = Some(ticket);
        }
        let mut pending = 2;
        let mut logical = 2;
        let mut physical = 2;
        host.counts(scope, pending, logical, physical)?;
        // First complete callbacks at time zero. Outcome 2 withholds the
        // reply through its deadline. Physical exit may lag logical progress.
        let mut held = [false; 2];
        for i in self.delivery() {
            let ticket = tickets[i].as_ref().unwrap();
            let engine = host.engines[i].view(scope);
            if self.outcomes[i] != 2 {
                let success = self.outcomes[i] == 0;
                let reply = if success {
                    Reply::Ok(self.values[i])
                } else {
                    Reply::Unknown
                };
                assert!(engine.reply(ticket, reply, 0)?);
                logical -= 1;
                if success {
                    assert!(!engine.reply(ticket, Reply::Ok(0), 0)?);
                    pending -= 1;
                }
                assert!(pump(i, 0)?.is_none());
            }
            held[i] = self.outcomes[i] == 2 || self.flags & (8 << i) != 0;
            if !held[i] {
                assert!(engine.physical_exit(ticket)?);
                assert!(!engine.physical_exit(ticket)?);
                physical -= 1;
            }
            host.counts(scope, pending, logical, physical)?;
        }
        for i in self.admission() {
            if self.outcomes[i] == 2 {
                assert!(host.engines[i].view(scope).run_due(1_000_000)?);
                assert!(pump(i, 1_000_000)?.is_none());
                logical -= 1;
                host.counts(scope, pending, logical, physical)?;
                observed.timeouts += 1;
            }
        }
        for i in order(self.flags & 32 != 0) {
            let first = tickets[i].as_ref().unwrap();
            let engine = host.engines[i].view(scope);
            if self.outcomes[i] != 0 && flows[i].0 == Safety::Reconcile {
                // Both policies have a matching retry rule. An uncertain
                // Reconcile task must wait for evidence, even after backoff.
                let now = 2_000_000;
                let key = first.context.key;
                assert!(pump(i, now)?.is_none());
                assert_eq!(engine.resume(key, now)?, Err(Problem::UnsafeRetry));
                assert_eq!(engine.retry_execution(0, now)?, Err(Problem::UnsafeRetry));
                assert!(pump(i, now)?.is_none());
                let saved = engine.snapshot(0)?.unwrap();
                let node = &saved.nodes[0];
                let reason = if self.outcomes[i] == 2 {
                    BlockReason::Timeout
                } else {
                    BlockReason::Unknown
                };
                assert_eq!(node.phase, Phase::Blocked(reason));
                assert!(node.uncertain);
                assert_eq!(node.attempt, 1);
                assert_eq!(node.operation_key, Some(key));
                assert_eq!(
                    node.request.as_ref().unwrap().args.as_ref(),
                    first.request.args()
                );
                host.counts(scope, pending, logical, physical)?;
                assert_eq!(engine.resolve(key, Known::Ok(self.values[i]), now)?, Ok(()));
                assert_eq!(
                    engine.resolve(key, Known::Ok(0), now)?,
                    Err(Problem::NotBlocked)
                );
                assert!(pump(i, now)?.is_none());
                observed.reconciled += 1;
                pending -= 1;
            } else if self.outcomes[i] != 0 {
                let retry = pump(i, 2_000_000)?.unwrap();
                assert_eq!(retry.context.attempt, 2);
                assert_eq!(retry.context.key, first.context.key);
                assert_eq!(retry.request, first.request);
                assert_eq!(retry.request.args(), payload(self.values[i]));
                host.counts(scope, pending, logical + 1, physical + 1)?;
                observed.retries += 1;
                assert!(engine.reply(
                    &retry,
                    Reply::Resolved(Known::Ok(self.values[i])),
                    2_000_000
                )?);
                assert!(engine.physical_exit(&retry)?);
                assert!(pump(i, 2_000_000)?.is_none());
                pending -= 1;
            }
            if held[i] {
                assert!(!engine.reply(first, Reply::Ok(0), 2_000_000)?);
                assert!(engine.physical_exit(first)?);
                assert!(!engine.physical_exit(first)?);
                physical -= 1;
            }
            assert_eq!(
                engine.snapshot(0)?.unwrap().status,
                Status::Succeeded(self.values[i])
            );
            host.counts(scope, pending, logical, physical)?;
        }
        Ok(())
    }

    fn addressed(&self, mut host: Host, observed: &mut Observed) -> Result<()> {
        host.run(|scope| {
            let reactor = host.reactor.view(scope);
            reactor.add_peer(peer(), 0)?;
            for i in self.admission() {
                let engine = host.engines[i].view(scope);
                assert_eq!(
                    engine.send(&Flow::<true>(Safety::Idempotent), self.values[i], 0, 1)?,
                    Ok(0)
                );
            }
            host.counts(scope, 2, 2, 0)?;
            let mut exchange = reactor.prepare_exchange(Lane::Interactive, 0)?.unwrap();
            assert_eq!(reactor.stats()?.active_calls, 1);
            let batch = exchange.batch.to_batch();
            let frames = &batch.segments[0].frames;
            assert_eq!(frames.len(), 2);
            for (frame, i) in frames.iter().zip(self.admission()) {
                let saved = host.engines[i].view(scope).snapshot(0)?.unwrap();
                let node = &saved.nodes[0];
                let key = node.operation_key.unwrap();
                assert_eq!((key.namespace, key.execution), (i as u64 + 1, 0));
                let Payload::Request {
                    origin,
                    id,
                    body,
                    route,
                    ..
                } = &frame.payload
                else {
                    panic!("expected addressed request")
                };
                assert_eq!(*id, node.external.unwrap().id);
                assert_eq!(route, "effect");
                assert_eq!(*body, payload(self.values[i]));
                assert_eq!(
                    origin.operation,
                    [
                        key.namespace.to_le_bytes().as_slice(),
                        key.execution.to_le_bytes().as_slice(),
                        key.node.to_le_bytes().as_slice(),
                        key.visit.to_le_bytes().as_slice()
                    ]
                    .concat()
                );
            }
            let ack = Acknowledgement::Accepted(vec![Prefix {
                priority: Lane::Interactive,
                accepted: frames.last().unwrap().sequence,
            }]);
            reactor.finish_exchange(&mut exchange, Some(ack), 0)?;
            assert_eq!(reactor.stats()?.active_calls, 0);
            Ok(())
        })?;
        let pause = Pause::new();
        let duplicate_owner = self.flags & 64 != 0;
        host.run(|scope| {
            let reactor = host.reactor.view(scope);
            for (position, i) in self.delivery().into_iter().enumerate() {
                // Zero or one accepted reply is insufficient for two owners.
                assert!(matches!(
                    host.runtime
                        .check_queued_reply_upgrade(&scope.read_only(), &host.reactor),
                    Err(Error::InvalidInput(_))
                ));
                let owner = if duplicate_owner {
                    self.delivery()[0]
                } else {
                    i
                };
                let address = host.engines[owner].view(scope).snapshot(0)?.unwrap().nodes[0]
                    .external
                    .unwrap();
                let frame = Frame {
                    sequence: position as u64 + 1,
                    required_reader: 1,
                    payload: Payload::Response {
                        id: address.id,
                        route: "effect".into(),
                        outcome: Response::Reply(
                            cdk_rsx_wire::encode(&self.values[i], PAYLOAD_LIMITS).unwrap(),
                        ),
                    },
                };
                let batch = Batch {
                    version: WIRE_VERSION,
                    segments: vec![Segment {
                        priority: Lane::Control,
                        frames: vec![frame],
                    }],
                };
                for replay in 0..=u8::from(self.flags & 8 != 0) {
                    let ack = reactor.receive(peer(), (&batch).into(), 0, || 0)?;
                    assert_eq!(
                        ack,
                        Acknowledgement::Accepted(vec![Prefix {
                            priority: Lane::Control,
                            accepted: position as u64 + 1
                        }])
                    );
                    observed.duplicate_frames += replay;
                }
            }
            assert_eq!(reactor.stats()?.incoming, 2);
            let result = host
                .runtime
                .check_queued_reply_upgrade(&scope.read_only(), &host.reactor);
            if duplicate_owner {
                assert!(matches!(
                    result,
                    Err(Error::InvalidInput(
                        "queued-reply KEEP has an unmatched inbox reply"
                    ))
                ));
                observed.refused_duplicate_owner = true;
                Ok(())
            } else {
                result
            }
        })?;
        if duplicate_owner {
            // Dispose the rejected fixture without attempting restoration.
            return host.runtime.scheduler().shutdown();
        }
        host = host.reopen()?;
        observed.restores += 1;
        if self.flags & 16 != 0 {
            host = host.reopen()?;
            observed.restores += 1;
        }
        drop(pause);
        host.run(|scope| {
            assert!(matches!(
                host.runtime
                    .check_queued_reply_upgrade(&scope.read_only(), &host.reactor),
                Err(Error::InvalidInput(_))
            ));
            let reactor = host.reactor.view(scope);
            let now = if self.flags & 32 != 0 { 1_000_000 } else { 1 };
            for (position, i) in self.delivery().into_iter().enumerate() {
                assert!(
                    reactor.process_one(Lane::Control, now, |_, _, _| panic!("only responses"))?
                );
                let mut budget = 32usize;
                host.runtime.scheduler().run(
                    scope,
                    || now,
                    || {
                        budget = budget.checked_sub(1).expect("bounded scheduler turn");
                        0
                    },
                )?;
                let outcome = host.engines[i].view(scope).snapshot(0)?.unwrap();
                assert_eq!(outcome.status, Status::Succeeded(self.values[i]));
                observed.deadline_deliveries += u8::from(now == 1_000_000);
                let pending = 1 - position as u32;
                host.counts(scope, pending, if now == 1 { pending } else { 0 }, 0)?;
            }
            assert_eq!(reactor.stats()?.incoming, 0);
            host.runtime.view(scope).shutdown()
        })?;
        host.runtime.scheduler().shutdown()
    }
}

// Dispatch is thread-local. Preserve the prior setting even during unwinding.
struct Pause(bool);
impl Pause {
    fn new() -> Self {
        let old = dispatch::is_paused();
        dispatch::set_paused(true);
        Self(old)
    }
}
impl Drop for Pause {
    fn drop(&mut self) {
        dispatch::set_paused(self.0);
    }
}

fn exercise(data: &[u8]) -> Observed {
    let mut input = Input::new(data);
    let history = History {
        flags: input.byte(),
        outcomes: [input.byte() % 3, input.byte() % 3],
        values: [input.word() as u64, 65536 + input.word() as u64],
    };
    let addressed = history.flags & 1 != 0;
    let host = Host::new(addressed).unwrap();
    let mut observed = Observed::default();
    if addressed {
        history.addressed(host, &mut observed).unwrap();
    } else {
        host.run(|scope| history.native(&host, scope, &mut observed))
            .unwrap();
    }
    observed
}

pub fn run(data: &[u8]) {
    exercise(data);
}

pub fn check_seed(file: &str, data: &[u8]) {
    let observed = exercise(data);
    match file {
        "timeout_retry.hex" => assert_eq!((observed.timeouts, observed.retries), (1, 2)),
        "reconcile.hex" => assert_eq!(
            (observed.timeouts, observed.reconciled, observed.retries),
            (1, 2, 0)
        ),
        "mixed_recovery.hex" => assert_eq!(
            (observed.timeouts, observed.reconciled, observed.retries),
            (1, 1, 1)
        ),
        "queued_replies.hex" => assert_eq!((observed.duplicate_frames, observed.restores), (2, 2)),
        "queued_deadline.hex" => {
            assert_eq!((observed.restores, observed.deadline_deliveries), (1, 2))
        }
        "duplicate_address.hex" => assert!(observed.refused_duplicate_owner),
        _ => panic!("unknown Takt regression seed"),
    }
}
