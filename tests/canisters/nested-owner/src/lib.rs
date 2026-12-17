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
fn publish_pair(first: String, second: String, trap_second: bool) -> notices::PairResult {
    root::with(|app| {
        app.notices()
            .publish_pair(app.history(), first, second, trap_second)
    })
}

const REPLY_LIMIT: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 16,
    ..cdk_rsx::wire::DEFAULT_LIMITS
};

#[cdk_rsx::update(guard = cdk_rsx::guards::controller, response_limits = REPLY_LIMIT)]
fn probe_pair_reply(extra_byte: bool) -> String {
    let result = root::with(|app| {
        app.notices().publish_pair(
            app.history(),
            "Front Street".into(),
            "Lake Road".into(),
            false,
        )
    });
    assert!(result.outcome.is_ok(), "reply probe requires two commits");
    // The string length and empty extension block use one byte each.
    "x".repeat(14 + usize::from(extra_byte))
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
