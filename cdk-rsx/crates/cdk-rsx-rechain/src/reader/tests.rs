use super::*;
use std::cell::RefCell;

struct Root;
cdk_rsx_store::module_children! { struct Children {
    reader: cdk_rsx_store::ChildSlot<memory::Memory>,
} }
unsafe impl cdk_rsx_store::ModuleMemory for Root {
    type Data = ();
    type Children = Children;
    const CONTRACT: [u8; 32] = [111; 32];
    fn physical_contract() -> [u8; 32] {
        [112; 32]
    }
}
const KEY: cdk_rsx_store::MemoryKey<Root> = unsafe { cdk_rsx_store::MemoryKey::new() };
fn genesis() -> block::Hash {
    [7; 32]
}
fn contract() -> RecordContract {
    RecordContract::IDENTITY
}
fn source() -> Principal {
    Principal::from_slice(&[1])
}
fn archive() -> Principal {
    Principal::from_slice(&[2])
}
struct Harness {
    actor: cdk_rsx_store::Actor<Root>,
    reader: Rc<Reader>,
}
impl Harness {
    fn new(start: Start) -> Self {
        let store = cdk_rsx_store::Store::default();
        let actor = store
            .install(&KEY, |cx| {
                let root = cx.create(&KEY, ())?;
                root.reference().children(cx, &KEY)?.reader.attach(
                    cx,
                    memory::new(cx, source(), genesis(), 7, contract(), start).unwrap(),
                )?;
                Ok(root)
            })
            .unwrap();
        let reader = bind(&actor);
        Self { actor, reader }
    }
    fn begin(&self) -> Poll {
        self.actor
            .with(|cx, _| Ok(self.reader.view(cx).begin().unwrap()))
            .unwrap()
    }
    fn apply<E>(
        &self,
        poll: Poll,
        read: impl FnOnce(&[u64], u64) -> ReadResult<E>,
    ) -> core::result::Result<Applied<E>, Error> {
        self.actor
            .with(|cx, _| Ok(self.reader.view(cx).apply(poll, read).unwrap()))
            .unwrap()
    }
    fn cursor(&self) -> Cursor {
        self.actor
            .read(|cx, _| Ok(self.reader.view(cx).cursor().unwrap()))
            .unwrap()
    }
    fn with_limits(start: Start, limits: Limits) -> Self {
        let mut harness = Self::new(start);
        harness.reader = harness
            .actor
            .read(|cx, root| {
                Ok(Reader::bind(
                    cx,
                    root.children(cx, &KEY)?.reader.reference(cx)?.unwrap(),
                    source(),
                    genesis(),
                    7,
                    contract(),
                    limits,
                )
                .unwrap())
            })
            .unwrap();
        harness
    }
}
fn bind(actor: &cdk_rsx_store::Actor<Root>) -> Rc<Reader> {
    actor
        .read(|cx, root| {
            Ok(Reader::bind(
                cx,
                root.children(cx, &KEY)?.reader.reference(cx)?.unwrap(),
                source(),
                genesis(),
                7,
                contract(),
                Limits::default(),
            )
            .unwrap())
        })
        .unwrap()
}
fn original(index: u64, payload: Vec<u8>, phash: Option<block::Hash>) -> Block {
    Block {
        header: block::RecordHeader {
            format: block::RECORD_FORMAT,
            context: block::RecordContext {
                source: source(),
                genesis: genesis(),
                chain: 7,
                index,
                phash,
                committed_at_ns: index + 1,
                contract: contract(),
                blinding_epoch: 0,
            },
            read_policy: vec![],
        },
        payload,
        opening: [0; 32],
    }
}
fn blocks(count: u64) -> Vec<wire::ServiceBlock> {
    let mut parent = None;
    (0..count)
        .map(|id| {
            let block = original(id, block::encode(&id).unwrap(), parent);
            parent = Some(block.hash());
            wire::ServiceBlock {
                id: id.into(),
                block: block.read_view(crate::ReadDecision::Original),
            }
        })
        .collect()
}
fn response(
    blocks: Vec<wire::ServiceBlock>,
    redirects: Vec<wire::ArchivedBlocks>,
) -> wire::GetBlocksResponse {
    Ok(wire::GetBlocksResult {
        chain: 7,
        log_length: 4u8.into(),
        blocks,
        archived_blocks: redirects,
    })
}
fn redirect(target: Principal, start: u64, length: u64) -> wire::ArchivedBlocks {
    wire::ArchivedBlocks {
        chain: 7,
        args: vec![wire::TransactionRange {
            start: start.into(),
            length: length.into(),
        }],
        callback: wire::GetBlocksFn::new(target, "get_blocks".into()),
    }
}

#[test]
fn partial_application_persists_exact_prefix_hash_and_source_binding() {
    let h = Harness::new(Start::At(0));
    let expected = blocks(4);
    let mut poll = h.begin();
    let request = poll.next_request().unwrap();
    assert_eq!(request.callback().principal, source());
    poll.accept(request, response(expected.clone(), vec![]))
        .unwrap();
    let applied = h
        .apply(poll, |actions, first| {
            assert_eq!(first, 0);
            assert_eq!(actions, [0, 1, 2, 3]);
            ReadResult::Err {
                accepted: 2,
                error: "pause",
            }
        })
        .unwrap();
    assert_eq!(applied.next, 2);
    assert_eq!(applied.error, Some("pause"));
    assert_eq!(h.cursor().hash, Some(expected[1].block.hash()));
    let store = h.actor.store().clone();
    drop(h);
    let actor = store.open(&KEY).unwrap();
    let reader = bind(&actor);
    actor
        .read(|cx, root| {
            let module = root.children(cx, &KEY)?.reader.reference(cx)?.unwrap();
            assert!(
                Reader::bind(
                    cx,
                    module,
                    archive(),
                    genesis(),
                    7,
                    contract(),
                    Limits::default()
                )
                .is_err()
            );
            assert!(
                Reader::bind(
                    cx,
                    module,
                    source(),
                    genesis(),
                    8,
                    contract(),
                    Limits::default()
                )
                .is_err()
            );
            assert_eq!(reader.view(cx).cursor().unwrap().next, 2);
            Ok(())
        })
        .unwrap();
    let h = Harness { actor, reader };
    let mut poll = h.begin();
    let request = poll.next_request().unwrap();
    assert_eq!(request.range().start, 2);
    poll.accept(request, response(expected[2..].to_vec(), vec![]))
        .unwrap();
    assert_eq!(
        h.apply::<()>(poll, |actions, first| {
            assert_eq!(first, 2);
            assert_eq!(actions, [2, 3]);
            ReadResult::Ok(2)
        })
        .unwrap()
        .next,
        4
    );
}

#[test]
fn deferred_local_prefix_resumes_before_a_saved_archive_after_reopen() {
    let expected = blocks(4);
    for accepted in [0, 1, 2] {
        let h = Harness::new(Start::At(0));
        let mut poll = h.begin();
        let local = poll.next_request().unwrap();
        poll.accept(
            local,
            response(expected[..2].to_vec(), vec![redirect(archive(), 2, 2)]),
        )
        .unwrap();
        let remote = poll.next_request().unwrap();
        poll.accept(remote, response(expected[2..].to_vec(), vec![]))
            .unwrap();
        h.apply::<()>(poll, |actions, _| {
            assert_eq!(actions, [0, 1, 2, 3]);
            ReadResult::Ok(accepted)
        })
        .unwrap();

        let store = h.actor.store().clone();
        drop(h);
        let actor = store.open(&KEY).unwrap();
        let reader = bind(&actor);
        let h = Harness { actor, reader };
        let saved = h.cursor();
        assert_eq!(saved.next, u64::from(accepted));
        assert_eq!(
            saved.hash,
            expected[..accepted as usize].last().map(|b| b.block.hash())
        );

        let resume = |suffix| {
            let mut poll = h.begin();
            if accepted < 2 {
                let local = poll.next_request().unwrap();
                assert_eq!(local.callback().principal, source());
                assert_eq!(local.range().start, saved.next);
                assert_eq!(local.range().length, 2 - saved.next);
                poll.accept(
                    local,
                    response(expected[accepted as usize..2].to_vec(), vec![]),
                )
                .unwrap();
            }
            let remote = poll.next_request().unwrap();
            assert_eq!(remote.callback().principal, archive());
            assert_eq!(remote.range().start, 2);
            assert_eq!(remote.range().length, 2);
            poll.accept(remote, response(suffix, vec![])).unwrap();
            assert!(poll.next_request().is_none());
            poll
        };
        // A broken link at the archive boundary rejects even the local prefix.
        let mut broken = expected[2..].to_vec();
        broken[0].block.header.context.phash = Some([8; 32]);
        assert_eq!(
            h.apply::<()>(resume(broken), |_, _| panic!("unverified prefix applied")),
            Err(Error::ParentMismatch(2))
        );
        assert_eq!(h.cursor(), saved);

        h.apply::<()>(resume(expected[2..].to_vec()), |actions, first| {
            assert_eq!(first, saved.next);
            assert_eq!(actions, &[0, 1, 2, 3][accepted as usize..]);
            ReadResult::Ok(actions.len() as u32)
        })
        .unwrap();
        assert_eq!(h.cursor().next, 4);
        assert_eq!(h.cursor().hash, Some(expected[3].block.hash()));
    }
}

#[test]
fn single_row_pages_reach_the_tip_with_either_archive_order() {
    let expected = blocks(4);
    for max_requests in [1, 16] {
        for archived in [2..4, 0..2] {
            let h = Harness::with_limits(
                Start::At(0),
                Limits {
                    max_requests,
                    max_redirect_depth: 1,
                    ..Default::default()
                },
            );
            let mut seen = Vec::new();
            // One source discovery and at most one poll per row.
            for _ in 0..5 {
                let mut poll = h.begin();
                let mut requests = 0;
                while let Some(request) = poll.next_request() {
                    requests += 1;
                    assert!(requests <= max_requests);
                    let start = request.range().start;
                    let end = (start + request.range().length).min(4);
                    let mut redirects = vec![];
                    let row = if request.callback().principal == source() {
                        let first = archived.start.max(start);
                        let last = archived.end.min(end);
                        if first < last {
                            redirects.push(redirect(archive(), first, last - first));
                        }
                        (start..end).find(|id| !archived.contains(id))
                    } else {
                        assert_eq!(request.callback().principal, archive());
                        assert_eq!(request.depth, 1);
                        assert!(archived.contains(&start));
                        Some(start)
                    };
                    let page = row
                        .map(|id| expected[id as usize].clone())
                        .into_iter()
                        .collect();
                    poll.accept(request, response(page, redirects)).unwrap();
                }
                h.apply::<()>(poll, |actions, first| {
                    assert_eq!(first, seen.len() as u64);
                    seen.extend_from_slice(actions);
                    ReadResult::Ok(actions.len() as u32)
                })
                .unwrap();
                assert_eq!(h.cursor().next, seen.len() as u64);
                if seen.len() == 4 {
                    break;
                }
            }
            assert_eq!(seen, [0, 1, 2, 3], "{max_requests} requests, {archived:?}");
            assert_eq!(h.cursor().hash, Some(expected[3].block.hash()));
        }
    }
}

#[test]
fn nested_archive_redirects_partial_replies_and_reordered_callbacks() {
    let h = Harness::new(Start::At(0));
    let expected = blocks(4);
    let mut poll = h.begin();
    let source_request = poll.next_request().unwrap();
    poll.accept(
        source_request,
        response(
            vec![expected[3].clone()],
            vec![
                redirect(archive(), 0, 2),
                redirect(Principal::from_slice(&[3]), 2, 1),
            ],
        ),
    )
    .unwrap();
    let first = poll.next_request().unwrap();
    let second = poll.next_request().unwrap();
    // Out-of-order transport completion does not change replay ordering.
    poll.accept(second, response(vec![expected[2].clone()], vec![]))
        .unwrap();
    poll.accept(
        first,
        response(vec![], vec![redirect(Principal::from_slice(&[4]), 0, 2)]),
    )
    .unwrap();
    let nested = poll.next_request().unwrap();
    assert_eq!(nested.callback().principal, Principal::from_slice(&[4]));
    poll.accept(nested, response(vec![expected[0].clone()], vec![]))
        .unwrap();
    let seen = RefCell::new(Vec::new());
    assert_eq!(
        h.apply::<()>(poll, |actions, _| {
            seen.borrow_mut().extend_from_slice(actions);
            ReadResult::Ok(actions.len() as u32)
        })
        .unwrap()
        .next,
        1
    );
    assert_eq!(*seen.borrow(), vec![0]);
    // A gap at ID 1 prevented applying the later local/archive blocks.
    assert_eq!(h.cursor().hash, Some(expected[0].block.hash()));
}

#[test]
fn malformed_payload_or_parent_never_invokes_application() {
    for broken_parent in [false, true] {
        let h = Harness::new(Start::At(0));
        let mut expected = blocks(4);
        if broken_parent {
            expected[2].block.header.context.phash = Some([8; 32]);
        } else {
            expected[3].block = original(3, vec![255], Some(expected[2].block.hash()))
                .read_view(crate::ReadDecision::Original);
        }
        let mut poll = h.begin();
        let request = poll.next_request().unwrap();
        poll.accept(request, response(expected, vec![])).unwrap();
        let result = h.apply::<()>(poll, |_, _| panic!("invalid batch applied"));
        assert!(matches!(
            result,
            Err(Error::ParentMismatch(2) | Error::InvalidPayload { id: 3, .. })
        ));
        assert_eq!(h.cursor().next, 0);
    }
}

#[test]
fn conflicting_duplicates_wrong_chain_and_foreign_request_are_rejected() {
    let h = Harness::new(Start::At(0));
    let mut poll = h.begin();
    let request = poll.next_request().unwrap();
    let mut foreign = h.begin();
    let foreign_request = foreign.next_request().unwrap();
    assert_eq!(
        poll.accept(foreign_request.clone(), response(vec![], vec![])),
        Err(Error::InvalidRange)
    );
    let mut duplicate = blocks(1);
    duplicate.push(wire::ServiceBlock {
        id: 0u8.into(),
        block: original(0, vec![9], None).read_view(crate::ReadDecision::Original),
    });
    assert_eq!(
        poll.accept(request, response(duplicate, vec![])),
        Err(Error::ConflictingBlock(0))
    );
    assert_eq!(
        h.apply::<()>(poll, |_, _| panic!()),
        Err(Error::ConflictingBlock(0))
    );
    let mut wrong = response(vec![], vec![]).unwrap();
    wrong.chain = 6;
    assert_eq!(
        foreign.accept(foreign_request, Ok(wrong)),
        Err(Error::WrongChain)
    );
}

#[test]
fn superseded_polls_cannot_apply_even_when_the_newer_poll_defers() {
    let h = Harness::new(Start::At(0));
    let mut old = h.begin();
    let mut current = h.begin();
    for poll in [&mut old, &mut current] {
        let request = poll.next_request().unwrap();
        poll.accept(request, response(blocks(4), vec![])).unwrap();
    }
    assert_eq!(
        h.apply::<()>(old, |_, _| panic!("stale callback")),
        Err(Error::StalePoll)
    );
    assert_eq!(
        h.apply::<()>(current, |_, _| ReadResult::Ok(0))
            .unwrap()
            .next,
        0
    );
    assert_eq!(h.cursor().hash, None);
}

#[test]
fn start_last_uses_the_last_block_and_deferred_cursor_survives_restart() {
    let h = Harness::new(Start::Last);
    let mut poll = h.begin();
    let probe = poll.next_request().unwrap();
    assert_eq!(probe.range().length, 0);
    poll.accept(probe, response(vec![], vec![])).unwrap();
    let request = poll.next_request().unwrap();
    assert_eq!(request.range().start, 3);
    poll.accept(request, response(blocks(4)[3..].to_vec(), vec![]))
        .unwrap();
    assert_eq!(
        h.apply::<()>(poll, |actions, first| {
            assert_eq!(actions, [3]);
            assert_eq!(first, 3);
            ReadResult::Ok(0)
        })
        .unwrap()
        .next,
        3
    );
    assert!(h.cursor().initialized);
    assert_eq!(h.cursor().hash, None);
}

#[test]
fn failed_or_undrained_requests_do_not_apply_any_actions() {
    let h = Harness::new(Start::At(0));
    let mut poll = h.begin();
    let _request = poll.next_request().unwrap();
    assert_eq!(
        h.apply::<()>(poll, |_, _| panic!()),
        Err(Error::OutstandingRequests)
    );
    let mut poll = h.begin();
    let request = poll.next_request().unwrap();
    poll.fail(request).unwrap();
    assert_eq!(
        h.apply::<()>(poll, |_, _| panic!()),
        Err(Error::FailedRequest)
    );
    assert_eq!(h.cursor().next, 0);
}

#[test]
fn unavailable_later_archive_does_not_block_an_earlier_verified_prefix() {
    let h = Harness::new(Start::At(0));
    let expected = blocks(4);
    let mut poll = h.begin();
    let root = poll.next_request().unwrap();
    poll.accept(
        root,
        response(expected[..2].to_vec(), vec![redirect(archive(), 2, 2)]),
    )
    .unwrap();
    let archive = poll.next_request().unwrap();
    poll.fail(archive).unwrap();
    assert_eq!(
        h.apply::<()>(poll, |actions, first| {
            assert_eq!(first, 0);
            assert_eq!(actions, [0, 1]);
            ReadResult::Ok(2)
        })
        .unwrap()
        .next,
        2
    );
}

#[test]
fn bounded_polls_resume_nested_prefix_routes_before_crowded_later_siblings() {
    for max_requests in [1, 2, 16] {
        let h = Harness::with_limits(
            Start::At(0),
            Limits {
                max_requests,
                ..Default::default()
            },
        );
        let expected = blocks(20);
        let deep = Principal::from_slice(&[99]);
        let mut applied = 0;
        for _ in 0..100 {
            let mut poll = h.begin();
            while let Some(request) = poll.next_request() {
                let start = request.range().start;
                let end = start.saturating_add(request.range().length).min(20);
                let (found, redirects) = if request.callback().principal == source() {
                    (
                        vec![],
                        (start..end)
                            .map(|id| redirect(Principal::from_slice(&[10 + id as u8]), id, 1))
                            .collect(),
                    )
                } else if request.callback().principal == Principal::from_slice(&[10]) {
                    (vec![], vec![redirect(deep, 0, 1)])
                } else {
                    (expected[start as usize..end as usize].to_vec(), vec![])
                };
                poll.accept(
                    request,
                    Ok(wire::GetBlocksResult {
                        chain: 7,
                        log_length: 20u8.into(),
                        blocks: found,
                        archived_blocks: redirects,
                    }),
                )
                .unwrap();
            }
            h.apply::<()>(poll, |actions, first| {
                assert_eq!(first, applied);
                for (offset, action) in actions.iter().enumerate() {
                    assert_eq!(*action, first + offset as u64);
                }
                applied += actions.len() as u64;
                ReadResult::Ok(actions.len() as u32)
            })
            .unwrap();
            h.actor
                .read(|cx, _| {
                    let view = h.reader.state.view(cx);
                    assert!(view.read()?.redirects.len() <= max_requests as usize * 2 + 1);
                    Ok(())
                })
                .unwrap();
            if applied == 20 {
                break;
            }
        }
        assert_eq!(
            applied, 20,
            "bounded polling must advance through the earliest nested route"
        );
        assert_eq!(h.cursor().hash, Some(expected[19].block.hash()));
    }
}

#[test]
fn individually_valid_large_replies_defer_later_blocks_instead_of_stalling_replay() {
    #[derive(serde::Serialize, serde::Deserialize)]
    struct BytePayload {
        #[serde(with = "cdk_rsx::wire::bytes")]
        bytes: Vec<u8>,
    }
    let h = Harness::new(Start::At(0));
    let first = original(
        0,
        block::encode(&BytePayload {
            bytes: vec![7u8; 800_000],
        })
        .unwrap(),
        None,
    )
    .read_view(crate::ReadDecision::Original);
    let second = original(
        1,
        block::encode(&BytePayload {
            bytes: vec![8u8; 800_000],
        })
        .unwrap(),
        Some(first.hash()),
    )
    .read_view(crate::ReadDecision::Original);
    for expected in 0..2 {
        let mut poll = h.begin();
        while let Some(request) = poll.next_request() {
            let response = if request.callback().principal == source() {
                Ok(wire::GetBlocksResult {
                    chain: 7,
                    log_length: 2u8.into(),
                    blocks: vec![wire::ServiceBlock {
                        id: 1u8.into(),
                        block: second.clone(),
                    }],
                    archived_blocks: if request.range().start == 0 {
                        vec![redirect(archive(), 0, 1)]
                    } else {
                        vec![]
                    },
                })
            } else {
                Ok(wire::GetBlocksResult {
                    chain: 7,
                    log_length: 2u8.into(),
                    blocks: vec![wire::ServiceBlock {
                        id: 0u8.into(),
                        block: first.clone(),
                    }],
                    archived_blocks: vec![],
                })
            };
            poll.accept(request, response).unwrap();
            assert!(poll.bytes <= 1_450_000);
        }
        h.actor
            .with(|cx, _| {
                let applied = h
                    .reader
                    .view(cx)
                    .apply::<BytePayload, ()>(poll, |actions, first| {
                        assert_eq!(first, expected);
                        assert_eq!(actions.len(), 1);
                        assert_eq!(actions[0].bytes.len(), 800_000);
                        assert!(
                            actions[0]
                                .bytes
                                .iter()
                                .all(|byte| *byte == 7 + expected as u8)
                        );
                        ReadResult::Ok(1)
                    })
                    .unwrap()
                    .unwrap();
                assert_eq!(applied.next, expected + 1);
                Ok(())
            })
            .unwrap();
    }
    assert_eq!(h.cursor().hash, Some(second.hash()));
}

#[test]
#[should_panic]
fn acknowledgement_beyond_the_supplied_prefix_traps() {
    let h = Harness::new(Start::At(0));
    let mut poll = h.begin();
    let request = poll.next_request().unwrap();
    poll.accept(request, response(blocks(4), vec![])).unwrap();
    let _ = h.apply::<()>(poll, |_, _| ReadResult::Ok(5));
}

#[test]
fn restricted_or_redacted_responses_never_invoke_reader_callback_or_advance_even_a_public_prefix() {
    for decision in [
        crate::ReadDecision::Restricted,
        crate::ReadDecision::Redacted(block::encode(&1u64).unwrap()),
    ] {
        let h = Harness::new(Start::At(0));
        let mut expected = blocks(4);
        let original = expected[1].block.clone().into_original().unwrap();
        expected[1].block = original.read_view(decision);
        assert_eq!(
            expected[1].block.hash(),
            original.hash(),
            "non-original header is still chain-verifiable"
        );
        let mut poll = h.begin();
        let request = poll.next_request().unwrap();
        assert_eq!(
            poll.accept(request, response(expected, vec![])),
            Err(Error::NonOriginal(1))
        );
        assert_eq!(
            h.apply::<()>(poll, |_, _| panic!("private/redacted action applied")),
            Err(Error::NonOriginal(1))
        );
        assert_eq!(h.cursor().next, 0);
        assert_eq!(h.cursor().hash, None);
    }
}

#[test]
fn reader_checks_original_opening_and_frozen_source_genesis_index_and_contract_before_decoding() {
    for kind in 0..6 {
        let h = Harness::new(Start::At(0));
        let mut expected = blocks(4);
        match kind {
            0 => expected[0].block.payload_commitment[0] ^= 1,
            1 => {
                if let Disclosure::Original { payload, .. } = &mut expected[0].block.disclosure {
                    payload[0] ^= 1;
                }
            }
            2 => expected[0].block.header.context.source = archive(),
            3 => expected[0].block.header.context.genesis[0] ^= 1,
            4 => expected[0].block.header.context.index = 1,
            _ => expected[0].block.header.context.contract.schema_id[0] ^= 1,
        }
        let mut poll = h.begin();
        let request = poll.next_request().unwrap();
        assert!(matches!(
            poll.accept(request, response(expected, vec![])),
            Err(Error::InvalidRecord { id: 0, .. })
        ));
        assert!(matches!(
            h.apply::<()>(poll, |_, _| panic!("unvalidated original applied")),
            Err(Error::InvalidRecord { id: 0, .. })
        ));
        assert_eq!(h.cursor().next, 0);
    }
    let h = Harness::new(Start::At(0));
    h.actor
        .read(|cx, root| {
            let module = root.children(cx, &KEY)?.reader.reference(cx)?.unwrap();
            assert!(
                Reader::bind(
                    cx,
                    module,
                    source(),
                    [8; 32],
                    7,
                    contract(),
                    Limits::default()
                )
                .is_err()
            );
            let mut changed = contract();
            changed.record_hook_id[0] ^= 1;
            assert!(
                Reader::bind(
                    cx,
                    module,
                    source(),
                    genesis(),
                    7,
                    changed,
                    Limits::default()
                )
                .is_err()
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn native_policy_rejection_fails_reader_without_callback_or_cursor_change() {
    let h = Harness::new(Start::At(0));
    let mut poll = h.begin();
    let request = poll.next_request().unwrap();
    assert_eq!(
        poll.accept(
            request,
            Err(wire::ChainError::ReadRejected("denied".into()))
        ),
        Err(Error::ReadRejected("denied".into()))
    );
    assert_eq!(
        h.apply::<()>(poll, |_, _| panic!("policy failure reached application")),
        Err(Error::ReadRejected("denied".into()))
    );
    assert_eq!(h.cursor().next, 0);
}
