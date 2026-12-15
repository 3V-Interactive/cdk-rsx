use super::*;
use crate::{Chain, ChainConfig, Runtime, TransactionRange};
use coordinator::{Error as TransferError, Moved};

struct Business;
impl Chain for Business {
    const ID: u8 = 0;
    type Action = u64;
}
fn genesis() -> block::Hash {
    [44; 32]
}
fn read_configs<C: Chain>() -> [crate::ChainReadConfig; 1] {
    [crate::ChainReadConfig::of::<C>()]
}
fn context() -> crate::ReadContext {
    crate::ReadContext {
        caller: source(),
        now_ns: 100,
    }
}
fn source() -> Principal {
    Principal::from_slice(&[1])
}
fn destination() -> Principal {
    Principal::from_slice(&[2])
}
fn second_destination() -> Principal {
    Principal::from_slice(&[3])
}
fn capacity(records: u64) -> Limits {
    Limits {
        max_records: records,
        max_bytes: 1_000_000,
        max_payload_bytes: 1_000_000,
    }
}
fn configs<C: Chain>(max_local_records: u64) -> [ChainConfig<'static>; 1] {
    [ChainConfig::of::<C>(
        "main",
        "archive fixture",
        crate::Limits {
            max_local_records,
            ..Default::default()
        },
    )
    .with_domain(source(), genesis())]
}
struct Root;
cdk_rsx_store::module_children! { struct Children {
    history: cdk_rsx_store::ChildSlot<crate::memory::Memory>,
    coordinator: cdk_rsx_store::ChildSlot<coordinator::memory::Memory>,
    archive: cdk_rsx_store::ChildSlot<memory::Memory>,
    second: cdk_rsx_store::ChildSlot<memory::Memory>,
    reader: cdk_rsx_store::ChildSlot<crate::reader::memory::Memory>,
} }
unsafe impl cdk_rsx_store::ModuleMemory for Root {
    type Data = ();
    type Children = Children;
    const CONTRACT: [u8; 32] = [121; 32];
    fn physical_contract() -> [u8; 32] {
        [122; 32]
    }
}
const KEY: cdk_rsx_store::MemoryKey<Root> = unsafe { cdk_rsx_store::MemoryKey::new() };
struct Harness {
    actor: cdk_rsx_store::Actor<Root>,
    history: Rc<Runtime>,
    coordinator: Rc<Coordinator>,
    archive: Rc<Store>,
    second: Rc<Store>,
}
impl Harness {
    fn new(first_capacity: Limits) -> Self {
        Self::new_configured::<Business>(first_capacity, 5, 4)
    }
    fn new_configured<C: Chain>(
        first_capacity: Limits,
        max_local_records: u64,
        max_batch_records: u32,
    ) -> Self {
        let store = cdk_rsx_store::Store::default();
        let actor = store
            .install(&KEY, |cx| {
                let root = cx.create(&KEY, ())?;
                let children = root.reference().children(cx, &KEY)?;
                children.history.attach(
                    cx,
                    crate::memory::new(cx, &configs::<C>(max_local_records)).unwrap(),
                )?;
                children.coordinator.attach(
                    cx,
                    coordinator::memory::new(cx, source(), 2, max_batch_records).unwrap(),
                )?;
                children.archive.attach(
                    cx,
                    memory::new(
                        cx,
                        source(),
                        genesis(),
                        first_capacity,
                        &read_configs::<C>(),
                    )
                    .unwrap(),
                )?;
                children.second.attach(
                    cx,
                    memory::new(cx, source(), genesis(), capacity(10), &read_configs::<C>())
                        .unwrap(),
                )?;
                children.reader.attach(
                    cx,
                    crate::reader::memory::new(
                        cx,
                        source(),
                        genesis(),
                        0,
                        C::CONTRACT,
                        crate::reader::Start::At(0),
                    )
                    .unwrap(),
                )?;
                Ok(root)
            })
            .unwrap();
        Self::bind_configured::<C>(actor, first_capacity, max_local_records)
    }
    fn bind(actor: cdk_rsx_store::Actor<Root>, first_capacity: Limits) -> Self {
        Self::bind_configured::<Business>(actor, first_capacity, 5)
    }
    fn bind_configured<C: Chain>(
        actor: cdk_rsx_store::Actor<Root>,
        first_capacity: Limits,
        max_local_records: u64,
    ) -> Self {
        let (history, coordinator, archive, second) = actor
            .read(|cx, root| {
                let children = root.children(cx, &KEY)?;
                Ok((
                    Runtime::bind(
                        cx,
                        children.history.reference(cx)?.unwrap(),
                        &configs::<C>(max_local_records),
                    )
                    .unwrap(),
                    Coordinator::bind(cx, children.coordinator.reference(cx)?.unwrap(), source())
                        .unwrap(),
                    Store::bind(
                        cx,
                        children.archive.reference(cx)?.unwrap(),
                        source(),
                        genesis(),
                        first_capacity,
                        &read_configs::<C>(),
                    )
                    .unwrap(),
                    Store::bind(
                        cx,
                        children.second.reference(cx)?.unwrap(),
                        source(),
                        genesis(),
                        capacity(10),
                        &read_configs::<C>(),
                    )
                    .unwrap(),
                ))
            })
            .unwrap();
        Self {
            actor,
            history,
            coordinator,
            archive,
            second,
        }
    }
    fn seed(&self, count: u64) {
        self.seed_as::<Business>(count);
    }
    fn seed_as<C: Chain<Action = u64>>(&self, count: u64) {
        self.actor
            .with(|cx, _| {
                for value in 0..count {
                    assert_eq!(
                        self.history
                            .view(cx)
                            .dispatch::<C, _>(&value, &(), value, |_, _| Ok(()))
                            .unwrap(),
                        Ok(value)
                    );
                }
                Ok(())
            })
            .unwrap();
    }
    fn register(&self, destination: Principal, limits: Limits) {
        self.actor
            .with(|cx, _| {
                Ok(self
                    .coordinator
                    .view(cx)
                    .register(destination, limits)
                    .unwrap()
                    .unwrap())
            })
            .unwrap();
    }
    fn prepare(&self) -> TransferStatus {
        self.actor
            .with(|cx, _| {
                Ok(self
                    .coordinator
                    .view(cx)
                    .prepare_retention(
                        self.history.view(cx),
                        0,
                        Retention {
                            max_records: 3,
                            settle_records: 1,
                        },
                    )
                    .unwrap()
                    .unwrap())
            })
            .unwrap()
    }
    fn send(&self, transfer: &Transfer, server: &Store) -> Acknowledgement {
        let (request,): (AppendRequest,) =
            cdk_rsx_wire::decode(&transfer.bytes, cdk_rsx_reactor::wire::PAYLOAD_LIMITS).unwrap();
        self.actor
            .with(|cx, _| Ok(server.view(cx).append(source(), request).unwrap().unwrap()))
            .unwrap()
    }
    fn finish(
        &self,
        transfer: &Transfer,
        ack: Acknowledgement,
    ) -> core::result::Result<Moved, TransferError> {
        self.actor
            .with(|cx, _| {
                Ok(self
                    .coordinator
                    .view(cx)
                    .finish(self.history.view(cx), transfer.destination, Ok(ack))
                    .unwrap())
            })
            .unwrap()
    }
    fn stats(&self) -> crate::Stats {
        self.actor
            .read(|cx, _| Ok(self.history.view(cx).stats(0).unwrap().unwrap()))
            .unwrap()
    }
    fn pending(&self) -> Option<Transfer> {
        self.actor
            .with(|cx, _| Ok(self.coordinator.view(cx).pending().unwrap()))
            .unwrap()
    }
}
fn prepared(status: TransferStatus) -> Transfer {
    let TransferStatus::Prepared(transfer) = status else {
        panic!("transfer not prepared")
    };
    transfer
}

#[test]
fn lost_reply_retries_exact_bytes_after_reopen_and_releases_only_the_acknowledged_prefix() {
    let h = Harness::new(capacity(2));
    h.seed(5);
    let tip = h.stats().phash;
    h.actor
        .with(|cx, _| {
            assert_eq!(
                h.history
                    .view(cx)
                    .dispatch::<Business, _>(&5, &(), 5, |_, _| Ok(()))
                    .unwrap(),
                Err(crate::DispatchError::Rechain(
                    crate::LibraryError::StorageFull
                ))
            );
            Ok(())
        })
        .unwrap();
    assert_eq!(h.prepare(), TransferStatus::NeedArchive);
    h.register(destination(), capacity(2));
    let transfer = prepared(h.prepare());
    let first_reply = h.send(&transfer, &h.archive);
    assert_eq!(first_reply.accepted, 2);
    assert!(first_reply.full);
    assert_eq!(
        h.stats().first_index,
        0,
        "send alone releases no local records"
    );
    let store = h.actor.store().clone();
    drop(h);
    let h = Harness::bind(store.open(&KEY).unwrap(), capacity(2));
    assert_eq!(h.pending(), Some(transfer.clone()));
    h.actor
        .read(|cx, _| {
            assert!(h.coordinator.view(cx).has_pending().unwrap());
            Ok(())
        })
        .unwrap();
    assert_eq!(prepared(h.prepare()), transfer);
    let retry_reply = h.send(&transfer, &h.archive);
    assert_eq!(retry_reply, first_reply);
    assert_eq!(h.finish(&transfer, retry_reply).unwrap().remaining, 2);
    assert_eq!(h.stats().first_index, 2);
    assert_eq!(h.stats().next_index, 5);
    assert_eq!(h.stats().local_records, 3);
    assert_eq!(h.stats().phash, tip);
    assert!(h.pending().is_none());
    assert_eq!(h.prepare(), TransferStatus::NeedArchive);
    h.register(second_destination(), capacity(10));
    let transfer = prepared(h.prepare());
    // The original settle target remains 4 even though local size is now at
    // the trigger threshold and a fresh cleanup would otherwise be idle.
    let ack = h.send(&transfer, &h.second);
    assert_eq!(ack.accepted, 2);
    assert_eq!(h.finish(&transfer, ack).unwrap().remaining, 0);
    assert_eq!(h.stats().first_index, 4);
    assert_eq!(h.stats().local_records, 1);
    assert_eq!(h.prepare(), TransferStatus::Idle);
    h.actor
        .with(|cx, _| {
            assert_eq!(
                h.history
                    .view(cx)
                    .dispatch::<Business, _>(&5, &(), 5, |_, _| Ok(()))
                    .unwrap(),
                Ok(5)
            );
            let reply = h
                .history
                .view(cx)
                .get_blocks(
                    0,
                    &[TransactionRange {
                        start: 5,
                        length: 1,
                    }],
                    &context(),
                )
                .unwrap()
                .unwrap();
            assert_eq!(reply.blocks[0].block.header.context.phash, tip);
            Ok(())
        })
        .unwrap();
}

#[test]
fn invalid_acknowledgements_keep_the_pending_identity_and_local_blocks() {
    let h = Harness::new(capacity(10));
    h.seed(5);
    h.register(destination(), capacity(10));
    let transfer = prepared(h.prepare());
    let ack = h.send(&transfer, &h.archive);
    let mut invalid = Vec::new();
    let mut value = ack.clone();
    value.source = destination();
    invalid.push(value);
    let mut value = ack.clone();
    value.chain = 1;
    invalid.push(value);
    let mut value = ack.clone();
    value.start += 1;
    invalid.push(value);
    let mut value = ack.clone();
    value.next += 1;
    invalid.push(value);
    let mut value = ack.clone();
    value.accepted += 1;
    invalid.push(value);
    let mut value = ack.clone();
    value.first_index += 1;
    invalid.push(value);
    let mut value = ack.clone();
    value.chain_records += 1;
    invalid.push(value);
    let mut value = ack.clone();
    value.total_records += 1;
    invalid.push(value);
    let mut value = ack.clone();
    value.total_bytes += 1;
    invalid.push(value);
    let mut value = ack.clone();
    value.last_hash = Some([9; 32]);
    invalid.push(value);
    for invalid in invalid {
        assert_eq!(
            h.finish(&transfer, invalid),
            Err(TransferError::InvalidAcknowledgement)
        );
        assert_eq!(h.pending(), Some(transfer.clone()));
        assert_eq!(h.stats().first_index, 0);
        assert_eq!(h.stats().local_records, 5);
    }
    assert_eq!(
        h.finish(
            &Transfer {
                destination: second_destination(),
                bytes: transfer.bytes.clone()
            },
            ack.clone()
        ),
        Err(TransferError::WrongDestination)
    );
    assert_eq!(h.finish(&transfer, ack).unwrap().count, 4);
}

#[test]
fn archive_authentication_capacity_and_complete_request_validation() {
    let h = Harness::new(Limits {
        max_bytes: 4,
        ..capacity(10)
    });
    h.seed(4);
    let blocks = h
        .actor
        .read(|cx, _| {
            Ok(h.history
                .view(cx)
                .original_blocks(
                    0,
                    &[TransactionRange {
                        start: 0,
                        length: 4,
                    }],
                )
                .unwrap()
                .unwrap()
                .blocks
                .into_iter()
                .map(|b| b.block)
                .collect::<Vec<_>>())
        })
        .unwrap();
    let request = AppendRequest {
        chain: 0,
        start: 0,
        blocks: blocks.clone(),
    };
    h.actor
        .with(|cx, _| {
            let server = h.archive.view(cx);
            assert_eq!(
                server.append(destination(), request.clone()).unwrap(),
                Err(Error::Unauthorized)
            );
            let mut malformed = request.clone();
            malformed.blocks[3].header.context.phash = Some([3; 32]);
            assert_eq!(
                server.append(source(), malformed).unwrap(),
                Err(Error::ParentMismatch(3))
            );
            assert_eq!(server.total_records().unwrap(), 0);
            let ack = server.append(source(), request.clone()).unwrap().unwrap();
            assert_eq!(ack.accepted, 2);
            assert!(ack.full);
            assert_eq!(server.total_records().unwrap(), 2);
            assert_eq!(server.total_bytes().unwrap(), 4);
            assert_eq!(
                server.append(source(), request.clone()).unwrap().unwrap(),
                ack
            );
            let mut conflicting = request.clone();
            conflicting.blocks[0].payload = block::encode(&9u64).unwrap();
            assert_eq!(
                server.append(source(), conflicting).unwrap(),
                Err(Error::ConflictingRetry(0))
            );
            assert_eq!(server.total_records().unwrap(), 2);
            Ok(())
        })
        .unwrap();
}

#[test]
fn queries_and_reader_replay_cross_rotated_archives_without_changing_permanent_blocks() {
    let h = Harness::new(capacity(2));
    h.seed(5);
    h.register(destination(), capacity(2));
    let transfer = prepared(h.prepare());
    h.finish(&transfer, h.send(&transfer, &h.archive)).unwrap();
    h.register(second_destination(), capacity(10));
    let transfer = prepared(h.prepare());
    h.finish(&transfer, h.send(&transfer, &h.second)).unwrap();
    let reader = h
        .actor
        .read(|cx, root| {
            Ok(crate::reader::Reader::bind(
                cx,
                root.children(cx, &KEY)?.reader.reference(cx)?.unwrap(),
                source(),
                genesis(),
                0,
                Business::CONTRACT,
                crate::reader::Limits::default(),
            )
            .unwrap())
        })
        .unwrap();
    let mut poll = h
        .actor
        .with(|cx, _| Ok(reader.view(cx).begin().unwrap()))
        .unwrap();
    while let Some(request) = poll.next_request() {
        let (ranges, selected) = request.args();
        let response = h
            .actor
            .read(|cx, _| {
                if request.callback().principal == source() {
                    Ok(h.coordinator
                        .view(cx)
                        .get_blocks(h.history.view(cx), &ranges, selected, &context())
                        .unwrap())
                } else if request.callback().principal == destination() {
                    Ok(h.archive
                        .view(cx)
                        .get_blocks(&ranges, selected.unwrap(), &context())
                        .unwrap())
                } else {
                    assert_eq!(request.callback().principal, second_destination());
                    Ok(h.second
                        .view(cx)
                        .get_blocks(&ranges, selected.unwrap(), &context())
                        .unwrap())
                }
            })
            .unwrap();
        poll.accept(request, response).unwrap();
    }
    h.actor
        .with(|cx, _| {
            let applied = reader
                .view(cx)
                .apply::<u64, ()>(poll, |actions, first| {
                    assert_eq!(first, 0);
                    assert_eq!(actions, [0, 1, 2, 3, 4]);
                    crate::reader::ReadResult::Ok(5)
                })
                .unwrap()
                .unwrap();
            assert_eq!(applied.next, 5);
            assert_eq!(
                reader.view(cx).cursor().unwrap().hash,
                h.history.view(cx).stats(0).unwrap().unwrap().phash
            );
            let info = h
                .coordinator
                .view(cx)
                .chain_info(
                    h.history.view(cx),
                    source(),
                    &wire::GetChainInfoArgs { from: None },
                    Some(0),
                )
                .unwrap()
                .unwrap();
            assert_eq!(info.archives.len(), 3);
            assert_eq!(info.archives[1].canister_id, destination());
            assert_eq!(info.archives[2].canister_id, second_destination());
            Ok(())
        })
        .unwrap();
}

#[test]
fn partial_acknowledgement_releases_exactly_the_accepted_prefix_then_continues_its_target() {
    let h = Harness::new(capacity(10));
    h.seed(5);
    h.register(destination(), capacity(10));
    let transfer = prepared(h.prepare());
    let (mut request,): (AppendRequest,) =
        cdk_rsx_wire::decode(&transfer.bytes, cdk_rsx_reactor::wire::PAYLOAD_LIMITS).unwrap();
    // Controlled archive fixture: emulate an additional physical bound that
    // accepted only the first two records of the original four-record batch.
    request.blocks.truncate(2);
    let ack = h
        .actor
        .with(|cx, _| {
            Ok(h.archive
                .view(cx)
                .append(source(), request)
                .unwrap()
                .unwrap())
        })
        .unwrap();
    assert_eq!(ack.accepted, 2);
    let moved = h.finish(&transfer, ack).unwrap();
    assert_eq!(moved.remaining, 2);
    assert_eq!(h.stats().first_index, 2);
    let next = prepared(h.prepare());
    let (request,): (AppendRequest,) =
        cdk_rsx_wire::decode(&next.bytes, cdk_rsx_reactor::wire::PAYLOAD_LIMITS).unwrap();
    assert_eq!(request.start, 2);
    assert_eq!(request.blocks.len(), 2);
    assert_eq!(
        h.finish(&next, h.send(&next, &h.archive))
            .unwrap()
            .remaining,
        0
    );
    assert_eq!(h.stats().first_index, 4);
}

#[test]
fn writes_after_partial_acknowledgement_do_not_extend_the_frozen_cleanup_target() {
    let h = Harness::new(capacity(10));
    h.seed(5);
    h.register(destination(), capacity(10));
    let transfer = prepared(h.prepare());
    let (mut request,): (AppendRequest,) =
        cdk_rsx_wire::decode(&transfer.bytes, cdk_rsx_reactor::wire::PAYLOAD_LIMITS).unwrap();
    request.blocks.truncate(2);
    let ack = h
        .actor
        .with(|cx, _| {
            Ok(h.archive
                .view(cx)
                .append(source(), request)
                .unwrap()
                .unwrap())
        })
        .unwrap();
    assert_eq!(h.finish(&transfer, ack).unwrap().remaining, 2);

    h.actor
        .with(|cx, _| {
            for id in 5..7 {
                assert_eq!(
                    h.history
                        .view(cx)
                        .dispatch::<Business, _>(&id, &(), id, |_, _| Ok(()))
                        .unwrap(),
                    Ok(id)
                );
            }
            Ok(())
        })
        .unwrap();
    assert_eq!(h.stats().next_index, 7);
    assert_eq!(h.stats().local_records, 5);

    // A fresh trigger would settle to endpoint 6. This cleanup still finishes
    // its original endpoint 4, rather than chasing the new business writes.
    let next = prepared(h.prepare());
    let (request,): (AppendRequest,) =
        cdk_rsx_wire::decode(&next.bytes, cdk_rsx_reactor::wire::PAYLOAD_LIMITS).unwrap();
    assert_eq!(request.start, 2);
    assert_eq!(request.blocks.len(), 2);
    let moved = h.finish(&next, h.send(&next, &h.archive)).unwrap();
    assert_eq!(moved.remaining, 0);
    assert_eq!(h.stats().first_index, 4);
    assert_eq!(h.stats().local_records, 3);
    assert_eq!(h.prepare(), TransferStatus::Idle);

    // A later round observes new work only after the frozen target completed.
    h.actor
        .with(|cx, _| {
            assert_eq!(
                h.history
                    .view(cx)
                    .dispatch::<Business, _>(&7, &(), 7, |_, _| Ok(()))
                    .unwrap(),
                Ok(7)
            );
            Ok(())
        })
        .unwrap();
    let fresh = prepared(h.prepare());
    let (request,): (AppendRequest,) =
        cdk_rsx_wire::decode(&fresh.bytes, cdk_rsx_reactor::wire::PAYLOAD_LIMITS).unwrap();
    assert_eq!(request.start, 4);
    assert_eq!(request.blocks.len(), 3);
    assert_eq!(
        h.finish(&fresh, h.send(&fresh, &h.archive))
            .unwrap()
            .remaining,
        0
    );
    assert_eq!(h.stats().first_index, 7);
}

#[test]
fn zero_progress_full_reply_preserves_records_and_frozen_empty_capacity() {
    let h = Harness::new(capacity(10));
    h.seed(5);
    h.register(destination(), capacity(10));
    let transfer = prepared(h.prepare());
    let zero = Acknowledgement {
        source: source(),
        chain: 0,
        start: 0,
        next: 0,
        accepted: 0,
        first_index: 0,
        chain_records: 0,
        total_records: 0,
        total_bytes: 0,
        last_hash: None,
        full: false,
    };
    assert_eq!(
        h.finish(&transfer, zero.clone()),
        Err(TransferError::InvalidAcknowledgement)
    );
    assert_eq!(
        h.finish(&transfer, Acknowledgement { full: true, ..zero })
            .unwrap()
            .count,
        0
    );
    assert_eq!(h.stats().local_records, 5);
    assert_eq!(h.prepare(), TransferStatus::NeedArchive);
    h.register(destination(), capacity(10));
    assert_eq!(
        h.prepare(),
        TransferStatus::NeedArchive,
        "same empty full destination cannot restart itself"
    );
    h.actor
        .with(|cx, root| {
            assert_eq!(
                h.coordinator
                    .view(cx)
                    .register(destination(), capacity(20))
                    .unwrap(),
                Err(TransferError::Capacity)
            );
            assert!(
                Store::bind(
                    cx,
                    root.children(cx, &KEY)?.archive.reference(cx)?.unwrap(),
                    source(),
                    genesis(),
                    capacity(20),
                    &read_configs::<Business>()
                )
                .is_err()
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn saved_transfer_interoperates_with_normal_sdk_wire_arguments_and_reply() {
    let h = Harness::new(capacity(10));
    h.seed(5);
    h.register(destination(), capacity(10));
    let transfer = prepared(h.prepare());
    let exact_bytes = transfer.bytes.clone();
    let call = transfer.call();
    drop(call); // The host alone owns polling/physical callback permits.
    assert_eq!(transfer.bytes, exact_bytes);
    let (request,): (AppendRequest,) = cdk_rsx::decode_arguments_with_limits(
        &transfer.bytes,
        cdk_rsx_reactor::wire::PAYLOAD_LIMITS,
    )
    .unwrap();
    let response = h
        .actor
        .with(|cx, _| Ok(h.archive.view(cx).append(source(), request).unwrap()))
        .unwrap();
    let reply = cdk_rsx::encode_reply_with_limits(response.clone(), ACK_LIMITS).unwrap();
    let decoded: AppendResponse = cdk_rsx::wire::decode(&reply, ACK_LIMITS).unwrap();
    assert_eq!(decoded, response);
    assert_eq!(h.finish(&transfer, decoded.unwrap()).unwrap().count, 4);
}

fn auditor() -> Principal {
    Principal::from_slice(&[90])
}
fn redacted_reader() -> Principal {
    Principal::from_slice(&[91])
}
struct PrivateBusiness;
impl Chain for PrivateBusiness {
    const ID: u8 = 0;
    type Action = u64;
    const CONTRACT: crate::RecordContract = crate::RecordContract {
        schema_id: [21; 32],
        record_hook_id: [22; 32],
        read_hook_id: [23; 32],
        commitment: crate::CommitmentMode::Blinded,
    };
    fn record(
        action: &u64,
        context: &crate::RecordContext,
        _: &[u8],
    ) -> core::result::Result<crate::RecordedPayload, String> {
        Ok(crate::RecordedPayload {
            bytes: block::encode(action)?,
            read_policy: context
                .committed_at_ns
                .checked_add(1000)
                .ok_or("release overflow")?
                .to_le_bytes()
                .to_vec(),
        })
    }
    fn read(
        header: &crate::RecordHeader,
        _: &[u8],
        context: &crate::ReadContext,
    ) -> core::result::Result<crate::ReadDecision, String> {
        let release = u64::from_le_bytes(
            header
                .read_policy
                .as_slice()
                .try_into()
                .map_err(|_| "invalid frozen release")?,
        );
        Ok(
            if context.caller == auditor() || context.now_ns >= release {
                crate::ReadDecision::Original
            } else if context.caller == redacted_reader() {
                crate::ReadDecision::Redacted(block::encode(&999u64)?)
            } else {
                crate::ReadDecision::Restricted
            },
        )
    }
}
fn private_configs() -> [ChainConfig<'static>; 1] {
    [ChainConfig::of::<PrivateBusiness>(
        "private",
        "delayed immutable originals",
        crate::Limits {
            max_local_records: 5,
            ..Default::default()
        },
    )
    .with_domain(source(), genesis())]
}
fn private_reads() -> [crate::ChainReadConfig; 1] {
    [crate::ChainReadConfig::of::<PrivateBusiness>()]
}
fn private_harness() -> Harness {
    let store = cdk_rsx_store::Store::default();
    let actor = store
        .install(&KEY, |cx| {
            let root = cx.create(&KEY, ())?;
            let children = root.reference().children(cx, &KEY)?;
            children
                .history
                .attach(cx, crate::memory::new(cx, &private_configs()).unwrap())?;
            children
                .coordinator
                .attach(cx, coordinator::memory::new(cx, source(), 2, 4).unwrap())?;
            children.archive.attach(
                cx,
                memory::new(cx, source(), genesis(), capacity(10), &private_reads()).unwrap(),
            )?;
            children.second.attach(
                cx,
                memory::new(cx, source(), genesis(), capacity(10), &private_reads()).unwrap(),
            )?;
            children.reader.attach(
                cx,
                crate::reader::memory::new(
                    cx,
                    source(),
                    genesis(),
                    0,
                    PrivateBusiness::CONTRACT,
                    crate::reader::Start::At(0),
                )
                .unwrap(),
            )?;
            Ok(root)
        })
        .unwrap();
    let (history, coordinator, archive, second) = actor
        .read(|cx, root| {
            let children = root.children(cx, &KEY)?;
            Ok((
                Runtime::bind(
                    cx,
                    children.history.reference(cx)?.unwrap(),
                    &private_configs(),
                )
                .unwrap(),
                Coordinator::bind(cx, children.coordinator.reference(cx)?.unwrap(), source())
                    .unwrap(),
                Store::bind(
                    cx,
                    children.archive.reference(cx)?.unwrap(),
                    source(),
                    genesis(),
                    capacity(10),
                    &private_reads(),
                )
                .unwrap(),
                Store::bind(
                    cx,
                    children.second.reference(cx)?.unwrap(),
                    source(),
                    genesis(),
                    capacity(10),
                    &private_reads(),
                )
                .unwrap(),
            ))
        })
        .unwrap();
    actor
        .with(|cx, _| {
            history
                .view(cx)
                .install_blinding_key(0, 1, [81; 32])
                .unwrap();
            for value in 0..5 {
                assert_eq!(
                    history
                        .view(cx)
                        .dispatch::<PrivateBusiness, _>(&value, &(), value, |_, _| Ok(()))
                        .unwrap(),
                    Ok(value)
                );
            }
            Ok(())
        })
        .unwrap();
    Harness {
        actor,
        history,
        coordinator,
        archive,
        second,
    }
}
fn ranges() -> [wire::TransactionRange; 1] {
    [wire::TransactionRange {
        start: 0u8.into(),
        length: 5u8.into(),
    }]
}

#[test]
fn private_transfer_keeps_originals_and_direct_archive_reads_enforce_frozen_policy_after_reopen() {
    let h = private_harness();
    let early = crate::ReadContext {
        caller: Principal::anonymous(),
        now_ns: 100,
    };
    h.actor
        .read(|cx, _| {
            let response = h
                .history
                .view(cx)
                .get_blocks(
                    0,
                    &[TransactionRange {
                        start: 0,
                        length: 5,
                    }],
                    &early,
                )
                .unwrap()
                .unwrap();
            assert!(
                response
                    .blocks
                    .iter()
                    .all(|row| matches!(row.block.disclosure, crate::Disclosure::Restricted))
            );
            Ok(())
        })
        .unwrap();
    h.register(destination(), capacity(10));
    let transfer = prepared(h.prepare());
    let (request,): (AppendRequest,) =
        cdk_rsx_wire::decode(&transfer.bytes, cdk_rsx_reactor::wire::PAYLOAD_LIMITS).unwrap();
    assert_eq!(request.blocks.len(), 4);
    for (index, block) in request.blocks.iter().enumerate() {
        assert_eq!(block::decode::<u64>(&block.payload).unwrap(), index as u64);
        assert_ne!(block.opening, [0; 32]);
        assert_eq!(block.header.context.committed_at_ns, index as u64);
        assert_eq!(
            block.header.read_policy,
            (1000 + index as u64).to_le_bytes()
        );
    }
    let ack = h.send(&transfer, &h.archive);
    h.finish(&transfer, ack).unwrap();
    let expected = request.blocks;
    let store = h.actor.store().clone();
    drop(h);
    let actor = store.open(&KEY).unwrap();
    actor.read(|cx, root| {
        let module = root.children(cx, &KEY)?.archive.reference(cx)?.unwrap();
        assert!(Store::bind(cx, module, destination(), genesis(), capacity(10), &private_reads()).is_err());
        assert!(Store::bind(cx, module, source(), [45; 32], capacity(10), &private_reads()).is_err());
        let mut changed = private_reads(); changed[0].contract.read_hook_id[0] ^= 1;
        assert!(Store::bind(cx, module, source(), genesis(), capacity(10), &changed).is_err());
        assert!(Store::bind(cx, module, source(), genesis(), capacity(10), &[]).is_err());
        let archive = Store::bind(cx, module, source(), genesis(), capacity(10), &private_reads()).unwrap();
        let restricted = archive.view(cx).get_blocks(&ranges(), 0, &early).unwrap().unwrap();
        for (index, item) in restricted.blocks.iter().enumerate() {
            assert!(matches!(item.block.disclosure, crate::Disclosure::Restricted));
            assert_eq!(item.block.header, expected[index].header);
            assert_eq!(item.block.hash(), expected[index].hash());
            assert!(item.block.clone().into_original().is_err());
        }
        let redacted = archive.view(cx).get_blocks(&ranges(), 0, &crate::ReadContext { caller: redacted_reader(), now_ns: 100 }).unwrap().unwrap();
        assert!(redacted.blocks.iter().all(|row| matches!(&row.block.disclosure,
            crate::Disclosure::Redacted { payload } if block::decode::<u64>(payload).unwrap() == 999)));
        let privileged = archive.view(cx).get_blocks(&ranges(), 0, &crate::ReadContext { caller: auditor(), now_ns: 100 }).unwrap().unwrap();
        let mature = archive.view(cx).get_blocks(&ranges(), 0, &crate::ReadContext { caller: Principal::anonymous(), now_ns: 1004 }).unwrap().unwrap();
        for response in [privileged, mature] {
            assert_eq!(response.blocks.into_iter().map(|row| row.block.into_original().unwrap()).collect::<Vec<_>>(), expected);
        }
        let boundary = archive.view(cx).get_blocks(&ranges(), 0, &crate::ReadContext { caller: Principal::anonymous(), now_ns: 1000 }).unwrap().unwrap();
        assert!(matches!(boundary.blocks[0].block.disclosure, crate::Disclosure::Original { .. }));
        assert!(matches!(boundary.blocks[1].block.disclosure, crate::Disclosure::Restricted));
        Ok(())
    }).unwrap();
}

#[test]
fn archive_rejects_wrong_metadata_in_any_suffix_before_mutation_and_preserves_exact_retry() {
    let h = private_harness();
    h.register(destination(), capacity(10));
    let transfer = prepared(h.prepare());
    let (request,): (AppendRequest,) =
        cdk_rsx_wire::decode(&transfer.bytes, cdk_rsx_reactor::wire::PAYLOAD_LIMITS).unwrap();
    h.actor
        .with(|cx, _| {
            let archive = h.archive.view(cx);
            assert_eq!(
                archive.append(destination(), request.clone()).unwrap(),
                Err(Error::Unauthorized)
            );
            for kind in 0..5 {
                let mut bad = request.clone();
                let last = bad.blocks.last_mut().unwrap();
                match kind {
                    0 => last.header.context.genesis[0] ^= 1,
                    1 => last.header.context.index += 1,
                    2 => last.header.context.source = destination(),
                    3 => last.header.context.contract.read_hook_id[0] ^= 1,
                    _ => {
                        last.header.read_policy =
                            vec![1; crate::settings::MAX_READ_POLICY_BYTES + 1]
                    }
                }
                assert!(matches!(
                    archive.append(source(), bad).unwrap(),
                    Err(Error::InvalidRecord { .. })
                ));
                assert_eq!(archive.total_records().unwrap(), 0);
            }
            let accepted = archive.append(source(), request.clone()).unwrap().unwrap();
            assert_eq!(
                archive.append(source(), request.clone()).unwrap().unwrap(),
                accepted
            );
            for metadata in [true, false] {
                let mut changed = request.clone();
                if metadata {
                    changed.blocks[0].header.context.committed_at_ns += 1;
                } else {
                    changed.blocks[0].opening[0] ^= 1;
                }
                assert_eq!(
                    archive.append(source(), changed).unwrap(),
                    Err(Error::ConflictingRetry(0))
                );
                assert_eq!(archive.total_records().unwrap(), 4);
            }
            Ok(())
        })
        .unwrap();
}

#[test]
fn failing_archive_policy_returns_typed_rejection_without_an_original_fallback() {
    let h = private_harness();
    h.register(destination(), capacity(10));
    let transfer = prepared(h.prepare());
    let (mut request,): (AppendRequest,) =
        cdk_rsx_wire::decode(&transfer.bytes, cdk_rsx_reactor::wire::PAYLOAD_LIMITS).unwrap();
    request.blocks.truncate(1);
    // Opaque policy bytes satisfy framing, but the installed native policy
    // rejects their interpretation. Returning a raw original is forbidden.
    request.blocks[0].header.read_policy = vec![1; 9];
    h.actor.with(|cx, _| {
        h.archive.view(cx).append(source(), request).unwrap().unwrap();
        let response = h.archive.view(cx).get_blocks(&ranges(), 0,
            &crate::ReadContext { caller: Principal::anonymous(), now_ns: 0 }).unwrap();
        assert!(matches!(response, Err(wire::ChainError::ReadRejected(reason)) if reason == "invalid frozen release"));
        Ok(())
    }).unwrap();
}

#[test]
fn coordinator_and_archive_queries_reject_excess_ranges_consistently() {
    let h = Harness::new(capacity(2));
    h.seed(5);
    h.register(destination(), capacity(10));
    let transfer = prepared(h.prepare());
    let reply = h.send(&transfer, &h.archive);
    h.finish(&transfer, reply).unwrap();

    let mut excess = vec![
        wire::TransactionRange {
            start: 0u64.into(),
            length: 0u64.into(),
        };
        crate::DEFAULT_MAX_BLOCK_REQUEST_RANGES as usize
    ];
    excess.push(wire::TransactionRange {
        start: 0u64.into(),
        length: 1u64.into(),
    });

    h.actor
        .read(|cx, _| {
            let coord_err = h
                .coordinator
                .view(cx)
                .get_blocks(h.history.view(cx), &excess, Some(0), &context())
                .unwrap();
            assert!(matches!(
                coord_err,
                Err(wire::ChainError::ReadRejected(reason)) if reason.contains("too many block ranges")
            ));
            let archive = h.archive.view(cx);
            let limits = crate::ReadLimits::default();
            let archive_err = archive
                .get_blocks_with_read_limits(&excess, 0, &context(), limits)
                .unwrap();
            assert!(matches!(
                archive_err,
                Err(wire::ChainError::ReadRejected(reason)) if reason.contains("too many block ranges")
            ));

            let coord_ok = h
                .coordinator
                .view(cx)
                .get_blocks(h.history.view(cx), &excess[1..], Some(0), &context())
                .unwrap()
                .unwrap();
            assert_eq!(coord_ok.archived_blocks.len(), 1);
            let archive_ok = archive
                .get_blocks_with_read_limits(&excess[1..], 0, &context(), limits)
                .unwrap()
                .unwrap();
            assert_eq!(archive_ok.blocks.len(), 1);
            // The original archive entry point does not impose the opt-in cap.
            assert_eq!(
                archive
                    .get_blocks(&excess, 0, &context())
                    .unwrap()
                    .unwrap()
                    .blocks
                    .len(),
                1
            );
            Ok(())
        })
        .unwrap();
}

struct PageBusiness;
impl Chain for PageBusiness {
    const ID: u8 = 0;
    type Action = u64;
    const CONTRACT: crate::RecordContract = crate::RecordContract {
        read_hook_id: [24; 32],
        ..crate::RecordContract::IDENTITY
    };
    fn read(
        header: &crate::RecordHeader,
        _: &[u8],
        context: &ReadContext,
    ) -> core::result::Result<crate::ReadDecision, String> {
        if header.context.index == crate::MAX_BLOCKS_PER_REPLY as u64 && context.caller != auditor()
        {
            return Err("auditor required for final record".into());
        }
        Ok(crate::ReadDecision::Original)
    }
}

#[test]
fn archive_full_page_fits_wire_limits_without_reading_next_block() {
    use cdk_rsx::wire::evolve::{self, Fixed};

    // The generated typed endpoint wraps the response in a one-slot Wire tuple.
    #[derive(cdk_rsx::wire::upstream::Wire)]
    #[wire(crate = "::cdk_rsx::wire::upstream")]
    struct Reply(Fixed<wire::GetBlocksResponse>);

    let page = crate::MAX_BLOCKS_PER_REPLY as u64;
    let total = page + 1;
    let h = Harness::new_configured::<PageBusiness>(capacity(total), total, 1000);
    h.seed_as::<PageBusiness>(total);
    h.register(destination(), capacity(total));
    let prepare = || {
        h.actor
            .with(|cx, _| {
                Ok(h.coordinator
                    .view(cx)
                    .prepare_prefix(h.history.view(cx), 0, total)
                    .unwrap()
                    .unwrap())
            })
            .unwrap()
    };
    for (start, count) in [(0, page), (page, 1)] {
        let transfer = prepared(prepare());
        let moved = h.finish(&transfer, h.send(&transfer, &h.archive)).unwrap();
        assert_eq!(moved.start, start);
        assert_eq!(u64::from(moved.count), count);
        assert_eq!(moved.remaining, total - start - count);
    }
    assert_eq!(prepare(), TransferStatus::Idle);
    assert_eq!(h.stats().first_index, total);

    let reply = h
        .actor
        .read(|cx, _| {
            Ok(h.archive
                .view(cx)
                .get_blocks(
                    &[wire::TransactionRange {
                        start: 0u8.into(),
                        length: total.into(),
                    }],
                    0,
                    &context(),
                )
                .unwrap()
                .unwrap())
        })
        .unwrap();
    assert_eq!(reply.log_length.try_to_u64(), Some(total));
    assert_eq!(reply.blocks.len(), crate::MAX_BLOCKS_PER_REPLY);
    let limits = cdk_rsx::wire::LARGE_PAYLOAD_LIMITS;
    let encoded = evolve::with_encoded_payload(Reply(Fixed(Ok(reply))), limits, <[u8]>::to_vec)
        .expect("full-page archive get_blocks reply must fit within IC Wire limits");
    let Reply(Fixed(decoded)) = evolve::decode_payload(&encoded, limits)
        .expect("full-page archive get_blocks reply must decode cleanly");
    let decoded = decoded.unwrap();
    assert_eq!(decoded.blocks.len(), crate::MAX_BLOCKS_PER_REPLY);
    assert_eq!(
        decoded.blocks.last().unwrap().id.try_to_u64(),
        Some(page - 1)
    );

    h.actor
        .read(|cx, _| {
            let info = h
                .coordinator
                .view(cx)
                .chain_info(
                    h.history.view(cx),
                    source(),
                    &wire::GetChainInfoArgs { from: None },
                    Some(0),
                )
                .unwrap()
                .unwrap();
            assert_eq!(info.chain.settings.max_records_to_archive.try_to_u64(), Some(page));
            for chain in info.chains {
                assert_eq!(chain.settings.max_records_to_archive.try_to_u64(), Some(page));
            }
            let request = [wire::TransactionRange {
                start: page.into(),
                length: 1u8.into(),
            }];
            let archive = h.archive.view(cx);
            assert!(matches!(
                archive.get_blocks(&request, 0, &context()).unwrap(),
                Err(wire::ChainError::ReadRejected(reason)) if reason == "auditor required for final record"
            ));
            let next = archive
                .get_blocks(&request, 0, &ReadContext { caller: auditor(), ..context() })
                .unwrap()
                .unwrap();
            assert_eq!(next.blocks.len(), 1);
            assert_eq!(next.blocks[0].id.try_to_u64(), Some(page));
            Ok(())
        })
        .unwrap();
}
