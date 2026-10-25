use super::*;
use crate::idempotency::*;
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
fn runtime(limits: Limits) -> Rc<Runtime> {
    Runtime::new(&[ChainConfig::of::<Business>("work", "test", limits)]).unwrap()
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
    let chain = Runtime::new(&[ChainConfig::of::<ReplayBusiness>(
        "work",
        "",
        Limits::default(),
    )])
    .unwrap();
    let replay = Idempotency::new(0, 10).unwrap();
    let count = Cell::new(0);
    assert_eq!(
        chain
            .dispatch::<ReplayBusiness, _>(
                &envelope(10),
                &replay.with(Counter(&count)),
                10,
                |_, _| Ok(())
            )
            .unwrap(),
        Ok(0)
    );
    assert_eq!(
        chain
            .dispatch::<ReplayBusiness, _>(
                &envelope(21),
                &replay.with(Counter(&count)),
                21,
                |_, _| panic!("duplicate listener")
            )
            .unwrap(),
        Err(DispatchError::App(ReplayError::Idempotency(
            idempotency::Error::DuplicateOf(0)
        )))
    );
    assert_eq!(count.get(), 1);
    assert_eq!(replay.retained_count().unwrap(), 1);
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
    let replay = Idempotency::new(0, 1).unwrap();
    let mut e = envelope(9);
    assert!(matches!(
        replay.prepare_request(e.request()).unwrap(),
        Err(idempotency::Error::CreatedInFuture { ledger_time: 9 })
    ));
    e.now = 10 + WINDOW_NANOS;
    assert!(matches!(
        replay.prepare_request(e.request()).unwrap(),
        Err(idempotency::Error::TooOld)
    ));
}
#[test]
fn archive_policy_is_explicitly_unsupported() {
    assert!(
        Runtime::new(&[ChainConfig::of::<Business>(
            "w",
            "",
            Limits {
                archive: Some(Retention {
                    after_records: 10,
                    settle_records: 1,
                    after_bytes: None,
                    settle_bytes: 0,
                    after_nanos: None,
                    delay_nanos: 0,
                    batch_records: 1
                }),
                ..Default::default()
            }
        )])
        .is_err()
    );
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
