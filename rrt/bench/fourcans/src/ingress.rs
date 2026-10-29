//! Explicit Heavy16 admission framing; observer/control endpoints remain Wire.
use crate::{api, flows::Workflow};
#[cfg(not(target_family = "wasm"))]
use cdk_rsx::wire::serde_json;
use cdk_rsx::{
    tripwire::{Bytes, BytesView},
    wire::Nat,
};
use cdk_rsx_common::tripwire as codec;
use cdk_rsx_common::{Error, Result};

#[cdk_rsx::tripwire::message]
pub struct StartPacket {
    workflow: u8,
    run: Bytes<2097152>,
    job: Bytes<2097152>,
    left: [u8; 30],
    right: [u8; 30],
    child: [u8; 30],
    units: Bytes<2097152>,
    delay_millis: Bytes<2097152>,
}
#[cdk_rsx::tripwire::message]
pub struct AdmissionPacket {
    accepted: bool,
    receipt: Bytes<2097152>,
    problem: u8,
}
fn nat(view: BytesView<'_, 2097152>) -> Result<Nat> {
    codec::nat(view.read_in(std::alloc::Global)?)
}
pub fn request(packet: StartPacket<'_>) -> Result<(Workflow, api::Start)> {
    let workflow = match packet.workflow() {
        0 => Workflow::Local,
        1 => Workflow::Parallel,
        2 => Workflow::Sequence,
        3 => Workflow::Scheduled,
        4 => Workflow::Child,
        5 => Workflow::Fanout,
        6 => Workflow::Relay,
        _ => return Err(Error::Codec("ingress workflow")),
    };
    Ok((
        workflow,
        api::Start {
            run: nat(packet.run()?)?,
            job: nat(packet.job()?)?,
            left: codec::read_principal(packet.left())?,
            right: codec::read_principal(packet.right())?,
            child: codec::read_principal(packet.child())?,
            units: nat(packet.units()?)?,
            delay_millis: nat(packet.delay_millis()?)?,
        },
    ))
}
pub fn response(value: api::Admission) -> Vec<u8> {
    let empty = Nat::default();
    let (accepted, receipt, problem) = match &value {
        api::Admission::Ok(id) => (true, id, 0),
        api::Admission::Err(problem) => (false, &empty, problem_tag(problem)),
    };
    AdmissionPacketArgs {
        accepted,
        receipt: receipt.as_le_bytes(),
        problem,
    }
    .encode()
    .expect("bounded admission reply")
}
fn problem_tag(value: &cdk_rsx_takt::Problem) -> u8 {
    use cdk_rsx_takt::Problem::*;
    match value {
        Busy => 0,
        PayloadTooLarge => 1,
        Missing => 2,
        Pending => 3,
        StaleKey => 4,
        NotBlocked => 5,
        UnsafeRetry => 6,
        InvalidEvent => 7,
        DefinitionChanged => 8,
        PendingCalls => 9,
        PendingAddress => 10,
    }
}
#[cfg(not(target_family = "wasm"))]
pub fn layout_manifest() -> serde_json::Value {
    serde_json::json!({"format":"fourcans-tripwire-ingress-v1","request":{"descriptor":StartPacket::DESCRIPTOR,"schema":StartPacket::SCHEMA},"response":{"descriptor":AdmissionPacket::DESCRIPTOR,"schema":AdmissionPacket::SCHEMA},
    "workflows":["Local","Parallel","Sequence","Scheduled","Child","Fanout","Relay"],"problems":["Busy","PayloadTooLarge","Missing","Pending","StaleKey","NotBlocked","UnsafeRetry","InvalidEvent","DefinitionChanged","PendingCalls","PendingAddress"]})
}
