use crate::{
    api,
    records::Envelope,
    root::{self, Role, checked},
};
use cdk_rsx::{Principal, call::Call};
use cdk_rsx_reactor::Priority;
use cdk_rsx_rechain::{Chain, ChainConfig, RecordContract, archive, reader, wire};

pub const GENESIS: [u8; 32] = [0xa7; 32];
pub const ARCHIVE_LIMITS: archive::Limits = archive::Limits {
    max_records: api::MAX_RECORDS as u64,
    max_bytes: 16_384,
    max_payload_bytes: 32,
};
pub const READER_LIMITS: reader::Limits = reader::Limits {
    max_blocks: api::MAX_BATCH as u32,
    max_requests: 4,
    max_redirect_depth: 1,
};
pub const RECORD_CONTRACT: RecordContract = RecordContract {
    schema_id: [17; 32],
    ..RecordContract::IDENTITY
};

struct Records;
impl Chain for Records {
    const ID: u8 = 0;
    const CONTRACT: RecordContract = RECORD_CONTRACT;
    type Action = Envelope;
}

pub fn chain(source: Principal) -> ChainConfig<'static> {
    ChainConfig::of::<Records>(
        "records",
        "Archive Reader fixture records",
        cdk_rsx_rechain::Limits {
            max_payload_bytes: ARCHIVE_LIMITS.max_payload_bytes,
            max_local_records: api::MAX_RECORDS as u64,
            max_local_bytes: ARCHIVE_LIMITS.max_bytes,
            record: true,
        },
    )
    .with_domain(source, GENESIS)
}

pub fn publish(record: Envelope) -> Result<u64, String> {
    let app = root::current();
    let Role::Source(history, _) = &app.role else {
        return Err("publish through the source".into());
    };
    checked(app.write_scope(|scope| {
        let history = history.view(scope);
        if history.stats(0)?.expect("installed chain").next_index == api::MAX_RECORDS as u64 {
            return Ok(Err("record limit reached".into()));
        }
        Ok(history
            .dispatch::<Records, _>(&record, &(), cdk_rsx::api::time(), |_, _| Ok(()))?
            .map_err(|error| format!("{error:?}")))
    }))
}

pub async fn move_prefix(end: u64) -> Result<Option<(u64, u32)>, String> {
    let app = root::current();
    let Role::Source(history, coordinator) = &app.role else {
        return Err("move the prefix through the source".into());
    };
    let permit = app
        .runtime
        .scheduler
        .acquire(Priority::Maintenance, 1)
        .ok_or("no call permit available")?;
    let transfer = checked(app.write_scope(|scope| {
        coordinator
            .view(scope)
            .prepare_prefix(history.view(scope), 0, end)
    }))
    .map_err(|error| format!("{error:?}"))?;
    let transfer = match transfer {
        archive::TransferStatus::Idle => return Ok(None),
        archive::TransferStatus::NeedArchive => return Err("configured archive has no room".into()),
        archive::TransferStatus::Prepared(transfer) => transfer,
    };
    // The coordinator owns the exact request bytes for the transfer, including retries.
    let response = transfer.call().await;
    drop(permit);
    let ack = response
        .map_err(|error| format!("{error:?}"))?
        .wire::<archive::AppendResponse>()
        .map_err(|error| format!("{error:?}"))?;
    checked(app.write_scope(|scope| {
        coordinator
            .view(scope)
            .finish(history.view(scope), transfer.destination, ack)
    }))
    .map(|moved| Some((moved.start, moved.count)))
    .map_err(|error| format!("{error:?}"))
}

pub async fn scan(
    accept_at_most: u8,
    fault: Option<api::PrefixFault>,
) -> Result<api::Progress, String> {
    if !(1..=api::MAX_BATCH).contains(&accept_at_most) {
        return Err("accept count must be 1–4".into());
    }
    let app = root::current();
    let Role::Indexer(reader, projection) = &app.role else {
        return Err("scan through the indexer".into());
    };
    let scheduler = &app.runtime.scheduler;
    // Reader::begin advances the poll generation. Refuse a second scan while
    // the fixture's only maintenance slot is held by a suspended peer call.
    if !scheduler.can_acquire(Priority::Maintenance, 1) {
        return Err("no call permit available".into());
    }
    let mut poll = checked(app.write_scope(|scope| reader.view(scope).begin()));
    let mut source_calls = 0;
    let mut archive_calls = 0;
    while let Some(request) = poll.next_request() {
        let callback = request.callback();
        if callback.method != "get_blocks"
            || (callback.principal != app.source && callback.principal != app.archive)
        {
            return Err("unsupported archive redirect".into());
        }
        let permit = scheduler
            .acquire(Priority::Maintenance, 1)
            .ok_or("no call permit available")?;
        source_calls += u8::from(callback.principal == app.source);
        archive_calls += u8::from(callback.principal == app.archive);
        let response = Call::bounded_wait(callback.principal, &callback.method)
            .with_args_with_limits(&request.args(), api::PEER_LIMITS)
            .with_response_limits(api::PEER_LIMITS)
            .await;
        drop(permit);
        match response
            .ok()
            .and_then(|bytes| bytes.wire::<wire::GetBlocksResponse>().ok())
        {
            Some(value) => poll.accept(request, value),
            None => poll.fail(request),
        }
        .map_err(|error| format!("Reader rejected response: {error:?}"))?;
    }
    let result = checked(app.write_scope(|scope| {
        reader
            .view(scope)
            .apply::<Envelope, String>(poll, |rows, first| {
                let accepted = rows.len().min(accept_at_most.into());
                let decoded = match rows
                    .iter()
                    .map(Envelope::project)
                    .collect::<Result<Vec<_>, _>>()
                {
                    Ok(decoded) => decoded,
                    Err(error) => return reader::ReadResult::Err { accepted: 0, error },
                };
                // The controller probe runs in the real peer callback. WriteExtra
                // deliberately violates the application's prefix obligation.
                if fault.is_some() {
                    assert_eq!((accepted, rows.len()), (1, 2));
                }
                let written =
                    accepted + usize::from(matches!(fault, Some(api::PrefixFault::WriteExtra)));
                checked(
                    projection
                        .view(scope)
                        .append_prefix(first, &decoded[..written]),
                );
                if matches!(fault, Some(api::PrefixFault::Trap)) {
                    cdk_rsx::trap("intentional trap after prefix write");
                }
                if fault.is_some() {
                    return reader::ReadResult::Err {
                        accepted: accepted as u32,
                        error: "stopped after one of two records".into(),
                    };
                }
                reader::ReadResult::Ok(accepted as u32)
            })
    }))
    .map_err(|error| format!("Reader rejected prefix: {error:?}"))?;
    if let Some(error) = result.error {
        return Err(error);
    }
    Ok(api::Progress {
        first_block: result.first,
        supplied: result.supplied,
        accepted: result.accepted,
        next_block: result.next,
        source_calls,
        archive_calls,
    })
}

pub fn snapshot() -> Result<api::Snapshot, String> {
    let app = root::current();
    let Role::Indexer(reader, projection) = &app.role else {
        return Err("snapshot belongs to the indexer".into());
    };
    Ok(checked(app.read_scope(|scope| {
        let cursor = reader.view(scope).cursor()?;
        Ok(api::Snapshot {
            next_block: cursor.next,
            last_hash: cursor.hash,
            rows: projection.view(scope).rows()?,
            active_permits: app.runtime.scheduler.stats().permits,
        })
    })))
}

pub fn projection_entries() -> Result<Vec<(u64, u8, u64)>, String> {
    let app = root::current();
    let Role::Indexer(_, projection) = &app.role else {
        return Err("entries belong to the indexer".into());
    };
    Ok(checked(
        app.read_scope(|scope| projection.view(scope).entries()),
    ))
}
