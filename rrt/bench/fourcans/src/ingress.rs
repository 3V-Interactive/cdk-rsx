//! Explicit Heavy16 admission framing; observer/control endpoints remain Wire.
use crate::{admissions, flows::Workflow, wire::NatBytes};
use cdk_rsx::tripwire::{Bytes, BytesView};
#[cfg(not(target_family = "wasm"))]
use cdk_rsx::wire::serde_json;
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
fn nat(view: BytesView<'_, 2097152>) -> Result<Option<u64>> {
    let mut bytes = [0; 8];
    if view.len() <= bytes.len() {
        let magnitude = view.read_into(&mut bytes)?;
        if magnitude.last() == Some(&0) {
            return Err(Error::Codec("Tripwire Nat"));
        }
        Ok(Some(u64::from_le_bytes(bytes)))
    } else {
        // Canonical magnitudes have exactly one value restriction: their last
        // byte is nonzero. Wider values remain valid inputs; admission rejects
        // their u64 conversion only after every field has been validated.
        let length = view.len();
        view.read_range_into(length - 1..length, &mut bytes[..1])?;
        if bytes[0] == 0 {
            return Err(Error::Codec("Tripwire Nat"));
        }
        Ok(None)
    }
}
pub(crate) fn request(packet: StartPacket<'_>) -> Result<(Workflow, admissions::Input)> {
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
        admissions::Input {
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
/// Exact generated response bytes, owned by the synchronous endpoint's stack.
pub(crate) struct AdmissionReply {
    bytes: [u8; AdmissionPacket::FIXED_LEN + 8],
    length: usize,
}
impl AsRef<[u8]> for AdmissionReply {
    fn as_ref(&self) -> &[u8] {
        &self.bytes[..self.length]
    }
}
pub(crate) fn response(value: std::result::Result<u64, cdk_rsx_takt::Problem>) -> AdmissionReply {
    let (accepted, receipt, problem) = match value {
        Ok(id) => (true, NatBytes::new(id), 0),
        Err(problem) => (false, NatBytes::new(0), problem_tag(&problem)),
    };
    let mut reply = AdmissionReply {
        bytes: [0; AdmissionPacket::FIXED_LEN + 8],
        length: 0,
    };
    reply.length = AdmissionPacketArgs {
        accepted,
        receipt: receipt.as_ref().as_le_bytes(),
        problem,
    }
    .encode_into(&mut reply.bytes)
    .expect("bounded admission reply")
    .len();
    reply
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

#[cfg(test)]
mod tests;
