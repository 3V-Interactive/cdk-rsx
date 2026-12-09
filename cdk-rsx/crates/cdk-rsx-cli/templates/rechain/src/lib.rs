//! A public road closure register with a retained Rechain action history.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code, unused_imports))]

mod history;
mod notices;
mod root;
mod runtime;

use cdk_rsx_rechain::{DispatchResult, GetBlocksResult, LibraryError, wire};
#[cfg(target_family = "wasm")]
use cdk_rsx_rechain::{ReadContext, TransactionRange};
use history::ClosureNotice;
#[cfg(target_family = "wasm")]
use history::{CHAIN, RoadClosures};
use notices::Refusal;

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn publish(#[evolve] notice: ClosureNotice) -> DispatchResult<Refusal> {
    root::with(|app| {
        app.history()
            .dispatch::<RoadClosures, _>(&notice, &app.notices(), 0, |_, _| Ok(()))
    })
}

#[cdk_rsx::query]
fn last_notice() -> u64 {
    root::read(|app| app.notices().last_number())
}

#[derive(cdk_rsx::WireType, serde::Serialize, serde::Deserialize)]
enum HistoryError {
    InvalidPageSize,
    History(LibraryError),
}

#[cdk_rsx::query]
fn history_page(start: u64, size: u8) -> Result<GetBlocksResult, HistoryError> {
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
