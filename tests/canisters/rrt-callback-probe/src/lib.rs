//! Actual-IC callback fixture. Deliberate faults are not benchmark endpoints.
#![feature(arbitrary_self_types_pointers)]
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
#[cfg(target_family = "wasm")]
mod admission;
mod flow;
mod memory;
mod probe;
pub mod root;
mod runtime;
mod timers;
use cdk_rsx::{Principal, query, update};
use serde::{Deserialize, Serialize};
pub(crate) fn checked<T, E: std::fmt::Debug>(result: std::result::Result<T, E>) -> T {
    result.unwrap_or_else(|e| cdk_rsx::trap(format!("callback fixture: {e:?}")))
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
        checked(runtime::install(checked(root::restore(store))));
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
    checked(runtime::with(|a| a.check_drained()));
    Ok(())
}
#[update]
fn add_peer(peer: Principal) {
    checked(runtime::with(|a| {
        a.with(|s| {
            a.probe.write(s)?.peer = peer;
            a.reactor.view(s).add_peer(peer, cdk_rsx::api::time())
        })
    }));
}
#[update]
fn controls(reject_receive: bool, hold_native: bool, fault_exchange: bool, fault_native: bool) {
    checked(runtime::with(|a| {
        a.with(|s| {
            let mut saved = a.probe.write(s)?;
            saved.reject_receive = reject_receive;
            saved.hold_native = hold_native;
            saved.fault_exchange = fault_exchange;
            saved.fault_native = fault_native;
            Ok(())
        })
    }));
}
/// Test-only: trap every Reactor pump that reaches the send driver.
#[update]
fn pump_fault(on: bool) {
    probe::PUMP_FAULT.set(on);
}
/// Test-only ACK faults: ordinary, malformed, or one byte beyond the ACK budget.
#[update]
fn reply_mode(mode: u8) {
    assert!(mode <= 2);
    checked(runtime::with(|a| {
        a.with(|s| {
            a.probe.write(s)?.reply_mode = mode;
            Ok(())
        })
    }));
}
#[update]
fn send(payload: Vec<u8>) {
    checked(runtime::with(|a| {
        a.with(|s| {
            assert_eq!(a.reactor.view(s).stats()?.outgoing, 0);
            {
                let mut saved = a.probe.write(s)?;
                saved.packet.clear();
                saved.prepared = 0;
            }
            let peer = a.probe.read(s)?.peer;
            a.reactor
                .view(s)
                .notify_encoded(
                    peer,
                    cdk_rsx_reactor::WorkPriority::Interactive,
                    a.reactor
                        .view(s)
                        .origin(cdk_rsx::api::msg_caller(), payload.clone()),
                    "probe.notify",
                    1,
                    payload,
                    cdk_rsx::api::time(),
                )?
                .unwrap();
            Ok(())
        })
    }));
}
#[update]
fn launch(input: u64) -> u64 {
    checked(runtime::with(|a| {
        a.with(|s| {
            use cdk_rsx_takt::DefinitionFactory;
            let factory = flow::Factory {
                store: a.store.clone(),
                probe: a.probe.clone(),
            };
            Ok(a.engine
                .view(s)
                .send(&factory.view(s), input, cdk_rsx::api::time(), 32)?
                .unwrap())
        })
    }))
}
#[update]
fn reconcile(id: u64, value: u64) {
    checked(runtime::with(|a| {
        a.with(|s| {
            let e = a.engine.view(s);
            let before = e.snapshot(id)?.unwrap();
            let key = before.nodes[0].operation_key.unwrap_or(before.nodes[0].key);
            e.resolve(key, cdk_rsx_takt::Known::Ok(value), cdk_rsx::api::time())?
                .unwrap();
            Ok(())
        })
    }));
}
#[derive(Serialize, Deserialize, cdk_rsx::WireType)]
pub struct State {
    sentinel: u64,
    exchange_cleanups: u64,
    handler_cleanups: u64,
    rejected_exchanges: u64,
    reply_received: u64,
    definite_rejects: u64,
    unknown_or_abandoned: u64,
    not_dispatched: u64,
    decoded_acks: u64,
    prepared: u64,
    packet: Vec<u8>,
    deliveries: u64,
    delivered: Vec<u8>,
    native_calls: Vec<(u64, u64)>,
    incoming: u64,
    outgoing: u64,
    active: u32,
    attempts: u64,
    callback_units: u32,
    permits: u32,
    pending: u32,
    logical: u32,
    physical: u32,
}
#[query]
fn state() -> State {
    checked(runtime::with(|a| {
        Ok(a.store.read(|s| {
            let saved = a.probe.read(s)?;
            let rs = checked(a.reactor.view(s).stats());
            let ts = checked(a.takt_runtime.view(s).stats());
            let ss = a.reactor_runtime.scheduler.stats();
            Ok(State {
                sentinel: saved.sentinel,
                exchange_cleanups: saved.exchange_cleanups,
                handler_cleanups: saved.handler_cleanups,
                rejected_exchanges: saved.rejected_exchanges,
                reply_received: saved.reply_received,
                definite_rejects: saved.definite_rejects,
                unknown_or_abandoned: saved.unknown_or_abandoned,
                not_dispatched: saved.not_dispatched,
                decoded_acks: saved.decoded_acks,
                prepared: saved.prepared,
                packet: saved.packet.to_vec(),
                deliveries: saved.deliveries,
                delivered: saved.delivered.to_vec(),
                native_calls: saved.native_calls.iter().map(|(k, v)| (*k, *v)).collect(),
                incoming: rs.incoming,
                outgoing: rs.outgoing,
                active: rs.active_calls,
                attempts: rs.attempts,
                callback_units: ss.callback_units,
                permits: ss.permits,
                pending: ts.pending,
                logical: ts.logical_calls,
                physical: ts.physical_calls,
            })
        })?)
    }))
}
#[derive(Serialize, Deserialize, cdk_rsx::WireType)]
pub struct WorkflowState {
    status: String,
    phase: String,
    key: Vec<u64>,
    attempt: u32,
    uncertain: bool,
    request: Vec<u8>,
    route: String,
    canister: Principal,
    caller: Principal,
    expires: Option<u64>,
    wake: Option<u64>,
}
#[query]
fn workflow(id: u64) -> Option<WorkflowState> {
    checked(runtime::with(|a| {
        Ok(a.store.read(|s| {
            Ok(checked(a.engine.view(s).snapshot(id)).map(|snapshot| {
                let node = snapshot.nodes.first();
                let request = node.and_then(|n| n.request.as_ref());
                WorkflowState {
                    status: format!("{:?}", snapshot.status),
                    phase: node.map_or(String::new(), |n| format!("{:?}", n.phase)),
                    key: node.map_or(vec![], |n| {
                        vec![
                            n.key.namespace,
                            n.key.execution,
                            u64::from(n.key.node),
                            u64::from(n.key.visit),
                            u64::from(n.key.version),
                        ]
                    }),
                    attempt: node.map_or(0, |n| n.attempt),
                    uncertain: node.is_some_and(|n| n.uncertain),
                    request: request.map_or(vec![], |r| r.args.to_vec()),
                    route: request.map_or(String::new(), |r| r.route.clone()),
                    canister: request.map_or(Principal::anonymous(), |r| r.canister),
                    caller: request.map_or(Principal::anonymous(), |r| r.caller),
                    expires: request.and_then(|r| r.expires_at),
                    wake: node.and_then(|n| n.wake_at),
                }
            }))
        })?)
    }))
}
#[cfg(not(feature = "tripwire"))]
const REACTOR_RECEIVE_BYTES: usize = cdk_rsx_reactor::wire::MAX_WIRE_BYTES;
#[cfg(feature = "tripwire")]
const REACTOR_RECEIVE_BYTES: usize = cdk_rsx_reactor::tripwire::MAX_ENVELOPE_BYTES;
#[update(raw, max_arg_bytes = REACTOR_RECEIVE_BYTES)]
fn reactor_receive(bytes: Vec<u8>) -> Vec<u8> {
    let (reject, mode) = checked(runtime::with(|a| {
        Ok(a.store.read(|s| {
            let saved = a.probe.read(s)?;
            Ok((saved.reject_receive, saved.reply_mode))
        })?)
    }));
    if reject {
        cdk_rsx::api::trap("intentional peer exchange rejection");
    }
    #[cfg(not(feature = "tripwire"))]
    let ack = cdk_rsx_reactor::ic::receive_wire(cdk_rsx::api::msg_caller(), &bytes);
    #[cfg(feature = "tripwire")]
    let ack = cdk_rsx_reactor::tripwire::EnvelopePacket::with_slice(
        &bytes,
        cdk_rsx_reactor::tripwire::MAX_ENVELOPE_BYTES,
        |packet| cdk_rsx_reactor::ic::receive_tripwire(cdk_rsx::api::msg_caller(), packet),
    )
    .expect("callback fixture Tripwire receive");
    match mode {
        0 => ack,
        1 => {
            // Compact kind 0 is a valid Accepted([]); kind 255 is invalid.
            #[cfg(feature = "tripwire")]
            {
                vec![u8::MAX]
            }
            #[cfg(not(feature = "tripwire"))]
            {
                vec![0]
            }
        }
        2 => vec![0; cdk_rsx_reactor::wire::ACK_LIMITS.bytes + 1],
        _ => unreachable!(),
    }
}

#[derive(Serialize, Deserialize, cdk_rsx::WireType)]
pub struct CallFailureState {
    failure: String,
    disposition: String,
    retires_delivery_debt: bool,
    response_size: Option<(u64, u64)>,
}
/// Exercise the real CDK failure boundary without manufacturing an error value.
/// Preflight is local; the response-limit case awaits a real eight-byte reply.
#[update]
async fn call_failure_probe(input: u64, preflight: bool) -> CallFailureState {
    use cdk_rsx::call::{Call, CallFailed};
    use cdk_rsx_reactor::ic::PhysicalDisposition;
    let peer = checked(runtime::with(|a| {
        Ok(a.store.read(|s| Ok(a.probe.read(s)?.peer))?)
    }));
    let bytes = input.to_le_bytes();
    let mut call = Call::bounded_wait(peer, "native_echo")
        .with_raw_args(&bytes)
        .with_response_limits(cdk_rsx::wire::Limits {
            bytes: 4,
            ..cdk_rsx::wire::DEFAULT_LIMITS
        });
    if preflight {
        call = call.with_cycles(u128::MAX);
    }
    let error = call.await.expect_err("intentional real CDK call failure");
    let (failure, response_size, expected) = match (&error, preflight) {
        (CallFailed::InsufficientLiquidCycleBalance(_), true) => (
            "InsufficientLiquidCycleBalance",
            None,
            PhysicalDisposition::NotDispatched,
        ),
        (CallFailed::ResponseLimitExceeded(limit), false) => {
            assert_eq!((limit.actual, limit.limit), (8, 4));
            (
                "ResponseLimitExceeded",
                Some((limit.actual as u64, limit.limit as u64)),
                PhysicalDisposition::ReplyReceived,
            )
        }
        _ => cdk_rsx::trap(format!("unexpected call failure: {error:?}")),
    };
    let disposition = PhysicalDisposition::from_call_failure(&error);
    assert_eq!(disposition, expected);
    CallFailureState {
        failure: failure.into(),
        disposition: format!("{disposition:?}"),
        retires_delivery_debt: disposition.retires_delivery_debt(),
        response_size,
    }
}
#[update(raw,max_arg_bytes=64,guard=self_only)]
fn reactor_turn(bytes: Vec<u8>) -> Vec<u8> {
    #[cfg(not(feature = "tripwire"))]
    {
        cdk_rsx_reactor::ic::turn_wire(&bytes)
    }
    #[cfg(feature = "tripwire")]
    {
        cdk_rsx_reactor::tripwire::TurnPacket::with_slice(
            &bytes,
            cdk_rsx_reactor::wire::MAX_TURN_WIRE_BYTES,
            cdk_rsx_reactor::ic::turn_tripwire,
        )
        .expect("callback fixture Tripwire turn")
    }
}
fn self_only() -> std::result::Result<(), String> {
    if cdk_rsx::api::msg_caller() == cdk_rsx::api::canister_self() {
        Ok(())
    } else {
        Err("private continuation".into())
    }
}
#[update(raw, max_arg_bytes = 8)]
async fn native_echo(bytes: Vec<u8>) -> Vec<u8> {
    let input = u64::from_le_bytes(bytes.as_slice().try_into().unwrap());
    checked(runtime::with(|a| {
        a.with(|s| {
            let mut saved = a.probe.write(s)?;
            *saved.native_calls.entry(input).or_insert(0) += 1;
            Ok(())
        })
    }));
    loop {
        let hold = checked(runtime::with(|a| {
            Ok(a.store.read(|s| Ok(a.probe.read(s)?.hold_native))?)
        }));
        if !hold {
            break;
        }
        let _ = cdk_rsx::call::Call::unbounded_wait(cdk_rsx::api::canister_self(), "gate_step")
            .with_raw_args(&[])
            .await;
    }
    bytes
}
#[update(raw,max_arg_bytes=8,guard=self_only)]
fn gate_step(_: Vec<u8>) -> Vec<u8> {
    vec![]
}
