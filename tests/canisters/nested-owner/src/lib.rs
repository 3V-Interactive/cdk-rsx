//! Local-only nested reducer fixture. The controller can inject a listener trap.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code, unused_imports))]

mod history;
mod notices;
mod root;
mod runtime;

use cdk_rsx_rechain::{
    DispatchResult, GetBlocksResult, LibraryError, ReadContext, TransactionRange, wire,
};
use history::CHAIN;
use notices::{ClosureNotice, Refusal};

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn publish(notice: ClosureNotice) -> DispatchResult<Refusal> {
    root::with(|app| app.notices().publish(app.history(), &notice, false))
}

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn inject_trap(notice: ClosureNotice) -> DispatchResult<Refusal> {
    root::with(|app| app.notices().publish(app.history(), &notice, true))
}

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn set_compact(value: bool) {
    root::with(|app| app.notices().set_compact(value))
}

#[cdk_rsx::query]
fn snapshot() -> notices::Snapshot {
    root::read(|app| app.notices().snapshot())
}

#[cdk_rsx::query]
fn paused() -> bool {
    cdk_rsx::dispatch::is_paused()
}

#[cdk_rsx::dto]
enum HistoryError {
    InvalidPageSize,
    History(LibraryError),
}

#[cdk_rsx::query]
fn get_blocks(start: u64, size: u8) -> Result<GetBlocksResult, HistoryError> {
    if !(1..=8).contains(&size) {
        return Err(HistoryError::InvalidPageSize);
    }
    let range = TransactionRange {
        start,
        length: u64::from(size),
    };
    root::read(|app| {
        Ok(app
            .history()
            .get_blocks(CHAIN, &[range], &ReadContext::from_system())?
            .map_err(HistoryError::History))
    })
}

#[cdk_rsx::query]
fn certified_tip() -> Result<Option<wire::DataCertificate>, wire::ChainError> {
    cdk_rsx_rechain::ic::get_tip_certificate(Some(CHAIN))
}
