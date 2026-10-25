//! Source-derived subscription and exact-event retention tests on heap Reactor.
use cdk_rsx::Principal;
use hrrt_common::{Error, Result};
use hrrt_reactor::{
    Address, Decision, Origin, Reactor, WorkPriority,
    scheduler::{Readiness, Scheduler},
};
use hrrt_takt::{Key, Problem, coordination::*};
use std::rc::Rc;
fn encode<T: serde::Serialize>(v: T) -> Result<Vec<u8>> {
    cdk_rsx::wire::encode(&v, hrrt_reactor::wire::PAYLOAD_LIMITS)
        .map_err(|_| Error::Codec("test encoding"))
}
fn decode<T: serde::Serialize + for<'de> serde::Deserialize<'de>>(b: &[u8]) -> Option<T> {
    cdk_rsx::wire::decode(b, hrrt_reactor::wire::PAYLOAD_LIMITS).ok()
}
struct App {
    reactor: Rc<Reactor>,
    coordination: Rc<Coordinator>,
}
impl App {
    fn reactor(&self) -> &Reactor {
        &self.reactor
    }
    fn coordination(&self) -> &Coordinator {
        &self.coordination
    }
}
struct Harness {
    app: App,
    id: Principal,
    runtime: Rc<Runtime>,
}
impl Harness {
    fn new(id: u8) -> Result<Self> {
        let id = Principal::from_slice(&[id, 1]);
        let scheduler = Scheduler::new(Default::default())?;
        let rt = hrrt_reactor::Runtime::new(id, 1, scheduler.clone())?;
        let reactor = Reactor::new(Default::default(), rt)?;
        let runtime = Runtime::new(scheduler);
        let coordination = Coordinator::new(reactor.clone(), runtime.clone());
        Ok(Self {
            app: App {
                reactor,
                coordination,
            },
            id,
            runtime,
        })
    }
    fn peer(&self, id: Principal) -> Result<()> {
        self.app.reactor.add_peer(id, 0)?;
        Ok(())
    }
    fn run<T>(&self, f: impl FnOnce(&App) -> Result<T>) -> Result<T> {
        f(&self.app)
    }
}
fn transfer(from: &Harness, to: &Harness, p: hrrt_reactor::Priority) -> Result<()> {
    let mut ex = from
        .app
        .reactor
        .prepare_exchange(p, 0)?
        .expect("queued exchange");
    let ack = to
        .app
        .reactor
        .receive(from.id, (&ex.batch.to_batch()).into(), 0, || 0)?;
    from.app.reactor.finish_exchange(&mut ex, Some(ack), 0)
}
fn topic() -> Topic {
    Topic {
        chain: 7,
        key: b"order:37".to_vec(),
    }
}
fn key() -> Key {
    Key {
        namespace: 3,
        execution: 8,
        node: 2,
        visit: 4,
        version: 1,
    }
}
#[test]
fn receiver_subscribes_before_child_admission_and_cleans_busy_subscription() -> Result<()> {
    let a = Harness::new(1)?;
    let peer = Principal::from_slice(&[2, 1]);
    a.peer(peer)?;
    let context = hrrt_reactor::Context {
        peer,
        origin: Origin {
            caller: peer,
            issuer: peer,
            operation: vec![],
        },
        priority: hrrt_reactor::Priority::Interactive,
        request: None,
    };
    let make = || Request {
        workflow: "child".into(),
        version: 1u32.into(),
        input: encode(4u64).unwrap(),
        topic: topic(),
        target: WireAddress {
            canister: peer,
            id: 8u64.into(),
        },
    };
    a.run(|r| {
        let receiver = Receiver::<u64>::new("child", 1);
        let result = receiver.receive(
            r.reactor(),
            context.clone(),
            make(),
            |_, _| true,
            |_| topic(),
            |_| {
                assert_eq!(r.reactor().stats()?.subscriptions, 1);
                Ok(Err(Problem::Busy))
            },
        )?;
        assert_eq!(result, Decision::Later);
        assert_eq!(r.reactor().stats()?.subscriptions, 0);
        let denied = receiver.receive(
            r.reactor(),
            context.clone(),
            make(),
            |_, _| false,
            |_| topic(),
            |_| panic!("unauthorized child was admitted"),
        )?;
        assert_eq!(denied, Decision::Blocked);
        let mut wrong = make();
        wrong.target.canister = Principal::anonymous();
        assert_eq!(
            receiver.receive(
                r.reactor(),
                context.clone(),
                wrong,
                |_, _| true,
                |_| topic(),
                |_| panic!("forged return address")
            )?,
            Decision::Blocked
        );
        assert_eq!(r.reactor().stats()?.subscriptions, 0);
        Ok(())
    })
}
#[test]
fn rejected_child_event_retains_exact_delivery_until_explicit_resume_succeeds() -> Result<()> {
    for problem in [
        Problem::Pending,
        Problem::PayloadTooLarge,
        Problem::StaleKey,
    ] {
        let a = Harness::new(1)?;
        let b = Harness::new(2)?;
        a.peer(b.id)?;
        b.peer(a.id)?;
        let mut saved_event = None;
        a.run(|r| {
            let plan = Client::<u64>::new("child", 1).plan(
                b.id,
                a.id,
                &37,
                topic(),
                WorkPriority::Interactive,
            )?;
            assert_eq!(r.coordination().enqueue(key(), key(), plan, 0)?, Ok(()));
            assert_eq!(r.coordination().pending()?, 1);
            Ok(())
        })?;
        transfer(&a, &b, hrrt_reactor::Priority::Interactive)?;
        b.run(|r| {
            assert!(r.reactor().process_one(
                hrrt_reactor::Priority::Interactive,
                0,
                |ctx, route, bytes| {
                    assert_eq!(route, ROUTE);
                    Receiver::<u64>::new("child", 1).dispatch(
                        r.reactor(),
                        ctx.clone(),
                        bytes,
                        |_, input| *input == 37,
                        |_| topic(),
                        |_| {
                            r.coordination().publish(
                                7,
                                19,
                                [Publication {
                                    key: topic().key,
                                    payload: vec![9],
                                }],
                                ctx.origin,
                            )?;
                            Ok(Ok(1))
                        },
                    )
                }
            )?);
            assert!(r.reactor().fanout_one(0)?);
            Ok(())
        })?;
        transfer(&b, &a, hrrt_reactor::Priority::Control)?;
        a.run(|r| {
            assert!(r.reactor().process_one(
                hrrt_reactor::Priority::Control,
                0,
                |_, _, _| panic!("event must not route to app")
            )?);
            assert!(r.coordination().process_one(0, |target, producer, bytes| {
                assert_eq!(target, key());
                assert_eq!(producer, b.id);
                let event = decode::<Event>(bytes).unwrap();
                assert_eq!(event.target, EventAddress::from(key()));
                assert_eq!(event.block, 19u64);
                assert_eq!(event.payload, vec![9]);
                saved_event = Some(bytes.to_vec());
                Ok(Err(problem.clone()))
            })?);
            assert_eq!(r.coordination().pending()?, 1);
            assert_eq!(r.reactor().stats()?.completions, 1);
            Ok(())
        })?;
        assert_eq!(
            a.runtime.readiness(0).deadline,
            (problem == Problem::Pending).then_some(1_000_000)
        );
        assert!(a.app.coordination.resume(0, 0)?);
        assert_eq!(
            a.runtime.readiness(0).priority,
            Some(hrrt_reactor::Priority::Control)
        );
        a.run(|r| {
            assert!(r.coordination().process_one(0, |target, producer, bytes| {
                assert_eq!(target, key());
                assert_eq!(producer, b.id);
                assert_eq!(Some(bytes), saved_event.as_deref());
                Ok(Ok(()))
            })?);
            assert_eq!(r.coordination().pending()?, 0);
            assert_eq!(r.reactor().stats()?.completions, 0);
            assert!(
                !r.coordination()
                    .process_one(0, |_, _, _| panic!("event repeated"))?
            );
            Ok(())
        })?;
        assert_eq!(a.runtime.readiness(0), Readiness::default());
    }
    Ok(())
}
#[test]
fn finite_wire_addresses_and_topic_identity_are_typed() {
    let wide = WireAddress {
        canister: Principal::anonymous(),
        id: u64::MAX,
    };
    assert_eq!(Address::try_from(wide).unwrap().id, u64::MAX);
    let a = encode(Topic {
        chain: 1,
        key: vec![2, 3],
    })
    .unwrap();
    let b = encode(Topic {
        chain: 2,
        key: vec![1, 3],
    })
    .unwrap();
    assert_ne!(a, b);
}
