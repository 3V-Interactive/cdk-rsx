#![feature(arbitrary_self_types_pointers)]
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]

mod api;
mod projection;
mod records;
mod root;
mod service;

#[cfg(target_family = "wasm")]
use cdk_rsx_rechain::{ReadContext, block::Disclosure};
use cdk_rsx_rechain::{archive, wire};
#[cfg(target_family = "wasm")]
use root::{Role, checked};

fn operator() -> Result<(), String> {
    if cdk_rsx::api::is_controller(&cdk_rsx::api::msg_caller()) {
        Ok(())
    } else {
        Err("operator permission required".into())
    }
}

#[cdk_rsx::update]
fn publish(value: u64) -> Result<u64, String> {
    operator()?;
    service::publish(records::transfer(&records::Transfer::new(value))?)
}

#[cdk_rsx::update]
fn publish_transfer(#[evolve] transfer: records::Transfer) -> Result<u64, String> {
    operator()?;
    service::publish(records::transfer(&transfer)?)
}

#[cfg(feature = "evolution-v2")]
#[cdk_rsx::update]
fn publish_note(value: u64) -> Result<u64, String> {
    operator()?;
    service::publish(records::note(value)?)
}

#[cfg(feature = "evolution-v2")]
#[cdk_rsx::update]
fn publish_fee(value: u64) -> Result<u64, String> {
    operator()?;
    service::publish(records::fee(value)?)
}

#[cfg(feature = "evolution-v2")]
#[cdk_rsx::update]
fn publish_invalid_transfer() -> Result<u64, String> {
    operator()?;
    service::publish(records::invalid_transfer())
}

#[cdk_rsx::update]
async fn move_prefix(end: u64) -> Result<Option<(u64, u32)>, String> {
    operator()?;
    service::move_prefix(end).await
}

#[cdk_rsx::update(request_limits = api::PEER_LIMITS, response_limits = archive::ACK_LIMITS)]
fn append_blocks(request: archive::AppendRequest) -> archive::AppendResponse {
    let app = root::current();
    let caller = cdk_rsx::api::msg_caller();
    let Role::Archive(store) = &app.role else {
        return Err(archive::Error::Unauthorized);
    };
    if caller != app.source {
        return Err(archive::Error::Unauthorized);
    }
    if request.blocks.len() > api::MAX_BATCH.into() {
        return Err(archive::Error::RequestTooLarge);
    }
    checked(app.write_scope(|scope| store.view(scope).append(caller, request)))
}

const ARCHIVE_READ_LIMITS: cdk_rsx_rechain::ReadLimits = cdk_rsx_rechain::ReadLimits {
    max_block_request_ranges: 1,
};

#[cdk_rsx::query(request_limits = api::PEER_LIMITS, response_limits = api::PEER_LIMITS)]
fn get_blocks(
    ranges: Vec<wire::TransactionRange>,
    selected: Option<u8>,
) -> wire::GetBlocksResponse {
    if ranges.iter().any(|range| {
        range
            .length
            .try_to_u64()
            .is_none_or(|length| length > api::MAX_BATCH.into())
    }) {
        return Err(wire::ChainError::ReadRejected(
            "each range may request at most four blocks".into(),
        ));
    }
    let app = root::current();
    let context = ReadContext::from_system();
    checked(app.read_scope(|scope| match &app.role {
        Role::Source(history, coordinator) => coordinator.view(scope).get_blocks(
            history.view(scope),
            &ranges,
            selected,
            &context,
        ),
        Role::Archive(store) => {
            let mut response = store.view(scope).get_blocks_with_read_limits(
                &ranges,
                selected.unwrap_or(0),
                &context,
                ARCHIVE_READ_LIMITS,
            )?;
            // Corrupt a served payload while leaving the stored archive and its commitment intact.
            if CORRUPT_ARCHIVE.get()
                && let Ok(batch) = &mut response
                && let Some(first) = batch.blocks.first_mut()
                && let Disclosure::Original { payload, .. } = &mut first.block.disclosure
            {
                payload[0] ^= 1;
            }
            Ok(response)
        }
        Role::Indexer(..) => Ok(Err(wire::ChainError::ReadRejected(
            "use the source or archive".into(),
        ))),
    }))
}

#[cdk_rsx::query]
fn get_read_limits() -> Option<cdk_rsx_rechain::ReadLimits> {
    let app = root::current();
    checked(app.read_scope(|scope| {
        Ok(match &app.role {
            Role::Source(history, _) => Some(history.view(scope).read_limits()),
            Role::Archive(_) => Some(ARCHIVE_READ_LIMITS),
            Role::Indexer(..) => None,
        })
    }))
}

thread_local! {
    static CORRUPT_ARCHIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cdk_rsx::update]
fn corrupt_archive(enabled: bool) -> Result<(), String> {
    operator()?;
    if !matches!(&root::current().role, Role::Archive(_)) {
        return Err("fault belongs to the fixture archive".into());
    }
    CORRUPT_ARCHIVE.set(enabled);
    Ok(())
}

#[cdk_rsx::update]
async fn scan(accept_at_most: u8) -> Result<api::Progress, String> {
    operator()?;
    service::scan(accept_at_most, None).await
}

#[cdk_rsx::update]
async fn probe_prefix(fault: api::PrefixFault) -> Result<api::Progress, String> {
    operator()?;
    service::scan(1, Some(fault)).await
}

#[cdk_rsx::query]
fn snapshot() -> Result<api::Snapshot, String> {
    service::snapshot()
}

#[cdk_rsx::query]
fn projection_entries() -> Result<Vec<(u64, u8, u64)>, String> {
    service::projection_entries()
}

#[cdk_rsx::query]
fn get_tip_certificate() -> Result<Option<wire::DataCertificate>, wire::ChainError> {
    if !matches!(&root::current().role, Role::Source(..)) {
        return Err(wire::ChainError::ReadRejected("query the source".into()));
    }
    cdk_rsx_rechain::ic::get_tip_certificate(Some(0))
}
