//! Installed rollback and populated KEEP test for direct Rechain storage.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
mod credits;
mod root;
mod writes;

use cdk_rsx::wire::bytes::ByteBuf;
use cdk_rsx_rechain::{
    Chain, Disclosure, DispatchError, LibraryError, ReadContext, TransactionRange, block,
};
struct Log;
impl Chain for Log {
    const ID: u8 = 0;
    type Action = ByteBuf;
}

#[cdk_rsx::update]
fn append(action: ByteBuf, fail_listener: bool) -> u64 {
    root::with(|app| {
        writes::reset();
        let result = app
            .history()
            .dispatch::<Log, _>(&action, &(), cdk_rsx::api::time(), |_, _| {
                if fail_listener {
                    // Require a substantial write before testing rollback. A trap
                    // with all changes still cached would miss this failure path.
                    assert!(writes::bytes() >= 65_536, "expected dirty eviction");
                    cdk_rsx::trap("deliberate listener failure after stable writes");
                }
                Ok(())
            })
            .expect("dispatch");
        Ok(match result {
            Ok(id) => id,
            Err(DispatchError::Rechain(LibraryError::StorageFull)) => u64::MAX,
            Err(_) => cdk_rsx::trap("unexpected rejection"),
        })
    })
}

#[cdk_rsx::query]
fn count() -> u64 {
    root::read(|app| Ok(app.history().stats(Log::ID).unwrap().unwrap().local_records))
}

#[cdk_rsx::query]
fn payload(index: u64) -> ByteBuf {
    block::decode(&original(Log::ID, index)).unwrap()
}

#[cdk_rsx::query]
fn payment_payload(index: u64) -> ByteBuf {
    original(credits::Payments::ID, index).into()
}

fn original(chain: u8, index: u64) -> Vec<u8> {
    root::read(|app| {
        let mut reply = app
            .history()
            .get_blocks(
                chain,
                &[TransactionRange {
                    start: index,
                    length: 1,
                }],
                &ReadContext::from_system(),
            )
            .unwrap()
            .unwrap();
        let body = reply.blocks.pop().expect("existing block").block;
        let Disclosure::Original { payload, .. } = body.disclosure else {
            cdk_rsx::trap("expected original")
        };
        Ok(payload)
    })
}
