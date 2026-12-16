//! Controller-only observations and recovery for the local delivery rehearsal.
//! Read the actual engine and reducer. No second copy of their state is saved.
#[cfg(target_family = "wasm")]
use super::Mem;
#[cfg(target_family = "wasm")]
use crate::root;
use crate::{api, wire};
use cdk_rsx::{Principal, wire::Nat};
use cdk_rsx_reactor::Decision;
use cdk_rsx_takt as flow;

/// V1 damages successful replies for sequence one inside the ordinary Reactor
/// result frame. The transport ACK and the sender's Remote mapper are unchanged.
pub(crate) fn business_reply(decision: Decision<Vec<u8>>) -> Decision<Vec<u8>> {
    if !cfg!(feature = "delivery-pilot-v2")
        && let Decision::Reply(bytes) = &decision
        && let Ok(wire::DeliverOutput::Ok(delivered)) = flow::decode_message(bytes)
        && delivered.sequence.try_to_u64() == Some(1)
    {
        return Decision::Reply(vec![0xff]);
    }
    decision
}

#[cdk_rsx::dto]
struct LiveRequest {
    key: (u64, u64, u32, u64, u32),
    step: u32,
    phase: String,
    attempt: u32,
    uncertain: bool,
    address: Option<(Principal, u64)>,
    wake: Option<u64>,
    route: String,
    reader_version: u32,
    caller: Principal,
    destination: Principal,
    expires: Option<u64>,
    #[serde(with = "cdk_rsx::wire::bytes")]
    args: Vec<u8>,
}

#[cdk_rsx::dto]
struct Execution {
    id: u64,
    version: u32,
    #[serde(with = "cdk_rsx::wire::bytes")]
    signature: Vec<u8>,
    input: api::SendInput,
    timestamp: u64,
    request: Option<LiveRequest>,
}

#[cdk_rsx::query(guard = cdk_rsx::guards::controller)]
fn pilot_execution(id: u64) -> Option<Execution> {
    root::read(|app| {
        let Some(saved) = app.send().engine().snapshot(id)? else {
            return Ok(None);
        };
        let Mem::Progress::Request(input) = saved.input;
        let request = saved.nodes.iter().find_map(|node| {
            let key = node.operation_key?;
            let call = node.request.as_ref()?;
            Some(LiveRequest {
                key: (
                    key.namespace,
                    key.execution,
                    key.node,
                    key.visit,
                    key.version,
                ),
                step: node.step,
                phase: format!("{:?}", node.phase),
                attempt: node.attempt,
                uncertain: node.uncertain,
                address: node.external.map(|address| (address.canister, address.id)),
                wake: node.wake_at,
                route: call.route.clone(),
                reader_version: call.reader_version,
                caller: call.caller,
                destination: call.canister,
                expires: call.expires_at,
                args: call.args.to_vec(),
            })
        });
        Ok(Some(Execution {
            id: saved.id,
            version: saved.version,
            signature: saved.signature.expect("generated definition").to_vec(),
            input: api::SendInput {
                #[cfg(feature = "expiry-pilot")]
                expires_at: crate::chat::expires_at(input.timestamp).expect("admitted transaction"),
                sender: input.sender.into(),
                target: input.target.into(),
                nonce: input.nonce.into(),
                body: input.body.to_vec(),
            },
            timestamp: input.timestamp,
            request,
        }))
    })
}

#[cdk_rsx::query(guard = cdk_rsx::guards::controller)]
fn pilot_state() -> (u32, bool, u32, u32) {
    let revision = if cfg!(feature = "delivery-pilot-v2") {
        2
    } else {
        1
    };
    root::read(|app| {
        let work = app.flow().stats()?;
        Ok((
            revision,
            cdk_rsx::dispatch::is_paused(),
            work.logical_calls,
            work.physical_calls,
        ))
    })
}

#[cdk_rsx::query(guard = cdk_rsx::guards::controller)]
fn pilot_receipt(target: Nat, sender: Nat, nonce: Nat) -> Option<u64> {
    let (target, sender, nonce) = (
        target.try_to_u128()?,
        sender.try_to_u128()?,
        nonce.try_to_u128()?,
    );
    root::read(|app| app.select().receipt(target, sender, nonce))
}

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn pilot_retry(id: u64) -> Result<(), String> {
    root::with(|app| {
        Ok(app
            .send()
            .engine()
            .retry_execution(id, cdk_rsx::api::time())?
            .map_err(|problem| format!("{problem:?}")))
    })
}

/// The controller attests the receiver's history row. Bind that evidence to
/// this request and use its original operation key, never a new submission.
#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn pilot_reconcile(id: u64, row: api::Message) -> Result<(), String> {
    root::with(|app| {
        let send = app.send();
        let engine = send.engine();
        let Some(saved) = engine.snapshot(id)? else {
            return Ok(Err("Missing".into()));
        };
        let Some(key) = saved.nodes.iter().find_map(|node| node.operation_key) else {
            return Ok(Err("Missing operation".into()));
        };
        let Mem::Progress::Request(mut request) = saved.input;
        let Some(sequence) = row.sequence.try_to_u64().filter(|n| *n > 0) else {
            return Ok(Err("Invalid sequence".into()));
        };
        if row.sender.try_to_u128() != Some(request.sender)
            || row.target.try_to_u128() != Some(request.target)
            || row.nonce.try_to_u128() != Some(request.nonce)
            || row.timestamp.try_to_u64() != Some(request.timestamp)
            || row.body != request.body.as_slice()
        {
            return Ok(Err("Mismatched receipt".into()));
        }
        request.sequence = sequence;
        let result = flow::Known::Ok(Mem::Progress::Request(request));
        Ok(engine
            .resolve_reactor(&app.reactor(), key, result, cdk_rsx::api::time())?
            .map_err(|problem| format!("{problem:?}")))
    })
}

#[test]
fn only_the_v1_sequence_one_reply_fails_the_business_decoder() {
    for sequence in [1u64, 2] {
        let output = wire::DeliverOutput::Ok(wire::Delivered {
            sequence: sequence.into(),
        });
        let bytes = flow::encode_message(&output).unwrap();
        let Decision::Reply(reply) = business_reply(Decision::Reply(bytes.clone())) else {
            panic!("expected an addressed business reply");
        };
        if sequence == 1 && !cfg!(feature = "delivery-pilot-v2") {
            assert!(flow::decode_message::<wire::DeliverOutput>(&reply).is_err());
        } else {
            assert_eq!(reply, bytes);
        }
    }
}
