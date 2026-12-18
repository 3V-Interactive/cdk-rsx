//! Exercise the real Hylix arena through Store frames, including a rebind.
use super::*;
use cdk_rsx_engine_hylix::{Arena, HYLIX_POLICY};
use cdk_rsx_platform::memory::VecMemory;
use cdk_rsx_store::{Actor, Store};

fn bind(actor: Actor<Root>, configs: &[ChainConfig<'_>]) -> TestRuntime {
    let service = actor
        .read(|cx, root| {
            let owner = root.children(cx, &ROOT_KEY)?.direct.reference(cx)?.unwrap();
            Ok(Runtime::bind_stable(cx, owner, configs).unwrap())
        })
        .unwrap();
    TestRuntime { actor, service }
}

fn direct(configs: &[ChainConfig<'_>]) -> TestRuntime {
    let store = Store::default()
        .with_hylix(Arena::format(VecMemory::new(), HYLIX_POLICY).unwrap())
        .unwrap();
    let actor = store
        .install(&ROOT_KEY, |cx| {
            let owner = cx.create(&ROOT_KEY, ())?;
            owner
                .reference()
                .children(cx, &ROOT_KEY)?
                .direct
                .attach(cx, stable::new(cx, configs).unwrap())?;
            Ok(owner)
        })
        .unwrap();
    bind(actor, configs)
}

fn reopen(runtime: TestRuntime, configs: &[ChainConfig<'_>]) -> TestRuntime {
    let store = runtime.actor.store().clone();
    drop(runtime);
    bind(store.open(&ROOT_KEY).unwrap(), configs)
}

fn append(r: &TestRuntime, n: u64) {
    assert_eq!(
        r.dispatch::<Business, _>(&Action(n), &(), n, |_, _| Ok(()))
            .unwrap(),
        Ok(n)
    );
}

const ALL: TransactionRange = TransactionRange {
    start: 0,
    length: u64::MAX,
};

#[test]
fn direct_stable_matches_retained_after_splits_reopen_and_continued_dispatch() {
    let configs = [
        ChainConfig::of::<Business>("work", "", Limits::default()),
        ChainConfig::of::<AddedBusiness>("second", "", Limits::default()),
    ];
    let retained = runtime_with_configs(&configs);
    let mut stable = direct(&configs);
    for n in 0..128 {
        for r in [&retained, &stable] {
            append(r, n);
            if n % 4 == 0 {
                assert_eq!(
                    r.dispatch::<AddedBusiness, _>(&Action(n + 1), &(), n, |_, _| Ok(()))
                        .unwrap(),
                    Ok(n / 4)
                );
            }
        }
        if n == 96 {
            stable = reopen(stable, &configs);
        }
    }
    for id in [0, 4] {
        assert_eq!(stable.stats(id).unwrap(), retained.stats(id).unwrap());
        stable
            .actor
            .read(|cx, _| {
                let state = stable.service.state.view(cx).read()?;
                assert!(state.chains[&id].history.is_empty());
                Ok(())
            })
            .unwrap();
        let ranges = [
            TransactionRange {
                start: 31,
                length: 4,
            },
            ALL,
        ];
        let wire =
            |r: &TestRuntime| block::encode(&r.get_blocks(id, &ranges).unwrap().unwrap()).unwrap();
        assert_eq!(wire(&stable), wire(&retained));
    }
}

#[test]
fn generated_pages_and_reopens_match_an_uninterrupted_retained_log() {
    let configs = configs(Limits::default());
    for seed in [42u64, 4701, 0x1234_5678, u64::MAX] {
        let retained = runtime_with_configs(&configs);
        let mut stable = direct(&configs);
        let mut log = Vec::new();
        let mut bits = seed;
        for step in 0..96u64 {
            bits ^= bits << 13;
            bits ^= bits >> 7;
            bits ^= bits << 17;
            let id = log.len() as u64;
            for runtime in [&retained, &stable] {
                let result = runtime
                    .dispatch::<Business, _>(&Action(bits), &(), step, |_, index| {
                        assert_eq!(index, id);
                        Ok(())
                    })
                    .unwrap();
                assert_eq!(result, Ok(id));
            }
            log.push(bits);
            if bits & 7 == 0 || step == 95 {
                stable = reopen(stable, &configs);
            }
            let stats = stable.stats(0).unwrap().unwrap();
            assert_eq!(Some(&stats), retained.stats(0).unwrap().as_ref());
            assert_eq!(stats.next_index, id + 1);
            let start = ((bits >> 8) % (id + 2)) as usize;
            let length = ((bits >> 16) % 17) as usize;
            let range = TransactionRange {
                start: start as u64,
                length: length as u64,
            };
            for range in [range].into_iter().chain((step == 95).then_some(ALL)) {
                let page = stable.get_blocks(0, &[range]).unwrap().unwrap();
                let baseline = retained.get_blocks(0, &[range]).unwrap().unwrap();
                assert_eq!(page.blocks, baseline.blocks, "seed {seed}, step {step}");
                assert_eq!(page.log_length, log.len() as u64);
                let expected = log
                    .iter()
                    .enumerate()
                    .skip(range.start as usize)
                    .take(range.length as usize);
                assert_eq!(page.blocks.len(), expected.len());
                for (row, (index, value)) in page.blocks.into_iter().zip(expected) {
                    assert_eq!(row.id, index as u64);
                    let original = row.block.into_original().unwrap();
                    assert_eq!(
                        block::decode::<Action>(&original.payload).unwrap().0,
                        *value
                    );
                    if index + 1 == log.len() {
                        assert_eq!(Some(original.hash()), stats.phash);
                    }
                }
            }
        }
    }
}

#[test]
fn direct_rejects_before_commit_and_reconfiguration_cannot_hide_stable_rows() {
    let config = configs(Limits {
        max_local_records: 2,
        ..Default::default()
    });
    let r = direct(&config);
    let value = Cell::new(0);
    let seen = RefCell::new(vec![]);
    let mut reducer = Reducer {
        value: &value,
        seen: &seen,
        reject: true,
    };
    assert_eq!(
        r.dispatch::<Business, _>(&Action(9), &reducer, 0, |_, _| panic!())
            .unwrap(),
        Err(DispatchError::App("rejected"))
    );
    assert_eq!(r.stats(0).unwrap().unwrap().local_records, 0);
    append(&r, 0);
    append(&r, 1);
    reducer.reject = false;
    let before = r.stats(0).unwrap();
    assert_eq!(
        r.dispatch::<Business, _>(&Action(9), &reducer, 2, |_, _| panic!())
            .unwrap(),
        Err(DispatchError::Rechain(LibraryError::StorageFull))
    );
    assert_eq!(value.get(), 0);
    assert_eq!(r.stats(0).unwrap(), before);
    r.actor
        .with(|cx, root| {
            let owner = root.children(cx, &ROOT_KEY)?.direct.reference(cx)?.unwrap();
            assert!(
                stable::configure(
                    cx,
                    owner,
                    &configs(Limits {
                        max_local_records: 1,
                        ..Default::default()
                    })
                )
                .is_err()
            );
            assert!(
                stable::configure(
                    cx,
                    owner,
                    &configs(Limits {
                        max_local_bytes: 1,
                        ..Default::default()
                    })
                )
                .is_err()
            );
            assert!(stable::configure(cx, owner, &[]).is_err());
            stable::configure(cx, owner, &configs(Limits::default())).unwrap();
            Ok(())
        })
        .unwrap();
    let r = reopen(r, &configs(Limits::default()));
    append(&r, 2);
    let r = direct(&configs(Limits {
        max_local_bytes: 1,
        ..Default::default()
    }));
    assert_eq!(
        r.dispatch::<Business, _>(&Action(9), &(), 0, |_, _| panic!())
            .unwrap(),
        Err(DispatchError::Rechain(LibraryError::StorageFull))
    );
    assert_eq!(r.stats(0).unwrap().unwrap().next_index, 0);
}

#[test]
fn direct_optional_archive_releases_only_verified_prefix_and_keeps_absolute_ids() {
    let configs = configs(Limits {
        max_local_records: 64,
        ..Default::default()
    });
    let r = direct(&configs);
    for i in 0..64 {
        append(&r, i);
    }
    let before = r.stats(0).unwrap().unwrap();
    r.actor
        .with(|cx, _| {
            let v = r.service.view(cx);
            let rows = v.original_blocks(0, &[ALL]).unwrap().unwrap().blocks;
            assert_eq!(rows.len(), 64);
            let hash = rows[47].block.hash();
            assert!(v.release_archived_prefix(0, 0, 48, None).is_err());
            assert!(v.release_archived_prefix(0, 1, 48, Some(hash)).is_err());
            assert_eq!(v.stats(0).unwrap().unwrap(), before);
            v.release_archived_prefix(0, 0, 48, Some(hash)).unwrap();
            Ok(())
        })
        .unwrap();
    let r = reopen(r, &configs);
    let stats = r.stats(0).unwrap().unwrap();
    assert_eq!(
        (stats.first_index, stats.local_records, stats.next_index),
        (48, 16, 64)
    );
    assert_eq!(stats.phash, before.phash);
    assert!(stats.local_bytes < before.local_bytes);
    append(&r, 64);
    let rows = r.get_blocks(0, &[ALL]).unwrap().unwrap().blocks;
    assert_eq!(
        rows.iter().map(|b| b.id).collect::<Vec<_>>(),
        (48..=64).collect::<Vec<_>>()
    );
    r.actor
        .with(|cx, _| {
            let v = r.service.view(cx);
            v.release_archived_prefix(0, 48, 17, v.stats(0).unwrap().unwrap().phash)
                .unwrap();
            assert_eq!(v.stats(0).unwrap().unwrap().local_bytes, 0);
            Ok(())
        })
        .unwrap();
    append(&r, 65);
}

#[test]
fn direct_private_history_preserves_originals_and_disclosure_rules() {
    let configs = private_configs(100);
    let r = direct(&configs);
    let action = PrivateAction {
        amount: 7,
        secret: vec![42; 128],
        fail: false,
    };
    r.actor
        .with(|cx, _| {
            r.service
                .view(cx)
                .install_blinding_key(0, 1, [5; 32])
                .unwrap();
            Ok(())
        })
        .unwrap();
    r.dispatch::<PrivateBusiness, _>(&action, &(), 10, |_, _| Ok(()))
        .unwrap()
        .unwrap();
    let r = reopen(r, &configs);
    r.actor
        .read(|cx, _| {
            let view = r.service.view(cx);
            let get = |caller, now_ns| {
                view.get_blocks(0, &[ALL], &ReadContext { caller, now_ns })
                    .unwrap()
                    .unwrap()
                    .blocks
                    .remove(0)
                    .block
            };
            let restricted = get(cdk_rsx::Principal::anonymous(), 109);
            let redacted = get(cdk_rsx::Principal::from_slice(&[8]), 109);
            let open = get(private_owner(), 109);
            assert!(matches!(restricted.disclosure, Disclosure::Restricted));
            assert!(matches!(&redacted.disclosure,Disclosure::Redacted{payload} if payload==&[42]));
            assert!(matches!(open.disclosure, Disclosure::Original { .. }));
            let original = view
                .original_blocks(0, &[ALL])
                .unwrap()
                .unwrap()
                .blocks
                .remove(0)
                .block;
            assert_eq!(original.payload, block::encode(&7u64).unwrap());
            for body in [restricted, redacted, open] {
                assert_eq!(body.hash(), original.hash());
            }
            Ok(())
        })
        .unwrap();
}

#[test]
fn direct_restricted_reads_bound_original_bytes_and_ranges() {
    let configs = [ChainConfig::of::<ScanBoundBusiness>(
        "big",
        "",
        Limits::default(),
    )];
    let r = direct(&configs);
    for n in 0..3 {
        r.dispatch::<ScanBoundBusiness, _>(&Action(n), &(), n, |_, _| Ok(()))
            .unwrap()
            .unwrap();
    }
    let r = reopen(r, &configs);
    let reply = r.get_blocks(0, &[ALL]).unwrap().unwrap();
    assert_eq!(reply.blocks.len(), 2);
    assert!(
        reply
            .blocks
            .iter()
            .all(|row| matches!(row.block.disclosure, Disclosure::Restricted))
    );
    r.actor
        .read(|cx, root| {
            let owner = root.children(cx, &ROOT_KEY)?.direct.reference(cx)?.unwrap();
            let service = Runtime::bind_stable_with_read_limits(
                cx,
                owner,
                &configs,
                ReadLimits {
                    max_block_request_ranges: 1,
                },
            )
            .unwrap();
            assert!(
                service
                    .view(cx)
                    .get_blocks(0, &[ALL, ALL], &read_context())
                    .is_err()
            );
            assert_eq!(
                service
                    .view(cx)
                    .original_blocks(0, &[ALL])
                    .unwrap()
                    .unwrap()
                    .blocks
                    .len(),
                2
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn direct_unrecorded_chain_advances_without_publishing_a_block() {
    let config = configs(Limits {
        record: false,
        ..Default::default()
    });
    let r = direct(&config);
    append(&r, 0);
    let r = reopen(r, &config);
    append(&r, 1);
    let s = r.stats(0).unwrap().unwrap();
    assert_eq!(
        (s.next_index, s.local_records, s.local_bytes, s.phash),
        (2, 0, 0, None)
    );
    assert!(r.get_blocks(0, &[ALL]).unwrap().unwrap().blocks.is_empty());
}

#[test]
fn direct_stable_preserves_bytes_at_segment_boundaries() {
    struct Opaque;
    impl Chain for Opaque {
        const ID: u8 = 0;
        type Action = cdk_rsx::wire::bytes::ByteBuf;
    }
    let configs = [ChainConfig::of::<Opaque>("opaque", "", Limits::default())];
    let direct = direct(&configs);
    let retained = runtime_with_configs(&configs);
    // The ICWire length prefix occupies two bytes around the first boundary.
    for (n, len) in [0, 4093, 4094, 4095, 8190, 8191, 70_009]
        .into_iter()
        .enumerate()
    {
        let bytes = (0..len)
            .map(|i| ((i * 13 + i / 251) % 256) as u8)
            .collect::<Vec<_>>();
        let action = cdk_rsx::wire::bytes::ByteBuf::from(bytes);
        for r in [&direct, &retained] {
            assert_eq!(
                r.dispatch::<Opaque, _>(&action, &(), n as u64, |_, _| Ok(()))
                    .unwrap(),
                Ok(n as u64)
            );
        }
    }
    let direct = reopen(direct, &configs);
    let blocks =
        |r: &TestRuntime| block::encode(&r.get_blocks(0, &[ALL]).unwrap().unwrap()).unwrap();
    assert_eq!(blocks(&direct), blocks(&retained));
    assert_eq!(direct.stats(0).unwrap(), retained.stats(0).unwrap());
}
