
use super::*;
use cdk_rsx_engine_hylix::Codec;
use cdk_rsx_store::{Actor, ChildSlot, MemoryKey, PhysicalModule};
struct TestMemory;
cdk_rsx_store::module_children! {struct TestChildren{runtime:ChildSlot<v1::RuntimeMemory>,reactor:ChildSlot<v1::ReactorMemory>}}
const TEST_KEY: MemoryKey<TestMemory> = unsafe { MemoryKey::new() };
const TEST_ABI: cdk_rsx_memory_abi::Physical =
    cdk_rsx_memory_abi::physical::<PhysicalModule<TestMemory>>();
unsafe impl cdk_rsx_store::ModuleMemory for TestMemory {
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
                let saved = cdk_rsx_store::hylix::read(runtime_ref, scope, &memory::RUNTIME_KEY)?;
                let settings =
                    cdk_rsx_store::hylix::read(reactor_ref, scope, &memory::REACTOR_KEY)?.settings;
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
    let store =
        cdk_rsx_common::hylix::initialize(cdk_rsx_store::Store::default(), [0xa9; 32]).unwrap();
    actor_in(id, store)
}
fn actor_in(id: u8, store: cdk_rsx_store::Store) -> Harness {
    let settings = Settings::default();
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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct StorageTrace {
    calls: usize,
    allocations: usize,
    frees: usize,
    writes: Vec<(cdk_rsx_engine_hylix::Block, u64, Vec<u8>)>,
}
struct ObservedStorage {
    arena: cdk_rsx_engine_hylix::Arena<cdk_rsx_platform::memory::VecMemory>,
    trace: ServiceRc<RefCell<StorageTrace>>,
}
impl cdk_rsx_engine_hylix::Storage for ObservedStorage {
    fn frame_begin(&self, writable: bool) -> cdk_rsx_engine_hylix::Result<()> { self.arena.frame_begin(writable) }
    fn frame_finish(&mut self) -> cdk_rsx_engine_hylix::Result<()> { self.arena.frame_finish() }
    fn frame_discard(&self) { self.arena.frame_discard(); }

    fn allocate(&mut self, len: u64) -> cdk_rsx_engine_hylix::Result<cdk_rsx_engine_hylix::Block> {
        let block = self.arena.allocate(len)?;
        let mut trace = self.trace.borrow_mut();
        trace.calls += 1;
        trace.allocations += 1;
        Ok(block)
    }
    fn deallocate(&mut self, block: cdk_rsx_engine_hylix::Block) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.deallocate(block)?;
        let mut trace = self.trace.borrow_mut();
        trace.calls += 1;
        trace.frees += 1;
        Ok(())
    }
    fn resize(&mut self, block: cdk_rsx_engine_hylix::Block, len: u64) -> cdk_rsx_engine_hylix::Result<cdk_rsx_engine_hylix::Block> {
        self.trace.borrow_mut().calls += 1;
        self.arena.resize(block, len)
    }
    fn len(&self, block: cdk_rsx_engine_hylix::Block) -> cdk_rsx_engine_hylix::Result<u64> {
        self.trace.borrow_mut().calls += 1;
        self.arena.len(block)
    }
    fn read(&self, block: cdk_rsx_engine_hylix::Block, at: u64, out: &mut [u8]) -> cdk_rsx_engine_hylix::Result<()> {
        self.trace.borrow_mut().calls += 1;
        self.arena.read(block, at, out)
    }
    fn read_with(&self, block: cdk_rsx_engine_hylix::Block, at: u64, len: usize, visit: &mut dyn FnMut(&[u8]) -> cdk_rsx_engine_hylix::Result<()>) -> cdk_rsx_engine_hylix::Result<()> {
        self.trace.borrow_mut().calls += 1;
        self.arena.read_with(block, at, len, visit)
    }
    fn write(&mut self, block: cdk_rsx_engine_hylix::Block, at: u64, bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.write(block, at, bytes)?;
        let mut trace = self.trace.borrow_mut();
        trace.calls += 1;
        trace.writes.push((block, at, bytes.to_vec()));
        Ok(())
    }
}
fn observed_store() -> (cdk_rsx_store::Store, ServiceRc<RefCell<StorageTrace>>) {
    let trace = ServiceRc::new(RefCell::new(StorageTrace::default()));
    let store = cdk_rsx_store::Store::default().with_hylix(ObservedStorage {
        arena: cdk_rsx_engine_hylix::Arena::format(cdk_rsx_platform::memory::VecMemory::new(), [0xa9; 32]).unwrap(),
        trace: trace.clone(),
    }).unwrap();
    (store, trace)
}
fn notification(sender: Principal, sequence: u64) -> Frame {
    Frame {
        sequence,
        origin: Origin { caller: sender, issuer: sender, operation: vec![1, 2, 3] },
        required_reader: 1,
        payload: Payload::Notify { route: "batch".into(), body: vec![sequence as u8] },
    }
}

#[test]
fn receive_publishes_one_peer_row_for_a_bounded_fresh_batch() -> Result<()> {
    let (store, trace) = observed_store();
    let h = actor_in(1, store);
    h.with(|r| {
        let sender = Principal::from_slice(&[2]);
        r.add_peer(sender, 0)?;
        trace.borrow_mut().writes.clear();
        let ack = r.receive_fixture(sender, Batch {
            version: WIRE_VERSION,
            segments: vec![Segment {
                priority: Priority::Interactive,
                frames: (1..=64).map(|sequence| notification(sender, sequence)).collect(),
            }],
        }, 0, 0)?;
        assert_eq!(ack, Acknowledgement::Accepted(vec![Prefix { priority: Priority::Interactive, accepted: 64 }]));
        // An Edit publishes precisely its encoded value span. Incoming/tree
        // writes have different spans; decode the one Peer publication too.
        let trace = trace.borrow();
        let publications: Vec<_> = trace.writes.iter().filter(|(_, _, bytes)| bytes.len() == Peer::SIZE).collect();
        assert_eq!(publications.len(), 1, "64 admissions share one peer Edit");
        let peer = Peer::decode(&publications[0].2).unwrap();
        assert_eq!(peer.lanes[Priority::Interactive.rank()].accepted, 64);
        assert_eq!(peer.lanes[Priority::Interactive.rank()].incoming.len(), 64);
        drop(trace);
        assert_eq!(r.stats()?.incoming, 64);
        assert_eq!(r.runtime.metrics().accepted_frames, 64);
        Ok(())
    })
}

#[test]
fn receive_checks_each_fresh_frame_and_stops_only_its_sorted_segment() -> Result<()> {
    let h = actor(1);
    h.with(|r| {
        let sender = Principal::from_slice(&[2]);
        r.add_peer(sender, 0)?;
        r.receive_fixture(sender, Batch {
            version: WIRE_VERSION,
            segments: vec![Segment { priority: Priority::Interactive, frames: vec![notification(sender, 1), notification(sender, 2)] }],
        }, 0, 0)?;
        let batch = Batch {
            version: WIRE_VERSION,
            segments: vec![
                Segment { priority: Priority::Maintenance, frames: vec![notification(sender, 1), notification(sender, 2), notification(sender, 3)] },
                Segment { priority: Priority::Interactive, frames: vec![notification(sender, 1), notification(sender, 2), notification(sender, 4), notification(sender, 3)] },
                Segment { priority: Priority::Control, frames: vec![notification(sender, 1), notification(sender, 2), notification(sender, 3)] },
            ],
        };
        let budget = r.settings.scheduler.instruction_budget;
        let mut meter = ReceiveMeter::samples(&[0, budget, 0, 0, budget]);
        let ack = r.receive_metered(sender, (&batch).into(), 0, &mut meter)?;
        assert_eq!(ack, Acknowledgement::Accepted(vec![
            Prefix { priority: Priority::Control, accepted: 1 },
            Prefix { priority: Priority::Interactive, accepted: 2 },
            Prefix { priority: Priority::Maintenance, accepted: 1 },
        ]));
        assert_eq!(meter.samples.unwrap().1, 5, "duplicates skip the meter; fresh gaps still sample it");
        assert_eq!(r.stats()?.incoming, 4);
        assert_eq!(r.runtime.metrics().duplicate_frames, 2);
        let state = r.state.borrow();
        let peer = state.peers.get(sender.as_slice()).unwrap();
        for priority in Priority::ALL {
            let lane = &peer.lanes[priority.rank()];
            let accepted = if priority == Priority::Interactive { 2 } else { 1 };
            assert_eq!(lane.incoming.len(), accepted as usize);
            assert!(lane.incoming.get(&(accepted + 1)).is_none(), "budget/gap suffix remains unsaved");
        }
        drop(peer);
        drop(state);
        // Retry the exact frames with an unlimited meter. The Interactive gap
        // still stops before its later seq3, and an older last value clamps ack.
        let ack = r.receive_fixture(sender, batch, 1, 0)?;
        assert_eq!(ack, Acknowledgement::Accepted(vec![
            Prefix { priority: Priority::Control, accepted: 3 },
            Prefix { priority: Priority::Interactive, accepted: 2 },
            Prefix { priority: Priority::Maintenance, accepted: 3 },
        ]));
        let older = Batch { version: WIRE_VERSION, segments: vec![Segment { priority: Priority::Control, frames: vec![notification(sender, 1)] }] };
        assert_eq!(r.receive_fixture(sender, older, 2, budget)?, Acknowledgement::Accepted(vec![Prefix { priority: Priority::Control, accepted: 1 }]));
        assert_eq!(r.stats()?.incoming, 8);
        Ok(())
    })
}

#[test]
fn typed_frame_snapshots_preserve_every_descriptor_without_storage_or_new_edges() {
    let (store, trace) = observed_store();
    store.with(|_| {
        let sender = Principal::from_slice(&[2]);
        let payloads = [
            Payload::Request { id: 41, route: "req".into(), body: vec![4; 4097], expires_at: Some(u64::MAX) },
            Payload::Request { id: 42, route: "req-none".into(), body: vec![], expires_at: None },
            Payload::Response { id: 43, route: "res".into(), outcome: Outcome::Reply(vec![5; 4097]) },
            Payload::Response { id: 44, route: "expired".into(), outcome: Outcome::Expired },
            Payload::Notify { route: "note".into(), body: vec![6; 4097] },
            Payload::Event { id: 45, body: vec![7; 4097] },
        ];
        for (index, payload) in payloads.into_iter().enumerate() {
            let mut frame = notification(sender, index as u64 + 1);
            frame.required_reader = 17;
            frame.payload = payload;
            let owner = SharedFrame::from(frame);
            let owned = owner.to_owned(); // Fill every transient cache first.
            let encoded = cdk_rsx_engine_hylix::encode(&owner);
            let before = trace.borrow().clone();
            // SAFETY: owner is not moved, published or retired until alias drops.
            let alias = unsafe { owner.snapshot_handle() };
            assert_eq!(cdk_rsx_engine_hylix::encode(&alias), encoded);
            assert_eq!(*trace.borrow(), before, "snapshot and descriptor encoding have zero provider operations");
            assert_eq!(alias.to_owned(), owned);
            drop(alias);
            assert_eq!(owner.to_owned(), owned);
            cdk_rsx_common::hylix::retire(owner);
        }
        assert_eq!(trace.borrow().allocations, trace.borrow().frees, "alias Drop adds or retires no stable edge");
        Ok(())
    }).unwrap();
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
            bytes.share(),
            None,
            0,
        )?
        .unwrap();
        let mut ex = a.prepare_exchange(Priority::Interactive, 0)?.unwrap();
        let SharedPayload::Request { body, route, .. } = &ex.batch.segments[0].frames[0].payload
        else {
            unreachable!()
        };
        assert!(body.same(&bytes));
        let saved_route = cdk_rsx_engine_hylix::encode(route);
        let origin = cdk_rsx_engine_hylix::Block::decode(&cdk_rsx_engine_hylix::encode(
            &ex.batch.segments[0].frames[0].origin,
        ))
        .unwrap();
        let header = ex.batch.segments[0].frames[0].to_owned();
        a.finish_exchange(&mut ex, None, 0)?;
        drop(ex);
        let body_block = cdk_rsx_engine_hylix::Block::decode(&cdk_rsx_engine_hylix::encode(&bytes)[..cdk_rsx_engine_hylix::Block::SIZE]).unwrap();
        assert!(
            cdk_rsx_engine_hylix::with_storage_read(|storage| cdk_rsx_engine_hylix::read_value::<u64>(
                storage, body_block, 0
            ))
            .unwrap()
                > 1
        );
        let due = a.runtime.outgoing_readiness(0).deadline.unwrap();
        let mut retry = a.prepare_exchange(Priority::Interactive, due)?.unwrap();
        let frame = &retry.batch.segments[0].frames[0];
        assert_eq!(frame.to_owned(), header);
        assert_eq!(
            cdk_rsx_engine_hylix::Block::decode(&cdk_rsx_engine_hylix::encode(&frame.origin)).unwrap(),
            origin
        );
        let SharedPayload::Request { body, route, .. } = &frame.payload else {
            unreachable!()
        };
        assert!(body.same(&bytes));
        assert_eq!(cdk_rsx_engine_hylix::encode(route), saved_route);
        a.finish_exchange(
            &mut retry,
            Some(Acknowledgement::Accepted(vec![Prefix {
                priority: Priority::Interactive,
                accepted: 1,
            }])),
            due,
        )?;
        drop(retry);
        assert_eq!(
            cdk_rsx_engine_hylix::with_storage_read(|storage| cdk_rsx_engine_hylix::read_value::<u64>(
                storage, body_block, 0
            ))
            .unwrap(),
            1
        );
        assert!(cdk_rsx_engine_hylix::with_storage_read(|storage| storage.len(origin)).is_err());
        assert_eq!(a.stats()?.outgoing, 0);
        assert_eq!(bytes.as_slice(), vec![7; 65537].as_slice(), "ack retires only Reactor's owning edge");
        cdk_rsx_common::hylix::retire(bytes);
        Ok(())
    })
}
#[test]
fn rejected_saved_requests_retire_only_the_new_shared_body_edge() -> Result<()> {
    let h = actor(1);
    h.with(|a| {
        let peer = Principal::from_slice(&[2]);
        let body = vec![9; a.settings.max_batch_bytes as usize].into_bytes();
        let block = cdk_rsx_engine_hylix::Block::decode(&cdk_rsx_engine_hylix::encode(&body)[..cdk_rsx_engine_hylix::Block::SIZE]).unwrap();
        let refs = || cdk_rsx_engine_hylix::with_storage_read(|storage| cdk_rsx_engine_hylix::read_value::<u64>(storage, block, 0)).unwrap();
        assert_eq!(refs(), 1);
        assert_eq!(a.request_encoded_until(peer, WorkPriority::Interactive, origin(&a), "exact", 1, body.share(), Some(9000), 0)?, Err(SendError::UnknownPeer));
        assert_eq!(refs(), 1, "unknown-peer discard retires the incoming shared edge");
        a.add_peer(peer, 0)?;
        assert_eq!(a.request_encoded_until(peer, WorkPriority::Interactive, origin(&a), "exact", 1, body.share(), Some(9000), 0)?, Err(SendError::TooLarge));
        assert_eq!(refs(), 1, "size rejection retires the incoming shared edge");
        assert_eq!(a.stats()?.outgoing, 0);
        assert_eq!(body.len(), a.settings.max_batch_bytes as usize);
        assert!(body.as_slice().iter().all(|byte| *byte == 9));
        cdk_rsx_common::hylix::retire(body);
        assert!(cdk_rsx_engine_hylix::with_storage_read(|storage| storage.len(block)).is_err());
        Ok(())
    })
}
#[test]
fn oversized_publication_never_rejects_and_all_recipients_share_payload() -> Result<()> {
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
        let bytes = vec![9; 1_950_001];
        r.publish(origin(&r), b"topic", bytes.clone())?;
        assert!(r.fanout_one(0)?);
        assert!(r.fanout_one(0)?);
        assert_eq!(r.stats()?.recipients, 0);
        let mut a = r.prepare_exchange(Priority::Control, 0)?.unwrap();
        let mut b = r.prepare_exchange(Priority::Control, 0)?.unwrap();
        let SharedPayload::Event { body: ba, .. } = &a.batch.segments[0].frames[0].payload else {
            unreachable!()
        };
        let SharedPayload::Event { body: bb, .. } = &b.batch.segments[0].frames[0].payload else {
            unreachable!()
        };
        assert!(ba.same(bb));
        assert_eq!(ba.as_slice(), bytes.as_slice());
        let original = a.batch.to_batch();
        r.finish_exchange(
            &mut a,
            Some(Acknowledgement::Rejected(Rejection::TooLarge)),
            0,
        )?;
        r.finish_exchange(&mut b, None, 0)?;
        assert_eq!(r.stats()?.outgoing, 2);
        let due = r.runtime.outgoing_readiness(0).deadline.unwrap();
        let mut retry = r.prepare_exchange(Priority::Control, due)?.unwrap();
        assert_eq!(retry.batch.to_batch(), original);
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
                assert!(r.take_result(a).unwrap().is_some());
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
                        origin: origin(&r),
                        required_reader: 1,
                        payload: Payload::Event {
                            id: address.id,
                            body: vec![8],
                        },
                    }],
                }],
            },
            0,
            0,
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
                        origin: origin(&r),
                        required_reader: 1,
                        payload: Payload::Notify {
                            route: "echo".into(),
                            body: vec![8],
                        },
                    }],
                }],
            },
            0,
            0,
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
                        origin: origin(&r),
                        required_reader: 2,
                        payload: Payload::Notify {
                            route: "new".into(),
                            body: vec![8],
                        },
                    }],
                }],
            },
            0,
            0,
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
                .view(scope).read()?.canister;
            let settings = Memory::bind(reactor_ref, &memory::REACTOR_KEY)
                .view(scope).read()?.settings;
            Ok((|| -> Result<_> {
                let runtime = Runtime::bind(scope, runtime_ref, canister, reader_version,
                    Scheduler::new(settings.scheduler)?)?;
                Reactor::bind(scope, reactor_ref, settings, runtime)
            })())
        })??;
        Ok(Harness { actor, reactor })
    }

    #[test]
    fn compatible_reader_restoration_promotes_exact_frames_once_and_rejects_downgrade() -> Result<()> {
        let old = actor(1);
        let peer = Principal::from_slice(&[2]);
        let batch = Batch {
            version: 1,
            segments: vec![Segment {
                priority: Priority::Interactive,
                frames: (1..=2).map(|sequence| Frame {
                    sequence,
                    origin: Origin { caller: Principal::anonymous(), issuer: peer,
                        operation: vec![0, 255, 7] },
                    required_reader: sequence as u32 + 1,
                    payload: Payload::Notify { route: "frozen.notify.v1".into(),
                        body: vec![0, 255, sequence as u8] },
                }).collect(),
            }],
        };
        old.with(|r| {
            r.add_peer(peer, 0)?;
            assert_eq!(r.receive_fixture(peer, batch.clone(), 37, 0)?,
                Acknowledgement::Accepted(vec![Prefix {
                    priority: Priority::Interactive, accepted: 2,
                }]));
            assert!(r.assert_drained().is_err());
            r.assert_reader_upgrade_ready()?;
            assert_eq!(r.runtime.incoming_readiness(u64::MAX).priority, None);
            assert!(!r.resume(IncomingKey { sender: peer,
                priority: Priority::Interactive, sequence: 1 }, 90)?);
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
            assert!(r.process_one(Priority::Interactive, 100, |context, route, body| {
                assert_eq!(context.peer, peer);
                assert_eq!(context.origin, batch.segments[0].frames[0].origin);
                assert_eq!(route, "frozen.notify.v1");
                assert_eq!(body, [0, 255, 1]);
                delivered += 1;
                Ok(Decision::Reply(vec![]))
            })?);
            assert_eq!(delivered, 1);
            assert!(!r.process_one(Priority::Interactive, 100, |_, _, _| unreachable!())?);
            assert_eq!(r.receive_fixture(peer, batch.clone(), 100, 0)?,
                Acknowledgement::Accepted(vec![Prefix {
                    priority: Priority::Interactive, accepted: 2,
                }]));
            assert_eq!(r.stats()?.incoming, 1);
            assert_eq!(r.stats()?.processed, 1);
            r.assert_reader_upgrade_ready()?;
            Ok(())
        })?;
        drop(new);
        assert!(matches!(bind_reader(saved_store.open(&TEST_KEY)?, 1),
            Err(Error::InvalidInput("Reactor reader version cannot decrease"))));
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
            r.receive_fixture(peer, Batch {
                version: 1,
                segments: vec![Segment { priority: Priority::Interactive,
                    frames: vec![Frame { sequence: 1, origin: origin(&r), required_reader: 1,
                        payload: Payload::Notify { route: "blocked".into(), body: vec![8] } }] }],
            }, 0, 0)?;
            assert!(r.assert_reader_upgrade_ready().is_err());
            r.process_one(Priority::Interactive, 0, |_, _, _| Ok(Decision::Blocked))?;
            assert_eq!(r.runtime.incoming_readiness(u64::MAX).priority, None);
            assert!(r.assert_reader_upgrade_ready().is_err());
            r.resume(IncomingKey { sender: peer, priority: Priority::Interactive, sequence: 1 }, 0)?;
            r.process_one(Priority::Interactive, 0, |_, _, _| Ok(Decision::Reply(vec![])))?;
            r.assert_reader_upgrade_ready()?;
            r.open(peer, CompletionKind::Event)?;
            assert!(r.assert_reader_upgrade_ready().is_err());
            assert!(r.assert_drained().is_err());
            Ok(())
        })
    }
