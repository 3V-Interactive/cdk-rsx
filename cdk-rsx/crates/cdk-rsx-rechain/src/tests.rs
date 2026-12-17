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
impl Prepare<Action, CommitToken> for Reducer<'_> {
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
impl Commit<Action, CommitToken> for Reducer<'_> {
    fn commit(&self, p: u64, t: &CommitToken) -> Result<()> {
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
    direct: cdk_rsx_store::ChildSlot<stable::Memory>,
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
    runtime_with_configs(&configs(limits))
}
fn runtime_with_configs(configs: &[ChainConfig<'_>]) -> TestRuntime {
    let store = cdk_rsx_store::Store::default();
    let actor = store
        .install(&ROOT_KEY, |scope| {
            let root = scope.create(&ROOT_KEY, ())?;
            root.reference()
                .children(scope, &ROOT_KEY)?
                .history
                .attach(scope, memory::new(scope, configs).unwrap())?;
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
            Ok(Runtime::bind(cx, reference, configs).unwrap())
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
            .read(|cx, _| {
                Ok(self
                    .service
                    .view(cx)
                    .get_blocks(id, requests, &read_context()))
            })
            .unwrap()
    }
    fn wire_get_blocks(
        &self,
        requests: &[wire::TransactionRange],
        selected: Option<u8>,
    ) -> Result<wire::GetBlocksResponse> {
        self.actor
            .read(|cx, _| {
                Ok(self
                    .service
                    .view(cx)
                    .wire_get_blocks(requests, selected, &read_context()))
            })
            .unwrap()
    }
    fn dispatch<C: Chain, R: Commit<C::Action, CommitToken>>(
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
        blocks.blocks[0]
            .block
            .clone()
            .into_original()
            .unwrap()
            .payload,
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
            metadata: Some(self.metadata.as_ref()),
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
impl Prepare<Envelope, CommitToken> for Counter<'_> {
    type Error = ();
    type Plan = ();
    fn prepare(&self, _: &Envelope) -> Result<core::result::Result<(), ()>> {
        Ok(Ok(()))
    }
}
impl Commit<Envelope, CommitToken> for Counter<'_> {
    fn commit(&self, _: (), _: &CommitToken) -> Result<()> {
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
fn replay_deadline_only_and_dated_requests_have_distinct_effects() {
    for created in [None, Some(10)] {
        let chain = runtime(Limits::default());
        let replay = chain.replay(1);
        let count = Cell::new(0);
        let listeners = Cell::new(0);
        for now in [10, 11, 20, 10 + idempotency::WINDOW_NANOS] {
            let mut action = envelope(now);
            action.metadata.memo = None;
            action.metadata.created_at_time = created;
            chain
                .actor
                .with(|cx, _| {
                    let result = chain
                        .service
                        .view(cx)
                        .dispatch::<ReplayBusiness, _>(
                            &action,
                            &replay.view(cx).with(Counter(&count)),
                            now,
                            |_, _| {
                                listeners.set(listeners.get() + 1);
                                Ok(())
                            },
                        )
                        .unwrap();
                    let refused = |e| Err(DispatchError::App(ReplayError::Idempotency(e)));
                    let expected = match (created, now) {
                        (_, 10) => Ok(0),
                        (None, 11) => Ok(1),
                        (None, _) => {
                            refused(idempotency::Error::TransactionExpired { ledger_time: now })
                        }
                        (Some(_), 11 | 20) => refused(idempotency::Error::DuplicateOf(0)),
                        (Some(_), _) => refused(idempotency::Error::TooOld),
                    };
                    assert_eq!(result, expected);
                    Ok(())
                })
                .unwrap();
            // Read through a new scope. An expired record may still occupy
            // its slot until a subsequent commit performs bounded pruning.
            let effects = if created.is_none() && now > 10 { 2 } else { 1 };
            assert_eq!(count.get(), effects);
            assert_eq!(listeners.get(), effects);
            let stats = chain.stats(0).unwrap().unwrap();
            assert_eq!(stats.next_index, effects);
            assert_eq!(stats.local_records, effects);
            chain
                .actor
                .read(|cx, _| {
                    assert_eq!(
                        replay.view(cx).retained_count().unwrap(),
                        u64::from(created.is_some())
                    );
                    assert_eq!(
                        replay.view(cx).next_expiry().unwrap(),
                        created.map(|t| t + idempotency::WINDOW_NANOS)
                    );
                    Ok(())
                })
                .unwrap();
        }
    }
}

#[test]
fn replay_fingerprint_ignores_receipt_time_but_preserves_identity() {
    let a = envelope(10);
    let b = envelope(11);
    assert_eq!(
        fingerprint(
            cdk_rsx::Principal::anonymous(),
            a.metadata.as_ref(),
            &a.identity
        ),
        fingerprint(
            cdk_rsx::Principal::anonymous(),
            b.metadata.as_ref(),
            &b.identity
        )
    );
    assert_ne!(
        fingerprint(
            cdk_rsx::Principal::anonymous(),
            a.metadata.as_ref(),
            &a.identity
        ),
        fingerprint(cdk_rsx::Principal::anonymous(), a.metadata.as_ref(), &[8])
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
fn root_reopen_preserves_history_hashes_and_nyxus_payload_addresses() {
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
            let state = &data.chains[&0];
            let history = state.history.as_slices().0.as_ptr() as usize;
            let payload = state.history[0].payload.as_ptr() as usize;
            assert!(cdk_rsx_engine_nyxus::contains(
                history..history + std::mem::size_of_val(state.history.as_slices().0)
            ));
            for saved in &state.history {
                let start = saved.payload.as_ptr() as usize;
                assert!(cdk_rsx_engine_nyxus::contains(
                    start..start + saved.payload.len()
                ));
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
                    &read_context(),
                )
                .unwrap()
                .unwrap();
            assert_eq!(reply.blocks.len(), 96);
            let mut parent = None;
            for (n, item) in reply.blocks.iter().enumerate() {
                let saved = item.block.clone().into_original().unwrap();
                assert_eq!(saved.payload, block::encode(&Action(n as u64)).unwrap());
                assert_eq!(saved.header.context.phash, parent);
                parent = Some(saved.hash());
                let start = saved.payload.as_ptr() as usize;
                assert!(
                    !cdk_rsx_engine_nyxus::contains(start..start + saved.payload.len()),
                    "reply buffers are transient"
                );
            }
            assert_eq!(view.stats(0).unwrap().unwrap().phash, parent);
            let binding = service.state.view(cx);
            let state = binding.read()?;
            assert_eq!(
                state.chains[&0].history.as_slices().0.as_ptr() as usize,
                history
            );
            assert_eq!(
                state.chains[&0].history[0].payload.as_ptr() as usize,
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
    let chain = runtime(Limits {
        max_local_records: 1,
        ..Default::default()
    });
    chain
        .dispatch::<Business, _>(&Action(3), &(), 0, |_, _| Ok(()))
        .unwrap()
        .unwrap();
    let tip = chain.stats(0).unwrap().unwrap().phash;
    let configs = [
        ChainConfig::of::<Business>(
            "renamed",
            "updated admission",
            Limits {
                max_local_records: 8,
                ..Default::default()
            },
        ),
        ChainConfig::of::<AddedBusiness>("new", "new chain", Limits::default()),
    ];
    let store = chain.actor.store().clone();
    drop(chain);
    let actor = store.open(&ROOT_KEY).unwrap();
    actor
        .with(|cx, root| {
            let module = root
                .children(cx, &ROOT_KEY)?
                .history
                .reference(cx)?
                .unwrap();
            memory::configure(cx, module, &configs).unwrap();
            let runtime = Runtime::bind(cx, module, &configs).unwrap();
            assert_eq!(runtime.view(cx).stats(0).unwrap().unwrap().phash, tip);
            assert_eq!(runtime.view(cx).stats(4).unwrap().unwrap().next_index, 0);
            assert_eq!(
                runtime
                    .view(cx)
                    .dispatch::<Business, _>(&Action(4), &(), 1, |_, _| Ok(()))
                    .unwrap(),
                Ok(1)
            );
            let blocks = runtime
                .view(cx)
                .get_blocks(
                    0,
                    &[TransactionRange {
                        start: 0,
                        length: 2,
                    }],
                    &read_context(),
                )
                .unwrap()
                .unwrap();
            assert_eq!(blocks.blocks[1].block.header.context.phash, tip);
            Ok(())
        })
        .unwrap();
}

#[test]
fn configuration_rejections_precede_all_mutation_and_keep_permanent_recording_contract() {
    let chain = runtime(Limits::default());
    chain
        .dispatch::<Business, _>(&Action(1), &(), 0, |_, _| Ok(()))
        .unwrap()
        .unwrap();
    chain
        .actor
        .with(|cx, root| {
            let module = root
                .children(cx, &ROOT_KEY)?
                .history
                .reference(cx)?
                .unwrap();
            let invalid = [ChainConfig::of::<Business>(
                "changed",
                "changed",
                Limits {
                    record: false,
                    ..Default::default()
                },
            )];
            assert!(memory::configure(cx, module, &invalid).is_err());
            assert!(memory::configure(cx, module, &[]).is_err());
            assert!(Runtime::bind(cx, module, &configs(Limits::default())).is_ok());
            Ok(())
        })
        .unwrap();
}

fn read_context() -> ReadContext {
    ReadContext {
        caller: cdk_rsx::Principal::anonymous(),
        now_ns: 0,
    }
}
struct AddedBusiness;
impl Chain for AddedBusiness {
    const ID: u8 = 4;
    type Action = Action;
}

#[derive(serde::Serialize)]
struct PrivateAction {
    amount: u64,
    secret: Vec<u8>,
    fail: bool,
}
struct PrivateBusiness;
impl Chain for PrivateBusiness {
    const ID: u8 = 0;
    type Action = PrivateAction;
    const CONTRACT: RecordContract = RecordContract {
        schema_id: [11; 32],
        record_hook_id: [12; 32],
        read_hook_id: [13; 32],
        commitment: CommitmentMode::Blinded,
    };
    fn record(
        action: &PrivateAction,
        context: &RecordContext,
        data: &[u8],
    ) -> core::result::Result<RecordedPayload, String> {
        if action.fail {
            return Err("deliberate record refusal".into());
        }
        let delay: u64 = block::decode(data)?;
        let reveal_at = context
            .committed_at_ns
            .checked_add(delay)
            .ok_or("reveal deadline overflow")?;
        Ok(RecordedPayload {
            bytes: block::encode(&action.amount)?,
            read_policy: block::encode(&reveal_at)?,
        })
    }
    fn read(
        header: &RecordHeader,
        _: &[u8],
        context: &ReadContext,
    ) -> core::result::Result<ReadDecision, String> {
        let reveal_at: u64 = block::decode(&header.read_policy)?;
        Ok(
            if context.caller == private_owner() || context.now_ns >= reveal_at {
                ReadDecision::Original
            } else if context.caller == cdk_rsx::Principal::from_slice(&[8]) {
                ReadDecision::Redacted(vec![42])
            } else {
                ReadDecision::Restricted
            },
        )
    }
}
fn private_owner() -> cdk_rsx::Principal {
    cdk_rsx::Principal::from_slice(&[9])
}
fn private_configs(delay: u64) -> [ChainConfig<'static>; 1] {
    [
        ChainConfig::of::<PrivateBusiness>(
            "private",
            "typed transformed record",
            Limits::default(),
        )
        .with_domain(cdk_rsx::Principal::from_slice(&[3]), [19; 32])
        .with_hook_data(block::encode(&delay).unwrap()),
    ]
}
struct PrivateReducer<'a> {
    value: &'a Cell<u64>,
    prepares: &'a Cell<u64>,
    commits: &'a Cell<u64>,
}
impl Prepare<PrivateAction, CommitToken> for PrivateReducer<'_> {
    type Error = ();
    type Plan = u64;
    fn prepare(&self, a: &PrivateAction) -> Result<core::result::Result<u64, ()>> {
        self.prepares.set(self.prepares.get() + 1);
        Ok(Ok(self.value.get() + a.amount))
    }
}
impl Commit<PrivateAction, CommitToken> for PrivateReducer<'_> {
    fn commit(&self, plan: u64, _: &CommitToken) -> Result<()> {
        self.commits.set(self.commits.get() + 1);
        self.value.set(plan);
        Ok(())
    }
}
#[test]
fn write_hook_is_atomic_prepares_once_and_private_disclosure_has_exact_deadline() {
    let configs = private_configs(100);
    let r = runtime_with_configs(&configs);
    let value = Cell::new(0);
    let prepares = Cell::new(0);
    let commits = Cell::new(0);
    let reducer = PrivateReducer {
        value: &value,
        prepares: &prepares,
        commits: &commits,
    };
    let action = PrivateAction {
        amount: 7,
        secret: vec![91; 128],
        fail: false,
    };
    assert_eq!(
        r.dispatch::<PrivateBusiness, _>(&action, &reducer, 10, |_, _| panic!(
            "key missing listener"
        ))
        .unwrap(),
        Err(DispatchError::Rechain(LibraryError::BlindingKeyUnavailable))
    );
    assert_eq!(
        (
            value.get(),
            commits.get(),
            r.stats(0).unwrap().unwrap().next_index
        ),
        (0, 0, 0)
    );
    r.actor
        .with(|cx, _| {
            r.service
                .view(cx)
                .install_blinding_key(0, 1, [5; 32])
                .unwrap();
            Ok(())
        })
        .unwrap();
    let fail = PrivateAction {
        amount: 7,
        secret: vec![],
        fail: true,
    };
    assert!(matches!(
        r.dispatch::<PrivateBusiness, _>(&fail, &reducer, 10, |_, _| panic!(
            "failed hook listener"
        ))
        .unwrap(),
        Err(DispatchError::Rechain(LibraryError::RecordTransformFailed(
            _
        )))
    ));
    assert_eq!(
        (
            value.get(),
            commits.get(),
            r.stats(0).unwrap().unwrap().local_records
        ),
        (0, 0, 0)
    );
    let before = prepares.get();
    assert_eq!(
        r.dispatch::<PrivateBusiness, _>(&action, &reducer, 10, |original, id| {
            assert_eq!(id, 0);
            assert_eq!(original.secret, action.secret);
            Ok(())
        })
        .unwrap(),
        Ok(0)
    );
    assert_eq!(
        (value.get(), commits.get(), prepares.get() - before),
        (7, 1, 1)
    );
    let ranges = [TransactionRange {
        start: 0,
        length: 1,
    }];
    r.actor
        .read(|cx, _| {
            let view = r.service.view(cx);
            let get = |caller, now_ns| {
                view.get_blocks(0, &ranges, &ReadContext { caller, now_ns })
                    .unwrap()
                    .unwrap()
                    .blocks
                    .remove(0)
                    .block
            };
            let hidden = get(cdk_rsx::Principal::anonymous(), 109);
            assert!(matches!(hidden.disclosure, Disclosure::Restricted));
            let redacted = get(cdk_rsx::Principal::from_slice(&[8]), 109);
            assert!(
                matches!(&redacted.disclosure,Disclosure::Redacted{payload} if payload==&vec![42])
            );
            assert!(redacted.clone().into_original().is_err());
            let owner = get(private_owner(), 10);
            let mature = get(cdk_rsx::Principal::anonymous(), 110);
            assert_eq!(owner, mature);
            assert_eq!(owner.hash(), hidden.hash());
            assert_eq!(owner.hash(), redacted.hash());
            let original = owner.into_original().unwrap();
            assert_eq!(block::decode::<u64>(&original.payload).unwrap(), 7);
            assert_ne!(original.opening, [0; 32]);
            assert_ne!(
                block::payload_commitment(&original.payload, &[0; 32]),
                hidden.payload_commitment
            );
            assert_eq!(original.header.context.committed_at_ns, 10);
            assert_eq!(original.header.context.contract, PrivateBusiness::CONTRACT);
            let stats = view.stats(0).unwrap().unwrap();
            assert_eq!(
                stats.local_bytes,
                (block::encode_header(&original.header).unwrap().len()
                    + original.payload.len()
                    + 32) as u64
            );
            Ok(())
        })
        .unwrap();
    let store = r.actor.store().clone();
    drop(r);
    let actor = store.open(&ROOT_KEY).unwrap();
    actor
        .with(|cx, root| {
            let reference = root
                .children(cx, &ROOT_KEY)?
                .history
                .reference(cx)?
                .unwrap();
            let service = Runtime::bind(cx, reference, &configs).unwrap();
            service
                .view(cx)
                .install_blinding_key(0, 1, [5; 32])
                .unwrap();
            assert!(
                service
                    .view(cx)
                    .install_blinding_key(0, 2, [6; 32])
                    .is_err()
            );
            assert!(Runtime::bind(cx, reference, &private_configs(101)).is_err());
            assert!(memory::configure(cx, reference, &private_configs(101)).is_err());
            let original = service
                .view(cx)
                .get_blocks(
                    0,
                    &ranges,
                    &ReadContext {
                        caller: private_owner(),
                        now_ns: 0,
                    },
                )
                .unwrap()
                .unwrap()
                .blocks
                .remove(0)
                .block
                .into_original()
                .unwrap();
            assert_eq!(block::decode::<u64>(&original.payload).unwrap(), 7);
            assert_eq!(original.header.context.blinding_epoch, 1);
            Ok(())
        })
        .unwrap();
}
struct LargePolicyBusiness;
impl Chain for LargePolicyBusiness {
    const ID: u8 = 0;
    type Action = Action;
    const CONTRACT: RecordContract = RecordContract {
        schema_id: [21; 32],
        record_hook_id: [22; 32],
        read_hook_id: [23; 32],
        commitment: CommitmentMode::Public,
    };
    fn record(
        a: &Action,
        _: &RecordContext,
        _: &[u8],
    ) -> core::result::Result<RecordedPayload, String> {
        Ok(RecordedPayload {
            bytes: block::encode(a)?,
            read_policy: vec![1; settings::MAX_READ_POLICY_BYTES],
        })
    }
}
#[test]
fn reply_budget_counts_large_headers_not_only_small_action_payloads() {
    let configs = [ChainConfig::of::<LargePolicyBusiness>(
        "headers",
        "bounded metadata",
        Limits::default(),
    )];
    let r = runtime_with_configs(&configs);
    for n in 0..400 {
        r.dispatch::<LargePolicyBusiness, _>(&Action(n), &(), n, |_, _| Ok(()))
            .unwrap()
            .unwrap();
    }
    let reply = r
        .get_blocks(
            0,
            &[TransactionRange {
                start: 0,
                length: 400,
            }],
        )
        .unwrap()
        .unwrap();
    assert!(!reply.blocks.is_empty());
    assert!(reply.blocks.len() < 400);
    assert!(block::encode(&reply).unwrap().len() < 1_450_000);
}

struct OversizedPolicyBusiness;
impl Chain for OversizedPolicyBusiness {
    const ID: u8 = 0;
    type Action = Action;
    const CONTRACT: RecordContract = RecordContract {
        schema_id: [24; 32],
        record_hook_id: [25; 32],
        read_hook_id: [26; 32],
        commitment: CommitmentMode::Public,
    };
    fn record(
        a: &Action,
        _: &RecordContext,
        _: &[u8],
    ) -> core::result::Result<RecordedPayload, String> {
        Ok(RecordedPayload {
            bytes: block::encode(a)?,
            read_policy: vec![1; settings::MAX_READ_POLICY_BYTES + 1],
        })
    }
}

#[test]
fn oversized_read_policy_reports_policy_bounds() {
    let configs = [ChainConfig::of::<OversizedPolicyBusiness>(
        "oversized-policy",
        "policy limit check",
        Limits::default(),
    )];
    let r = runtime_with_configs(&configs);
    let err = r
        .dispatch::<OversizedPolicyBusiness, _>(&Action(1), &(), 0, |_, _| Ok(()))
        .unwrap();
    assert_eq!(
        err,
        Err(DispatchError::Rechain(LibraryError::TransactionTooLarge {
            actual_bytes: (settings::MAX_READ_POLICY_BYTES + 1) as u64,
            max_bytes: settings::MAX_READ_POLICY_BYTES as u64,
        }))
    );
}

#[test]
fn block_queries_bound_empty_request_ranges() {
    let r = runtime(Limits::default());
    r.dispatch::<Business, _>(&Action(42), &(), 0, |_, _| Ok(()))
        .unwrap()
        .unwrap();
    let default_limit = DEFAULT_MAX_BLOCK_REQUEST_RANGES as usize;
    let mut ranges = vec![TransactionRange { start: 0, length: 0 }; default_limit];
    ranges.push(TransactionRange {
        start: 0,
        length: 1,
    });
    assert!(matches!(
        r.get_blocks(0, &ranges),
        Err(Error::InvalidInput(_))
    ));
    let within = r.get_blocks(0, &ranges[1..]).unwrap().unwrap();
    assert_eq!(within.blocks.len(), 1);

    let mut wire_ranges = vec![
        wire::TransactionRange {
            start: 0u64.into(),
            length: 0u64.into(),
        };
        default_limit
    ];
    wire_ranges.push(wire::TransactionRange {
        start: 0u64.into(),
        length: 1u64.into(),
    });
    let rejected = r.wire_get_blocks(&wire_ranges, Some(0)).unwrap();
    assert!(matches!(
        rejected,
        Err(wire::ChainError::ReadRejected(reason)) if reason.contains("too many block ranges")
    ));
    let accepted = r.wire_get_blocks(&wire_ranges[1..], Some(0)).unwrap().unwrap();
    assert_eq!(accepted.blocks.len(), 1);
}

#[test]
fn read_limit_can_change_when_rebinding_existing_history() {
    let configs = configs(Limits::default());
    let r = runtime_with_configs(&configs);
    r.dispatch::<Business, _>(&Action(42), &(), 0, |_, _| Ok(()))
        .unwrap()
        .unwrap();

    r.actor
        .read(|cx, root| {
            let module = root
                .children(cx, &ROOT_KEY)?
                .history
                .reference(cx)?
                .unwrap();
            let request = TransactionRange {
                start: 0,
                length: 1,
            };
            let wire_request = wire::TransactionRange {
                start: 0u64.into(),
                length: 1u64.into(),
            };
            for cap in [0, 1, DEFAULT_MAX_BLOCK_REQUEST_RANGES + 1] {
                let limits = ReadLimits {
                    max_block_request_ranges: cap,
                };
                let bound = Runtime::bind_with_read_limits(cx, module, &configs, limits).unwrap();
                let view = bound.view(cx);
                assert_eq!(view.read_limits(), limits);
                let mut wire_ranges = vec![
                    wire::TransactionRange {
                        start: 0u64.into(),
                        length: 0u64.into(),
                    };
                    cap.saturating_sub(1) as usize
                ];
                if cap > 0 {
                    wire_ranges.push(wire_request.clone());
                }
                let accepted = view
                    .wire_get_blocks(&wire_ranges, Some(0), &read_context())
                    .unwrap()
                    .unwrap();
                assert_eq!(accepted.blocks.len(), usize::from(cap > 0));
                wire_ranges.resize_with(cap as usize + 1, || wire_request.clone());
                let rejected = view
                    .wire_get_blocks(&wire_ranges, Some(0), &read_context())
                    .unwrap();
                assert!(matches!(
                    rejected,
                    Err(wire::ChainError::ReadRejected(reason)) if reason ==
                        format!("too many block ranges requested (max {cap})")
                ));
                let direct = view.get_blocks(0, &[request], &read_context());
                if cap == 0 {
                    assert!(matches!(direct, Err(Error::InvalidInput(_))));
                } else {
                    assert_eq!(direct.unwrap().unwrap().blocks.len(), 1);
                }
                // Disabling public reads must not stop internal archive transfers.
                assert_eq!(
                    view.original_blocks(0, &[request])
                        .unwrap()
                        .unwrap()
                        .blocks
                        .len(),
                    1
                );
            }
            Ok(())
        })
        .unwrap();
}

struct ScanBoundBusiness;
impl Chain for ScanBoundBusiness {
    const ID: u8 = 0;
    type Action = Action;
    const CONTRACT: RecordContract = RecordContract {
        schema_id: [31; 32],
        record_hook_id: [32; 32],
        read_hook_id: [33; 32],
        commitment: CommitmentMode::Public,
    };
    fn record(
        a: &Action,
        _: &RecordContext,
        _: &[u8],
    ) -> core::result::Result<RecordedPayload, String> {
        Ok(RecordedPayload::new(vec![a.0 as u8; 600_000]))
    }
    fn read(
        _: &RecordHeader,
        _: &[u8],
        _: &ReadContext,
    ) -> core::result::Result<ReadDecision, String> {
        Ok(ReadDecision::Restricted)
    }
}
#[test]
fn restricted_read_bounds_original_hash_work_even_when_disclosures_are_tiny() {
    let configs = [ChainConfig::of::<ScanBoundBusiness>(
        "bounded scan",
        "private body scan work",
        Limits::default(),
    )];
    let r = runtime_with_configs(&configs);
    for n in 0..3 {
        r.dispatch::<ScanBoundBusiness, _>(&Action(n), &(), n, |_, _| Ok(()))
            .unwrap()
            .unwrap();
    }
    let reply = r
        .get_blocks(
            0,
            &[TransactionRange {
                start: 0,
                length: 3,
            }],
        )
        .unwrap()
        .unwrap();
    assert_eq!(reply.log_length, 3);
    assert_eq!(reply.blocks.len(), 2);
    assert!(
        reply
            .blocks
            .iter()
            .all(|row| matches!(row.block.disclosure, Disclosure::Restricted))
    );
    assert!(block::encode(&reply).unwrap().len() < 1024);
}

mod certificate_wire {
    use crate::wire::{ChainError, DataCertificate, Tip};
    use cdk_rsx::wire::{self, DEFAULT_LIMITS, Nat, Registry, WireType};

    #[derive(Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize, cdk_rsx::WireType)]
    enum ListTip {
        Empty,
        Unrecorded,
        Tip { index: Nat, hash: Vec<u8> },
    }

    #[derive(Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize, cdk_rsx::WireType)]
    struct ListCertifiedTip {
        chain: u8,
        tip: ListTip,
    }

    #[derive(Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize, cdk_rsx::WireType)]
    struct ListCertificate {
        certificate: Vec<u8>,
        hash_tree: Vec<u8>,
        tips: Vec<ListCertifiedTip>,
    }

    #[test]
    fn certificate_reply_preserves_existing_payload_bytes() {
        for (certificate_len, witness_len) in [(0, 0), (127, 128), (760, 218)] {
            let previous = ListCertificate {
                certificate: (0..certificate_len).map(|byte| byte as u8).collect(),
                hash_tree: (0..witness_len).map(|byte| !(byte as u8)).collect(),
                tips: vec![
                    ListCertifiedTip {
                        chain: 0,
                        tip: ListTip::Empty,
                    },
                    ListCertifiedTip {
                        chain: 3,
                        tip: ListTip::Unrecorded,
                    },
                    ListCertifiedTip {
                        chain: 7,
                        tip: ListTip::Tip {
                            index: 65_537u64.into(),
                            hash: (224..=255).collect(),
                        },
                    },
                ],
            };
            let list_reply = (Ok::<_, ChainError>(Some(&previous)),);
            let list_bytes = wire::encode(&list_reply, DEFAULT_LIMITS).unwrap();
            let byte_reply: (Result<Option<DataCertificate>, ChainError>,) =
                wire::decode(&list_bytes, DEFAULT_LIMITS).unwrap();
            let decoded = byte_reply.0.as_ref().unwrap().as_ref().unwrap();
            assert_eq!(decoded.certificate, previous.certificate);
            assert_eq!(decoded.hash_tree, previous.hash_tree);
            assert_eq!(
                decoded.tips.iter().map(|tip| tip.chain).collect::<Vec<_>>(),
                [0, 3, 7]
            );
            assert!(matches!(decoded.tips[0].tip, Tip::Empty));
            assert!(matches!(decoded.tips[1].tip, Tip::Unrecorded));
            assert!(matches!(&decoded.tips[2].tip, Tip::Tip { index, hash }
                if index.try_to_u64() == Some(65_537) && hash.iter().copied().eq(224..=255)));

            let byte_bytes = wire::encode(&byte_reply, DEFAULT_LIMITS).unwrap();
            assert_eq!(byte_bytes, list_bytes);
            let restored: (Result<Option<ListCertificate>, ChainError>,) =
                wire::decode(&byte_bytes, DEFAULT_LIMITS).unwrap();
            assert_eq!(restored.0.unwrap().unwrap(), previous);

            if certificate_len == 760 {
                let limits = wire::Limits {
                    nodes: 512,
                    ..DEFAULT_LIMITS
                };
                assert_eq!(
                    wire::encode(&list_reply, limits),
                    Err(wire::Error::Limit(wire::LimitKind::Nodes))
                );
                assert_eq!(wire::encode(&byte_reply, limits).unwrap(), byte_bytes);
                assert!(matches!(
                    wire::decode::<(Result<Option<ListCertificate>, ChainError>,)>(
                        &byte_bytes,
                        limits
                    ),
                    Err(wire::Error::Limit(wire::LimitKind::Nodes))
                ));
                assert!(
                    wire::decode::<(Result<Option<DataCertificate>, ChainError>,)>(
                        &list_bytes,
                        limits
                    )
                    .is_ok()
                );
            }
        }
    }

    #[test]
    fn certificate_schemas_advertise_byte_buffers_for_all_three_fields() {
        let mut registry = Registry::default();
        let list = ListCertificate::wire_type(&mut registry);
        let list_tip = ListTip::wire_type(&mut registry);
        let bytes = DataCertificate::wire_type(&mut registry);
        let byte_tip = Tip::wire_type(&mut registry);
        let list = &registry.types[list["name"].as_str().unwrap()];
        let bytes = &registry.types[bytes["name"].as_str().unwrap()];
        for (position, name) in ["certificate", "hash_tree"].into_iter().enumerate() {
            let old = &list["fields"][position];
            let new = &bytes["fields"][position];
            assert_eq!(old["name"], name);
            assert_eq!(new["name"], name);
            assert_eq!(old["value"]["k"], "list");
            assert_eq!(old["value"]["item"]["bits"], 8);
            assert_eq!(new["value"]["k"], "bytes");
        }
        let list_tip = &registry.types[list_tip["name"].as_str().unwrap()];
        let byte_tip = &registry.types[byte_tip["name"].as_str().unwrap()];
        let old = &list_tip["variants"][2]["value"]["fields"][1];
        let new = &byte_tip["variants"][2]["value"]["fields"][1];
        assert_eq!(old["name"], "hash");
        assert_eq!(new["name"], "hash");
        assert_eq!(old["value"]["k"], "list");
        assert_eq!(old["value"]["item"]["bits"], 8);
        assert_eq!(new["value"]["k"], "bytes");
    }
}

mod direct;
