//! Source-derived runtime behavior on the typed persistent engine.
use cdk_rsx_reactor::Result;
use cdk_rsx_takt::*;
use std::cell::Cell;
mod support;
use cdk_rsx_store::Scope;
struct App<'a, 's> {
    engines: &'a support::Engines,
    scope: &'a Scope<'s>,
}
impl<'a, 's> App<'a, 's> {
    fn first(&self) -> EngineView<'_, Scope<'s>, u64, u32> {
        self.engines.first.view(self.scope)
    }
    fn second(&self) -> EngineView<'_, Scope<'s>, u64, u32> {
        self.engines.second.view(self.scope)
    }
    fn runtime(&self) -> cdk_rsx_takt::runtime::RuntimeView<'_, Scope<'s>> {
        self.engines.runtime.view(self.scope)
    }
}
struct Harness {
    engines: support::Engines,
}
impl Harness {
    fn run<T>(&self, f: impl for<'a, 's> FnOnce(&App<'a, 's>) -> Result<T>) -> Result<T> {
        self.engines.with(|scope| {
            f(&App {
                engines: &self.engines,
                scope,
            })
        })
    }
}
fn setup(settings: Settings, global: RuntimeSettings) -> Result<Harness> {
    Ok(Harness {
        engines: support::Engines::new(settings, global)?,
    })
}
#[derive(Clone, Copy)]
enum Mode {
    Linear,
    Wait,
    Parallel,
    ParallelRemote,
    Remote,
    Handler,
    Event,
    Loop,
    Local,
}
struct Flow {
    mode: Mode,
    safety: Safety,
    retries: u32,
    exhausted: Exhausted,
    until: Option<u64>,
    prepare: Cell<u32>,
    local: Cell<u32>,
    event_calls: Cell<u32>,
}
impl Flow {
    fn new(mode: Mode) -> Self {
        Self {
            mode,
            safety: Safety::Idempotent,
            retries: 0,
            exhausted: Exhausted::Pause,
            until: None,
            prepare: Cell::new(0),
            local: Cell::new(0),
            event_calls: Cell::new(0),
        }
    }
}
impl Definition for Flow {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "tests.flow";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    fn kind(&self, node: u32) -> NodeKind {
        match (self.mode, node) {
            (Mode::Remote | Mode::Handler, 0) | (Mode::ParallelRemote, 1) => NodeKind::Remote,
            (Mode::Event, 0) => NodeKind::Await,
            (Mode::Linear, 1) | (Mode::Local, 0) => NodeKind::Local,
            _ => NodeKind::Control,
        }
    }
    fn step(&self, node: u32, input: &u64, ctx: &Context) -> Step<u64, u32> {
        match (self.mode, node) {
            (Mode::Linear, 0) => Step::Next {
                node: 1,
                data: *input + 1,
            },
            (Mode::Linear, 1) | (Mode::Local, 0) => {
                self.local.set(self.local.get() + 1);
                Step::Local {
                    reply: Known::Ok(*input + 1),
                    next: Some(2),
                }
            }
            (Mode::Wait, 0) => Step::Wait {
                until: *input,
                next: Some(1),
                data: *input,
            },
            (Mode::Parallel | Mode::ParallelRemote, 0) => Step::Parallel {
                branches: vec![(1, *input + 1), (2, *input + 2)],
                next: Some(3),
            },
            (Mode::Handler, 0) => Step::Handler { next: None },
            (Mode::Remote, 0) | (Mode::ParallelRemote, 1) => {
                assert_eq!(ctx.attempt, 0);
                self.prepare.set(self.prepare.get() + 1);
                let branch = matches!(self.mode, Mode::ParallelRemote);
                Step::Remote {
                    request: Request {
                        canister: Principal::from_slice(&[1]),
                        caller: Principal::from_slice(&[2]),
                        route: "effect".into(),
                        reader_version: 1,
                        args: input.to_le_bytes().to_vec().into(),
                        expires_at: self.until,
                        priority: cdk_rsx_takt::Priority::Interactive,
                        transport: if branch {
                            Transport::Reactor
                        } else {
                            Transport::NativeUpdate
                        },
                    },
                    next: (!branch).then_some(1),
                }
            }
            (Mode::Event, 0) => Step::Await {
                producer: Principal::from_slice(&[1]),
                next: Some(1),
            },
            (Mode::Loop, _) if *input > 0 => Step::Next {
                node: 0,
                data: *input - 1,
            },
            _ => Step::Succeed(*input),
        }
    }
    fn policy(&self, _: u32) -> TaskPolicy {
        TaskPolicy {
            safety: self.safety,
            timeout_millis: 1,
            call_timeout_millis: 1000,
            on_exhausted: self.exhausted,
        }
    }
    fn event_source(&self, _: u32, _: &u64) -> Option<Principal> {
        self.event_calls.set(self.event_calls.get() + 1);
        Some(Principal::from_slice(&[1]))
    }
    fn safe_until(&self, _: u32, _: &u64) -> Option<u64> {
        self.until
    }
    fn retry_rule(&self, _: u32, _: &Failure<u32>) -> Option<(u8, Backoff)> {
        (self.retries > 0).then_some((
            0,
            Backoff {
                interval_millis: 1,
                multiplier: 2,
                max_delay_millis: 8,
                max_retries: self.retries,
            },
        ))
    }
    fn join(&self, _: u32, _: &u64, values: &[u64]) -> u64 {
        values.iter().sum()
    }
    fn event(&self, _: u32, _: &u64, _: Principal, bytes: &[u8]) -> Option<u64> {
        self.event_calls.set(self.event_calls.get() + 1);
        Some(u64::from_le_bytes(bytes.try_into().ok()?))
    }
}
fn pump(
    engine: EngineView<'_, Scope<'_>, u64, u32>,
    flow: &impl Definition<Data = u64, Error = u32>,
    now: u64,
) -> Result<Vec<CallTicket>> {
    let mut calls = Vec::new();
    for _ in 0..100 {
        match engine.run_one(flow, now)? {
            Run::Idle => return Ok(calls),
            Run::Call(c) => calls.push(c),
            Run::Progress => {}
            Run::Handler(_) => panic!("unexpected handler in synchronous test pump"),
        }
    }
    panic!("unexpected unbounded work")
}
fn snapshot(e: EngineView<'_, Scope<'_>, u64, u32>, id: u64) -> Result<Snapshot<u64, u32>> {
    Ok(e.snapshot(id)?.unwrap())
}
#[test]
fn inline_local_dispatch_and_result_commit_synchronously() -> Result<()> {
    let h = setup(Settings::default(), RuntimeSettings::default())?;
    let f = Flow::new(Mode::Linear);
    h.run(|a| {
        let id = a.first().send(&f, 5, 0, 20)?.unwrap();
        assert_eq!(snapshot(a.first(), id)?.status, Status::Succeeded(7));
        assert_eq!(a.runtime().stats()?.pending, 0);
        Ok(())
    })?;
    assert_eq!(f.local.get(), 1);
    Ok(())
}

// A blocked action may already have written. Its resolution must consume
// the supplied result once, using the continuation of that exact attempt.
#[derive(Clone, Copy)]
enum RecoveryCase {
    Success,
    Error,
    Terminal,
    Branch,
    Retry,
    ImmediateSuccess,
    ImmediateError,
}
struct TaskRecovery {
    case: RecoveryCase,
    actions: Cell<u32>,
    continuations: Cell<u32>,
}
impl Definition for TaskRecovery {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "tests.task-recovery";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    const DATA_BYTES: Option<fn(&u64) -> usize> = Some(|n| *n as usize);
    const ERROR_BYTES: Option<fn(&u32) -> usize> = Some(|n| *n as usize);
    fn kind(&self, node: u32) -> NodeKind {
        match (self.case, node) {
            (RecoveryCase::Branch, 0) | (_, 3) => NodeKind::Control,
            (RecoveryCase::ImmediateSuccess | RecoveryCase::ImmediateError, 0) => NodeKind::Remote,
            _ => NodeKind::Local,
        }
    }
    fn step(&self, node: u32, input: &u64, ctx: &Context) -> Step<u64, u32> {
        match node {
            0 if matches!(self.case, RecoveryCase::Branch) => Step::Parallel {
                branches: vec![(1, *input), (3, *input)],
                next: None,
            },
            0 | 1 => {
                self.actions.set(self.actions.get() + 1);
                match self.case {
                    RecoveryCase::ImmediateSuccess => Step::RemoteReply {
                        reply: Reply::Ok(9),
                        next: Some(2),
                    },
                    RecoveryCase::ImmediateError => Step::RemoteReply {
                        reply: Reply::Err(9),
                        next: Some(2),
                    },
                    // A retry can return a different continuation.
                    RecoveryCase::Retry if ctx.attempt == 1 => Step::Local {
                        reply: Known::Err(1),
                        next: Some(3),
                    },
                    case => Step::Local {
                        reply: if matches!(case, RecoveryCase::Error) {
                            Known::Err(9)
                        } else {
                            Known::Ok(9)
                        },
                        next: (!matches!(case, RecoveryCase::Terminal)).then_some(2),
                    },
                }
            }
            2 => {
                self.continuations.set(self.continuations.get() + 1);
                Step::Local {
                    reply: Known::Ok(*input + 1),
                    next: None,
                }
            }
            3 => Step::Succeed(*input),
            _ => unreachable!(),
        }
    }
    fn retry_rule(&self, _: u32, error: &Failure<u32>) -> Option<(u8, Backoff)> {
        (matches!(self.case, RecoveryCase::Retry) && *error == Failure::App(1)).then_some((
            0,
            Backoff {
                interval_millis: 1,
                multiplier: 1,
                max_delay_millis: 1,
                max_retries: 1,
            },
        ))
    }
    fn join(&self, _: u32, _: &u64, values: &[u64]) -> u64 {
        assert_eq!(values, [3, 1]);
        values.iter().sum()
    }
}

fn recover_task(
    case: RecoveryCase,
    resolution: Known<u64, u32>,
    expected: Status<u64, u32>,
) -> Result<()> {
    let host = setup(custom_settings(4, 4), RuntimeSettings::default())?;
    let flow = TaskRecovery {
        case,
        actions: Cell::new(0),
        continuations: Cell::new(0),
    };
    let now = 1_000_000;
    let attempts = if matches!(case, RecoveryCase::Retry) {
        2
    } else {
        1
    };
    let id = host.run(|app| {
        let engine = app.first();
        let id = engine.send(&flow, 1, 0, 20)?.unwrap();
        pump(engine, &flow, now)?;
        Ok(id)
    })?;
    let continuation =
        matches!(resolution, Known::Ok(_)) && !matches!(case, RecoveryCase::Terminal);
    host.run(|app| {
        let engine = app.first();
        let saved = snapshot(app.first(), id)?;
        let blocked = saved
            .nodes
            .iter()
            .find(|node| node.phase == Phase::Blocked(BlockReason::StorageLimit))
            .unwrap();
        assert_eq!(blocked.attempt, attempts);
        assert!(blocked.uncertain);
        assert_eq!(blocked.failure, None);
        assert_eq!(blocked.data, 1);
        assert!(blocked.request.is_none());
        let stats = app.runtime().stats()?;
        assert_eq!(
            (stats.pending, stats.logical_calls, stats.physical_calls),
            (1, 0, 0)
        );
        assert_eq!(
            app.runtime().workflow_metrics()?.attempts,
            u64::from(attempts)
        );
        assert_eq!(flow.actions.get(), attempts);
        assert_eq!(engine.resume(blocked.key, now)?, Err(Problem::UnsafeRetry));
        assert_eq!(engine.retry_execution(id, now)?, Err(Problem::UnsafeRetry));
        assert_eq!(
            engine.resolve(blocked.key, Known::Ok(5), now)?,
            Err(Problem::PayloadTooLarge)
        );
        assert_eq!(
            engine.resolve(blocked.key, Known::Err(5), now)?,
            Err(Problem::PayloadTooLarge)
        );
        assert_eq!(engine.resolve(blocked.key, resolution, now)?, Ok(()));
        assert_eq!(
            engine.resolve(blocked.key, Known::Ok(2), now)?,
            Err(Problem::NotBlocked)
        );
        Ok(())
    })?;
    host.run(|app| {
        pump(app.first(), &flow, now + 1)?;
        assert_eq!(snapshot(app.first(), id)?.status, expected);
        assert_eq!(flow.actions.get(), attempts);
        assert_eq!(flow.continuations.get(), u32::from(continuation));
        assert_eq!(app.runtime().stats()?.pending, 0);
        Ok(())
    })
}

#[test]
fn oversized_local_success_or_error_preserves_next() -> Result<()> {
    for case in [RecoveryCase::Success, RecoveryCase::Error] {
        recover_task(case, Known::Ok(2), Status::Succeeded(3))?;
    }
    Ok(())
}

#[test]
fn oversized_local_retry_replaces_prior_error_and_next() -> Result<()> {
    recover_task(RecoveryCase::Retry, Known::Ok(2), Status::Succeeded(3))
}

#[test]
fn oversized_local_branch_resumes_before_join() -> Result<()> {
    recover_task(RecoveryCase::Branch, Known::Ok(2), Status::Succeeded(4))
}

#[test]
fn oversized_local_terminal_and_resolved_error_do_not_run_next() -> Result<()> {
    recover_task(RecoveryCase::Terminal, Known::Ok(2), Status::Succeeded(2))?;
    recover_task(
        RecoveryCase::Success,
        Known::Err(2),
        Status::Failed(Failure::App(2)),
    )
}

#[test]
fn oversized_immediate_remote_reply_can_resolve_without_call_or_repreparation() -> Result<()> {
    for case in [RecoveryCase::ImmediateSuccess, RecoveryCase::ImmediateError] {
        recover_task(case, Known::Ok(2), Status::Succeeded(3))?;
        recover_task(case, Known::Err(2), Status::Failed(Failure::App(2)))?;
    }
    Ok(())
}

#[test]
fn wait_deadline_remains_absolute_between_turns() -> Result<()> {
    let h = setup(Settings::default(), RuntimeSettings::default())?;
    let f = Flow::new(Mode::Wait);
    h.run(|a| {
        a.first().send(&f, 20_000_000, 0, 20)?.unwrap();
        Ok(())
    })?;
    h.run(|a| {
        pump(a.first(), &f, 5_000_000)?;
        assert_eq!(a.first().deadline()?, Some(20_000_000));
        pump(a.first(), &f, 19_999_999)?;
        assert!(matches!(snapshot(a.first(), 0)?.status, Status::Running));
        pump(a.first(), &f, 20_000_000)?;
        assert_eq!(
            snapshot(a.first(), 0)?.status,
            Status::Succeeded(20_000_000)
        );
        Ok(())
    })
}
#[test]
fn parallel_siblings_join_in_declared_order() -> Result<()> {
    let h = setup(Settings::default(), RuntimeSettings::default())?;
    let f = Flow::new(Mode::Parallel);
    h.run(|a| {
        a.first().send(&f, 10, 0, 20)?.unwrap();
        assert_eq!(snapshot(a.first(), 0)?.status, Status::Succeeded(23));
        Ok(())
    })
}

struct ParallelRounds;
impl Definition for ParallelRounds {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "tests.parallel-rounds";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    fn kind(&self, _: u32) -> NodeKind {
        NodeKind::Control
    }
    fn step(&self, node: u32, data: &u64, _: &Context) -> Step<u64, u32> {
        match node {
            0 if *data != 0 => Step::Parallel {
                branches: vec![(1, *data), (2, *data)],
                next: Some(3),
            },
            3 => Step::Next {
                node: 0,
                data: *data,
            },
            _ => Step::Succeed(*data),
        }
    }
    fn join(&self, _: u32, data: &u64, branches: &[u64]) -> u64 {
        assert_eq!(branches, &[*data, *data]);
        data - 1
    }
}

#[test]
fn branch_ids_terminal_payload_and_history_survive_each_turn() -> Result<()> {
    for trace_events in [0, 4] {
        let host = setup(
            Settings {
                trace_events,
                ..Default::default()
            },
            RuntimeSettings::default(),
        )?;
        host.run(|app| {
            app.first().send(&ParallelRounds, 3, 0, 0)?.unwrap();
            Ok(())
        })?;
        let mut child_ids = std::collections::BTreeSet::new();
        let mut finished = false;
        for now in 1..64 {
            host.run(|app| {
                assert!(matches!(
                    app.first().run_one(&ParallelRounds, now)?,
                    Run::Progress
                ));
                Ok(())
            })?;
            finished = host.run(|app| {
                let saved = app.first().snapshot(0)?.unwrap();
                for node in &saved.nodes {
                    child_ids.extend(node.children.iter().copied());
                }
                if matches!(saved.status, Status::Running) {
                    return Ok(false);
                }
                assert_eq!(saved.status, Status::Succeeded(0));
                assert!(saved.nodes.is_empty());
                assert_eq!(saved.finished_at, Some(now));
                assert_eq!(
                    saved.expires_at,
                    Some(now + Settings::default().result_retention_nanos)
                );
                let history = app.first().history_metadata(0)?;
                assert_eq!(
                    history.next_sequence,
                    if trace_events == 0 { 0 } else { 26 }
                );
                assert_eq!(history.retained, u64::from(trace_events));
                if trace_events != 0 {
                    let events = app.first().history(0, history.first_sequence, 4)?;
                    assert_eq!(events.len(), 4);
                    assert_eq!(events.last().unwrap().kind, EventKind::Completed);
                }
                Ok(true)
            })?;
            if finished {
                break;
            }
        }
        assert!(finished, "bounded graph completed");
        assert_eq!(
            child_ids.into_iter().collect::<Vec<_>>(),
            vec![1, 2, 3, 4, 5, 6]
        );
    }
    Ok(())
}
#[test]
fn repeated_parallel_rounds_keep_sparse_lifetime_ids_with_three_live_nodes() -> Result<()> {
    let host = setup(
        Settings {
            max_nodes: 3,
            ..Default::default()
        },
        RuntimeSettings::default(),
    )?;
    host.run(|app| {
        app.first().send(&ParallelRounds, 140, 0, 0)?.unwrap();
        Ok(())
    })?;
    let mut children = std::collections::BTreeSet::new();
    let mut finished = false;
    for now in 1..2000 {
        finished = host.run(|app| {
            assert!(matches!(
                app.first().run_one(&ParallelRounds, now)?,
                Run::Progress
            ));
            let saved = app.first().snapshot(0)?.unwrap();
            assert!(saved.nodes.len() <= 3);
            assert!(
                saved
                    .nodes
                    .windows(2)
                    .all(|pair| pair[0].key.node < pair[1].key.node)
            );
            for node in &saved.nodes {
                children.extend(node.children.iter().copied());
            }
            if matches!(saved.status, Status::Running) {
                return Ok(false);
            }
            assert_eq!(saved.status, Status::Succeeded(0));
            assert!(saved.nodes.is_empty());
            Ok(true)
        })?;
        if finished {
            break;
        }
    }
    assert!(finished, "bounded repeated parallel graph completed");
    assert_eq!(
        children.into_iter().collect::<Vec<_>>(),
        (1..=280).collect::<Vec<_>>()
    );
    Ok(())
}

struct FanoutLimit {
    branches: usize,
}
impl Definition for FanoutLimit {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "tests.node-capacity";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    fn kind(&self, _: u32) -> NodeKind {
        NodeKind::Control
    }
    fn step(&self, node: u32, data: &u64, _: &Context) -> Step<u64, u32> {
        if node == 0 {
            Step::Parallel {
                branches: (0..self.branches).map(|i| (1, i as u64)).collect(),
                next: Some(2),
            }
        } else {
            Step::Succeed(*data)
        }
    }
    fn join(&self, _: u32, _: &u64, values: &[u64]) -> u64 {
        values.len() as u64
    }
}

#[test]
fn maximum_live_node_capacity_admits_128_and_rejects_the_next_before_branches() -> Result<()> {
    for branches in [127, 128] {
        let host = setup(
            Settings {
                max_nodes: 128,
                ..Default::default()
            },
            RuntimeSettings::default(),
        )?;
        let definition = FanoutLimit { branches };
        host.run(|app| {
            app.first().send(&definition, 0, 0, 0)?.unwrap();
            assert!(matches!(
                app.first().run_one(&definition, 1)?,
                Run::Progress
            ));
            let saved = app.first().snapshot(0)?.unwrap();
            if branches == 128 {
                assert_eq!(saved.status, Status::Failed(Failure::Capacity));
                assert!(saved.nodes.is_empty());
                assert_eq!(app.runtime().workflow_metrics()?.entered, 1);
                return Ok(());
            }
            assert_eq!(saved.nodes.len(), 128);
            assert_eq!(
                saved.nodes.iter().map(|n| n.key.node).collect::<Vec<_>>(),
                (0..128).collect::<Vec<_>>()
            );
            for _ in 0..500 {
                if matches!(app.first().run_one(&definition, 2)?, Run::Idle) {
                    break;
                }
            }
            assert_eq!(
                app.first().snapshot(0)?.unwrap().status,
                Status::Succeeded(127)
            );
            Ok(())
        })?;
    }
    Ok(())
}
#[test]
fn admission_caps_shared_across_typed_engines() -> Result<()> {
    let h = setup(
        Settings::default(),
        RuntimeSettings {
            max_pending: 1,
            ..Default::default()
        },
    )?;
    let f = Flow::new(Mode::Wait);
    h.run(|a| {
        assert_eq!(a.first().send(&f, 10, 0, 20)?, Ok(0));
        assert_eq!(a.second().send(&f, 10, 0, 20)?, Err(Problem::Busy));
        pump(a.first(), &f, 10)?;
        assert_eq!(a.second().send(&f, 10, 10, 20)?, Ok(0));
        Ok(())
    })
}

#[test]
fn timeout_keeps_physical_slot_until_callback_exits() -> Result<()> {
    let h = setup(Settings::default(), RuntimeSettings::default())?;
    let f = Flow::new(Mode::Remote);
    h.run(|a| {
        a.first().send(&f, 5, 0, 20)?.unwrap();
        let c = pump(a.first(), &f, 0)?.remove(0);
        pump(a.first(), &f, 1_000_000)?;
        let stats = a.runtime().stats()?;
        assert_eq!((stats.logical_calls, stats.physical_calls), (0, 1));
        assert!(a.first().physical_exit(&c)?);
        assert!(!a.first().physical_exit(&c)?);
        assert_eq!(a.runtime().stats()?.physical_calls, 0);
        Ok(())
    })
}
#[test]
fn reconciliation_without_an_executed_callback_still_owns_the_only_native_slot() -> Result<()> {
    let h = setup(
        Settings::default(),
        RuntimeSettings {
            max_physical: 1,
            ..Default::default()
        },
    )?;
    let mut f = Flow::new(Mode::Remote);
    f.safety = Safety::Reconcile;
    let original = h.run(|app| {
        app.first().send(&f, 9, 0, 20)?.unwrap();
        Ok(pump(app.first(), &f, 0)?.remove(0))
    })?;
    // No receive, cleanup or physical_exit. Locally this prefix is also
    // possible when a response was consumed without executing Wasm.
    h.run(|app| {
        assert!(pump(app.first(), &f, 1_000_000)?.is_empty());
        let key = original.context.key;
        let saved = snapshot(app.first(), 0)?;
        assert_eq!(saved.nodes[0].phase, Phase::Blocked(BlockReason::Timeout));
        assert!(saved.nodes[0].uncertain);
        assert_eq!(
            app.first().resume(key, 1_000_000)?,
            Err(Problem::UnsafeRetry)
        );
        app.first().resolve(key, Known::Ok(77), 1_000_000)?.unwrap();
        assert!(pump(app.first(), &f, 1_000_000)?.is_empty());
        assert_eq!(snapshot(app.first(), 0)?.status, Status::Succeeded(77));
        Ok(())
    })?;
    h.run(|app| {
        let stats = app.runtime().stats()?;
        assert_eq!(
            (stats.pending, stats.logical_calls, stats.physical_calls),
            (0, 0, 1)
        );
        let scheduler = app.engines.runtime.scheduler().stats();
        assert_eq!((scheduler.permits, scheduler.callback_units), (1, 2));
        assert_eq!(
            app.engines
                .runtime
                .check_local_upgrade(&app.scope.read_only()),
            Err(Error::InvalidInput(
                "local-work KEEP requires physical and call drain"
            ))
        );
        let other = app.second().send(&f, 11, 1_000_000, 20)?.unwrap();
        assert!(pump(app.second(), &f, 1_000_000)?.is_empty());
        assert_eq!(
            snapshot(app.second(), other)?.nodes[0].phase,
            Phase::QueuedCall
        );
        Ok(())
    })?;

    // Positive control for a *delayed* response. Only this branch has
    // executable Wasm that can exit the ticket and admit the next call.
    h.run(|app| {
        let late = ReplyObserver {
            reply: Box::new(|_| panic!("a retired task cannot run the mapper")),
        };
        assert!(!app.first().receive(&late, &original, &[], 1_000_001)?);
        assert!(app.first().physical_exit(&original)?);
        let other = pump(app.second(), &f, 1_000_001)?.remove(0);
        assert_eq!(other.request.args(), &11u64.to_le_bytes());
        assert!(app.second().reply(&other, Reply::Ok(88), 1_000_002)?);
        assert!(app.second().physical_exit(&other)?);
        pump(app.second(), &f, 1_000_002)?;
        assert_eq!(snapshot(app.first(), 0)?.status, Status::Succeeded(77));
        assert_eq!(snapshot(app.second(), 0)?.status, Status::Succeeded(88));
        app.engines
            .runtime
            .check_local_upgrade(&app.scope.read_only())?;
        Ok(())
    })
}

#[test]
fn retry_keeps_exact_request_and_operation_key() -> Result<()> {
    let h = setup(Settings::default(), RuntimeSettings::default())?;
    let mut f = Flow::new(Mode::Remote);
    f.retries = 2;
    h.run(|a| {
        a.first().send(&f, 9, 0, 20)?.unwrap();
        let first = pump(a.first(), &f, 0)?.remove(0);
        assert_eq!(first.context.attempt, 1);
        a.first().reply(&first, Reply::Unknown, 0)?;
        a.first().physical_exit(&first)?;
        pump(a.first(), &f, 0)?;
        let second = pump(a.first(), &f, 1_000_000)?.remove(0);
        assert_eq!(first.request, second.request);
        assert_eq!(first.context.key, second.context.key);
        assert_eq!(second.context.attempt, 2);
        assert_eq!(f.prepare.get(), 1);
        a.first()
            .reply(&second, Reply::Resolved(Known::Ok(42)), 1_000_000)?;
        a.first().physical_exit(&second)?;
        pump(a.first(), &f, 1_000_000)?;
        assert_eq!(snapshot(a.first(), 0)?.status, Status::Succeeded(42));
        Ok(())
    })
}
#[test]
fn ordinary_rejection_cannot_erase_prior_uncertainty() -> Result<()> {
    let h = setup(Settings::default(), RuntimeSettings::default())?;
    let mut f = Flow::new(Mode::Remote);
    f.retries = 1;
    h.run(|a| {
        a.first().send(&f, 9, 0, 20)?.unwrap();
        let first = pump(a.first(), &f, 0)?.remove(0);
        a.first().reply(&first, Reply::Unknown, 0)?;
        a.first().physical_exit(&first)?;
        pump(a.first(), &f, 0)?;
        let second = pump(a.first(), &f, 1_000_000)?.remove(0);
        a.first().reply(&second, Reply::Err(7), 1_000_000)?;
        a.first().physical_exit(&second)?;
        pump(a.first(), &f, 1_000_000)?;
        let state = snapshot(a.first(), 0)?;
        assert!(matches!(state.status, Status::Running));
        assert_eq!(state.nodes[0].phase, Phase::Blocked(BlockReason::Unknown));
        assert!(state.nodes[0].uncertain);
        Ok(())
    })
}
#[test]
fn authoritative_resolution_fences_late_success_from_started_attempts() -> Result<()> {
    let h = setup(Settings::default(), RuntimeSettings::default())?;
    let mut f = Flow::new(Mode::Remote);
    f.retries = 2;
    h.run(|a| {
        a.first().send(&f, 9, 0, 20)?.unwrap();
        let first = pump(a.first(), &f, 0)?.remove(0);
        pump(a.first(), &f, 1_000_000)?;
        let second = pump(a.first(), &f, 2_000_000)?.remove(0);
        assert_eq!(
            a.first()
                .resolve(first.context.key, Known::Err(7), 2_000_000)?,
            Err(Problem::NotBlocked)
        );
        assert!(
            a.first()
                .reply(&second, Reply::Resolved(Known::Err(7)), 2_000_000)?
        );
        assert!(!a.first().reply(&first, Reply::Ok(999), 2_000_000)?);
        assert!(!a.first().reply(&second, Reply::Ok(999), 2_000_000)?);
        assert_eq!(a.runtime().stats()?.physical_calls, 2);
        a.first().physical_exit(&first)?;
        a.first().physical_exit(&second)?;
        Ok(())
    })
}
#[test]
fn late_positive_old_attempt_settles_same_unfenced_operation() -> Result<()> {
    let h = setup(Settings::default(), RuntimeSettings::default())?;
    let mut f = Flow::new(Mode::Remote);
    f.retries = 2;
    h.run(|a| {
        a.first().send(&f, 9, 0, 20)?.unwrap();
        let first = pump(a.first(), &f, 0)?.remove(0);
        pump(a.first(), &f, 1_000_000)?;
        let second = pump(a.first(), &f, 2_000_000)?.remove(0);
        assert!(a.first().reply(&first, Reply::Ok(42), 2_000_000)?);
        pump(a.first(), &f, 2_000_000)?;
        assert_eq!(snapshot(a.first(), 0)?.status, Status::Succeeded(42));
        assert!(!a.first().reply(&second, Reply::Err(7), 2_000_000)?);
        a.first().physical_exit(&first)?;
        a.first().physical_exit(&second)?;
        Ok(())
    })
}
#[test]
fn first_expiry_fails_without_launch_and_releases_admission() -> Result<()> {
    for (mode, inline, now) in [
        (Mode::Local, 0, 5),
        (Mode::Remote, 0, 6),
        (Mode::Remote, 1, 5),
        (Mode::Handler, 1, 6),
        // The sibling finishes inline. Expiry in the coordinated FIFO must wake the join.
        (Mode::ParallelRemote, 3, 5),
    ] {
        let host = setup(
            Settings {
                max_pending: 1,
                ..Default::default()
            },
            RuntimeSettings {
                max_pending: 1,
                ..Default::default()
            },
        )?;
        let mut f = Flow::new(mode);
        f.until = Some(5);
        f.retries = 1;
        host.run(|a| {
            assert_eq!(a.first().send(&f, 9, 0, inline)?, Ok(0));
            if inline > 0 {
                let saved = snapshot(a.first(), 0)?;
                assert!(
                    saved
                        .nodes
                        .iter()
                        .any(|n| n.phase == Phase::QueuedCall && n.attempt == 0)
                );
            }
            Ok(())
        })?;
        host.run(|a| {
            assert!(pump(a.first(), &f, now)?.is_empty());
            let saved = snapshot(a.first(), 0)?;
            assert_eq!(saved.status, Status::Failed(Failure::Timeout));
            assert!(saved.nodes.is_empty());
            assert_eq!(f.local.get(), 0);
            assert_eq!(
                f.prepare.get(),
                u32::from(inline > 0 && !matches!(mode, Mode::Handler))
            );
            assert_eq!(a.runtime().stats()?, Default::default());
            let metrics = a.runtime().workflow_metrics()?;
            assert_eq!((metrics.attempts, metrics.failed_executions), (0, 1));
            let next = Flow::new(Mode::Local);
            for engine in [a.first(), a.second()] {
                let id = engine.send(&next, 10, now, 2)?.unwrap();
                assert_eq!(snapshot(engine, id)?.status, Status::Succeeded(11));
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn retry_expiry_preserves_prior_attempt_and_requires_resolution() -> Result<()> {
    for queued in [false, true] {
        for (reply, reason) in [
            (Reply::Unknown, BlockReason::Unknown),
            (Reply::Err(7), BlockReason::RetryExhausted),
        ] {
            let host = setup(Settings::default(), RuntimeSettings::default())?;
            let mut f = Flow::new(Mode::Remote);
            let expiry = 2_000_000;
            f.until = Some(expiry);
            f.retries = 1;
            host.run(|a| {
                let engine = a.first();
                let id = engine.send(&f, 9, 0, 1)?.unwrap();
                let first = pump(a.first(), &f, 0)?.remove(0);
                assert!(engine.reply(&first, reply, 0)?);
                assert!(engine.physical_exit(&first)?);
                assert!(pump(a.first(), &f, 0)?.is_empty());
                if queued {
                    // Wake and queue the retry before expiry, delay its dispatch.
                    for _ in 0..2 {
                        assert!(matches!(engine.run_one(&f, 1_000_000)?, Run::Progress));
                    }
                    assert_eq!(snapshot(a.first(), id)?.nodes[0].phase, Phase::QueuedCall);
                }
                assert!(pump(a.first(), &f, expiry)?.is_empty());
                let saved = snapshot(a.first(), id)?;
                let node = &saved.nodes[0];
                assert_eq!(node.phase, Phase::Blocked(reason));
                assert_eq!(node.uncertain, reason == BlockReason::Unknown);
                assert_eq!(node.attempt, 1);
                assert_eq!(f.prepare.get(), 1);
                assert_eq!(engine.resume(node.key, expiry)?, Err(Problem::UnsafeRetry));
                assert_eq!(engine.resolve(node.key, Known::Ok(42), expiry)?, Ok(()));
                assert!(!engine.reply(&first, Reply::Ok(99), expiry)?);
                assert!(pump(a.first(), &f, expiry)?.is_empty());
                assert_eq!(snapshot(a.first(), id)?.status, Status::Succeeded(42));
                assert_eq!(a.runtime().stats()?, Default::default());
                Ok(())
            })?;
        }
    }
    Ok(())
}

struct CustomBounds;
thread_local! {
    static DATA_BOUND_CALLS: Cell<usize> = const { Cell::new(0) };
    static ERROR_BOUND_CALLS: Cell<usize> = const { Cell::new(0) };
}
impl Definition for CustomBounds {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "tests.custom-bounds";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    const DATA_BYTES: Option<fn(&u64) -> usize> = Some(|value| {
        DATA_BOUND_CALLS.with(|calls| calls.set(calls.get() + 1));
        *value as usize
    });
    const ERROR_BYTES: Option<fn(&u32) -> usize> = Some(|value| {
        ERROR_BOUND_CALLS.with(|calls| calls.set(calls.get() + 1));
        *value as usize
    });
    fn kind(&self, _: u32) -> NodeKind {
        NodeKind::Remote
    }
    fn step(&self, _: u32, _: &u64, _: &Context) -> Step<u64, u32> {
        Step::Handler { next: None }
    }
}
fn start_custom_handler(engine: EngineView<'_, Scope<'_>, u64, u32>) -> Result<HandlerTicket> {
    engine.send(&CustomBounds, 1, 0, 20)?.unwrap();
    let Run::Handler(ticket) = engine.run_one(&CustomBounds, 0)? else {
        panic!("custom-bound handler must launch");
    };
    Ok(ticket)
}
fn custom_settings(max_data_bytes: u32, max_error_bytes: u32) -> Settings {
    Settings {
        max_data_bytes,
        max_error_bytes,
        ..Settings::default()
    }
}
#[test]
fn callback_capture_uses_custom_bounds_in_both_directions() -> Result<()> {
    // Generic u64/u32 sizes are eight/four. The configured bounds deliberately
    // admit smaller reports and reject larger reports than those fixed sizes.
    for (limit, reply, accepted, data_calls, error_calls) in [
        (1, Reply::Ok(1), true, 1, 0),
        (8, Reply::Ok(9), false, 1, 0),
        (1, Reply::Err(1), true, 0, 1),
        (4, Reply::Err(5), false, 0, 1),
    ] {
        let h = setup(custom_settings(limit, limit), RuntimeSettings::default())?;
        h.run(|app| {
            let ticket = start_custom_handler(app.first())?;
            DATA_BOUND_CALLS.with(|calls| calls.set(0));
            ERROR_BOUND_CALLS.with(|calls| calls.set(0));
            assert!(app.first().handler_reply(&ticket, reply, 1)?);
            assert_eq!(DATA_BOUND_CALLS.with(Cell::get), data_calls);
            assert_eq!(ERROR_BOUND_CALLS.with(Cell::get), error_calls);
            let saved = snapshot(app.first(), ticket.context.key.execution)?;
            assert_eq!(saved.nodes[0].data, 1);
            if accepted {
                assert_eq!(saved.nodes[0].phase, Phase::Received);
            } else {
                assert_eq!(
                    saved.nodes[0].phase,
                    Phase::Blocked(BlockReason::StorageLimit)
                );
                assert!(saved.nodes[0].uncertain);
                assert!(!saved.nodes[0].confirmed_success);
                assert!(
                    saved.nodes[0].failure.is_none(),
                    "oversized errors are never retained"
                );
            }
            assert!(app.first().handler_exit(&ticket)?);
            if accepted {
                pump(app.first(), &CustomBounds, 1)?;
                assert!(!matches!(snapshot(app.first(), 0)?.status, Status::Running));
            }
            Ok(())
        })?;
    }
    Ok(())
}
#[test]
fn resolution_uses_custom_bounds_once_and_rejects_without_mutation() -> Result<()> {
    for (limit, result, accepted, data_calls, error_calls) in [
        (1, Known::Ok(1), true, 1, 0),
        (8, Known::Ok(9), false, 1, 0),
        (1, Known::Err(1), true, 0, 1),
        (4, Known::Err(5), false, 0, 1),
    ] {
        let h = setup(custom_settings(limit, limit), RuntimeSettings::default())?;
        h.run(|app| {
            let ticket = start_custom_handler(app.first())?;
            app.first().handler_reply(&ticket, Reply::Unknown, 1)?;
            app.first().handler_exit(&ticket)?;
            pump(app.first(), &CustomBounds, 1)?;
            let before = snapshot(app.first(), ticket.context.key.execution)?;
            assert!(matches!(before.nodes[0].phase, Phase::Blocked(_)));
            DATA_BOUND_CALLS.with(|calls| calls.set(0));
            ERROR_BOUND_CALLS.with(|calls| calls.set(0));
            assert_eq!(
                app.first().resolve(ticket.context.key, result, 2)?,
                if accepted {
                    Ok(())
                } else {
                    Err(Problem::PayloadTooLarge)
                }
            );
            assert_eq!(DATA_BOUND_CALLS.with(Cell::get), data_calls);
            assert_eq!(ERROR_BOUND_CALLS.with(Cell::get), error_calls);
            let after = snapshot(app.first(), ticket.context.key.execution)?;
            if accepted {
                assert_eq!(after.nodes[0].phase, Phase::Received);
                pump(app.first(), &CustomBounds, 2)?;
                assert!(!matches!(snapshot(app.first(), 0)?.status, Status::Running));
            } else {
                assert_eq!(after.nodes[0].phase, before.nodes[0].phase);
                assert_eq!(after.nodes[0].uncertain, before.nodes[0].uncertain);
                assert_eq!(after.nodes[0].failure, before.nodes[0].failure);
                assert!(!app.first().has_ready()?);
            }
            Ok(())
        })?;
    }
    Ok(())
}
#[test]
fn admitted_replies_survive_tighter_admission_limits() -> Result<()> {
    for (reply, expected) in [
        (Reply::Ok(8), Status::Succeeded(8)),
        (Reply::Err(4), Status::Failed(Failure::App(4))),
    ] {
        let global = RuntimeSettings::default();
        let engines = support::Engines::new(custom_settings(8, 4), global)?;
        engines.with(|scope| {
            let ticket = start_custom_handler(engines.first.view(scope))?;
            let engine = engines.first.view(scope);
            assert!(engine.handler_reply(&ticket, reply, 1)?);
            assert!(engine.handler_exit(&ticket)?);
            assert_eq!(snapshot(engine, 0)?.nodes[0].phase, Phase::Received);
            Ok(())
        })?;
        let engines = engines.reopen(custom_settings(1, 1), global)?;
        engines.first.bind_definition::<CustomBounds>()?;
        engines.with(|scope| {
            pump(engines.first.view(scope), &CustomBounds, 2)?;
            let engine = engines.first.view(scope);
            assert_eq!(engine.snapshot(0)?.unwrap().status, expected);
            assert_eq!(engine.pending()?, 0);
            assert_eq!(
                engine.send(&CustomBounds, 8, 3, 0)?,
                Err(Problem::PayloadTooLarge)
            );
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn reopened_raw_engine_rebinds_custom_callback_bounds() -> Result<()> {
    let settings = custom_settings(8, 4);
    let global = RuntimeSettings::default();
    let engines = support::Engines::new(settings, global)?;
    let key = engines.with(|scope| {
        let engine = engines.first.view(scope);
        let ticket = start_custom_handler(engine)?;
        let engine = engines.first.view(scope);
        engine.handler_reply(&ticket, Reply::Unknown, 1)?;
        engine.handler_exit(&ticket)?;
        pump(engines.first.view(scope), &CustomBounds, 1)?;
        Ok(ticket.context.key)
    })?;
    let engines = engines.reopen(settings, global)?;
    engines.first.bind_definition::<CustomBounds>()?;
    engines.with(|scope| {
        assert_eq!(
            engines.first.view(scope).resolve(key, Known::Ok(9), 2)?,
            Err(Problem::PayloadTooLarge)
        );
        assert_eq!(
            engines.first.view(scope).resolve(key, Known::Ok(1), 2)?,
            Ok(())
        );
        pump(engines.first.view(scope), &CustomBounds, 2)?;
        assert_eq!(
            engines.first.view(scope).snapshot(0)?.unwrap().status,
            Status::Succeeded(1)
        );
        Ok(())
    })
}
#[test]
fn event_checks_exact_producer_visit_and_version() -> Result<()> {
    let h = setup(Settings::default(), RuntimeSettings::default())?;
    let f = Flow::new(Mode::Event);
    h.run(|a| {
        a.first().send(&f, 9, 0, 20)?.unwrap();
        let key = snapshot(a.first(), 0)?.nodes[0].key;
        assert_eq!(
            a.first().signal(
                &f,
                key,
                Principal::from_slice(&[3]),
                &42u64.to_le_bytes(),
                0
            )?,
            Err(Problem::InvalidEvent)
        );
        assert_eq!(
            a.first().signal(
                &f,
                Key { visit: 99, ..key },
                Principal::from_slice(&[1]),
                &42u64.to_le_bytes(),
                0
            )?,
            Err(Problem::Missing)
        );
        assert_eq!(
            a.first().signal(
                &f,
                key,
                Principal::from_slice(&[1]),
                &42u64.to_le_bytes(),
                0
            )?,
            Ok(())
        );
        pump(a.first(), &f, 0)?;
        assert_eq!(snapshot(a.first(), 0)?.status, Status::Succeeded(42));
        Ok(())
    })
}
#[test]
fn event_and_resolution_errors_preserve_source_lookup_order() -> Result<()> {
    for inline in [0, 20] {
        let host = setup(Settings::default(), Default::default())?;
        let flow = Flow::new(Mode::Event);
        host.run(|app| {
            app.first().send(&flow, 9, 0, inline)?.unwrap();
            let key = snapshot(app.first(), 0)?.nodes[0].key;
            let producer = Principal::from_slice(&[1]);
            for (candidate, expected) in [
                (
                    Key {
                        namespace: key.namespace + 1,
                        execution: 99,
                        ..key
                    },
                    Problem::StaleKey,
                ),
                (
                    Key {
                        execution: 99,
                        version: 99,
                        ..key
                    },
                    Problem::Missing,
                ),
                (Key { node: 99, ..key }, Problem::Missing),
                (Key { visit: 99, ..key }, Problem::Missing),
            ] {
                assert_eq!(
                    app.first()
                        .signal(&flow, candidate, producer, &42u64.to_le_bytes(), 0)?,
                    Err(expected.clone())
                );
                assert_eq!(
                    app.first().resolve(candidate, Known::Ok(42), 0)?,
                    Err(expected.clone())
                );
                assert_eq!(app.first().resume(candidate, 0)?, Err(expected));
            }
            assert_eq!(
                app.first().signal(
                    &flow,
                    Key { version: 99, ..key },
                    producer,
                    &42u64.to_le_bytes(),
                    0
                )?,
                Err(Problem::StaleKey)
            );
            // Resolve/retry check phase before comparing the immutable task key.
            for candidate in [key, Key { version: 99, ..key }] {
                assert_eq!(
                    app.first().resolve(candidate, Known::Ok(42), 0)?,
                    Err(Problem::NotBlocked)
                );
                assert_eq!(app.first().resume(candidate, 0)?, Err(Problem::NotBlocked));
            }
            assert_eq!(
                app.first().signal(
                    &flow,
                    key,
                    Principal::from_slice(&[3]),
                    &42u64.to_le_bytes(),
                    0
                )?,
                Err(Problem::InvalidEvent)
            );
            if inline == 0 {
                assert_eq!(
                    app.first()
                        .signal(&flow, key, producer, &42u64.to_le_bytes(), 0)?,
                    Err(Problem::Pending)
                );
                pump(app.first(), &flow, 0)?;
            }
            app.first()
                .signal(&flow, key, producer, &42u64.to_le_bytes(), 0)?
                .unwrap();
            assert_eq!(
                app.first()
                    .signal(&flow, key, producer, &42u64.to_le_bytes(), 0)?,
                Err(Problem::Missing)
            );
            pump(app.first(), &flow, 0)?;
            assert_eq!(
                app.first()
                    .signal(&flow, key, producer, &42u64.to_le_bytes(), 0)?,
                Err(Problem::Missing)
            );
            Ok(())
        })?;
    }
    Ok(())
}
#[test]
fn bounded_history_and_result_expiry() -> Result<()> {
    let h = setup(
        Settings {
            trace_events: 8,
            result_retention_nanos: 100,
            ..Default::default()
        },
        RuntimeSettings::default(),
    )?;
    let f = Flow::new(Mode::Loop);
    h.run(|a| {
        a.first().send(&f, 30, 0, 2)?.unwrap();
        pump(a.first(), &f, 0)?;
        let history = a.first().history(0, 0, 128)?;
        assert_eq!(history.len(), 8);
        assert!(history[0].sequence > 0);
        pump(a.first(), &f, 99)?;
        assert!(a.first().snapshot(0)?.is_some());
        pump(a.first(), &f, 100)?;
        assert!(a.first().snapshot(0)?.is_none());
        Ok(())
    })
}
#[test]
fn terminal_expiry_does_not_lose_physical_callback_accounting() -> Result<()> {
    let h = setup(
        Settings {
            result_retention_nanos: 1,
            ..Default::default()
        },
        RuntimeSettings::default(),
    )?;
    let f = Flow::new(Mode::Remote);
    h.run(|a| {
        a.first().send(&f, 9, 0, 20)?.unwrap();
        let call = pump(a.first(), &f, 0)?.remove(0);
        a.first().reply(&call, Reply::Ok(1), 0)?;
        pump(a.first(), &f, 0)?;
        pump(a.first(), &f, 1)?;
        assert!(a.first().snapshot(0)?.is_none());
        assert!(a.first().physical_exit(&call)?);
        Ok(())
    })
}

#[test]
fn metrics_count_visits_attempts_and_terminal_executions_without_history() -> Result<()> {
    let h = setup(Settings::default(), RuntimeSettings::default())?;
    let flow = Flow::new(Mode::Linear);
    h.run(|a| {
        a.first().send(&flow, 5, 0, 20)?.unwrap();
        let m = a.runtime().workflow_metrics()?;
        assert_eq!(
            (
                m.admitted,
                m.entered,
                m.completed,
                m.attempts,
                m.succeeded,
                m.failed_executions
            ),
            (1, 3, 3, 1, 1, 0)
        );
        assert!(a.first().history(0, 0, 128)?.is_empty());
        Ok(())
    })
}
#[test]
fn tracing_changes_future_default_without_erasing_existing_execution_history() -> Result<()> {
    let h = setup(Settings::default(), Default::default())?;
    h.run(|a| {
        let f = Flow::new(Mode::Wait);
        a.first().configure_tracing(true)?;
        let first = a.first().send(&f, 100, 0, 20)?.unwrap();
        a.first().configure_tracing(false)?;
        let second = a.first().send(&f, 200, 0, 20)?.unwrap();
        assert!(!a.first().history(first, 0, 128)?.is_empty());
        assert!(a.first().history(second, 0, 128)?.is_empty());
        a.first().set_tracing(second, true, 1)?.unwrap();
        assert_eq!(a.first().tracing(second)?, Some((true, 1)));
        assert_eq!(
            a.first().history(second, 0, 128)?[0].kind,
            EventKind::Restored
        );
        a.first().set_tracing(second, true, 2)?.unwrap();
        assert_eq!(a.first().tracing(second)?, Some((true, 1)));
        Ok(())
    })
}
struct AsyncFlow;
impl Definition for AsyncFlow {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "test.async";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    fn kind(&self, _: u32) -> NodeKind {
        NodeKind::Remote
    }
    fn step(&self, _: u32, _: &u64, _: &Context) -> Step<u64, u32> {
        Step::Handler { next: None }
    }
    fn handler(
        &self,
        _: u32,
        input: u64,
        _: Context,
        sink: ReplySink<u64, u32>,
    ) -> Option<HandlerFuture> {
        Some(Box::pin(async move {
            sink(Reply::Ok(input + 1));
            std::future::pending::<()>().await;
        }))
    }
}
#[test]
fn early_handler_reply_finishes_logical_work_but_retains_physical_slot_until_exit() -> Result<()> {
    let h = setup(Settings::default(), Default::default())?;
    let ticket = h.run(|a| {
        let id = a.first().send(&AsyncFlow, 41, 0, 20)?.unwrap();
        let Run::Handler(ticket) = a.first().run_one(&AsyncFlow, 0)? else {
            panic!("handler launch")
        };
        assert!(a.first().handler_reply(&ticket, Reply::Ok(42), 1)?);
        a.first().run_one(&AsyncFlow, 1)?;
        assert_eq!(snapshot(a.first(), id)?.status, Status::Succeeded(42));
        assert_eq!(a.runtime().stats()?.physical_calls, 1);
        assert_eq!(a.runtime().stats()?.logical_calls, 0);
        a.first().run_one(&AsyncFlow, 3_600_000_000_001)?;
        assert!(a.first().snapshot(id)?.is_none());
        assert!(a.first().handler_exit(&ticket)?);
        assert!(!a.first().handler_exit(&ticket)?);
        assert_eq!(a.runtime().stats()?.physical_calls, 0);
        Ok(ticket)
    })?;
    assert_eq!(ticket.context.attempt, 1);
    Ok(())
}

struct CatchFlow;
impl Definition for CatchFlow {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "test.catch";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    const DATA_BYTES: Option<fn(&u64) -> usize> = Some(|value| *value as usize);
    fn kind(&self, node: u32) -> NodeKind {
        if node == 0 {
            NodeKind::Local
        } else {
            NodeKind::Control
        }
    }
    fn step(&self, node: u32, input: &u64, _: &Context) -> Step<u64, u32> {
        if node == 0 {
            Step::Local {
                reply: Known::Err(7),
                next: None,
            }
        } else {
            Step::Succeed(*input)
        }
    }
    fn catch(&self, node: u32, input: &u64, _: &Failure<u32>) -> Option<(u32, u64)> {
        (node == 0).then_some((1, *input + 1))
    }
}

#[test]
fn oversized_catch_finishes_the_failed_visit_once() -> Result<()> {
    let h = setup(custom_settings(1, 4), Default::default())?;
    h.run(|app| {
        let engine = app.first();
        let id = engine.send(&CatchFlow, 1, 0, 32)?.unwrap();
        assert_eq!(
            engine.snapshot(id)?.unwrap().status,
            Status::Failed(Failure::Capacity)
        );
        assert_eq!(engine.pending()?, 0);
        let m = app.runtime().workflow_metrics()?;
        assert_eq!(
            (m.entered, m.failed, m.completed, m.failed_executions),
            (1, 1, 0, 1)
        );
        Ok(())
    })
}

#[test]
fn caught_failure_counts_failed_visit_once_and_successful_recovery_separately() -> Result<()> {
    let h = setup(Settings::default(), Default::default())?;
    h.run(|a| {
        a.first().send(&CatchFlow, 1, 0, 32)?.unwrap();
        let m = a.runtime().workflow_metrics()?;
        assert_eq!(
            (
                m.entered,
                m.completed,
                m.failed,
                m.attempts,
                m.succeeded,
                m.failed_executions
            ),
            (2, 1, 1, 1, 1, 0)
        );
        Ok(())
    })
}
#[test]
fn execution_pages_use_inclusive_continuation_without_duplicates() -> Result<()> {
    let h = setup(Settings::default(), Default::default())?;
    h.run(|a| {
        for n in 0..5 {
            a.first()
                .send(&Flow::new(Mode::Wait), 100 + n, 0, 32)?
                .unwrap();
        }
        let first = a.first().execution_page(None, 2)?;
        assert_eq!(
            first.entries.iter().map(|e| e.id).collect::<Vec<_>>(),
            vec![0, 1]
        );
        assert_eq!(first.next_from, Some(2));
        let second = a.first().execution_page(first.next_from, 2)?;
        assert_eq!(
            second.entries.iter().map(|e| e.id).collect::<Vec<_>>(),
            vec![2, 3]
        );
        let last = a.first().execution_page(second.next_from, 2)?;
        assert_eq!(
            last.entries.iter().map(|e| e.id).collect::<Vec<_>>(),
            vec![4]
        );
        assert_eq!(last.next_from, None);
        Ok(())
    })
}
#[test]
fn ready_event_rejects_wrong_producer_before_returning_pending() -> Result<()> {
    let h = setup(Settings::default(), Default::default())?;
    h.run(|a| {
        let f = Flow::new(Mode::Event);
        a.first().send(&f, 7, 0, 0)?.unwrap();
        let key = snapshot(a.first(), 0)?.nodes[0].key;
        assert_eq!(
            a.first()
                .signal(&f, key, Principal::from_slice(&[2]), &7u64.to_le_bytes(), 0)?,
            Err(Problem::InvalidEvent)
        );
        assert_eq!(
            a.first()
                .signal(&f, key, Principal::from_slice(&[1]), &7u64.to_le_bytes(), 0)?,
            Err(Problem::Pending)
        );
        Ok(())
    })
}

struct Signed<const HASH: u8>(Flow);
impl<const HASH: u8> Definition for Signed<HASH> {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "tests.signed";
    const VERSION: u32 = 1;
    const SIGNATURE: Option<[u8; 32]> = Some([HASH; 32]);
    const START: u32 = 0;
    fn kind(&self, node: u32) -> NodeKind {
        self.0.kind(node)
    }
    fn step(&self, node: u32, data: &u64, context: &Context) -> Step<u64, u32> {
        match self.0.step(node, data, context) {
            Step::Remote { mut request, next } => {
                request.transport = Transport::Reactor;
                Step::Remote { request, next }
            }
            result => result,
        }
    }
    fn policy(&self, node: u32) -> TaskPolicy {
        self.0.policy(node)
    }
    fn event_source(&self, node: u32, input: &u64) -> Option<Principal> {
        self.0.event_source(node, input)
    }
    fn event(&self, node: u32, input: &u64, producer: Principal, bytes: &[u8]) -> Option<u64> {
        self.0.event(node, input, producer, bytes)
    }
}

#[test]
fn resolving_an_addressed_call_retires_its_late_reply() -> Result<()> {
    use cdk_rsx_reactor::{
        self as reactor,
        wire::{Batch, Frame, Payload, Segment},
    };
    let h = setup(Default::default(), Default::default())?;
    let f = Signed::<1>(Flow::new(Mode::Remote));
    h.run(|a| {
        let me = Principal::from_slice(&[2]);
        let peer = Principal::from_slice(&[1]);
        let indexes = reactor::new_runtime_memory(a.scope, me, 1)?;
        let state = reactor::new_reactor_memory(a.scope, Default::default())?;
        let runtime = reactor::Runtime::bind(
            a.scope,
            indexes.reference(),
            me,
            1,
            a.runtime().scheduler().clone(),
        )?;
        let service =
            reactor::Reactor::bind(a.scope, state.reference(), Default::default(), runtime)?;
        let r = service.view(a.scope);
        r.add_peer(peer, 0)?;
        a.engines.first.bind_coordinated(
            service.clone(),
            std::rc::Rc::new(|_| panic!("retired address woke")),
            |_| 1,
        )?;
        let id = a.first().send(&f, 7, 0, 8)?.unwrap();
        pump(a.first(), &f, 1_000_000)?;
        let node = &snapshot(a.first(), id)?.nodes[0];
        let address = node.external.unwrap();
        assert_eq!(
            a.first().resolve(node.key, Known::Ok(8), 1_000_000)?,
            Err(Problem::PendingAddress)
        );
        a.first()
            .resolve_reactor(&r, node.key, Known::Ok(8), 1_000_000)?
            .unwrap();
        pump(a.first(), &f, 1_000_000)?;
        let batch = Batch {
            version: 1,
            segments: vec![Segment {
                priority: reactor::Priority::Control,
                frames: vec![Frame {
                    sequence: 1,
                    required_reader: 1,
                    payload: Payload::Response {
                        id: address.id,
                        route: "effect".into(),
                        outcome: reactor::Outcome::Reply(vec![9]),
                    },
                }],
            }],
        };
        r.receive(peer, (&batch).into(), 1_000_001, || 0)?;
        assert!(r.process_one(
            reactor::Priority::Control,
            1_000_001,
            |_, _, _| unreachable!()
        )?);
        assert_eq!(r.stats()?.completions, 0);
        assert_eq!(snapshot(a.first(), id)?.status, Status::Succeeded(8));
        Ok(())
    })
}

#[test]
fn retry_execution_rejects_unresolved_address_and_forget_rejects_active_work() -> Result<()> {
    let h = setup(Settings::default(), RuntimeSettings::default())?;
    let f = Signed::<1>(Flow::new(Mode::Remote));
    h.run(|a| {
        a.first().send(&f, 7, 0, 8)?.unwrap();
        let ticket = pump(a.first(), &f, 0)?.remove(0);
        a.first()
            .attach_address(
                &ticket,
                ExternalAddress {
                    canister: Principal::anonymous(),
                    id: 42,
                },
            )?
            .unwrap();
        pump(a.first(), &f, 1_000_000)?;
        assert!(matches!(
            snapshot(a.first(), 0)?.nodes[0].phase,
            Phase::Blocked(_)
        ));
        assert_eq!(
            a.first().retry_execution(0, 1_000_000)?,
            Err(Problem::Pending)
        );
        assert_eq!(a.first().forget_execution(0)?, Err(Problem::Pending));
        assert_eq!(a.first().retry_execution(999, 0)?, Err(Problem::Missing));
        Ok(())
    })
}

#[test]
fn history_cursor_and_metadata_remain_exact_after_ring_wrap() -> Result<()> {
    let h = setup(
        Settings {
            trace_events: 4,
            ..Default::default()
        },
        RuntimeSettings::default(),
    )?;
    let flow = Flow::new(Mode::Loop);
    h.run(|a| {
        a.first().send(&flow, 8, 0, 64)?.unwrap();
        Ok(())
    })?;
    h.run(|a| {
        let meta = a.first().history_metadata(0)?;
        assert_eq!(meta.retained, 4);
        assert!(meta.first_sequence > 0);
        assert_eq!(meta.next_sequence - meta.first_sequence, 4);
        let page = a.first().history(0, meta.first_sequence + 2, 1)?;
        assert_eq!(page.len(), 1);
        assert_eq!(page[0].sequence, meta.first_sequence + 2);
        assert!(a.first().history(0, u64::MAX, 10)?.is_empty());
        Ok(())
    })
}

struct BranchRetries;
impl Definition for BranchRetries {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "test.retry_branches";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    fn kind(&self, n: u32) -> NodeKind {
        if n == 1 || n == 2 {
            NodeKind::Remote
        } else {
            NodeKind::Control
        }
    }
    fn policy(&self, n: u32) -> TaskPolicy {
        TaskPolicy {
            safety: if n == 1 {
                Safety::Idempotent
            } else {
                Safety::Reconcile
            },
            ..Default::default()
        }
    }
    fn step(&self, n: u32, input: &u64, context: &Context) -> Step<u64, u32> {
        if n == 0 {
            Step::Parallel {
                branches: vec![(1, 10), (2, 20)],
                next: None,
            }
        } else {
            let Step::Remote { request, .. } = Flow::new(Mode::Remote).step(0, input, context)
            else {
                unreachable!()
            };
            Step::Remote {
                request,
                next: None,
            }
        }
    }
    fn join(&self, _: u32, _: &u64, values: &[u64]) -> u64 {
        values.iter().sum()
    }
}
#[test]
fn retry_execution_preflights_all_branches_before_any_resume() -> Result<()> {
    let h = setup(Settings::default(), RuntimeSettings::default())?;
    h.run(|a| {
        a.first().send(&BranchRetries, 0, 0, 32)?.unwrap();
        let tickets = pump(a.first(), &BranchRetries, 0)?;
        assert_eq!(tickets.len(), 2);
        for ticket in &tickets {
            a.first().reply(ticket, Reply::Unknown, 1)?;
            a.first().physical_exit(ticket)?;
        }
        pump(a.first(), &BranchRetries, 1)?;
        assert_eq!(a.first().retry_execution(0, 2)?, Err(Problem::UnsafeRetry));
        let saved = snapshot(a.first(), 0)?;
        assert_eq!(
            saved
                .nodes
                .iter()
                .filter(|n| matches!(n.phase, Phase::Blocked(_)))
                .count(),
            2
        );
        assert!(!a.first().has_ready()?);
        a.first()
            .resolve(tickets[1].context.key, Known::Ok(20), 3)?
            .unwrap();
        pump(a.first(), &BranchRetries, 3)?;
        a.first().retry_execution(0, 4)?.unwrap();
        let next = pump(a.first(), &BranchRetries, 4)?.remove(0);
        assert_eq!(next.context.key, tickets[0].context.key);
        assert_eq!(next.context.attempt, 2);
        a.first().reply(&next, Reply::Ok(10), 5)?;
        a.first().physical_exit(&next)?;
        pump(a.first(), &BranchRetries, 5)?;
        assert_eq!(snapshot(a.first(), 0)?.status, Status::Succeeded(30));
        Ok(())
    })
}

#[test]
fn prepared_call_starts_before_a_sustained_admission_backlog() -> Result<()> {
    let host = setup(Settings::default(), RuntimeSettings::default())?;
    let flow = Flow::new(Mode::Remote);
    host.run(|app| {
        let prepared = app.first().send(&flow, 77, 0, 20)?.unwrap();
        let key = snapshot(app.first(), prepared)?.nodes[0]
            .operation_key
            .unwrap();
        for input in 0..32 {
            app.first().send(&flow, input, 0, 0)?.unwrap();
        }
        let Run::Call(ticket) = app.first().run_one(&flow, 0)? else {
            panic!("free launch capacity must take precedence over local-ready admissions");
        };
        assert_eq!(ticket.context.key, key);
        assert_eq!(ticket.context.attempt, 1);
        assert_eq!(ticket.request.args(), &77u64.to_le_bytes());
        assert_eq!(flow.prepare.get(), 1, "do not reprepare the saved effect");
        assert_eq!(snapshot(app.first(), 1)?.nodes[0].phase, Phase::Ready);
        Ok(())
    })
}

#[test]
fn unavailable_logical_capacity_does_not_block_local_progress() -> Result<()> {
    // Exercise both the engine-local and shared-runtime launch limits.
    for local_limit in [true, false] {
        let host = setup(
            Settings {
                max_concurrent: if local_limit { 1 } else { 10 },
                ..Settings::default()
            },
            RuntimeSettings {
                max_concurrent: if local_limit { 10 } else { 1 },
                ..Default::default()
            },
        )?;
        let flow = Flow::new(Mode::Remote);
        host.run(|app| {
            app.first().send(&flow, 10, 0, 20)?.unwrap();
            assert!(matches!(app.first().run_one(&flow, 0)?, Run::Call(_)));
            let blocked = app.first().send(&flow, 20, 0, 20)?.unwrap();
            let ready = app.first().send(&flow, 30, 0, 0)?.unwrap();
            assert!(matches!(app.first().run_one(&flow, 0)?, Run::Progress));
            assert_eq!(
                snapshot(app.first(), blocked)?.nodes[0].phase,
                Phase::QueuedCall
            );
            assert_eq!(
                snapshot(app.first(), ready)?.nodes[0].phase,
                Phase::QueuedCall
            );
            assert_eq!(app.runtime().stats()?.logical_calls, 1);
            assert_eq!(flow.prepare.get(), 3);
            Ok(())
        })?;
    }
    Ok(())
}

struct MixedTransport(Flow);
impl Definition for MixedTransport {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "tests.mixed-transport";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    fn kind(&self, node: u32) -> NodeKind {
        self.0.kind(node)
    }
    fn policy(&self, node: u32) -> TaskPolicy {
        self.0.policy(node)
    }
    fn step(&self, node: u32, data: &u64, context: &Context) -> Step<u64, u32> {
        match self.0.step(node, data, context) {
            Step::Remote { mut request, next } => {
                if data % 2 == 1 {
                    request.transport = Transport::Reactor;
                }
                Step::Remote { request, next }
            }
            other => other,
        }
    }
}

#[test]
fn eligible_native_and_reactor_lanes_alternate_ahead_of_ready_work() -> Result<()> {
    let host = setup(Settings::default(), RuntimeSettings::default())?;
    let flow = MixedTransport(Flow::new(Mode::Remote));
    host.run(|app| {
        // Enqueue each lane contiguously: fairness must come from selection,
        // rather than an accidentally alternating admission order.
        for input in [10, 12, 11, 13] {
            app.first().send(&flow, input, 0, 20)?.unwrap();
        }
        let ready = app.first().send(&flow, 99, 0, 0)?.unwrap();
        for (input, transport) in [
            // Existing constructors prefer coordinated work initially.
            (11u64, Transport::Reactor),
            (10, Transport::NativeUpdate),
            (13, Transport::Reactor),
            (12, Transport::NativeUpdate),
        ] {
            let Run::Call(ticket) = app.first().run_one(&flow, 0)? else {
                panic!("eligible lane was starved");
            };
            assert_eq!(ticket.request.transport(), transport);
            assert_eq!(ticket.request.args(), &input.to_le_bytes());
            assert_eq!(ticket.context.attempt, 1);
        }
        assert_eq!(snapshot(app.first(), ready)?.nodes[0].phase, Phase::Ready);
        assert_eq!(flow.0.prepare.get(), 4);
        assert_eq!(app.runtime().stats()?.logical_calls, 4);
        assert_eq!(app.runtime().stats()?.physical_calls, 2);
        Ok(())
    })
}

#[test]
fn native_physical_limit_does_not_block_reactor_launch_or_local_work() -> Result<()> {
    let host = setup(
        Settings::default(),
        RuntimeSettings {
            max_physical: 1,
            ..Default::default()
        },
    )?;
    let flow = MixedTransport(Flow::new(Mode::Remote));
    host.run(|app| {
        app.first().send(&flow, 10, 0, 20)?.unwrap();
        assert!(matches!(app.first().run_one(&flow, 0)?, Run::Call(_)));
        let native = app.first().send(&flow, 12, 0, 20)?.unwrap();
        app.first().send(&flow, 11, 0, 20)?.unwrap();
        let ready = app.first().send(&flow, 14, 0, 0)?.unwrap();
        let Run::Call(ticket) = app.first().run_one(&flow, 0)? else {
            panic!("Reactor lane has independent physical eligibility");
        };
        assert_eq!(ticket.request.transport(), Transport::Reactor);
        assert!(matches!(app.first().run_one(&flow, 0)?, Run::Progress));
        assert_eq!(
            snapshot(app.first(), ready)?.nodes[0].phase,
            Phase::QueuedCall
        );
        assert_eq!(
            snapshot(app.first(), native)?.nodes[0].phase,
            Phase::QueuedCall
        );
        assert_eq!(app.runtime().stats()?.physical_calls, 1);
        Ok(())
    })
}

#[test]
fn due_timeout_still_precedes_prepared_calls_and_ready_work() -> Result<()> {
    let host = setup(Settings::default(), RuntimeSettings::default())?;
    let flow = Flow::new(Mode::Remote);
    host.run(|app| {
        let active = app.first().send(&flow, 10, 0, 20)?.unwrap();
        let Run::Call(ticket) = app.first().run_one(&flow, 0)? else {
            panic!("initial launch");
        };
        let queued = app.first().send(&flow, 20, 0, 20)?.unwrap();
        app.first().send(&flow, 30, 0, 0)?.unwrap();
        assert!(matches!(
            app.first().run_one(&flow, 1_000_000)?,
            Run::Progress
        ));
        assert_eq!(
            snapshot(app.first(), active)?.nodes[0].phase,
            Phase::Received
        );
        assert_eq!(
            snapshot(app.first(), queued)?.nodes[0].phase,
            Phase::QueuedCall
        );
        assert_eq!(app.runtime().stats()?.logical_calls, 0);
        assert_eq!(app.runtime().stats()?.physical_calls, 1);
        assert!(app.first().physical_exit(&ticket)?);
        Ok(())
    })
}

#[test]
fn other_engine_occupies_shared_capacity_without_blocking_local_progress() -> Result<()> {
    let host = setup(
        Settings::default(),
        RuntimeSettings {
            max_concurrent: 1,
            ..Default::default()
        },
    )?;
    let flow = Flow::new(Mode::Remote);
    host.run(|app| {
        app.second().send(&flow, 10, 0, 20)?.unwrap();
        let Run::Call(other) = app.second().run_one(&flow, 0)? else {
            panic!("second launch")
        };
        let queued = app.first().send(&flow, 20, 0, 20)?.unwrap();
        let original_key = snapshot(app.first(), queued)?.nodes[0]
            .operation_key
            .unwrap();
        let local = app.first().send(&flow, 30, 0, 0)?.unwrap();
        assert!(matches!(app.first().run_one(&flow, 0)?, Run::Progress));
        assert_eq!(
            snapshot(app.first(), local)?.nodes[0].phase,
            Phase::QueuedCall
        );
        assert_eq!(app.runtime().stats()?.logical_calls, 1);
        assert!(app.second().reply(&other, Reply::Ok(10), 0)?);
        assert!(app.second().physical_exit(&other)?);
        let Run::Call(ticket) = app.first().run_one(&flow, 0)? else {
            panic!("shared capacity released")
        };
        assert_eq!(ticket.context.key, original_key);
        assert_eq!(ticket.request.args(), &20u64.to_le_bytes());
        assert_eq!(ticket.context.attempt, 1);
        Ok(())
    })
}

#[test]
fn engine_physical_ceiling_still_allows_reactor_and_local_work() -> Result<()> {
    let host = setup(
        Settings {
            max_concurrent: 1,
            ..Default::default()
        },
        RuntimeSettings::default(),
    )?;
    let flow = MixedTransport(Flow::new(Mode::Remote));
    host.run(|app| {
        for round in 0..4 {
            let now = round * 1_000_000;
            app.first().send(&flow, 10 + round * 2, now, 20)?.unwrap();
            assert!(matches!(app.first().run_one(&flow, now)?, Run::Call(_)));
            // Timeout only frees the logical slot; the four callbacks remain physical.
            assert!(matches!(
                app.first().run_one(&flow, now + 1_000_000)?,
                Run::Progress
            ));
            assert!(pump(app.first(), &flow, now + 1_000_000)?.is_empty());
        }
        assert_eq!(app.first().physical_calls()?, 4);
        assert_eq!(app.runtime().stats()?.logical_calls, 0);
        let native = app.first().send(&flow, 20, 4_000_000, 20)?.unwrap();
        app.first().send(&flow, 21, 4_000_000, 20)?.unwrap();
        let ready = app.first().send(&flow, 22, 4_000_000, 0)?.unwrap();
        let Run::Call(ticket) = app.first().run_one(&flow, 4_000_000)? else {
            panic!("Reactor independent of native physical ceiling")
        };
        assert_eq!(ticket.request.transport(), Transport::Reactor);
        assert!(matches!(
            app.first().run_one(&flow, 4_000_000)?,
            Run::Progress
        ));
        assert_eq!(
            snapshot(app.first(), native)?.nodes[0].phase,
            Phase::QueuedCall
        );
        assert_eq!(
            snapshot(app.first(), ready)?.nodes[0].phase,
            Phase::QueuedCall
        );
        assert_eq!(app.runtime().stats()?.physical_calls, 4);
        Ok(())
    })
}

#[test]
fn alternation_survives_continuously_replenished_local_ready_work() -> Result<()> {
    let host = setup(
        Settings {
            max_concurrent: 30,
            ..Default::default()
        },
        RuntimeSettings {
            max_concurrent: 30,
            ..Default::default()
        },
    )?;
    let flow = MixedTransport(Flow::new(Mode::Remote));
    host.run(|app| {
        for input in (0..24).step_by(2).chain((1..24).step_by(2)) {
            app.first().send(&flow, input, 0, 20)?.unwrap();
        }
        for turn in 0u64..24 {
            let expected = turn ^ 1; // Existing initial preference is Reactor.
            let waiting = app.first().send(&flow, 100 + expected, 0, 0)?.unwrap();
            let Run::Call(ticket) = app.first().run_one(&flow, 0)? else {
                panic!("prepared lane starved at {expected}")
            };
            assert_eq!(ticket.request.args(), &expected.to_le_bytes());
            assert_eq!(snapshot(app.first(), waiting)?.nodes[0].phase, Phase::Ready);
        }
        assert_eq!(flow.0.prepare.get(), 24);
        assert_eq!(app.runtime().stats()?.logical_calls, 24);
        assert_eq!(app.runtime().stats()?.physical_calls, 12);
        Ok(())
    })
}

struct ReenterReady<'a> {
    nested: Box<dyn Fn() + 'a>,
}
impl Definition for ReenterReady<'_> {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "tests.reenter-ready";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    fn step(&self, _: u32, input: &u64, _: &Context) -> Step<u64, u32> {
        (self.nested)();
        Step::Succeed(*input)
    }
}
#[test]
fn inline_admission_reentry_uses_an_independent_pending_fifo() -> Result<()> {
    let h = setup(Settings::default(), RuntimeSettings::default())?;
    let nested = Flow::new(Mode::Linear);
    h.run(|a| {
        let nested_id = std::cell::Cell::new(None);
        let outer = ReenterReady {
            nested: Box::new(|| {
                nested_id.set(Some(a.first().send(&nested, 5, 0, 20).unwrap().unwrap()));
            }),
        };
        let outer_id = a.first().send(&outer, 99, 0, 20)?.unwrap();
        assert_eq!(snapshot(a.first(), outer_id)?.status, Status::Succeeded(99));
        let nested_id = nested_id.get().unwrap();
        // The shared scheduler defers a nested prefix while the outer one pumps.
        assert_eq!(snapshot(a.first(), nested_id)?.status, Status::Running);
        assert_eq!(nested.local.get(), 0);
        pump(a.first(), &nested, 0)?;
        assert_eq!(snapshot(a.first(), nested_id)?.status, Status::Succeeded(7));
        assert_eq!(a.runtime().stats()?.pending, 0);
        assert_eq!(nested.local.get(), 1);
        Ok(())
    })
}

struct ReplyObserver<'a> {
    reply: Box<dyn Fn(&Context) -> Reply<u64, u32> + 'a>,
}
impl Definition for ReplyObserver<'_> {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "tests.flow";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    fn step(&self, _: u32, _: &u64, _: &Context) -> Step<u64, u32> {
        unreachable!("reply observer is not a runnable graph")
    }
    fn reply(&self, _: u32, _: &u64, _: &[u8], context: &Context) -> Reply<u64, u32> {
        (self.reply)(context)
    }
}

#[test]
fn reply_mapper_reads_original_calling_node_and_reenters_admission_before_commit() -> Result<()> {
    let h = setup(Settings::default(), RuntimeSettings::default())?;
    let remote = Flow::new(Mode::Remote);
    let nested = Flow::new(Mode::Linear);
    h.run(|app| {
        app.first().configure_tracing(true)?;
        let id = app.first().send(&remote, 9, 0, 20)?.unwrap();
        let ticket = pump(app.first(), &remote, 0)?.remove(0);
        let before_node = snapshot(app.first(), id)?;
        let original_request = before_node.nodes[0].request.clone();
        let before = format!("{before_node:?}");
        let nested_id = Cell::new(None);
        let mapper = ReplyObserver {
            reply: Box::new(|context| {
                assert_eq!(context.key, ticket.context.key);
                assert_eq!(format!("{:?}", snapshot(app.first(), id).unwrap()), before);
                assert_eq!(app.runtime().stats().unwrap().logical_calls, 1);
                nested_id.set(Some(app.first().send(&nested, 5, 1, 20).unwrap().unwrap()));
                Reply::Ok(42)
            }),
        };
        assert!(app.first().receive(&mapper, &ticket, &[], 1)?);
        assert_eq!(
            snapshot(app.first(), nested_id.get().unwrap())?.status,
            Status::Succeeded(7)
        );
        let received = snapshot(app.first(), id)?;
        assert_eq!(received.nodes[0].phase, Phase::Received);
        assert!(received.nodes[0].confirmed_success);
        assert_eq!(received.nodes[0].request, original_request);
        assert_eq!(app.runtime().stats()?.logical_calls, 0);
        assert_eq!(app.runtime().stats()?.physical_calls, 1);
        assert!(app.first().physical_exit(&ticket)?);
        pump(app.first(), &remote, 1)?;
        assert_eq!(snapshot(app.first(), id)?.status, Status::Succeeded(42));
        assert_eq!(app.runtime().stats()?.pending, 0);
        Ok(())
    })
}

#[test]
fn fenced_attempt_can_run_a_mapper_before_its_result_is_discarded() -> Result<()> {
    for effectful in [false, true] {
        let h = setup(Settings::default(), RuntimeSettings::default())?;
        let mut f = Flow::new(Mode::Remote);
        f.retries = 1;
        let now = 2_000_000;
        let old = h.run(|app| {
            app.first().send(&f, 9, 0, 20)?.unwrap();
            let first = pump(app.first(), &f, 0)?.remove(0);
            pump(app.first(), &f, 1_000_000)?;
            let second = pump(app.first(), &f, now)?.remove(0);
            assert_eq!(first.context.key, second.context.key);
            assert_eq!(first.request, second.request);
            assert_eq!(app.runtime().stats()?.physical_calls, 2);
            let winner = ReplyObserver {
                reply: Box::new(|context| {
                    assert_eq!(context.attempt, 2);
                    Reply::Resolved(Known::Ok(77))
                }),
            };
            assert!(app.first().receive(&winner, &second, &[], now)?);
            assert!(app.first().physical_exit(&second)?);
            Ok(first)
        })?;
        // The task still exists until consumption. Even though callback
        // capture is fenced, mapping runs in a new write scope first.
        let mapped = Cell::new(0);
        h.run(|app| {
            let before = snapshot(app.first(), 0)?;
            assert_eq!(before.nodes[0].phase, Phase::Received);
            assert!(before.nodes[0].confirmed_success);
            let loser = ReplyObserver {
                reply: Box::new(|context| {
                    assert_eq!(context.attempt, 1);
                    mapped.set(mapped.get() + 1);
                    if effectful {
                        assert_eq!(
                            app.second()
                                .send(&Flow::new(Mode::Local), 10, now, 20)
                                .unwrap(),
                            Ok(0)
                        );
                    }
                    Reply::Ok(42)
                }),
            };
            assert!(!app.first().receive(&loser, &old, &[], now)?);
            assert_eq!(mapped.get(), 1);
            assert_eq!(app.runtime().stats()?.logical_calls, 0);
            assert_eq!(app.runtime().stats()?.physical_calls, 1);
            assert!(app.first().physical_exit(&old)?);
            assert!(!app.first().physical_exit(&old)?);
            Ok(())
        })?;
        h.run(|app| {
            if effectful {
                assert_eq!(snapshot(app.second(), 0)?.status, Status::Succeeded(11));
            } else {
                assert!(app.second().snapshot(0)?.is_none());
            }
            assert!(pump(app.first(), &f, now)?.is_empty());
            assert_eq!(snapshot(app.first(), 0)?.status, Status::Succeeded(77));
            let stats = app.runtime().stats()?;
            assert_eq!(
                (stats.pending, stats.logical_calls, stats.physical_calls),
                (0, 0, 0)
            );
            let scheduler = app.engines.runtime.scheduler().stats();
            assert_eq!((scheduler.permits, scheduler.callback_units), (0, 0));
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn reply_mapper_reentrant_resolution_is_revalidated_before_outer_capture() -> Result<()> {
    let h = setup(Settings::default(), RuntimeSettings::default())?;
    let remote = Flow::new(Mode::Remote);
    h.run(|app| {
        let id = app.first().send(&remote, 9, 0, 20)?.unwrap();
        let ticket = pump(app.first(), &remote, 0)?.remove(0);
        let mapper = ReplyObserver {
            reply: Box::new(|_| {
                assert!(
                    app.first()
                        .reply(&ticket, Reply::Resolved(Known::Ok(77)), 1)
                        .unwrap()
                );
                Reply::Ok(42)
            }),
        };
        assert!(!app.first().receive(&mapper, &ticket, &[], 1)?);
        assert_eq!(app.runtime().stats()?.logical_calls, 0);
        assert!(app.first().physical_exit(&ticket)?);
        pump(app.first(), &remote, 1)?;
        assert_eq!(snapshot(app.first(), id)?.status, Status::Succeeded(77));
        assert_eq!(app.runtime().stats()?.pending, 0);
        Ok(())
    })
}

#[test]
fn replacing_a_queued_negative_reply_publishes_one_ready_item_and_keeps_trace_order() -> Result<()>
{
    let h = setup(Settings::default(), RuntimeSettings::default())?;
    let f = Flow::new(Mode::Remote);
    h.run(|a| {
        a.first().configure_tracing(true)?;
        let id = a.first().send(&f, 9, 0, 20)?.unwrap();
        let ticket = pump(a.first(), &f, 0)?.remove(0);
        assert!(a.first().reply(&ticket, Reply::Err(7), 1)?);
        assert!(a.first().reply(&ticket, Reply::Ok(42), 2)?);
        assert!(!a.first().reply(&ticket, Reply::Ok(99), 3)?);
        assert_eq!(snapshot(a.first(), id)?.nodes[0].phase, Phase::Received);
        let received = a
            .first()
            .history(id, 0, 128)?
            .into_iter()
            .filter(|event| event.kind == EventKind::Received)
            .map(|event| event.at)
            .collect::<Vec<_>>();
        assert_eq!(received, vec![1, 2]);
        assert_eq!(a.runtime().stats()?.logical_calls, 0);
        assert_eq!(a.runtime().stats()?.physical_calls, 1);
        assert!(matches!(a.first().run_one(&f, 3)?, Run::Progress));
        assert_eq!(snapshot(a.first(), id)?.status, Status::Running);
        assert_eq!(snapshot(a.first(), id)?.nodes[0].phase, Phase::Ready);
        assert!(matches!(a.first().run_one(&f, 3)?, Run::Progress));
        assert_eq!(snapshot(a.first(), id)?.status, Status::Succeeded(42));
        assert!(matches!(a.first().run_one(&f, 3)?, Run::Idle));
        assert!(a.first().physical_exit(&ticket)?);
        assert!(!a.first().physical_exit(&ticket)?);
        assert_eq!(a.runtime().stats()?.physical_calls, 0);
        Ok(())
    })
}

#[test]
fn native_service_rebind_preserves_terminal_state_cumulative_metrics_and_tracing_default()
-> Result<()> {
    let h = setup(Settings::default(), RuntimeSettings::default())?;
    let flow = Flow::new(Mode::Linear);
    let (saved, metrics) = h.run(|app| {
        app.first().configure_tracing(true)?;
        let id = app.first().send(&flow, 7, 0, 20)?.unwrap();
        assert_eq!(app.runtime().stats()?.pending, 0);
        Ok((
            snapshot(app.first(), id)?,
            app.runtime().workflow_metrics()?,
        ))
    })?;
    let rebound = Harness {
        engines: h
            .engines
            .reopen(Settings::default(), RuntimeSettings::default())?,
    };
    rebound.run(|app| {
        let current = snapshot(app.first(), saved.id)?;
        assert_eq!(current.input, saved.input);
        assert_eq!(current.status, saved.status);
        assert_eq!(current.created_at, saved.created_at);
        assert_eq!(current.finished_at, saved.finished_at);
        assert_eq!(current.expires_at, saved.expires_at);
        assert_eq!(app.runtime().workflow_metrics()?, metrics);
        assert_eq!(app.runtime().stats()?.pending, 0);
        assert_eq!(app.runtime().stats()?.logical_calls, 0);
        assert_eq!(app.runtime().stats()?.physical_calls, 0);
        let id = app
            .first()
            .send(&Flow::new(Mode::Wait), 100, 1, 20)?
            .unwrap();
        assert!(
            !app.first().history(id, 0, 128)?.is_empty(),
            "persisted tracing override must survive service reconstruction"
        );
        Ok(())
    })
}

#[test]
fn oversized_control_output_releases_admission() -> Result<()> {
    struct Repack;
    impl Definition for Repack {
        type Data = u64;
        type Error = u32;
        const ID: &'static str = "tests.repack";
        const VERSION: u32 = 1;
        const START: u32 = 0;
        const DATA_BYTES: Option<fn(&u64) -> usize> = Some(|n| *n as usize);
        fn kind(&self, _: u32) -> NodeKind {
            NodeKind::Control
        }
        fn step(&self, _: u32, n: &u64, _: &Context) -> Step<u64, u32> {
            Step::Wait {
                until: 10,
                next: None,
                data: n + 1,
            }
        }
    }
    let host = setup(
        Settings {
            max_pending: 1,
            max_data_bytes: 512,
            ..Default::default()
        },
        RuntimeSettings::default(),
    )?;
    host.run(|app| {
        let engine = app.first();
        let id = engine.send(&Repack, 512, 0, 1)?.unwrap();
        assert_eq!(
            snapshot(app.first(), id)?.status,
            Status::Failed(Failure::Capacity)
        );
        assert_eq!(app.runtime().stats()?.pending, 0);
        let id = engine.send(&Repack, 511, 0, 1)?.unwrap();
        pump(app.first(), &Repack, 10)?;
        assert_eq!(snapshot(app.first(), id)?.status, Status::Succeeded(512));
        Ok(())
    })
}

#[test]
fn late_retry_honors_saved_failure_without_another_dispatch() -> Result<()> {
    let expiry = 2_000_000;
    for queued in [false, true] {
        for exhausted in [Exhausted::Fail, Exhausted::Pause] {
            let host = setup(Settings::default(), RuntimeSettings::default())?;
            let mut f = Flow::new(Mode::Remote);
            f.until = Some(expiry);
            f.retries = 1;
            f.exhausted = exhausted;
            host.run(|a| {
                let engine = a.first();
                let id = engine.send(&f, 9, 0, 1)?.unwrap();
                let first = pump(a.first(), &f, 0)?.remove(0);
                assert!(engine.reply(&first, Reply::Err(7), 0)?);
                assert!(engine.physical_exit(&first)?);
                assert!(pump(a.first(), &f, 0)?.is_empty());
                if queued {
                    for _ in 0..2 {
                        assert!(matches!(engine.run_one(&f, 1_000_000)?, Run::Progress));
                    }
                    assert_eq!(snapshot(a.first(), id)?.nodes[0].phase, Phase::QueuedCall);
                }
                assert!(pump(a.first(), &f, expiry)?.is_empty());
                if exhausted == Exhausted::Pause {
                    let node = &snapshot(a.first(), id)?.nodes[0];
                    assert_eq!(node.phase, Phase::Blocked(BlockReason::RetryExhausted));
                    assert_eq!(engine.resolve(node.key, Known::Err(7), expiry)?, Ok(()));
                    assert!(pump(a.first(), &f, expiry)?.is_empty());
                }
                assert_eq!(
                    snapshot(a.first(), id)?.status,
                    Status::Failed(Failure::App(7))
                );
                assert_eq!(a.runtime().stats()?, Default::default());
                Ok(())
            })?;
        }
    }
    Ok(())
}
