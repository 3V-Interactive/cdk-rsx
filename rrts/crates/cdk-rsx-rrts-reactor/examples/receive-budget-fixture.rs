//! Native qualification helper for the real raw Reactor wire contract.
//! It performs no transport and is never linked into a canister.
use cdk_rsx::Principal;
use cdk_rsx_reactor::{Priority, wire::{self, Acknowledgement, Batch, Frame, Origin, Payload, Segment}};
use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [command, sender, first, count, path] if command == "encode" => {
            let sender = Principal::from_text(sender)?;
            let first: u64 = first.parse()?;
            let count: u64 = count.parse()?;
            if first == 0 || count == 0 || count > 1024 || first.checked_add(count).is_none() {
                return Err("invalid bounded fixture sequence range".into());
            }
            let batch = Batch {
                version: wire::WIRE_VERSION,
                segments: vec![Segment {
                    priority: Priority::Interactive,
                    frames: (first..first + count).map(|sequence| Frame {
                        sequence,
                        origin: Origin { caller: sender, issuer: sender, operation: vec![3, 1, 4] },
                        // Store without invoking an application route. These
                        // bytes remain durable and unpolled for every retry.
                        required_reader: 2,
                        payload: Payload::Notify {
                            route: "budget.fixture".into(),
                            body: sequence.to_le_bytes().to_vec(),
                        },
                    }).collect(),
                }],
            };
            fs::write(path, cdk_rsx::wire::encode_request(wire::RECEIVE_METHOD_ID, &batch, wire::PAYLOAD_LIMITS)?)?;
        }
        [command, input, first, output] if command == "suffix" => {
            let first: u64 = first.parse()?;
            let bytes = fs::read(input)?;
            let mut batch: Batch = cdk_rsx::wire::decode_request(wire::RECEIVE_METHOD_ID, &bytes, wire::PAYLOAD_LIMITS)?;
            // Reuse the actual decoded original frames. No identity, origin,
            // route, reader version or body is reconstructed for a retry.
            for segment in &mut batch.segments {
                segment.frames.retain(|frame| frame.sequence >= first);
            }
            if batch.segments.iter().all(|segment| segment.frames.is_empty()) {
                return Err("empty retry suffix".into());
            }
            fs::write(output, cdk_rsx::wire::encode_request(wire::RECEIVE_METHOD_ID, &batch, wire::PAYLOAD_LIMITS)?)?;
        }
        [command, path] if command == "decode" => {
            let bytes = fs::read(path)?;
            let ack: Acknowledgement = cdk_rsx::wire::decode_response(wire::RECEIVE_METHOD_ID, &bytes, wire::ACK_LIMITS)?;
            println!("{}", serde_json::to_string(&ack)?);
        }
        _ => return Err("usage: receive-budget-fixture encode <sender> <first> <count> <path> | suffix <input> <first> <output> | decode <path>".into()),
    }
    Ok(())
}
