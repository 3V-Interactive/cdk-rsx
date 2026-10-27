use super::*;
use crate::idempotency::{
    Idempotency, Identify, Metadata, ReplayError, Request, WINDOW_NANOS, fingerprint,
};
use std::cell::{Cell, RefCell};
#[derive(serde::Serialize, serde::Deserialize)]
struct Action(u64);
struct Business;
impl Chain for Business {
    const ID: u8 = 0;
    type Action = Action;
}
struct Reducer<'a> {
    value: &'a Cell<u64>,
    seen: &'a RefCell<Vec<&'static str>>,
    reject: bool,
}
impl Prepare<Action> for Reducer<'_> {
    type Error = &'static str;
    type Plan = u64;
    fn prepare(&self, a: &Action) -> Result<core::result::Result<u64, Self::Error>> {
        self.seen.borrow_mut().push("prepare");
        Ok(if self.reject {
            Err("rejected")
        } else {
            Ok(self.value.get() + a.0)
        })
    }
}
impl Commit<Action> for Reducer<'_> {
    fn commit(&self, p: u64, _: u64, t: &CommitToken) -> Result<()> {
        assert_eq!(t.chain(), 0);
        self.value.set(p);
        self.seen.borrow_mut().push("commit");
        Ok(())
    }
}
// The fixture root only exercises attachment/lifetime composition. Rechain's
// own module uses its real compile-time physical certificate below this root.
struct Root;
cdk_rsx_store::module_children! { struct Children {
    history: cdk_rsx_store::ChildSlot<memory::Memory>,
    replay: cdk_rsx_store::ChildSlot<idempotency::memory::Memory>,
} }
unsafe impl cdk_rsx_store::ModuleMemory for Root {
    type Data = ();
    type Children = Children;
    const CONTRACT: [u8; 32] = [19; 32];
    fn physical_contract() -> [u8; 32] {
        [20; 32]
    }
}
const ROOT_KEY: cdk_rsx_store::MemoryKey<Root> = unsafe { cdk_rsx_store::MemoryKey::new() };
struct TestRuntime {
    actor: cdk_rsx_store::Actor<Root>,
    service: Rc<Runtime>,
}
fn configs(limits: Limits) -> [ChainConfig<'static>; 1] {
    [ChainConfig::of::<Business>("work", "test", limits)]
}
fn runtime(limits: Limits) -> TestRuntime {
    let store =
        cdk_rsx_common::hylix::initialize(cdk_rsx_store::Store::default(), [0xa9; 32]).unwrap();
    let actor = store
        .install(&ROOT_KEY, |scope| {
            let root = scope.create(&ROOT_KEY, ())?;
            root.reference()
                .children(scope, &ROOT_KEY)?
                .history
                .attach(scope, memory::new(scope, &configs(limits)).unwrap())?;
            Ok(root)
        })
        .unwrap();
    let service = actor
        .read(|cx, root| {
            let reference = root
                .children(cx, &ROOT_KEY)?
                .history
                .reference(cx)?
                .unwrap();
            Ok(Runtime::bind(cx, reference, &configs(limits)).unwrap())
        })
        .unwrap();
    TestRuntime { actor, service }
}
impl TestRuntime {
    fn stats(&self, id: u8) -> Result<Option<Stats>> {
        self.actor
            .read(|cx, _| Ok(self.service.view(cx).stats(id)))
            .unwrap()
    }
    fn get_blocks(
        &self,
        id: u8,
        requests: &[TransactionRange],
    ) -> Result<core::result::Result<GetBlocksResult, LibraryError>> {
        self.actor
            .read(|cx, _| Ok(self.service.view(cx).get_blocks(id, requests)))
            .unwrap()
    }
    fn wire_get_blocks(
        &self,
        requests: &[wire::TransactionRange],
        selected: Option<u8>,
    ) -> Result<wire::GetBlocksResponse> {
        self.actor
            .read(|cx, _| Ok(self.service.view(cx).wire_get_blocks(requests, selected)))
            .unwrap()
    }
    fn dispatch<C: Chain, R: Commit<C::Action>>(
        &self,
        action: &C::Action,
        reducers: &R,
        timestamp: u64,
        listener: impl FnOnce(&C::Action, BlockId) -> Result<()>,
    ) -> Result<DispatchResult<R::Error>> {
        self.actor
            .with(|cx, _| {
                Ok(self
                    .service
                    .view(cx)
                    .dispatch::<C, R>(action, reducers, timestamp, listener))
            })
            .unwrap()
    }
    fn replay(&self, max_records: u64) -> Rc<Idempotency> {
        self.actor
            .with(|cx, root| {
                let module = idempotency::memory::new(cx, 0, max_records).unwrap();
                let reference = module.reference();
                root.children(cx, &ROOT_KEY)?.replay.attach(cx, module)?;
                Ok(Idempotency::bind(cx, reference, 0, max_records).unwrap())
            })
            .unwrap()
    }
}
#[test]
fn all_reducers_prepare_before_any_commit_and_listener() {
    let r = runtime(Limits::default());
    let a = Cell::new(0);
    let b = Cell::new(0);
    let seen = RefCell::new(Vec::new());
    let reducers = (
        Reducer {
            value: &a,
            seen: &seen,
            reject: false,
        },
        Reducer {
            value: &b,
            seen: &seen,
            reject: false,
        },
    );
    assert_eq!(
        r.dispatch::<Business, _>(&Action(7), &reducers, 99, |_, id| {
            assert_eq!(id, 0);
            assert_eq!(a.get(), 7);
            assert_eq!(b.get(), 7);
            seen.borrow_mut().push("listener");
            Ok(())
        })
        .unwrap(),
        Ok(0)
    );
    assert_eq!(
        *seen.borrow(),
        vec!["prepare", "prepare", "commit", "commit", "listener"]
    );
    let blocks = r
        .get_blocks(
            0,
            &[TransactionRange {
                start: 0,
                length: 100,
            }],
        )
        .unwrap()
        .unwrap();
    assert_eq!(blocks.blocks.len(), 1);
    assert_eq!(
        blocks.blocks[0].block.payload,
        block::encode(&Action(7)).unwrap()
    );
    assert_eq!(
        r.stats(0).unwrap().unwrap().phash,
        Some(blocks.blocks[0].block.hash())
    );
}
#[test]
fn rejecting_second_reducer_leaves_everything_unchanged() {
    let r = runtime(Limits::default());
    let a = Cell::new(0);
    let b = Cell::new(0);
    let seen = RefCell::new(Vec::new());
    let reducers = (
        Reducer {
            value: &a,
            seen: &seen,
            reject: false,
        },
        Reducer {
            value: &b,
            seen: &seen,
            reject: true,
        },
    );
    assert_eq!(
        r.dispatch::<Business, _>(&Action(7), &reducers, 0, |_, _| panic!("listener"))
            .unwrap(),
        Err(DispatchError::App("rejected"))
    );
    assert_eq!(a.get(), 0);
    assert_eq!(b.get(), 0);
    assert_eq!(r.stats(0).unwrap().unwrap().next_index, 0);
}
#[test]
fn storage_full_rejects_before_business_commit() {
    let r = runtime(Limits {
        max_local_records: 1,
        ..Default::default()
    });
    let a = Cell::new(0);
    let seen = RefCell::new(Vec::new());
    let reducer = Reducer {
        value: &a,
        seen: &seen,
        reject: false,
    };
    assert_eq!(
        r.dispatch::<Business, _>(&Action(1), &reducer, 0, |_, _| Ok(()))
            .unwrap(),
        Ok(0)
    );
    assert_eq!(
        r.dispatch::<Business, _>(&Action(1), &reducer, 0, |_, _| panic!("listener"))
            .unwrap(),
        Err(DispatchError::Rechain(LibraryError::StorageFull))
    );
    assert_eq!(a.get(), 1);
    assert_eq!(r.stats(0).unwrap().unwrap().next_index, 1);
}
#[test]
fn unrecorded_chain_still_commits_and_advances_ids() {
    let r = runtime(Limits {
        record: false,
        ..Default::default()
    });
    let a = Cell::new(0);
    let seen = RefCell::new(Vec::new());
    let reducer = Reducer {
        value: &a,
        seen: &seen,
        reject: false,
    };
    for i in 0..3 {
        assert_eq!(
            r.dispatch::<Business, _>(&Action(1), &reducer, 0, |_, _| Ok(()))
                .unwrap(),
            Ok(i)
        );
    }
    let stats = r.stats(0).unwrap().unwrap();
    assert_eq!(stats.next_index, 3);
    assert_eq!(stats.local_records, 0);
    assert_eq!(stats.phash, None);
    assert_eq!(
        r.get_blocks(
            0,
            &[TransactionRange {
                start: 0,
                length: 9
            }]
        )
        .unwrap()
        .unwrap()
        .log_length,
        0
    );
}
#[test]
fn wire_ranges_bound_overflow_and_reply_count() {
    let r = runtime(Limits::default());
    let a = Cell::new(0);
    let seen = RefCell::new(Vec::new());
    let reducer = Reducer {
        value: &a,
        seen: &seen,
        reject: false,
    };
    for _ in 0..1002 {
        r.dispatch::<Business, _>(&Action(1), &reducer, 0, |_, _| Ok(()))
            .unwrap()
            .unwrap();
    }
    let reply = r
        .get_blocks(
            0,
            &[TransactionRange {
                start: 0,
                length: u64::MAX,
            }],
        )
        .unwrap()
        .unwrap();
    assert_eq!(reply.blocks.len(), 1000);
    let reply = r
        .wire_get_blocks(
            &[wire::TransactionRange {
                start: cdk_rsx::wire::Nat::from(u128::MAX),
                length: 1u8.into(),
            }],
            None,
        )
        .unwrap()
        .unwrap();
    assert!(reply.blocks.is_empty());
}
struct Envelope {
    metadata: Metadata,
    now: u64,
    identity: Vec<u8>,
}
impl serde::Serialize for Envelope {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> core::result::Result<S::Ok, S::Error> {
        serializer.serialize_u64(1)
    }
}
impl Identify for Envelope {
    fn request(&self) -> Request<'_> {
        Request {
            caller: cdk_rsx::Principal::anonymous(),
            now: self.now,
            metadata: Some(&self.metadata),
            identity: &self.identity,
        }
    }
}
struct ReplayBusiness;
impl Chain for ReplayBusiness {
    const ID: u8 = 0;
    type Action = Envelope;
}
struct Counter<'a>(&'a Cell<u64>);
impl Prepare<Envelope> for Counter<'_> {
    type Error = ();
    type Plan = ();
    fn prepare(&self, _: &Envelope) -> Result<core::result::Result<(), ()>> {
        Ok(Ok(()))
    }
}
impl Commit<Envelope> for Counter<'_> {
    fn commit(&self, _: (), _: u64, _: &CommitToken) -> Result<()> {
        self.0.set(self.0.get() + 1);
        Ok(())
    }
}
fn envelope(now: u64) -> Envelope {
    Envelope {
        metadata: Metadata {
            memo: Some(vec![3]),
            created_at_time: Some(10),
            expire_at: Some(20),
        },
        now,
        identity: vec![7],
    }
}
#[test]
fn replay_returns_original_even_after_admission_expiry() {
    let chain = runtime(Limits::default());
    let replay = chain.replay(10);
    let count = Cell::new(0);
    chain
        .actor
        .with(|cx, _| {
            assert_eq!(
                chain
                    .service
                    .view(cx)
                    .dispatch::<ReplayBusiness, _>(
                        &envelope(10),
                        &replay.view(cx).with(Counter(&count)),
                        10,
                        |_, _| Ok(())
                    )
                    .unwrap(),
                Ok(0)
            );
            Ok(())
        })
        .unwrap();
    chain
        .actor
        .with(|cx, _| {
            assert_eq!(
                chain
                    .service
                    .view(cx)
                    .dispatch::<ReplayBusiness, _>(
                        &envelope(21),
                        &replay.view(cx).with(Counter(&count)),
                        21,
                        |_, _| panic!("duplicate listener")
                    )
                    .unwrap(),
                Err(DispatchError::App(ReplayError::Idempotency(
                    idempotency::Error::DuplicateOf(0)
                )))
            );
            Ok(())
        })
        .unwrap();
    assert_eq!(count.get(), 1);
    chain
        .actor
        .read(|cx, _| {
            assert_eq!(replay.view(cx).retained_count().unwrap(), 1);
            Ok(())
        })
        .unwrap();
}
#[test]
fn replay_fingerprint_ignores_receipt_time_but_preserves_identity() {
    let a = envelope(10);
    let b = envelope(11);
    assert_eq!(
        fingerprint(cdk_rsx::Principal::anonymous(), &a.metadata, &a.identity),
        fingerprint(cdk_rsx::Principal::anonymous(), &b.metadata, &b.identity)
    );
    assert_ne!(
        fingerprint(cdk_rsx::Principal::anonymous(), &a.metadata, &a.identity),
        fingerprint(cdk_rsx::Principal::anonymous(), &a.metadata, &[8])
    );
}
#[test]
fn expiry_boundary_and_future_creation_are_exact() {
    let chain = runtime(Limits::default());
    let replay = chain.replay(1);
    chain
        .actor
        .read(|cx, _| {
            let mut e = envelope(9);
            assert!(matches!(
                replay.view(cx).prepare_request(e.request()).unwrap(),
                Err(idempotency::Error::CreatedInFuture { ledger_time: 9 })
            ));
            e.now = 10 + WINDOW_NANOS;
            assert!(matches!(
                replay.view(cx).prepare_request(e.request()).unwrap(),
                Err(idempotency::Error::TooOld)
            ));
            Ok(())
        })
        .unwrap();
}

#[test]
fn publisher_hot_path_defers_then_publishes_all_tips() {
    use certification::{Publisher, Tip};
    let mut p = Publisher::restore([(0, Tip::Empty)]);
    assert!(
        p.recorded(
            0,
            Tip::Tip {
                index: 0,
                hash: [1; 32]
            },
            0
        )
        .is_some()
    );
    assert!(
        p.recorded(
            0,
            Tip::Tip {
                index: 1,
                hash: [2; 32]
            },
            0
        )
        .is_some()
    );
    assert!(
        p.recorded(
            0,
            Tip::Tip {
                index: 2,
                hash: [3; 32]
            },
            0
        )
        .is_none()
    );
    assert!(p.publish_due(999_999_999).is_none());
    assert!(p.publish_due(1_000_000_000).is_some());
    assert_eq!(
        p.proof(Some(0)).unwrap().tips,
        vec![(
            0,
            Tip::Tip {
                index: 2,
                hash: [3; 32]
            }
        )]
    );
}

#[test]
fn root_reopen_preserves_history_hashes_and_stable_payload_identities() {
    let chain = runtime(Limits::default());
    for n in 0..96 {
        assert_eq!(
            chain
                .dispatch::<Business, _>(&Action(n), &(), n, |_, _| Ok(()))
                .unwrap(),
            Ok(n)
        );
    }
    let (history, payload) = chain
        .actor
        .read(|cx, _| {
            let view = chain.service.state.view(cx);
            let data = view.read()?;
            let state = data.chains.get(&0).unwrap();
            let history = cdk_rsx_engine_hylix::encode(&state.history);
            let payload = cdk_rsx_engine_hylix::encode(&state.history.get(0).unwrap().payload);
            for saved in state.history.iter() {
                let carrier = cdk_rsx_engine_hylix::encode(&saved.payload);
                let block: cdk_rsx_engine_hylix::Block = cdk_rsx_engine_hylix::decode(&carrier[..16]).unwrap();
                let allocated =
                    cdk_rsx_engine_hylix::with_storage_read(|storage| storage.len(block)).unwrap();
                assert!(allocated >= saved.payload.len() as u64);
                assert!(!saved.payload.is_empty());
            }
            Ok((history, payload))
        })
        .unwrap();
    let store = chain.actor.store().clone();
    drop(chain);
    let actor = store.open(&ROOT_KEY).unwrap();
    actor
        .read(|cx, root| {
            let reference = root
                .children(cx, &ROOT_KEY)?
                .history
                .reference(cx)?
                .unwrap();
            let service = Runtime::bind(cx, reference, &configs(Limits::default())).unwrap();
            assert!(
                Runtime::bind(
                    cx,
                    reference,
                    &configs(Limits {
                        max_local_records: 99,
                        ..Default::default()
                    })
                )
                .is_err()
            );
            let view = service.view(cx);
            let reply = view
                .get_blocks(
                    0,
                    &[TransactionRange {
                        start: 0,
                        length: 200,
                    }],
                )
                .unwrap()
                .unwrap();
            assert_eq!(reply.blocks.len(), 96);
            let mut parent = None;
            for (n, saved) in reply.blocks.iter().enumerate() {
                assert_eq!(
                    saved.block.payload,
                    block::encode(&Action(n as u64)).unwrap()
                );
                assert_eq!(saved.block.phash, parent);
                parent = Some(saved.block.hash());
                let start = saved.block.payload.as_ptr() as usize;
                assert!(
                    !cdk_rsx_engine_nyxus::contains(start..start + saved.block.payload.len()),
                    "reply buffers are transient"
                );
            }
            assert_eq!(view.stats(0).unwrap().unwrap().phash, parent);
            let binding = service.state.view(cx);
            let state = binding.read()?;
            let saved = state.chains.get(&0).unwrap();
            assert_eq!(cdk_rsx_engine_hylix::encode(&saved.history), history);
            assert_eq!(
                cdk_rsx_engine_hylix::encode(&saved.history.get(0).unwrap().payload),
                payload
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn replay_capacity_rejection_and_expired_prefix_pruning_survive_reopen() {
    let chain = runtime(Limits::default());
    let replay = chain.replay(1);
    let count = Cell::new(0);
    chain
        .actor
        .with(|cx, _| {
            assert_eq!(
                chain
                    .service
                    .view(cx)
                    .dispatch::<ReplayBusiness, _>(
                        &envelope(10),
                        &replay.view(cx).with(Counter(&count)),
                        10,
                        |_, _| Ok(())
                    )
                    .unwrap(),
                Ok(0)
            );
            let mut fresh = envelope(11);
            fresh.identity = vec![8];
            fresh.metadata.created_at_time = Some(11);
            assert_eq!(
                chain
                    .service
                    .view(cx)
                    .dispatch::<ReplayBusiness, _>(
                        &fresh,
                        &replay.view(cx).with(Counter(&count)),
                        11,
                        |_, _| panic!("full replay index listener")
                    )
                    .unwrap(),
                Err(DispatchError::App(ReplayError::Idempotency(
                    idempotency::Error::Capacity { max_records: 1 }
                )))
            );
            Ok(())
        })
        .unwrap();
    assert_eq!(count.get(), 1);
    let store = chain.actor.store().clone();
    drop(replay);
    drop(chain);
    let actor = store.open(&ROOT_KEY).unwrap();
    actor
        .with(|cx, root| {
            let children = root.children(cx, &ROOT_KEY)?;
            let chain = Runtime::bind(
                cx,
                children.history.reference(cx)?.unwrap(),
                &configs(Limits::default()),
            )
            .unwrap();
            let replay =
                Idempotency::bind(cx, children.replay.reference(cx)?.unwrap(), 0, 1).unwrap();
            assert_eq!(replay.view(cx).retained_count().unwrap(), 1);
            assert_eq!(
                replay.view(cx).next_expiry().unwrap(),
                Some(10 + WINDOW_NANOS)
            );
            let now = 10 + WINDOW_NANOS;
            let mut fresh = envelope(now);
            fresh.identity = vec![8];
            fresh.metadata.created_at_time = Some(now);
            fresh.metadata.expire_at = Some(now + 10);
            assert_eq!(
                chain
                    .view(cx)
                    .dispatch::<ReplayBusiness, _>(
                        &fresh,
                        &replay.view(cx).with(Counter(&count)),
                        now,
                        |_, _| Ok(())
                    )
                    .unwrap(),
                Ok(1)
            );
            assert_eq!(replay.view(cx).retained_count().unwrap(), 1);
            assert_eq!(
                replay.view(cx).next_expiry().unwrap(),
                Some(now + WINDOW_NANOS)
            );
            assert_eq!(chain.view(cx).stats(0).unwrap().unwrap().local_records, 2);
            Ok(())
        })
        .unwrap();
    assert_eq!(count.get(), 2);
}

#[test]
fn service_binding_does_not_pin_detached_history_module() {
    let chain = runtime(Limits::default());
    assert_eq!(
        chain
            .dispatch::<Business, _>(&Action(7), &(), 0, |_, _| Ok(()))
            .unwrap(),
        Ok(0)
    );
    chain
        .actor
        .with(|cx, root| {
            let ticket = root.children(cx, &ROOT_KEY)?.history.take(cx)?.unwrap();
            std::mem::forget(ticket);
            assert_eq!(
                chain
                    .service
                    .view(cx)
                    .stats(0)
                    .unwrap()
                    .unwrap()
                    .local_records,
                1
            );
            Ok(())
        })
        .unwrap();
    chain
        .actor
        .read(|cx, _| {
            assert!(matches!(
                chain.service.view(cx).stats(0),
                Err(Error::Memory(cdk_rsx_store::Error::Stale))
            ));
            Ok(())
        })
        .unwrap();
}

#[test]
fn startup_configuration_can_raise_capacity_and_add_a_chain_without_rewriting_history() {
    let chain = runtime(Limits { max_local_records: 1, ..Default::default() });
    chain.dispatch::<Business, _>(&Action(3), &(), 0, |_, _| Ok(())).unwrap().unwrap();
    let tip = chain.stats(0).unwrap().unwrap().phash;
    let configs = [
        ChainConfig::of::<Business>("renamed", "updated admission", Limits { max_local_records: 8, ..Default::default() }),
        ChainConfig { id: 4, name: "new", description: "new chain", limits: Limits::default() },
    ];
    let store = chain.actor.store().clone();
    drop(chain);
    let actor = store.open(&ROOT_KEY).unwrap();
    actor.with(|cx, root| {
        let module = root.children(cx, &ROOT_KEY)?.history.reference(cx)?.unwrap();
        memory::configure(cx, module, &configs).unwrap();
        let runtime = Runtime::bind(cx, module, &configs).unwrap();
        assert_eq!(runtime.view(cx).stats(0).unwrap().unwrap().phash, tip);
        assert_eq!(runtime.view(cx).stats(4).unwrap().unwrap().next_index, 0);
        assert_eq!(runtime.view(cx).dispatch::<Business, _>(&Action(4), &(), 1, |_, _| Ok(())).unwrap(), Ok(1));
        let blocks = runtime.view(cx).get_blocks(0, &[TransactionRange { start: 0, length: 2 }]).unwrap().unwrap();
        assert_eq!(blocks.blocks[1].block.phash, tip);
        Ok(())
    }).unwrap();
}

#[test]
fn configuration_rejections_precede_all_mutation_and_keep_permanent_recording_contract() {
    let chain = runtime(Limits::default());
    chain.dispatch::<Business, _>(&Action(1), &(), 0, |_, _| Ok(())).unwrap().unwrap();
    chain.actor.with(|cx, root| {
        let module = root.children(cx, &ROOT_KEY)?.history.reference(cx)?.unwrap();
        let invalid = [ChainConfig::of::<Business>("changed", "changed", Limits { record: false, ..Default::default() })];
        assert!(memory::configure(cx, module, &invalid).is_err());
        assert!(memory::configure(cx, module, &[]).is_err());
        assert!(Runtime::bind(cx, module, &configs(Limits::default())).is_ok());
        Ok(())
    }).unwrap();
}
