//! Two-image qualification fixture for durable future-reader inbox recovery.
#![feature(arbitrary_self_types_pointers)]
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
#[cfg(target_family = "wasm")]
mod admission;
mod observer;
pub mod root;
mod runtime;
use cdk_rsx::{Principal, query, update};
use cdk_rsx_reactor::Result;
use serde::{Deserialize, Serialize};

pub(crate) fn checked<T, E: std::fmt::Debug>(result: std::result::Result<T, E>) -> T {
    result.unwrap_or_else(|error| cdk_rsx::trap(format!("reader fixture: {error:?}")))
}
pub(crate) fn self_id() -> Principal {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx::api::canister_self()
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Principal::from_slice(&[1])
    }
}
pub(crate) fn reader_version() -> u32 {
    if cfg!(feature = "reader-two") { 2 } else { 1 }
}
fn initialize((): ()) -> cdk_rsx_store::Result<()> {
    #[cfg(target_family = "wasm")]
    let store = cdk_rsx_store::Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = cdk_rsx_store::Store::default();
    checked(runtime::install(checked(root::install(store))));
    #[cfg(target_family = "wasm")]
    admission::publish();
    Ok(())
}
fn restore() -> cdk_rsx_store::Result<()> {
    #[cfg(target_family = "wasm")]
    {
        let store = unsafe { cdk_rsx_store::Store::reopen() }?;
        checked(runtime::install(checked(root::reopen(store))));
        admission::publish();
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(cdk_rsx_store::Error::NotInstalled)
    }
}
fn check() -> cdk_rsx_store::Result<()> {
    cdk_rsx_store::assert_quiescent();
    checked(runtime::with(|app| app.check_reader_upgrade()));
    Ok(())
}
#[update]
fn queue_future(body: Vec<u8>, operation: Vec<u8>) {
    checked(runtime::with(|app| {
        app.with(|scope| {
            let reactor = app.reactor.view(scope);
            checked(reactor.notify_encoded(
                self_id(),
                cdk_rsx_reactor::WorkPriority::Interactive,
                reactor.origin(self_id(), operation),
                "reader.notify.v1",
                2,
                body,
                cdk_rsx::api::time(),
            )?);
            Ok(())
        })
    }));
}
#[update]
fn controls(trap_restore: bool) {
    checked(runtime::with(|app| {
        app.with(|scope| app.observer.view(scope).controls(trap_restore))
    }));
}
#[update]
async fn replay_packet() -> u64 {
    let packet = checked(runtime::with(|app| {
        app.read(|scope| app.observer.view(scope).packet())
    }));
    let response = checked(
        cdk_rsx::call::Call::bounded_wait(self_id(), "reactor_receive")
            .with_raw_args(&packet)
            .await,
    );
    let ack: cdk_rsx_reactor::Acknowledgement = checked(cdk_rsx::wire::decode_response(
        cdk_rsx_reactor::wire::RECEIVE_METHOD_ID,
        &response.into_bytes(),
        cdk_rsx_reactor::wire::ACK_LIMITS,
    ));
    match ack {
        cdk_rsx_reactor::Acknowledgement::Accepted(prefixes) => prefixes[0].accepted,
        other => panic!("expected stored-prefix replay ACK: {other:?}"),
    }
}
#[derive(Serialize, Deserialize, cdk_rsx::WireType)]
pub struct State {
    reader: u32,
    incoming: u64,
    outgoing: u64,
    active_calls: u32,
    callback_units: u32,
    permits: u32,
    processed: u64,
    accepted: u64,
    duplicates: u64,
    sequences: Vec<u64>,
    waiting: Vec<Option<u32>>,
    deliveries: u64,
    body: Vec<u8>,
    operation: Vec<u8>,
    promoted: u64,
    strict_drain: bool,
    reader_upgrade_ready: bool,
}
#[query]
fn state() -> State {
    checked(runtime::with(|app| {
        app.read(|scope| {
            let reactor = app.reactor.view(scope);
            let stats = reactor.stats()?;
            let scheduler = app.runtime.scheduler.stats();
            let inbox = reactor.inbox(None, 128)?;
            let metrics = app.runtime.view(scope).metrics();
            let (deliveries, body, operation, promoted) = app.observer.view(scope).snapshot()?;
            Ok(State {
                reader: app.runtime.reader_version,
                incoming: stats.incoming,
                outgoing: stats.outgoing,
                active_calls: stats.active_calls,
                callback_units: scheduler.callback_units,
                permits: scheduler.permits,
                processed: stats.processed,
                accepted: metrics.accepted_frames,
                duplicates: metrics.duplicate_frames,
                sequences: inbox
                    .entries
                    .iter()
                    .map(|entry| entry.key.sequence)
                    .collect(),
                waiting: inbox
                    .entries
                    .iter()
                    .map(|entry| entry.waiting_for_upgrade)
                    .collect(),
                deliveries,
                body,
                operation,
                promoted,
                strict_drain: reactor.assert_drained().is_ok(),
                reader_upgrade_ready: reactor.assert_reader_upgrade_ready().is_ok(),
            })
        })
    }))
}
#[update(raw, max_arg_bytes = 2_000_000)]
fn reactor_receive(bytes: Vec<u8>) -> Vec<u8> {
    cdk_rsx_reactor::ic::receive_wire(cdk_rsx::api::msg_caller(), &bytes)
}
#[update(raw, max_arg_bytes = 64, guard = self_only)]
fn reactor_turn(bytes: Vec<u8>) -> Vec<u8> {
    cdk_rsx_reactor::ic::turn_wire(&bytes)
}
fn self_only() -> std::result::Result<(), String> {
    if cdk_rsx::api::msg_caller() == self_id() {
        Ok(())
    } else {
        Err("private continuation".into())
    }
}
