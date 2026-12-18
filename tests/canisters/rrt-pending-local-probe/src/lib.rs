//! Qualification fixture for opt-in, unchanged, entirely local pending work.
#![feature(arbitrary_self_types_pointers)]
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
#[cfg(target_family = "wasm")]
mod admission;
mod flow;
mod memory;
mod probe;
pub mod root;
mod runtime;
use cdk_rsx::{Principal, query, update};
use serde::{Deserialize, Serialize};
pub(crate) fn checked<T, E: std::fmt::Debug>(r: std::result::Result<T, E>) -> T {
    r.unwrap_or_else(|e| cdk_rsx::trap(format!("pending-local fixture: {e:?}")))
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
fn initialize((): ()) -> cdk_rsx_store::Result<()> {
    #[cfg(target_family = "wasm")]
    let store = cdk_rsx_store::Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = cdk_rsx_store::Store::default();
    checked(runtime::install(checked(root::install(store)), false));
    #[cfg(target_family = "wasm")]
    admission::publish();
    Ok(())
}
fn restore() -> cdk_rsx_store::Result<()> {
    #[cfg(target_family = "wasm")]
    {
        let store = unsafe { cdk_rsx_store::Store::reopen() }?;
        checked(runtime::install(checked(root::restore(store)), true));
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
    checked(runtime::with(|a| a.check_reactor()));
    Ok(())
}
#[query]
fn revision() -> u32 {
    if cfg!(feature = "revision2") { 2 } else { 1 }
}
#[query]
fn now() -> u64 {
    cdk_rsx::api::time()
}
#[query]
fn dispatch_paused() -> bool {
    cdk_rsx::dispatch::is_paused()
}
#[query]
fn driver_ordinal() -> String {
    checked(runtime::with(|a| {
        Ok(format!("{:?}", a.workflow_driver.get().unwrap()))
    }))
}
#[update]
fn controls(hold_native: bool, fault_reply: bool, trap_restore: bool) {
    checked(runtime::with(|a| {
        a.with(|s| {
            let mut saved = a.probe.write(s)?;
            saved.hold_native = hold_native;
            saved.fault_reply = fault_reply;
            saved.trap_restore = trap_restore;
            Ok(())
        })
    }));
}
#[update(guard = cdk_rsx::guards::controller)]
fn pair_dispatch_peer(peer: Principal) {
    checked(runtime::with(|a| {
        a.with(|s| {
            a.probe.write(s)?.peer = peer;
            Ok(())
        })
    }));
}
#[update(guard = cdk_rsx::guards::controller)]
fn arm_dispatch_timer() {
    cdk_rsx_timers::set_timer(std::time::Duration::ZERO, async {
        checked(runtime::with(|a| {
            a.with(|s| {
                a.probe.write(s)?.timer_fires += 1;
                Ok(())
            })
        }));
    });
}
#[update(guard = cdk_rsx::guards::controller)]
async fn probe_raw_dispatch() -> (bool, bool) {
    use cdk_rsx::call::{Call, CallFailed, OnewayError};
    let call = Call::bounded_wait(self_id(), "gate_step").with_raw_args(&[]);
    let oneway = matches!(call.oneway(), Err(OnewayError::DispatchPaused(_)));
    let awaited = matches!(call.await, Err(CallFailed::DispatchPaused(_)));
    (oneway, awaited)
}
#[update]
fn launch(input: u64) -> u64 {
    checked(runtime::with(|a| {
        a.with(|s| {
            use cdk_rsx_takt::DefinitionFactory;
            let f = flow::Factory {
                probe: a.probe.clone(),
            };
            Ok(a.engine
                .view(s)
                .send(
                    &f.view(s),
                    flow::Progress::Value(input),
                    cdk_rsx::api::time(),
                    32,
                )?
                .unwrap())
        })
    }))
}
#[update]
fn retry_blocked(id: u64) -> String {
    checked(runtime::with(|a| {
        a.with(|s| {
            let engine = a.engine.view(s);
            let key = engine.snapshot(id)?.unwrap().nodes[0]
                .operation_key
                .unwrap();
            Ok(format!("{:?}", engine.resume(key, cdk_rsx::api::time())?))
        })
    }))
}
#[update]
fn confirm_receipt(id: u64) {
    checked(runtime::with(|a| {
        a.with(|s| {
            let engine = a.engine.view(s);
            let snapshot = engine.snapshot(id)?.unwrap();
            let input = snapshot.input.value();
            // Fixture evidence is either the prepared reply or the committed charge.
            assert!(
                input == u64::MAX - 2 || (input == u64::MAX - 3 && a.probe.read(s)?.sentinel == 1)
            );
            engine
                .resolve(
                    snapshot.nodes[0].operation_key.unwrap(),
                    cdk_rsx_takt::Known::Ok(flow::confirmed_receipt()),
                    cdk_rsx::api::time(),
                )?
                .unwrap();
            Ok(())
        })
    }));
}
#[update]
fn reconcile(id: u64, value: u64) {
    checked(runtime::with(|a| {
        a.with(|s| {
            let engine = a.engine.view(s);
            let snapshot = engine.snapshot(id)?.unwrap();
            let n = &snapshot.nodes[0];
            engine
                .resolve(
                    n.operation_key.unwrap_or(n.key),
                    cdk_rsx_takt::Known::Ok(flow::Progress::Value(value)),
                    cdk_rsx::api::time(),
                )?
                .unwrap();
            Ok(())
        })
    }));
}
#[derive(Serialize, Deserialize, cdk_rsx::WireType)]
pub struct State {
    pending: u32,
    logical: u32,
    physical: u32,
    callback_units: u32,
    permits: u32,
    native_calls: u64,
    timer_fires: u64,
    sentinel: u64,
    local_upgrade_error: Option<String>,
}
#[query]
fn state() -> State {
    checked(runtime::with(|a| {
        a.read(|s| {
            let ts = a.takt_runtime.view(s).stats()?;
            let ss = a.reactor_runtime.scheduler.stats();
            let saved = a.probe.read(s)?;
            Ok(State {
                pending: ts.pending,
                logical: ts.logical_calls,
                physical: ts.physical_calls,
                callback_units: ss.callback_units,
                permits: ss.permits,
                native_calls: saved.native_calls,
                timer_fires: saved.timer_fires,
                sentinel: saved.sentinel,
                local_upgrade_error: a
                    .takt_runtime
                    .check_local_upgrade(s)
                    .err()
                    .map(|e| format!("{e:?}")),
            })
        })
    }))
}
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, cdk_rsx::WireType)]
pub struct WorkflowState {
    id: u64,
    version: u32,
    input: u64,
    status: String,
    created: u64,
    finished: Option<u64>,
    phase: String,
    key: Vec<u64>,
    attempt: u32,
    uncertain: bool,
    wake: Option<u64>,
    request: Vec<u8>,
}
fn project(snapshot: cdk_rsx_takt::Snapshot<flow::Progress, u32>) -> WorkflowState {
    let n = snapshot.nodes.first();
    WorkflowState {
        id: snapshot.id,
        version: snapshot.version,
        input: snapshot.input.value(),
        status: format!("{:?}", snapshot.status),
        created: snapshot.created_at,
        finished: snapshot.finished_at,
        phase: n.map_or(String::new(), |n| format!("{:?}", n.phase)),
        key: n.map_or(vec![], |n| {
            vec![
                n.key.namespace,
                n.key.execution,
                u64::from(n.key.node),
                u64::from(n.key.visit),
                u64::from(n.key.version),
            ]
        }),
        attempt: n.map_or(0, |n| n.attempt),
        uncertain: n.is_some_and(|n| n.uncertain),
        wake: n.and_then(|n| n.wake_at),
        request: n
            .and_then(|n| n.request.as_ref())
            .map_or(vec![], |r| r.args.to_vec()),
    }
}
#[query]
fn workflow(id: u64) -> Option<WorkflowState> {
    checked(runtime::with(|a| {
        a.read(|s| Ok(a.engine.view(s).snapshot(id)?.map(project)))
    }))
}
#[update(raw, max_arg_bytes = 2_000_000)]
fn reactor_receive(bytes: Vec<u8>) -> Vec<u8> {
    cdk_rsx_reactor::ic::receive_wire(cdk_rsx::api::msg_caller(), &bytes)
}
#[update(raw,max_arg_bytes=64,guard=self_only)]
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
fn fixture_peer() -> std::result::Result<(), String> {
    let caller = cdk_rsx::api::msg_caller();
    let peer = checked(runtime::with(|a| a.read(|s| Ok(a.probe.read(s)?.peer))));
    if caller == self_id() || caller == peer {
        Ok(())
    } else {
        Err("test peer required".into())
    }
}
// Accept the full test envelope so the counter detects an accidental send.
#[update(raw,max_arg_bytes=513,guard=fixture_peer)]
async fn native_echo(bytes: Vec<u8>) -> Vec<u8> {
    checked(runtime::with(|a| {
        a.with(|s| {
            a.probe.write(s)?.native_calls += 1;
            Ok(())
        })
    }));
    while checked(runtime::with(|a| {
        a.read(|s| Ok(a.probe.read(s)?.hold_native))
    })) {
        let _ = cdk_rsx::call::Call::unbounded_wait(self_id(), "gate_step")
            .with_raw_args(&[])
            .await;
    }
    bytes
}
#[update(raw,max_arg_bytes=0,guard=self_only)]
fn gate_step(_: Vec<u8>) -> Vec<u8> {
    vec![]
}

#[cfg(test)]
mod tests;
