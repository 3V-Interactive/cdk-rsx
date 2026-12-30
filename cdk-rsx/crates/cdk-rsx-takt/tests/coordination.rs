//! Source-derived subscription and exact-event retention tests on root-owned native Reactor.
use cdk_rsx::Principal;
use cdk_rsx_reactor::{
    Address, Decision, Origin, Reactor, WorkPriority,
    scheduler::{Readiness, Scheduler},
};
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_reactor::{
    ReactorView,
    memory::v1::{ReactorMemory, RuntimeMemory},
};
use cdk_rsx_store::{Actor, ChildSlot, MemoryKey, ModuleMemory, Scope, Store};
use cdk_rsx_takt::{Key, Problem, coordination::*};
use std::rc::Rc;
fn encode<T: MessageEncode>(v: T) -> Result<Vec<u8>> {
    #[cfg(feature = "tripwire-workload")]
    {
        cdk_rsx_reactor::tripwire_codec::encode(&v)
    }
    #[cfg(not(feature = "tripwire-workload"))]
    {
        cdk_rsx::wire::encode(&v, cdk_rsx_reactor::wire::PAYLOAD_LIMITS)
            .map_err(|_| Error::Codec("test encoding"))
    }
}
fn decode<T: MessageDecode>(b: &[u8]) -> Option<T> {
    #[cfg(feature = "tripwire-workload")]
    {
        cdk_rsx_reactor::tripwire_codec::decode(b).ok()
    }
    #[cfg(not(feature = "tripwire-workload"))]
    {
        cdk_rsx::wire::decode(b, cdk_rsx_reactor::wire::PAYLOAD_LIMITS).ok()
    }
}
struct Root;
cdk_rsx_store::module_children! { struct Children {
    runtime: ChildSlot<RuntimeMemory>,
    reactor: ChildSlot<ReactorMemory>,
} }
const ROOT: MemoryKey<Root> = unsafe { MemoryKey::new() };
const PHYSICAL: cdk_rsx_memory_abi::Physical =
    cdk_rsx_memory_abi::physical::<cdk_rsx_store::PhysicalModule<Root>>();
unsafe impl ModuleMemory for Root {
    type Data = ();
    type Children = Children;
    const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "takt/coordination-test-root/v1",
        &[include_str!("coordination.rs")],
        &[RuntimeMemory::CONTRACT, ReactorMemory::CONTRACT],
    );
    fn physical_contract() -> [u8; 32] {
        PHYSICAL.digest()
    }
}
struct Services {
    reactor: Rc<Reactor>,
    coordination: Rc<Coordinator>,
}
struct App<'a, 's> {
    services: &'a Services,
    scope: &'a Scope<'s>,
}
impl<'a, 's> App<'a, 's> {
    fn reactor(&self) -> ReactorView<'a, Scope<'s>> {
        self.services.reactor.view(self.scope)
    }
    fn coordination(&self) -> CoordinatorView<'a, Scope<'s>> {
        self.services.coordination.view(self.scope)
    }
}
struct Harness {
    app: Services,
    actor: Actor<Root>,
    id: Principal,
    runtime: Rc<Runtime>,
}
impl Harness {
    fn new(id: u8) -> Result<Self> {
        let id = Principal::from_slice(&[id, 1]);
        let store = Store::default();
        let actor = store.install(&ROOT, |scope| {
            let root = scope.create(&ROOT, ())?;
            let children = root.reference().children(scope, &ROOT)?;
            children.runtime.attach(
                scope,
                cdk_rsx_reactor::new_runtime_memory(scope, id, 1).expect("valid runtime"),
            )?;
            children.reactor.attach(
                scope,
                cdk_rsx_reactor::new_reactor_memory(scope, Default::default())
                    .expect("valid settings"),
            )?;
            drop(children);
            Ok(root)
        })?;
        let (runtime_memory, reactor_memory) = actor.read(|scope, root| {
            let children = root.children(scope, &ROOT)?;
            Ok((
                children.runtime.reference(scope)?.unwrap(),
                children.reactor.reference(scope)?.unwrap(),
            ))
        })?;
        let scheduler = Scheduler::new(Default::default())?;
        let reactor = actor.read(|scope, _| {
            Ok((|| -> Result<_> {
                let rt = cdk_rsx_reactor::Runtime::bind(
                    scope,
                    runtime_memory,
                    id,
                    1,
                    scheduler.clone(),
                )?;
                Reactor::bind(scope, reactor_memory, Default::default(), rt)
            })())
        })??;
        let runtime = Runtime::new(scheduler);
        let coordination = Coordinator::new(reactor.clone(), runtime.clone());
        Ok(Self {
            app: Services {
                reactor,
                coordination,
            },
            actor,
            id,
            runtime,
        })
    }
    fn peer(&self, id: Principal) -> Result<()> {
        self.run(|app| {
            app.reactor().add_peer(id, 0)?;
            Ok(())
        })
    }
    fn run<T>(&self, f: impl FnOnce(&App<'_, '_>) -> Result<T>) -> Result<T> {
        self.actor.with(|scope, _| {
            Ok(f(&App {
                services: &self.app,
                scope,
            }))
        })?
    }
}
fn transfer(from: &Harness, to: &Harness, p: cdk_rsx_reactor::Priority) -> Result<()> {
    let mut ex = from.run(|app| {
        Ok(app
            .reactor()
            .prepare_exchange(p, 0)?
            .expect("queued exchange"))
    })?;
    let ack = to.run(|app| {
        app.reactor()
            .receive(from.id, (&ex.batch.to_batch()).into(), 0, || 0)
    })?;
    from.run(|app| app.reactor().finish_exchange(&mut ex, Some(ack), 0))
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
    let context = cdk_rsx_reactor::Context {
        peer,
        origin: Origin {
            caller: peer,
            issuer: peer,
            operation: vec![],
        },
        priority: cdk_rsx_reactor::Priority::Interactive,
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
            &r.reactor(),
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
            &r.reactor(),
            context.clone(),
            make(),
            |_, _| false,
            |_| topic(),
            |_| panic!("unauthorized child was admitted"),
        )?;
        assert_eq!(denied, Decision::Blocked);
        let mut oversized = make();
        oversized.topic.key = vec![0; 512];
        let long_topic = oversized.topic.clone();
        assert_eq!(
            receiver.receive(
                &r.reactor(),
                context.clone(),
                oversized,
                |_, _| true,
                |_| long_topic,
                |_| panic!("unsubscribable child was admitted")
            )?,
            Decision::Blocked
        );
        let mut wrong = make();
        wrong.target.canister = Principal::anonymous();
        assert_eq!(
            receiver.receive(
                &r.reactor(),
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
fn topic_limit_applies_to_the_encoded_identity_before_opening_an_address() -> Result<()> {
    let a = Harness::new(1)?;
    let peer = Principal::from_slice(&[2, 1]);
    a.peer(peer)?;
    a.run(|r| {
        let mut plan = Client::<u64>::new("child", 1).plan(
            peer,
            a.id,
            &37,
            topic(),
            WorkPriority::Interactive,
        )?;
        // The chain and encoded key length count toward Reactor's 512 bytes.
        plan.topic.key = vec![0; 512];
        let overhead = encode(&plan.topic)?.len()
            - plan.topic.key.len()
            - usize::from(!cfg!(feature = "tripwire-workload"));
        plan.topic.key.truncate(513 - overhead);
        assert_eq!(
            r.coordination().enqueue(key(), key(), plan.clone(), 0)?,
            Err(cdk_rsx_reactor::wire::SendError::TooLarge)
        );
        assert_eq!(r.coordination().pending()?, 0);
        assert_eq!(r.reactor().stats()?.completions, 0);
        assert_eq!(r.reactor().stats()?.outgoing, 0);
        plan.topic.key.pop();
        assert_eq!(r.coordination().enqueue(key(), key(), plan, 0)?, Ok(()));
        Ok(())
    })
}
#[test]
fn rejected_child_event_retains_exact_delivery_until_explicit_resume_succeeds() -> Result<()> {
    for problem in [
        Problem::Pending,
        Problem::Missing,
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
        transfer(&a, &b, cdk_rsx_reactor::Priority::Interactive)?;
        b.run(|r| {
            assert!(r.reactor().process_one(
                cdk_rsx_reactor::Priority::Interactive,
                0,
                |ctx, route, bytes| {
                    assert_eq!(route, ROUTE);
                    Receiver::<u64>::new("child", 1).dispatch(
                        &r.reactor(),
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
                            )?;
                            Ok(Ok(1))
                        },
                    )
                }
            )?);
            assert!(r.reactor().fanout_one(0)?);
            Ok(())
        })?;
        transfer(&b, &a, cdk_rsx_reactor::Priority::Control)?;
        a.run(|r| {
            assert!(r.reactor().process_one(
                cdk_rsx_reactor::Priority::Control,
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
        if problem == Problem::Missing {
            let stale = Key {
                visit: key().visit - 1,
                ..key()
            };
            assert!(!a.run(|r| r.coordination().resume_for_visit(stale, 0))?);
            assert_eq!(a.runtime.readiness(0), Readiness::default());
            for _ in 0..2 {
                assert!(a.run(|r| r.coordination().resume_for_visit(key(), 0))?);
            }
        } else {
            assert!(a.run(|r| r.coordination().resume(0, 0))?);
        }
        assert_eq!(
            a.runtime.readiness(0).priority,
            Some(cdk_rsx_reactor::Priority::Control)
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
            assert!(!r.coordination().resume_for_visit(key(), 0)?);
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
fn ambiguous_visit_does_not_queue_either_binding() -> Result<()> {
    let a = Harness::new(1)?;
    let b = Harness::new(2)?;
    a.peer(b.id)?;
    a.run(|r| {
        for execution in [7, 8] {
            let operation = Key { execution, ..key() };
            let plan = Client::<u64>::new("child", 1).plan(
                b.id,
                a.id,
                &37,
                topic(),
                WorkPriority::Interactive,
            )?;
            assert_eq!(r.coordination().enqueue(operation, key(), plan, 0)?, Ok(()));
        }
        assert!(matches!(
            r.coordination().resume_for_visit(key(), 0),
            Err(Error::InvalidInput(_))
        ));
        assert_eq!(r.coordination().pending()?, 2);
        Ok(())
    })?;
    assert_eq!(a.runtime.readiness(0), Readiness::default());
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
