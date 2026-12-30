//! Source-derived native heap protocol and scheduler regression tests.
use super::*;
use crate::Result;
use crate::wire::*;
use cdk_rsx::Principal;
use cdk_rsx_store::{ChildSlot, MemoryKey, ModuleMemory, ReadScope, Scope, Store};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
struct Harness {
    reactor: Rc<Reactor>,
    runtime: Rc<Runtime>,
    id: Principal,
    store: Store,
}
struct TestRoot;
cdk_rsx_store::module_children! {
    struct TestChildren {
        runtime: ChildSlot<crate::transport::memory::RuntimeMemory>,
        reactor: ChildSlot<crate::transport::memory::ReactorMemory>,
    }
}
const ROOT_KEY: MemoryKey<TestRoot> = unsafe { MemoryKey::new() };
const ROOT_ABI: cdk_rsx_memory_abi::Physical =
    cdk_rsx_memory_abi::physical::<cdk_rsx_store::PhysicalModule<TestRoot>>();
// SAFETY: this fresh native test root owns both typed modules through the
// accounted child fields, with no mutable ownership projection or saved code.
unsafe impl ModuleMemory for TestRoot {
    type Data = ();
    type Children = TestChildren;
    const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
        "reactor/native-test-root/v1",
        &["runtime + reactor children"],
    );
    fn physical_contract() -> [u8; 32] {
        ROOT_ABI.digest()
    }
}
fn with_scope<R>(store: &Store, f: impl FnOnce(&Scope<'_>) -> Result<R>) -> Result<R> {
    store.with(|scope| Ok(f(scope)))?
}
fn read_scope<R>(store: &Store, f: impl FnOnce(&ReadScope<'_>) -> Result<R>) -> Result<R> {
    store.read(|scope| Ok(f(scope)))?
}
impl Harness {
    fn new(id: u8, settings: Settings) -> Result<Self> {
        let id = principal(id);
        settings.validate()?;
        let store = Store::default();
        let root = store.install(&ROOT_KEY, |scope| {
            let root = scope.create(&ROOT_KEY, ())?;
            let children = root.reference().children(scope, &ROOT_KEY)?;
            // Settings and the positive reader version were validated above;
            // constructor failures here must be actual memory errors.
            let memory_error = |error| match error {
                crate::Error::Memory(error) => error,
                other => panic!("validated test construction failed: {other:?}"),
            };
            children.runtime.attach(
                scope,
                new_runtime_memory(scope, id, 1).map_err(memory_error)?,
            )?;
            children.reactor.attach(
                scope,
                new_reactor_memory(scope, settings).map_err(memory_error)?,
            )?;
            drop(children);
            Ok(root)
        })?;
        let (runtime_ref, reactor_ref) = root.read(|scope, root| {
            let children = root.children(scope, &ROOT_KEY)?;
            Ok((
                children.runtime.reference(scope)?.unwrap(),
                children.reactor.reference(scope)?.unwrap(),
            ))
        })?;
        let (runtime, reactor) = read_scope(&store, |scope| {
            let runtime = Runtime::bind(
                scope,
                runtime_ref,
                id,
                1,
                scheduler::Scheduler::new(settings.scheduler)?,
            )?;
            let reactor = Reactor::bind(scope, reactor_ref, settings, runtime.clone())?;
            Ok((runtime, reactor))
        })?;
        Ok(Self {
            reactor,
            runtime,
            id,
            store,
        })
    }
    fn peer(&mut self, id: Principal) -> Result<()> {
        with_scope(&self.store, |scope| {
            self.reactor.view(scope).add_peer(id, 0)
        })?;
        Ok(())
    }
}
macro_rules! update {
    ($h:expr,|$r:ident|$body:expr) => {{
        with_scope(&$h.store, |scope| {
            let $r = $h.reactor.view(scope);
            $body
        })
    }};
}
macro_rules! read {
    ($h:expr,|$r:ident|$body:expr) => {{
        read_scope(&$h.store, |scope| {
            let $r = $h.reactor.view(scope);
            $body
        })
    }};
}
macro_rules! runtime_read {
    ($h:expr,|$r:ident|$body:expr) => {{
        read_scope(&$h.store, |scope| {
            let $r = $h.runtime.view(scope);
            Ok($body)
        })?
    }};
}
fn principal(id: u8) -> Principal {
    Principal::from_slice(&[id, 1])
}
fn origin(id: Principal) -> Origin {
    Origin {
        caller: principal(99),
        issuer: id,
        operation: vec![1, 2, 3],
    }
}
fn frame(id: Principal, sequence: u64, value: u8) -> Frame {
    Frame {
        sequence,
        required_reader: 1,
        payload: Payload::Notify {
            origin: origin(id),
            route: "count".into(),
            body: vec![value],
        },
    }
}
fn packet(p: Priority, frames: Vec<Frame>) -> Batch {
    Batch {
        version: 1,
        segments: vec![Segment {
            priority: p,
            frames,
        }],
    }
}
fn drain(h: &mut Harness, now: u64, trace: &mut Vec<u8>) -> Result<()> {
    loop {
        let Some(p) = runtime_read!(h, |runtime| runtime.incoming_readiness(now)).priority else {
            break;
        };
        update!(h, |r| r.process_one(p, now, |_, _, b| {
            trace.push(b[0]);
            Ok(Decision::Reply(vec![]))
        }))?;
    }
    Ok(())
}
fn exchange(a: &mut Harness, b: &mut Harness, now: u64) -> Result<bool> {
    let Some(p) = runtime_read!(a, |runtime| runtime.outgoing_readiness(now)).priority else {
        return Ok(false);
    };
    let Some(mut ex) = update!(a, |r| r.prepare_exchange(p, now))? else {
        return Ok(false);
    };
    let ack = update!(b, |r| r.receive_fixture(
        a.id,
        ex.batch.to_batch(),
        now,
        || 0
    ))?;
    update!(a, |r| r.finish_exchange(&mut ex, Some(ack), now))?;
    Ok(true)
}
struct TestDriver {
    p: Priority,
    id: u8,
    left: Cell<u32>,
    trace: Rc<RefCell<Vec<u8>>>,
    clock: Rc<Cell<u64>>,
    deadline: Cell<Option<u64>>,
}
impl scheduler::Driver for TestDriver {
    fn readiness(&self, _: &ReadScope<'_>, now: u64) -> scheduler::Readiness {
        scheduler::Readiness {
            priority: (self.left.get() > 0 && self.deadline.get().is_none_or(|t| t <= now))
                .then_some(self.p),
            deadline: self.deadline.get().filter(|t| *t > now),
            backlog: u64::from(self.left.get()),
        }
    }
    fn step(&self, scope: &Scope<'_>, _: Priority, now: u64) -> Result<scheduler::Step> {
        self.left.set(self.left.get() - 1);
        self.trace.borrow_mut().push(self.id);
        self.clock.set(self.clock.get() + 1);
        Ok(scheduler::Step::done(
            self.readiness(&scope.read_only(), now),
        ))
    }
}

#[test]
fn shorter_lost_ack_retry_does_not_lower_cursor_or_repeat_effects() -> Result<()> {
    let mut b = Harness::new(2, Settings::default())?;
    let a = principal(1);
    b.peer(a)?;
    let frames: Vec<_> = (1..=4).map(|n| frame(a, n, n as u8)).collect();
    let ack = update!(b, |r| r.receive_fixture(
        a,
        packet(Priority::Interactive, frames.clone()),
        0,
        || 0
    ))?;
    assert_eq!(
        ack,
        Acknowledgement::Accepted(vec![Prefix {
            priority: Priority::Interactive,
            accepted: 4
        }])
    );
    let mut trace = Vec::new();
    drain(&mut b, 0, &mut trace)?;
    let ack = update!(b, |r| r.receive_fixture(
        a,
        packet(Priority::Interactive, frames[..2].to_vec()),
        1,
        || 0
    ))?;
    assert_eq!(
        ack,
        Acknowledgement::Accepted(vec![Prefix {
            priority: Priority::Interactive,
            accepted: 2
        }])
    );
    let mut retry = frames[2..].to_vec();
    retry.push(frame(a, 5, 5));
    update!(b, |r| r.receive_fixture(
        a,
        packet(Priority::Interactive, retry),
        2,
        || 0
    ))?;
    drain(&mut b, 2, &mut trace)?;
    assert_eq!(trace, vec![1, 2, 3, 4, 5]);
    assert_eq!(
        runtime_read!(b, |runtime| runtime.metrics()).duplicate_frames,
        4
    );
    Ok(())
}

#[test]
fn partial_control_ack_and_shorter_interactive_retry_retire_only_their_own_prefixes() -> Result<()>
{
    let settings = Settings {
        max_batch_items: 4,
        ..Settings::default()
    };
    let mut a = Harness::new(1, settings)?;
    let mut b = Harness::new(2, settings)?;
    a.peer(b.id)?;
    b.peer(a.id)?;
    let mut addresses = Vec::new();
    for _ in 0..3 {
        addresses.push(update!(b, |r| r.open(a.id, CompletionKind::Event))?);
    }
    let append = |n: u8| -> Result<()> {
        update!(a, |r| {
            assert!(r.subscribe(b"tick", addresses[n as usize - 1])?);
            r.publish(b"tick", vec![10 + n])?;
            assert!(r.fanout_one(0)?);
            r.notify_encoded(
                b.id,
                WorkPriority::Interactive,
                origin(a.id),
                "count",
                1,
                vec![n],
                0,
            )?
            .unwrap();
            Ok(())
        })
    };
    let permit = |held: u32| {
        let stats = a.runtime.scheduler.stats();
        assert_eq!((stats.permits, stats.callback_units), (held, 2 * held));
    };
    let prefixes = |control, interactive| {
        Acknowledgement::Accepted(vec![
            Prefix {
                priority: Priority::Control,
                accepted: control,
            },
            Prefix {
                priority: Priority::Interactive,
                accepted: interactive,
            },
        ])
    };
    let expected =
        |control: std::ops::RangeInclusive<u8>, interactive: std::ops::RangeInclusive<u8>| Batch {
            version: WIRE_VERSION,
            segments: vec![
                Segment {
                    priority: Priority::Control,
                    frames: control
                        .map(|n| Frame {
                            sequence: n as u64,
                            required_reader: 1,
                            payload: Payload::Event {
                                id: addresses[n as usize - 1].id,
                                body: vec![10 + n],
                            },
                        })
                        .collect(),
                },
                Segment {
                    priority: Priority::Interactive,
                    frames: interactive.map(|n| frame(a.id, n as u64, n)).collect(),
                },
            ],
        };
    append(1)?;
    append(2)?;
    let mut flight = update!(a, |r| r.prepare_exchange(Priority::Control, 0))?.unwrap();
    permit(1);
    append(3)?;
    assert_eq!(flight.batch.to_batch(), expected(1..=2, 1..=2));
    let ack = update!(b, |r| r.receive_fixture(
        a.id,
        flight.batch.to_batch(),
        0,
        || 0
    ))?;
    assert_eq!(ack, prefixes(2, 2));
    let mut effects = vec![];
    drain(&mut b, 0, &mut effects)?;
    assert_eq!(effects, [1, 2]);
    update!(a, |r| r.finish_exchange(&mut flight, None, 0))?;
    permit(0);
    assert_eq!(read!(a, |r| r.stats())?.outgoing, 6);

    // Appending Control 3 displaced Interactive 2 from the retry. Only the
    // new Control frame needs budget. Even a zero budget permits duplicates.
    let due = runtime_read!(a, |r| r.outgoing_readiness(0))
        .deadline
        .unwrap();
    let mut retry = update!(a, |r| r.prepare_exchange(Priority::Control, due))?.unwrap();
    permit(1);
    assert_eq!(retry.batch.to_batch(), expected(1..=3, 1..=1));
    let ack = update!(b, |r| r.receive_fixture(
        a.id,
        retry.batch.to_batch(),
        due,
        || u64::MAX
    ))?;
    assert_eq!(ack, prefixes(2, 1));
    update!(a, |r| r.finish_exchange(&mut retry, Some(ack), due))?;
    permit(0);
    assert_eq!(read!(a, |r| r.stats())?.outgoing, 3);

    let mut rest = update!(a, |r| r.prepare_exchange(Priority::Control, due))?.unwrap();
    permit(1);
    assert_eq!(rest.batch.to_batch(), expected(3..=3, 2..=3));
    let ack = update!(b, |r| r.receive_fixture(
        a.id,
        rest.batch.to_batch(),
        due,
        || 0
    ))?;
    assert_eq!(ack, prefixes(3, 3));
    update!(a, |r| r.finish_exchange(&mut rest, Some(ack), due))?;
    permit(0);
    drain(&mut b, due, &mut effects)?;
    assert_eq!(effects, [1, 2, 3]);
    for (i, address) in addresses.into_iter().enumerate() {
        assert_eq!(
            read!(b, |r| r.result(address))?,
            Some(Outcome::Reply(vec![11 + i as u8]))
        );
    }
    assert_eq!(read!(a, |r| r.stats())?.outgoing, 0);
    let metrics = runtime_read!(b, |r| r.metrics());
    assert_eq!((metrics.accepted_frames, metrics.duplicate_frames), (6, 4));
    Ok(())
}

#[test]
fn authorization_shape_gap_and_budget_validate_before_admission() -> Result<()> {
    let mut b = Harness::new(2, Settings::default())?;
    let a = principal(1);
    assert_eq!(
        update!(b, |r| r.receive_fixture(
            a,
            packet(Priority::Interactive, vec![frame(a, 1, 1)]),
            0,
            || 0
        ))?,
        Acknowledgement::Rejected(Rejection::Unauthorized)
    );
    b.peer(a)?;
    let batch = packet(Priority::Interactive, vec![frame(a, 1, 1), frame(a, 3, 3)]);
    assert_eq!(
        update!(b, |r| r.receive_fixture(a, batch, 0, || 0))?,
        Acknowledgement::Accepted(vec![Prefix {
            priority: Priority::Interactive,
            accepted: 1
        }])
    );
    let batch = packet(Priority::Interactive, vec![frame(a, 2, 2)]);
    assert_eq!(
        update!(b, |r| r
            .receive_fixture(a, batch.clone(), 0, || 1_000_000_000))?,
        Acknowledgement::Accepted(vec![Prefix {
            priority: Priority::Interactive,
            accepted: 1
        }])
    );
    let mut duplicate = batch;
    duplicate.segments.push(duplicate.segments[0].clone());
    assert_eq!(
        update!(b, |r| r.receive_fixture(a, duplicate, 0, || 0))?,
        Acknowledgement::Rejected(Rejection::Version)
    );
    assert_eq!(read!(b, |r| r.stats())?.incoming, 1);
    Ok(())
}

#[test]
fn request_response_mailbox_keeps_exact_source_bytes() -> Result<()> {
    #[derive(Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    struct Echo(#[serde(with = "cdk_rsx::wire::bytes")] Vec<u8>);

    #[derive(Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    struct Receipt(Echo);

    let echo = typed::Endpoint::<Echo, Receipt>::new("echo");
    let mut a = Harness::new(1, Settings::default())?;
    let mut b = Harness::new(2, Settings::default())?;
    a.peer(b.id)?;
    b.peer(a.id)?;
    let input = Echo(vec![7; 80_000]);
    let encoded = echo.encode(&input)?;
    let address = update!(a, |r| echo.request(
        &r,
        b.id,
        WorkPriority::Interactive,
        origin(a.id),
        &input,
        None,
        0
    ))?
    .unwrap();
    let ready = Rc::new(Cell::new(false));
    let signal = ready.clone();
    update!(a, |r| r.watch(
        address,
        Rc::new(move |_, delivered| {
            assert_eq!(delivered, address);
            signal.set(true);
        })
    ))?;

    assert!(exchange(&mut a, &mut b, 0)?);
    assert_eq!(read!(a, |r| r.stats())?.outgoing, 0);
    assert!(!ready.get());
    assert_eq!(read!(a, |r| r.result(address))?, None);
    update!(b, |r| r.process_one(
        Priority::Interactive,
        0,
        |c, route, bytes| {
            assert_eq!(route, echo.route);
            assert_eq!(bytes, &encoded);
            echo.dispatch(c, bytes, |context, request| {
                assert_eq!(context.origin, origin(a.id));
                assert_eq!(request, input);
                Ok(Decision::Reply(Receipt(request)))
            })
        }
    ))?;
    assert!(exchange(&mut b, &mut a, 0)?);
    assert!(!ready.get());
    update!(a, |r| r.process_one(
        Priority::Control,
        0,
        |_, _, _| panic!("response must not enter router")
    ))?;
    assert!(ready.get());
    assert!(read!(a, |r| r.assert_drained()).is_err());
    update!(a, |r| {
        let Some(Outcome::Reply(bytes)) = r.take_result(address)? else {
            panic!("expected an echo receipt");
        };
        assert_eq!(bytes, encoded);
        assert_eq!(echo.decode(&bytes)?, Receipt(input));
        Ok(())
    })?;
    assert!(update!(a, |r| r.take_result(address))?.is_none());
    read!(a, |r| r.assert_drained())?;
    read!(b, |r| r.assert_drained())?;
    Ok(())
}

#[test]
fn deferred_receive_precedes_new_arrivals_in_due_order() -> Result<()> {
    let mut b = Harness::new(2, Settings::default())?;
    let older = principal(9);
    let newer = principal(1);
    b.peer(older)?;
    b.peer(newer)?;
    update!(b, |r| r.receive_fixture(
        older,
        packet(Priority::Interactive, vec![frame(older, 1, 9)]),
        10,
        || 0
    ))?;
    update!(b, |r| r.receive_fixture(
        newer,
        packet(Priority::Interactive, vec![frame(newer, 1, 1)]),
        20,
        || 0
    ))?;
    let mut trace = Vec::new();
    drain(&mut b, 20, &mut trace)?;
    assert_eq!(trace, [9, 1]);
    update!(b, |r| r.receive_fixture(
        older,
        packet(Priority::Interactive, vec![frame(older, 2, 2)]),
        30,
        || 0
    ))?;
    update!(b, |r| r.process_one(
        Priority::Interactive,
        30,
        |_, _, _| Ok(Decision::Later)
    ))?;
    let due = read!(b, |r| r.inbox(None, 10))?.entries[0].due.unwrap();
    update!(b, |r| r.receive_fixture(
        newer,
        packet(Priority::Interactive, vec![frame(newer, 2, 3)]),
        due + 1,
        || 0
    ))?;
    trace.clear();
    drain(&mut b, due + 1, &mut trace)?;
    assert_eq!(trace, [2, 3]);
    Ok(())
}

#[test]
fn blocked_resume_is_once_only_and_after_older_ready_work() -> Result<()> {
    let mut b = Harness::new(2, Settings::default())?;
    let a = principal(1);
    b.peer(a)?;
    update!(b, |r| r.receive_fixture(
        a,
        packet(Priority::Interactive, vec![frame(a, 1, 9)]),
        0,
        || 0
    ))?;
    update!(b, |r| r.process_one(
        Priority::Interactive,
        0,
        |_, _, _| Ok(Decision::Blocked)
    ))?;
    let key = read!(b, |r| r.inbox(None, 1))?.entries[0].key;
    update!(b, |r| r.receive_fixture(
        a,
        packet(Priority::Interactive, vec![frame(a, 2, 1)]),
        1,
        || 0
    ))?;
    assert!(update!(b, |r| r.resume(key, 2))?);
    assert!(!update!(b, |r| r.resume(key, 2))?);
    update!(b, |r| r.receive_fixture(
        a,
        packet(Priority::Interactive, vec![frame(a, 3, 3)]),
        3,
        || 0
    ))?;
    let mut trace = Vec::new();
    drain(&mut b, 3, &mut trace)?;
    assert_eq!(trace, [1, 9, 3]);
    Ok(())
}

#[test]
fn wrong_producer_duplicate_and_fenced_events_do_not_pin_the_inbox() -> Result<()> {
    let mut b = Harness::new(2, Settings::default())?;
    let a = principal(1);
    let other = principal(3);
    b.peer(a)?;
    b.peer(other)?;
    let address = update!(b, |r| r.open(a, CompletionKind::Event))?;
    let event = |sequence, value| Frame {
        sequence,
        required_reader: 1,
        payload: Payload::Event {
            id: address.id,
            body: vec![value],
        },
    };
    update!(b, |r| r.receive_fixture(
        other,
        packet(Priority::Control, vec![event(1, 8)]),
        0,
        || 0
    ))?;
    update!(b, |r| r.process_one(
        Priority::Control,
        0,
        |_, _, _| unreachable!()
    ))?;
    assert!(read!(b, |r| r.result(address))?.is_none());
    update!(b, |r| r.receive_fixture(
        a,
        packet(Priority::Control, vec![event(1, 7)]),
        0,
        || 0
    ))?;
    update!(b, |r| r.process_one(
        Priority::Control,
        0,
        |_, _, _| unreachable!()
    ))?;
    let count = Rc::new(Cell::new(0));
    let count2 = count.clone();
    update!(b, |r| r.watch(
        address,
        Rc::new(move |_, _| count2.set(count2.get() + 1))
    ))?;
    assert_eq!(count.get(), 1);
    update!(b, |r| r.receive_fixture(
        a,
        packet(Priority::Control, vec![event(2, 6)]),
        0,
        || 0
    ))?;
    update!(b, |r| r.process_one(
        Priority::Control,
        0,
        |_, _, _| unreachable!()
    ))?;
    assert_eq!(
        read!(b, |r| r.result(address))?,
        Some(Outcome::Reply(vec![7]))
    );
    assert!(update!(b, |r| r.fence(address))?);
    assert!(read!(b, |r| r.result(address))?.is_none());
    let late = update!(b, |r| r.open(a, CompletionKind::Event))?;
    update!(b, |r| r.fence(late))?;
    let f = Frame {
        sequence: 3,
        required_reader: 1,
        payload: Payload::Event {
            id: late.id,
            body: vec![1],
        },
    };
    update!(b, |r| r.receive_fixture(
        a,
        packet(Priority::Control, vec![f]),
        0,
        || 0
    ))?;
    update!(b, |r| r.process_one(
        Priority::Control,
        0,
        |_, _, _| unreachable!()
    ))?;
    assert_eq!(read!(b, |r| r.stats())?.completions, 0);
    read!(b, |r| r.assert_drained())?;
    Ok(())
}

#[test]
fn subscriptions_capture_detached_bucket_and_fanout_incrementally() -> Result<()> {
    let mut p = Harness::new(1, Settings::default())?;
    let a = principal(2);
    p.peer(a)?;
    let address = Address { canister: a, id: 0 };
    update!(p, |r| r.subscribe(b"topic", address))?;
    update!(p, |r| r.subscribe(b"topic", address))?;
    assert_eq!(read!(p, |r| r.stats())?.subscriptions, 1);
    update!(p, |r| r.publish(b"topic", vec![7]))?;
    let later = Address { canister: a, id: 1 };
    update!(p, |r| r.subscribe(b"topic", later))?;
    update!(p, |r| r.unsubscribe(b"topic", address))?;
    let stats = read!(p, |r| r.stats())?;
    assert_eq!(
        (stats.subscriptions, stats.recipients, stats.outgoing),
        (1, 1, 0)
    );
    assert!(update!(p, |r| r.fanout_one(0))?);
    let mut ex = update!(p, |r| r.prepare_exchange(Priority::Control, 0))?.unwrap();
    assert!(
        matches!(&ex.batch.segments[0].frames[0].payload,SharedPayload::Event{id:0,body}if body.as_slice()==[7])
    );
    update!(p, |r| r.finish_exchange(&mut ex, None, 0))?;
    assert_eq!(read!(p, |r| r.stats())?.subscriptions, 1);
    Ok(())
}

#[test]
fn contact_failure_keeps_exact_frames_and_new_traffic_cannot_reset_backoff() -> Result<()> {
    let mut a = Harness::new(1, Settings::default())?;
    let b = principal(2);
    a.peer(b)?;
    update!(a, |r| r.notify_encoded(
        b,
        WorkPriority::Interactive,
        origin(a.id),
        "n",
        1,
        vec![9],
        0
    ))?
    .unwrap();
    let mut ex = update!(a, |r| r.prepare_exchange(Priority::Interactive, 0))?.unwrap();
    let original = ex.batch.to_batch();
    assert_eq!(a.runtime.scheduler.stats().callback_units, 2);
    update!(a, |r| r.finish_exchange(&mut ex, None, 0))?;
    assert_eq!(a.runtime.scheduler.stats().callback_units, 0);
    update!(a, |r| r.notify_encoded(
        b,
        WorkPriority::Maintenance,
        origin(a.id),
        "n",
        1,
        vec![8],
        10
    ))?
    .unwrap();
    assert_eq!(
        runtime_read!(a, |runtime| runtime.outgoing_readiness(10)).priority,
        None
    );
    assert_eq!(
        runtime_read!(a, |runtime| runtime.outgoing_readiness(10)).priority,
        None
    );
    let mut retry = update!(a, |r| r
        .prepare_exchange(Priority::Interactive, 1_000_000_000))?
    .unwrap();
    assert_eq!(retry.batch.to_batch().segments[0], original.segments[0]);
    update!(a, |r| r.finish_exchange(
        &mut retry,
        Some(Acknowledgement::Accepted(vec![Prefix {
            priority: Priority::Interactive,
            accepted: 100
        }])),
        1_000_000_000
    ))?;
    assert_eq!(read!(a, |r| r.stats())?.outgoing, 2);
    Ok(())
}

#[test]
fn dispatch_pause_keeps_queued_frames_while_existing_exchange_finishes() -> Result<()> {
    struct Paused;
    impl Drop for Paused {
        fn drop(&mut self) {
            cdk_rsx::dispatch::__set_paused(false);
        }
    }

    let mut a = Harness::new(1, Settings::default())?;
    let first = principal(2);
    let pending = principal(3);
    a.peer(first)?;
    a.peer(pending)?;
    update!(a, |r| r.notify_encoded(
        first,
        WorkPriority::Interactive,
        origin(a.id),
        "count",
        1,
        vec![7],
        0
    ))?
    .unwrap();
    let mut flight = update!(a, |r| r.prepare_exchange(Priority::Interactive, 0))?.unwrap();
    cdk_rsx::dispatch::__set_paused(true);
    let paused = Paused;

    update!(a, |r| r.notify_encoded(
        pending,
        WorkPriority::Interactive,
        origin(a.id),
        "count",
        1,
        vec![9],
        0
    ))?
    .unwrap();
    assert!(update!(a, |r| r.prepare_exchange(Priority::Interactive, 0))?.is_none());
    let stats = read!(a, |r| r.stats())?;
    assert_eq!(
        (stats.active_calls, stats.attempts, stats.outgoing),
        (1, 1, 2)
    );

    update!(a, |r| r.finish_exchange(
        &mut flight,
        Some(Acknowledgement::Accepted(vec![Prefix {
            priority: Priority::Interactive,
            accepted: 1,
        }])),
        0,
    ))?;
    assert_eq!(a.runtime.scheduler.stats().permits, 0);
    let readiness = runtime_read!(a, |runtime| runtime.outgoing_readiness(0));
    assert_eq!((readiness.priority, readiness.backlog), (None, 1));
    assert!(read!(a, |r| r.assert_drained()).is_err());

    drop(paused);
    let mut next = update!(a, |r| r.prepare_exchange(Priority::Interactive, 0))?.unwrap();
    assert_eq!(next.destination, pending);
    assert_eq!(
        next.batch.to_batch(),
        packet(Priority::Interactive, vec![frame(a.id, 1, 9)]),
    );
    update!(a, |r| r.finish_exchange(
        &mut next,
        Some(Acknowledgement::Accepted(vec![Prefix {
            priority: Priority::Interactive,
            accepted: 1,
        }])),
        0,
    ))?;
    read!(a, |r| r.assert_drained())
}

#[test]
fn expired_request_replies_without_router_effect_and_oversize_send_has_no_orphan() -> Result<()> {
    let mut a = Harness::new(1, Settings::default())?;
    let mut b = Harness::new(2, Settings::default())?;
    a.peer(b.id)?;
    b.peer(a.id)?;
    assert_eq!(
        update!(a, |r| r.request_encoded_until(
            b.id,
            WorkPriority::Interactive,
            origin(a.id),
            "e",
            1,
            vec![0; 1_900_000],
            None,
            0
        ))?,
        Err(SendError::TooLarge)
    );
    assert_eq!(read!(a, |r| r.stats())?.completions, 0);
    assert_eq!(
        update!(a, |r| r.notify_encoded(
            b.id,
            WorkPriority::Interactive,
            origin(a.id),
            "e",
            1,
            vec![0; 1_950_001],
            0
        ))?,
        Err(SendError::TooLarge)
    );
    assert_eq!(
        update!(a, |r| r.notify_with_event(
            b.id,
            WorkPriority::Interactive,
            origin(a.id),
            "e",
            |_| Ok(vec![0; 1_950_001]),
            0
        ))?,
        Err(SendError::TooLarge)
    );
    assert_eq!(read!(a, |r| r.stats())?.completions, 0);
    assert_eq!(read!(a, |r| r.stats())?.outgoing, 0);
    let address = update!(a, |r| r.request_encoded_until(
        b.id,
        WorkPriority::Interactive,
        origin(a.id),
        "e",
        1,
        vec![1],
        Some(10),
        0
    ))?
    .unwrap();
    exchange(&mut a, &mut b, 20)?;
    update!(b, |r| r.process_one(
        Priority::Interactive,
        20,
        |_, _, _| panic!("expired effect")
    ))?;
    exchange(&mut b, &mut a, 20)?;
    update!(a, |r| r.process_one(
        Priority::Control,
        20,
        |_, _, _| unreachable!()
    ))?;
    assert_eq!(read!(a, |r| r.result(address))?, Some(Outcome::Expired));
    assert_eq!(
        runtime_read!(b, |runtime| runtime.metrics()).processed_requests,
        0
    );
    Ok(())
}

#[test]
fn pagination_is_keyset_ordered_for_untrusted_absent_cursor() -> Result<()> {
    let mut b = Harness::new(9, Settings::default())?;
    for id in [3, 1, 2] {
        let a = principal(id);
        b.peer(a)?;
        for p in Priority::ALL {
            let mut f = frame(a, 1, id);
            f.required_reader = 2;
            update!(b, |r| r.receive_fixture(a, packet(p, vec![f]), 0, || 0))?;
        }
    }
    let all = read!(b, |r| r.inbox(None, 128))?;
    assert_eq!(all.entries.len(), 9);
    assert!(all.entries.windows(2).all(|w| w[0].key < w[1].key));
    let mut after = None;
    let mut paged = Vec::new();
    loop {
        let page = read!(b, |r| r.inbox(after, 2))?;
        paged.extend(page.entries);
        after = page.next;
        if after.is_none() {
            break;
        }
    }
    assert_eq!(paged, all.entries);
    let absent = IncomingKey {
        sender: principal(2),
        priority: Priority::Interactive,
        sequence: u64::MAX,
    };
    let page = read!(b, |r| r.inbox(Some(absent), 128))?;
    assert_eq!(
        page.entries,
        all.entries
            .into_iter()
            .filter(|e| e.key > absent)
            .collect::<Vec<_>>()
    );
    Ok(())
}

#[test]
fn ic_turn_clock_is_lazy_and_refreshes_for_each_physical_turn() {
    let reads = Cell::new(0);
    let source = Cell::new(0);
    let read = || {
        reads.set(reads.get() + 1);
        source.get()
    };
    let unused = ic::turn_clock(|| panic!("unused clock must not read the IC API"));
    assert_eq!(reads.get(), 0);
    // Constructing and dropping a turn performs no API read, including where
    // time is unavailable. Zero and the full u64 domain are valid timestamps.
    drop(unused);
    for at in [0, 1_800_000_000_123_456_789, u64::MAX] {
        source.set(at);
        let before = reads.get();
        let mut now = ic::turn_clock(read);
        assert_eq!(reads.get(), before);
        assert_eq!(now(), at);
        source.set(at.wrapping_add(1));
        assert_eq!(now(), at);
        assert_eq!(reads.get(), before + 1);
    }
}

#[test]
fn ic_turn_clock_preserves_protocol_phases_absolute_deadlines_and_outcomes() -> Result<()> {
    #[derive(Debug, PartialEq, Eq)]
    struct Snapshot {
        phases: Vec<(&'static str, u64)>,
        plans: Vec<scheduler::WakePlan>,
        results: Vec<Option<Outcome>>,
        requests: Vec<u8>,
        steps: u64,
    }
    struct Receiver {
        reactor: Rc<Reactor>,
        runtime: Rc<Runtime>,
        phases: Rc<RefCell<Vec<(&'static str, u64)>>>,
        deferred: Cell<bool>,
    }
    impl scheduler::Driver for Receiver {
        fn readiness(&self, scope: &ReadScope<'_>, now: u64) -> scheduler::Readiness {
            self.phases.borrow_mut().push(("readiness", now));
            self.runtime.view(scope).incoming_readiness(now)
        }
        fn step(&self, scope: &Scope<'_>, p: Priority, now: u64) -> Result<scheduler::Step> {
            self.phases.borrow_mut().push(("step", now));
            assert_eq!(
                self.runtime.scheduler.run(
                    scope,
                    ic::turn_clock(|| panic!("reentrant scheduling must not read time")),
                    || panic!("reentrant scheduling must not read instructions"),
                )?,
                scheduler::WakePlan::default()
            );
            self.reactor
                .view(scope)
                .process_one(p, now, |_, route, body| {
                    self.phases.borrow_mut().push(("router", now));
                    Ok(if route == "later" && !self.deferred.replace(true) {
                        Decision::Later
                    } else {
                        assert_ne!(route, "expired", "expired requests must not run an effect");
                        Decision::Reply(body.to_vec())
                    })
                })?;
            Ok(scheduler::Step::done(
                self.readiness(&scope.read_only(), now),
            ))
        }
    }
    const AT: u64 = 1_800_000_000_123_456_789;
    fn run(cached: bool) -> Result<(Snapshot, Vec<u64>)> {
        let mut a = Harness::new(1, Settings::default())?;
        let mut b = Harness::new(2, Settings::default())?;
        a.peer(b.id)?;
        b.peer(a.id)?;
        let mut addresses = Vec::new();
        for (route, body, expiry) in [
            ("expired", 1, Some(AT - 1)),
            ("reply", 2, Some(AT + 10_000_000_000)),
            ("later", 3, None),
        ] {
            addresses.push(
                update!(a, |r| r.request_encoded_until(
                    b.id,
                    WorkPriority::Interactive,
                    origin(a.id),
                    route,
                    1,
                    vec![body],
                    expiry,
                    AT - 2,
                ))?
                .unwrap(),
            );
        }
        let mut request = update!(a, |r| r.prepare_exchange(Priority::Interactive, AT))?.unwrap();
        let batch = request.batch.to_batch();
        let requests = receive_fixture_bytes(&batch);
        let ack = update!(b, |r| r.receive_fixture(a.id, batch, AT, || 0))?;
        update!(a, |r| r.finish_exchange(&mut request, Some(ack), AT))?;
        let phases = Rc::new(RefCell::new(Vec::new()));
        let scheduler = &b.runtime.scheduler;
        scheduler.register(
            Rc::new(Receiver {
                reactor: b.reactor.clone(),
                runtime: b.runtime.clone(),
                phases: phases.clone(),
                deferred: Cell::new(false),
            }),
            false,
        );
        let mut plans = Vec::new();
        let mut counts = Vec::new();
        for at in [AT, AT + 999_999_999, AT + 1_000_000_000] {
            let reads = Cell::new(0);
            let now = || {
                reads.set(reads.get() + 1);
                at
            };
            plans.push(with_scope(&b.store, |scope| {
                if cached {
                    scheduler.run(scope, ic::turn_clock(now), || 0)
                } else {
                    scheduler.run(scope, now, || 0)
                }
            })?);
            counts.push(reads.get());
        }
        assert_eq!(plans[0].deadline, Some(AT + 1_000_000_000));
        assert_eq!(plans[1], plans[0]);
        assert_eq!(plans[2], scheduler::WakePlan::default());
        let steps = scheduler.stats().steps;
        assert!(exchange(&mut b, &mut a, AT + 1_000_000_000)?);
        drain(&mut a, AT + 1_000_000_000, &mut Vec::new())?;
        let results = addresses
            .into_iter()
            .map(|address| read!(a, |r| r.result(address)))
            .collect::<Result<Vec<_>>>()?;
        assert_eq!(
            results,
            [
                Some(Outcome::Expired),
                Some(Outcome::Reply(vec![2])),
                Some(Outcome::Reply(vec![3]))
            ]
        );
        let phases = phases.borrow().clone();
        Ok((
            Snapshot {
                phases,
                plans,
                results,
                requests,
                steps,
            },
            counts,
        ))
    }
    let (raw, raw_reads) = run(false)?;
    let (cached, cached_reads) = run(true)?;
    assert_eq!(cached, raw);
    assert_eq!(cached_reads, [1, 1, 1]);
    assert!(
        raw_reads
            .iter()
            .zip(cached_reads)
            .all(|(raw, cached)| *raw > cached)
    );
    Ok(())
}

#[test]
fn scheduler_priority_fair_batches_instruction_budget_and_no_idle_poll() -> Result<()> {
    let store = Store::default();
    let scheduler = scheduler::Scheduler::new(SchedulerSettings {
        instruction_budget: 70,
        ..Default::default()
    })?;
    let trace = Rc::new(RefCell::new(Vec::new()));
    let clock = Rc::new(Cell::new(0));
    for (id, p, left) in [
        (1, Priority::Interactive, 100),
        (2, Priority::Interactive, 100),
        (3, Priority::Control, 1),
    ] {
        scheduler.register(
            Rc::new(TestDriver {
                p,
                id,
                left: Cell::new(left),
                trace: trace.clone(),
                clock: clock.clone(),
                deadline: Cell::new(None),
            }),
            false,
        );
    }
    let plan = with_scope(&store, |scope| scheduler.run(scope, || 0, || clock.get()))?;
    assert!(plan.immediate);
    assert_eq!(trace.borrow().len(), 70);
    assert_eq!(trace.borrow()[0], 3);
    assert_eq!(&trace.borrow()[1..33], &[1; 32]);
    assert_eq!(&trace.borrow()[33..65], &[2; 32]);
    clock.set(0);
    with_scope(&store, |scope| scheduler.run(scope, || 0, || clock.get()))?;
    clock.set(0);
    let plan = with_scope(&store, |scope| scheduler.run(scope, || 0, || clock.get()))?;
    assert!(!plan.immediate);
    assert!(plan.deadline.is_none());
    assert_eq!(trace.borrow().len(), 201);
    Ok(())
}

#[test]
fn scheduler_rotates_after_each_physical_launch_and_retains_its_permit() -> Result<()> {
    struct Launcher {
        id: u8,
        left: Cell<u32>,
        scheduler: scheduler::Scheduler,
        trace: Rc<RefCell<Vec<u8>>>,
        held: Rc<RefCell<Vec<scheduler::Permit>>>,
    }
    impl scheduler::WorkDriver for Launcher {
        fn readiness(&self, _: &ReadScope<'_>, _: u64) -> scheduler::Readiness<WorkPriority> {
            scheduler::Readiness {
                priority: (self.left.get() > 0
                    && self.scheduler.can_acquire(Priority::Interactive, 2))
                .then_some(WorkPriority::Interactive),
                deadline: None,
                backlog: self.left.get().into(),
            }
        }
        fn step(
            &self,
            scope: &Scope<'_>,
            _: WorkPriority,
            now: u64,
        ) -> Result<scheduler::Step<WorkPriority>> {
            self.held.borrow_mut().push(
                self.scheduler
                    .acquire(Priority::Interactive, 2)
                    .expect("reported launch capacity"),
            );
            self.left.set(self.left.get() - 1);
            self.trace.borrow_mut().push(self.id);
            Ok(scheduler::Step::launched(
                self.readiness(&scope.read_only(), now),
            ))
        }
    }
    let store = Store::default();
    let scheduler = scheduler::Scheduler::new(SchedulerSettings {
        max_callbacks: 12,
        reserved_control: 0,
        ..Default::default()
    })?;
    let trace = Rc::new(RefCell::new(Vec::new()));
    let held = Rc::new(RefCell::new(Vec::new()));
    let leases: Vec<_> = [1, 2]
        .into_iter()
        .map(|id| {
            scheduler.register_work(
                Rc::new(Launcher {
                    id,
                    left: Cell::new(3),
                    scheduler: scheduler.clone(),
                    trace: trace.clone(),
                    held: held.clone(),
                }),
                true,
            )
        })
        .collect();
    assert!(!with_scope(&store, |scope| scheduler.run(scope, || 0, || 0))?.immediate);
    assert_eq!(*trace.borrow(), [1, 2, 1, 2, 1, 2]);
    assert_eq!(scheduler.stats().steps, 6);
    assert_eq!(scheduler.stats().callback_units, 12);
    assert_eq!(scheduler.stats().permits, 6);
    held.borrow_mut().clear();
    assert_eq!(scheduler.stats().callback_units, 0);
    assert_eq!(scheduler.stats().permits, 0);
    for lease in leases {
        lease.remove();
    }
    Ok(())
}

#[test]
fn scheduler_deadlines_removal_and_control_reserved_permits() -> Result<()> {
    let store = Store::default();
    let scheduler = scheduler::Scheduler::new(SchedulerSettings {
        instruction_budget: 100,
        max_callbacks: 4,
        reserved_control: 2,
    })?;
    let permit = scheduler.acquire(Priority::Interactive, 2).unwrap();
    assert!(scheduler.acquire(Priority::Maintenance, 1).is_none());
    let control = scheduler.acquire(Priority::Control, 2).unwrap();
    assert_eq!(scheduler.stats().callback_units, 4);
    drop(permit);
    drop(control);
    assert_eq!(scheduler.stats().permits, 0);
    let trace = Rc::new(RefCell::new(Vec::new()));
    let clock = Rc::new(Cell::new(0));
    let d = Rc::new(TestDriver {
        p: Priority::Interactive,
        id: 1,
        left: Cell::new(1),
        trace,
        clock: clock.clone(),
        deadline: Cell::new(Some(50)),
    });
    let lease = scheduler.register(d, false);
    assert_eq!(
        read_scope(&store, |scope| Ok(scheduler.refresh(scope, 0)))?,
        scheduler::WakePlan {
            immediate: false,
            deadline: Some(50)
        }
    );
    assert_eq!(
        with_scope(&store, |scope| scheduler.run(scope, || 50, || clock.get()))?,
        scheduler::WakePlan::default()
    );
    lease.remove();
    assert_eq!(scheduler.stats().drivers, 0);
    Ok(())
}

#[test]
fn wire_frame_checks_method_direction_and_exact_consumption() -> Result<()> {
    let batch = packet(Priority::Interactive, vec![frame(principal(1), 1, 3)]);
    let bytes = cdk_rsx::wire::encode_request(
        RECEIVE_METHOD_ID,
        &SharedBatch::from(batch.clone()),
        PAYLOAD_LIMITS,
    )
    .unwrap();
    assert_eq!(
        cdk_rsx::wire::decode_request::<Batch>(RECEIVE_METHOD_ID, &bytes, PAYLOAD_LIMITS).unwrap(),
        batch
    );
    assert!(matches!(
        cdk_rsx::wire::decode_request::<Batch>(TURN_METHOD_ID, &bytes, PAYLOAD_LIMITS),
        Err(cdk_rsx::wire::Error::Identity)
    ));
    assert!(matches!(
        cdk_rsx::wire::decode_response::<Batch>(RECEIVE_METHOD_ID, &bytes, PAYLOAD_LIMITS),
        Err(cdk_rsx::wire::Error::Identity)
    ));
    let mut trailing = bytes;
    trailing.push(0);
    assert!(matches!(
        cdk_rsx::wire::decode_request::<Batch>(RECEIVE_METHOD_ID, &trailing, PAYLOAD_LIMITS),
        Err(cdk_rsx::wire::Error::Trailing)
    ));
    Ok(())
}

#[test]
#[cfg(not(feature = "tripwire"))]
fn maximum_wire_envelope_and_1024_frames_use_the_actual_sdk_decoder() -> Result<()> {
    let a = principal(1);
    let mut f = frame(a, 1, 1);
    f.payload = Payload::Notify {
        origin: origin(principal(1)),
        route: "large".into(),
        body: vec![7; 1_899_000],
    };
    let saved = packet(Priority::Interactive, vec![f]);
    let shared = SharedBatch::from(saved.clone());
    let bytes = encode_receive_batch(&shared).unwrap();
    assert!(bytes.len() > 1_899_000 && bytes.len() < 2_000_000);
    let decoded = peer::decode_receive_batch(&bytes).unwrap();
    assert_eq!(decoded.segments[0].frames.len(), 1);
    let saved = packet(
        Priority::Interactive,
        (1..=1024).map(|n| frame(a, n, 1)).collect(),
    );
    let shared = SharedBatch::from(saved.clone());
    let bytes = encode_receive_batch(&shared).unwrap();
    let decoded = peer::decode_receive_batch(&bytes).unwrap();
    assert_eq!(decoded.segments[0].frames.len(), 1024);
    Ok(())
}

#[test]
fn shared_and_owned_wire_batches_preserve_every_payload_case_and_exact_values() {
    let bodies = vec![7; 65_537];
    let payloads = vec![
        Payload::Request {
            origin: Origin {
                operation: vec![0, 255, 128, 1],
                ..origin(principal(1))
            },
            id: u64::MAX,
            route: "request.λ".into(),
            body: bodies.clone(),
            expires_at: Some(u64::MAX),
        },
        Payload::Request {
            origin: Origin {
                operation: vec![0, 255, 128, 1],
                ..origin(principal(1))
            },
            id: 0,
            route: String::new(),
            body: Vec::new(),
            expires_at: None,
        },
        Payload::Response {
            id: u64::MAX,
            route: "reply".into(),
            outcome: Outcome::Reply(bodies.clone()),
        },
        Payload::Response {
            id: 0,
            route: "expired".into(),
            outcome: Outcome::Expired,
        },
        Payload::Notify {
            origin: Origin {
                operation: vec![0, 255, 128, 1],
                ..origin(principal(1))
            },
            route: "notify".into(),
            body: bodies.clone(),
        },
        Payload::Event {
            id: u64::MAX,
            body: bodies,
        },
    ];
    let batch = packet(
        Priority::Control,
        payloads
            .into_iter()
            .enumerate()
            .map(|(sequence, payload)| Frame {
                sequence: sequence as u64 + 1,
                required_reader: u32::MAX,
                payload,
            })
            .collect(),
    );
    let bytes = cdk_rsx::wire::encode_request(
        RECEIVE_METHOD_ID,
        &SharedBatch::from(batch.clone()),
        PAYLOAD_LIMITS,
    )
    .unwrap();
    let owned = cdk_rsx::wire::encode_request(RECEIVE_METHOD_ID, &batch, PAYLOAD_LIMITS).unwrap();
    assert_eq!(
        bytes, owned,
        "shared payloads serialize without changing bytes"
    );
    let decoded: Batch =
        cdk_rsx::wire::decode_request(RECEIVE_METHOD_ID, &bytes, PAYLOAD_LIMITS).unwrap();
    assert_eq!(decoded, batch);
}

#[test]
fn mixed_length_principal_cursors_follow_motoko_byte_order() -> Result<()> {
    let mut b = Harness::new(9, Settings::default())?;
    let raw: Vec<Vec<u8>> = vec![
        vec![],
        vec![0],
        vec![0, 0],
        vec![0, 255],
        vec![1],
        vec![255],
        vec![255; 29],
    ];
    for bytes in raw.iter().rev() {
        let sender = Principal::from_slice(bytes);
        b.peer(sender)?;
        let mut f = frame(sender, 1, 1);
        f.required_reader = 2;
        update!(b, |r| r.receive_fixture(
            sender,
            packet(Priority::Interactive, vec![f]),
            0,
            || 0
        ))?;
    }
    let values = read!(b, |r| r.inbox(None, 128))?
        .entries
        .into_iter()
        .map(|e| e.key.sender.as_slice().to_vec())
        .collect::<Vec<_>>();
    assert_eq!(values, raw);
    let values = read!(b, |r| r.inbox(None, 128))?
        .entries
        .into_iter()
        .map(|e| e.key.sender.as_slice().to_vec())
        .collect::<Vec<_>>();
    assert_eq!(values, raw);
    Ok(())
}

#[test]
fn inline_never_reenters_driver_and_yields_to_uncertain_control() -> Result<()> {
    struct NeverRead;
    impl scheduler::Driver for NeverRead {
        fn readiness(&self, _: &ReadScope<'_>, _: u64) -> scheduler::Readiness {
            panic!("nested root scope")
        }
        fn step(&self, _: &Scope<'_>, _: Priority, _: u64) -> Result<scheduler::Step> {
            unreachable!()
        }
    }
    let store = Store::default();
    let scheduler = scheduler::Scheduler::new(SchedulerSettings::default())?;
    let lease = scheduler.register(Rc::new(NeverRead), false);
    let calls = Cell::new(0u32);
    with_scope(&store, |scope| {
        scheduler.run_inline(
            scope,
            Priority::Interactive,
            || 0,
            || 0,
            || calls.get() < 100,
            || {
                calls.set(calls.get() + 1);
                Ok(())
            },
        )
    })?;
    assert_eq!(calls.get(), 0);
    lease.publish(scheduler::Readiness::default(), 0);
    with_scope(&store, |scope| {
        scheduler.run_inline(
            scope,
            Priority::Interactive,
            || 0,
            || 0,
            || calls.get() < 100,
            || {
                calls.set(calls.get() + 1);
                if calls.get() == 1 {
                    lease.publish(
                        scheduler::Readiness {
                            priority: Some(Priority::Control),
                            deadline: None,
                            backlog: 1,
                        },
                        0,
                    );
                }
                Ok(())
            },
        )
    })?;
    assert_eq!(calls.get(), 32);
    Ok(())
}

#[test]
fn scheduler_twenty_thousand_commands_complete_without_count_cap() -> Result<()> {
    let store = Store::default();
    let scheduler = scheduler::Scheduler::new(SchedulerSettings::default())?;
    let trace = Rc::new(RefCell::new(Vec::new()));
    let clock = Rc::new(Cell::new(0));
    scheduler.register(
        Rc::new(TestDriver {
            p: Priority::Interactive,
            id: 1,
            left: Cell::new(20_000),
            trace: trace.clone(),
            clock: clock.clone(),
            deadline: Cell::new(None),
        }),
        false,
    );
    let plan = with_scope(&store, |scope| scheduler.run(scope, || 0, || clock.get()))?;
    assert_eq!(trace.borrow().len(), 20_000);
    assert!(!plan.immediate);
    assert_eq!(scheduler.stats().turns, 1);
    Ok(())
}

#[test]
fn admitted_reply_commits_once_and_keeps_exact_bytes_after_ack_loss() -> Result<()> {
    let settings = Settings {
        max_batch_bytes: 1024,
        ..Settings::default()
    };
    let mut a = Harness::new(1, settings)?;
    let mut b = Harness::new(2, settings)?;
    a.peer(b.id)?;
    b.peer(a.id)?;
    let address = update!(a, |r| r.request_encoded_until(
        b.id,
        WorkPriority::Interactive,
        origin(a.id),
        "large",
        1,
        vec![3],
        None,
        0,
    ))?
    .unwrap();
    let mut request = update!(a, |r| r.prepare_exchange(Priority::Interactive, 0))?.unwrap();
    let original_request = request.batch.to_batch();
    let ack = update!(b, |r| r.receive_fixture(
        a.id,
        original_request.clone(),
        0,
        || 0
    ))?;
    update!(a, |r| r.finish_exchange(&mut request, Some(ack), 0))?;
    let body = vec![0x5a; settings.max_batch_bytes as usize - 256 - 512 - "large".len()];
    let effects = Cell::new(0);
    update!(b, |r| r.process_one(Priority::Interactive, 0, |_, _, _| {
        effects.set(effects.get() + 1);
        Ok(Decision::Reply(body.clone()))
    }))?;
    update!(b, |r| r.receive_fixture(a.id, original_request, 0, || 0))?;
    assert!(!update!(b, |r| r.process_one(
        Priority::Interactive,
        0,
        |_, _, _| panic!("duplicate effect")
    ))?);
    let mut response = update!(b, |r| r.prepare_exchange(Priority::Control, 0))?.unwrap();
    let original = response.batch.clone();
    assert!(
        matches!(&original.segments[0].frames[0].payload,SharedPayload::Response{id,outcome:SharedOutcome::Reply(bytes),..} if *id==address.id&&bytes.as_slice()==body.as_slice())
    );
    let ack = update!(a, |r| r.receive_fixture(
        b.id,
        response.batch.to_batch(),
        0,
        || 0
    ))?;
    assert_eq!(
        ack,
        Acknowledgement::Accepted(vec![Prefix {
            priority: Priority::Control,
            accepted: 1,
        }])
    );
    update!(b, |r| r.finish_exchange(&mut response, None, 0))?;
    let due = runtime_read!(b, |runtime| runtime.outgoing_readiness(0))
        .deadline
        .unwrap();
    let mut retry = update!(b, |r| r.prepare_exchange(Priority::Control, due))?.unwrap();
    assert_eq!(retry.batch, original);
    let retry_ack = update!(a, |r| r.receive_fixture(
        b.id,
        retry.batch.to_batch(),
        due,
        || 0
    ))?;
    assert_eq!(retry_ack, ack);
    update!(b, |r| r.finish_exchange(&mut retry, Some(retry_ack), due))?;
    assert!(update!(a, |r| r.process_one(
        Priority::Control,
        due,
        |_, _, _| { unreachable!() }
    ))?);
    assert_eq!(effects.get(), 1);
    assert_eq!(read!(b, |r| r.stats())?.outgoing, 0);
    assert_eq!(read!(a, |r| r.result(address))?, Some(Outcome::Reply(body)));
    assert_eq!(b.runtime.scheduler.stats().callback_units, 0);
    Ok(())
}

#[test]
fn oversized_handler_reply_traps() -> Result<()> {
    let settings = Settings {
        max_batch_bytes: 1024,
        ..Settings::default()
    };
    let mut receiver = Harness::new(1, settings)?;
    let sender = principal(2);
    receiver.peer(sender)?;
    let name = "route";
    let request = packet(
        Priority::Interactive,
        vec![Frame {
            sequence: 1,
            required_reader: 1,
            payload: Payload::Request {
                origin: origin(sender),
                id: 1,
                route: name.into(),
                body: vec![],
                expires_at: None,
            },
        }],
    );
    let ack = update!(receiver, |r| r.receive_fixture(sender, request, 0, || 0))?;
    assert_eq!(
        ack,
        Acknowledgement::Accepted(vec![Prefix {
            priority: Priority::Interactive,
            accepted: 1,
        }])
    );
    // The native trap unwinds. Discard the fixture because only the IC can
    // roll back the scheduler and handler state.
    let handler_called = Cell::new(false);
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        update!(receiver, |r| r.process_one(
            Priority::Interactive,
            0,
            |_, _, _| {
                handler_called.set(true);
                let size = settings.max_batch_bytes as usize - 256 - 512 - name.len() + 1;
                Ok(Decision::Reply(vec![0; size]))
            }
        ))
    }));
    assert!(handler_called.get());
    assert!(outcome.is_err());
    Ok(())
}

fn receive_fixture_bytes(batch: &Batch) -> Vec<u8> {
    #[cfg(feature = "tripwire")]
    {
        crate::tripwire::encode_batch(&crate::SharedBatch::from(batch.clone()))
    }
    #[cfg(not(feature = "tripwire"))]
    {
        encode_receive_batch(&SharedBatch::from(batch.clone())).unwrap()
    }
}
fn with_receive_fixture<R>(bytes: &[u8], consume: impl for<'a> FnOnce(BatchRef<'a>) -> R) -> R {
    #[cfg(feature = "tripwire")]
    {
        crate::tripwire::BatchPacket::with_slice(bytes, crate::wire::MAX_WIRE_BYTES, |packet| {
            consume(BatchRef::from_packet(packet).unwrap())
        })
        .unwrap()
    }
    #[cfg(not(feature = "tripwire"))]
    {
        consume(peer::decode_receive_batch(bytes).unwrap())
    }
}

#[test]
fn borrowed_admission_copies_only_accepted_prefix_and_survives_raw_drop_block_retry() -> Result<()>
{
    let mut b = Harness::new(2, Settings::default())?;
    let a = principal(1);
    b.peer(a)?;
    let input = packet(Priority::Interactive, vec![frame(a, 1, 9), frame(a, 2, 7)]);
    let mut raw = receive_fixture_bytes(&input);
    let exact_retry = raw.clone();
    let calls = Cell::new(0);
    let ack = with_receive_fixture(&raw, |decoded| {
        update!(b, |r| r.receive(a, decoded, 0, || {
            let old = calls.replace(calls.get() + 1);
            if old == 0 { 0 } else { 1_000_000_000 }
        }))
    })?;
    assert_eq!(
        ack,
        Acknowledgement::Accepted(vec![Prefix {
            priority: Priority::Interactive,
            accepted: 1
        }])
    );
    assert_eq!(read!(b, |r| r.stats())?.incoming, 1);
    raw.fill(255);
    drop(raw);
    assert!(update!(b, |r| r.process_one(
        Priority::Interactive,
        0,
        |context, route, bytes| {
            assert_eq!(context.origin.operation, [1, 2, 3]);
            assert_eq!(route, "count");
            assert_eq!(bytes, [9]);
            Ok(Decision::Blocked)
        }
    ))?);
    let key = read!(b, |r| r.inbox(None, 1))?.entries[0].key;
    assert!(update!(b, |r| r.resume(key, 1))?);
    let mut trace = vec![];
    drain(&mut b, 1, &mut trace)?;
    assert_eq!(
        with_receive_fixture(&exact_retry, |decoded| update!(b, |r| r.receive(
            a,
            decoded,
            2,
            || 0
        )))?,
        Acknowledgement::Accepted(vec![Prefix {
            priority: Priority::Interactive,
            accepted: 2
        }])
    );
    drop(exact_retry);
    drain(&mut b, 2, &mut trace)?;
    assert_eq!(trace, [9, 7]);
    assert_eq!(
        runtime_read!(b, |runtime| runtime.metrics()).duplicate_frames,
        1
    );
    assert_eq!(read!(b, |r| r.stats())?.incoming, 0);
    Ok(())
}

#[test]
fn borrowed_event_body_outlives_raw_buffer_and_completion_is_consumed_once() -> Result<()> {
    let mut b = Harness::new(2, Settings::default())?;
    let a = principal(1);
    b.peer(a)?;
    let address = update!(b, |r| r.open(a, CompletionKind::Event))?;
    let input = packet(
        Priority::Control,
        vec![Frame {
            sequence: 1,
            required_reader: 1,
            payload: Payload::Event {
                id: address.id,
                body: vec![0x5a; 65537],
            },
        }],
    );
    let mut raw = receive_fixture_bytes(&input);
    with_receive_fixture(&raw, |decoded| {
        update!(b, |r| r.receive(a, decoded, 0, || 0))
    })?;
    raw.fill(0);
    drop(raw);
    assert!(update!(b, |r| r.process_one(
        Priority::Control,
        0,
        |_, _, _| unreachable!()
    ))?);
    let Some(SharedOutcome::Reply(body)) = update!(b, |r| r.take_shared_result(address))? else {
        panic!("event result missing")
    };
    assert_eq!(body.as_slice(), vec![0x5a; 65537].as_slice());
    assert!(update!(b, |r| r.take_shared_result(address))?.is_none());
    Ok(())
}

#[test]
fn prepared_frames_keep_payload_identity_after_queue_growth_and_partial_ack() -> Result<()> {
    let mut a = Harness::new(1, Settings::default())?;
    let destination = principal(2);
    a.peer(destination)?;
    let body = cdk_rsx_collections::nyxus::SharedSlice::copy_from_slice(&vec![0x5a; 4097]);
    update!(a, |r| r.request_encoded_until(
        destination,
        WorkPriority::Interactive,
        origin(a.id),
        "saved.identity",
        1,
        body.clone(),
        Some(9000),
        0,
    ))?
    .unwrap();
    let mut first = update!(a, |r| r.prepare_exchange(Priority::Interactive, 0))?.unwrap();
    let encode = |batch: &SharedBatch| {
        #[cfg(feature = "tripwire")]
        {
            crate::tripwire::encode_envelope(batch)
        }
        #[cfg(not(feature = "tripwire"))]
        {
            encode_receive_batch(batch).unwrap()
        }
    };
    let first_bytes = encode(&first.batch);
    let SharedPayload::Request { body: saved, .. } = &first.batch.segments[0].frames[0].payload
    else {
        panic!("saved request missing")
    };
    #[cfg(not(feature = "tripwire"))]
    assert!(cdk_rsx_collections::nyxus::SharedSlice::ptr_eq(
        saved, &body
    ));
    #[cfg(feature = "tripwire")]
    assert!(crate::transport::memory::v1::PayloadBytes::shares_slice(
        saved, &body
    ));
    // Grow the same outgoing queue while an owned exchange is already live.
    for value in 0..128 {
        update!(a, |r| r.notify_encoded(
            destination,
            WorkPriority::Interactive,
            origin(a.id),
            "later",
            1,
            vec![value],
            0,
        ))?
        .unwrap();
    }
    update!(a, |r| r.finish_exchange(
        &mut first,
        Some(Acknowledgement::Accepted(vec![Prefix {
            priority: Priority::Interactive,
            accepted: 1,
        }])),
        0,
    ))?;
    assert_eq!(read!(a, |r| r.stats())?.outgoing, 128);
    assert_eq!(encode(&first.batch), first_bytes);
    let SharedPayload::Request { body: saved, .. } = &first.batch.segments[0].frames[0].payload
    else {
        panic!("saved request changed after acknowledgement")
    };
    #[cfg(not(feature = "tripwire"))]
    assert!(cdk_rsx_collections::nyxus::SharedSlice::ptr_eq(
        saved, &body
    ));
    #[cfg(feature = "tripwire")]
    assert!(crate::transport::memory::v1::PayloadBytes::shares_slice(
        saved, &body
    ));
    drop(first);
    let mut second = update!(a, |r| r.prepare_exchange(Priority::Interactive, 0))?.unwrap();
    assert_eq!(second.batch.segments[0].frames[0].sequence, 2);
    let exact_retry = second.batch.clone();
    update!(a, |r| r.finish_exchange(&mut second, None, 0))?;
    let at = runtime_read!(a, |runtime| runtime.outgoing_readiness(0))
        .deadline
        .unwrap();
    let mut retry = update!(a, |r| r.prepare_exchange(Priority::Interactive, at))?.unwrap();
    assert_eq!(retry.batch, exact_retry);
    update!(a, |r| r.finish_exchange(
        &mut retry,
        Some(Acknowledgement::Accepted(vec![Prefix {
            priority: Priority::Interactive,
            accepted: 2,
        }])),
        at,
    ))?;
    assert_eq!(read!(a, |r| r.stats())?.outgoing, 127);
    assert_eq!(retry.batch, exact_retry);
    let mut suffix = update!(a, |r| r.prepare_exchange(Priority::Interactive, at))?.unwrap();
    assert_eq!(suffix.batch.segments[0].frames[0].sequence, 3);
    update!(a, |r| r.finish_exchange(&mut suffix, None, at))?;
    assert_eq!(a.runtime.scheduler.stats().callback_units, 0);
    Ok(())
}

#[test]
fn routing_frame_survives_reentrant_incoming_growth_and_block_resume() -> Result<()> {
    let mut b = Harness::new(
        2,
        Settings {
            max_batch_items: 128,
            ..Default::default()
        },
    )?;
    let sender = principal(1);
    b.peer(sender)?;
    let mut first = frame(sender, 1, 9);
    let Payload::Notify { body, .. } = &mut first.payload else {
        unreachable!()
    };
    *body = vec![0x5a; 4097];
    update!(b, |r| r.receive_fixture(
        sender,
        packet(Priority::Interactive, vec![first]),
        0,
        || 0
    ))?;
    update!(b, |r| r.process_one(
        Priority::Interactive,
        0,
        |context, route, bytes| {
            let pointer = bytes.as_ptr();
            assert_eq!(context.origin.operation, [1, 2, 3]);
            assert_eq!(route, "count");
            assert_eq!(bytes, vec![0x5a; 4097]);
            let appended = (2..=129)
                .map(|sequence| frame(sender, sequence, sequence as u8))
                .collect();
            let ack =
                r.receive_fixture(sender, packet(Priority::Interactive, appended), 0, || 0)?;
            assert_eq!(
                ack,
                Acknowledgement::Accepted(vec![Prefix {
                    priority: Priority::Interactive,
                    accepted: 129
                }])
            );
            assert_eq!(bytes.as_ptr(), pointer);
            assert_eq!(bytes, vec![0x5a; 4097]);
            Ok(Decision::Blocked)
        }
    ))?;
    assert_eq!(read!(b, |r| r.stats())?.incoming, 129);
    let inbox = read!(b, |r| r.inbox(None, 128))?;
    let first_key = inbox.entries[0].key;
    assert_eq!(first_key.sequence, 1);
    assert!(inbox.entries[0].blocked);
    let mut seen = Vec::new();
    drain(&mut b, 0, &mut seen)?;
    assert_eq!(seen, (2..=129).map(|v| v as u8).collect::<Vec<_>>());
    assert_eq!(read!(b, |r| r.stats())?.incoming, 1);
    assert!(update!(b, |r| r.resume(first_key, 1))?);
    update!(b, |r| r.process_one(
        Priority::Interactive,
        1,
        |context, route, bytes| {
            assert_eq!(context.origin.operation, [1, 2, 3]);
            assert_eq!(route, "count");
            assert_eq!(bytes, vec![0x5a; 4097]);
            Ok(Decision::Reply(vec![]))
        }
    ))?;
    assert_eq!(read!(b, |r| r.stats())?.incoming, 0);
    println!(
        "inline frame sizes: SharedFrame={} Incoming={} Lane={}",
        std::mem::size_of::<SharedFrame>(),
        std::mem::size_of::<crate::transport::memory::v1::Incoming>(),
        std::mem::size_of::<crate::transport::memory::v1::Lane>(),
    );
    Ok(())
}

#[test]
fn origin_free_controls_keep_peer_id_kind_and_response_route_authority() -> Result<()> {
    let mut host = Harness::new(1, Settings::default())?;
    let producer = principal(2);
    let other = principal(3);
    host.peer(producer)?;
    host.peer(other)?;
    let response = update!(host, |r| r.request_encoded_until(
        producer,
        WorkPriority::Interactive,
        origin(host.id),
        "expected",
        1,
        vec![7],
        None,
        0
    ))?
    .unwrap();
    let event = update!(host, |r| r.open(producer, CompletionKind::Event))?;
    let deliver = |sender, sequence, payload| -> Result<()> {
        let bytes = receive_fixture_bytes(&packet(
            Priority::Control,
            vec![Frame {
                sequence,
                required_reader: 1,
                payload,
            }],
        ));
        let ack = with_receive_fixture(&bytes, |batch| {
            update!(host, |r| r.receive(sender, batch, 0, &mut || 0))
        })?;
        assert_eq!(
            ack,
            Acknowledgement::Accepted(vec![Prefix {
                priority: Priority::Control,
                accepted: sequence
            }])
        );
        assert!(update!(host, |r| r.process_one(
            Priority::Control,
            0,
            |_, _, _| panic!("control entered business router")
        ))?);
        Ok(())
    };
    deliver(
        other,
        1,
        Payload::Response {
            id: response.id,
            route: "expected".into(),
            outcome: Outcome::Reply(vec![99]),
        },
    )?;
    assert_eq!(read!(host, |r| r.result(response))?, None);
    let invalid = [
        Payload::Response {
            id: response.id + 99,
            route: "expected".into(),
            outcome: Outcome::Reply(vec![98]),
        },
        Payload::Response {
            id: event.id,
            route: "expected".into(),
            outcome: Outcome::Reply(vec![97]),
        },
        Payload::Event {
            id: response.id,
            body: vec![96],
        },
        Payload::Response {
            id: response.id,
            route: "wrong".into(),
            outcome: Outcome::Reply(vec![95]),
        },
    ];
    for (index, payload) in invalid.into_iter().enumerate() {
        deliver(producer, index as u64 + 1, payload)?;
        assert_eq!(read!(host, |r| r.result(response))?, None);
        assert_eq!(read!(host, |r| r.result(event))?, None);
    }
    deliver(
        producer,
        5,
        Payload::Response {
            id: response.id,
            route: "expected".into(),
            outcome: Outcome::Reply(vec![8]),
        },
    )?;
    deliver(
        producer,
        6,
        Payload::Event {
            id: event.id,
            body: vec![9],
        },
    )?;
    assert_eq!(
        update!(host, |r| r.take_result(response))?,
        Some(Outcome::Reply(vec![8]))
    );
    assert_eq!(
        update!(host, |r| r.take_result(event))?,
        Some(Outcome::Reply(vec![9]))
    );
    assert_eq!(update!(host, |r| r.take_result(response))?, None);
    assert_eq!(read!(host, |r| r.stats())?.incoming, 0);
    Ok(())
}
