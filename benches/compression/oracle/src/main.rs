//! Native registry oracle and exact production packed-frame corpus producer.
use std::{error::Error, fs, path::Path};
use upstream_lz4::block;

fn compress(raw: &[u8]) -> Vec<u8> {
    let mut output = vec![0; block::get_maximum_output_size(raw.len())];
    let length = block::compress_into(raw, &mut output).unwrap();
    output.truncate(length);
    output
}
fn main() -> Result<(), Box<dyn Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.first().map(String::as_str) {
        Some("encode") if args.len() == 3 => {
            fs::write(&args[2], compress(&fs::read(&args[1])?))?;
        }
        Some("decode") if args.len() == 4 => {
            let mut output = vec![0; args[3].parse()?];
            let length = block::decompress_into(&fs::read(&args[1])?, &mut output)?;
            output.truncate(length);
            fs::write(&args[2], output)?;
        }
        Some("probe") if args.len() == 3 => {
            let mut output = vec![0; args[2].parse()?];
            match block::decompress_into(&fs::read(&args[1])?, &mut output) {
                Ok(length) => println!("{{\"ok\":true,\"length\":{length},\"decoded\":\"{}\"}}", hex(&output[..length])),
                Err(error) => println!("{{\"ok\":false,\"error\":{}}}", serde_json::to_string(&error.to_string())?),
            }
        }
        Some("produce") if args.len() == 2 => produce(Path::new(&args[1]))?,
        Some("encode-batch") if args.len() == 3 => {
            let rows: Vec<String> = serde_json::from_slice(&fs::read(&args[1])?)?;
            let encoded = rows.iter().map(|raw| Ok(hex(&compress(&unhex(raw)?))))
                .collect::<Result<Vec<_>, Box<dyn Error>>>()?;
            fs::write(&args[2], serde_json::to_vec(&encoded)?)?;
        }
        Some("verify-batch") if args.len() == 2 => {
            let rows: Vec<(String, String)> = serde_json::from_slice(&fs::read(&args[1])?)?;
            for (raw, encoded) in &rows {
                let raw = unhex(raw)?;
                let mut output = vec![0; raw.len()];
                assert_eq!(block::decompress_into(&unhex(encoded)?, &mut output)?, raw.len());
                assert_eq!(output, raw, "independent upstream output mismatch");
            }
            println!("{{\"checked\":{}}}", rows.len());
        }
        _ => return Err("usage: oracle encode RAW BLOCK | decode BLOCK RAW CAPACITY | probe BLOCK CAPACITY | produce NEW_DIR".into()),
    }
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
fn unhex(text: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    if text.len() % 2 != 0 {
        return Err("odd hex length".into());
    }
    text.as_bytes()
        .chunks_exact(2)
        .map(|pair| Ok(u8::from_str_radix(std::str::from_utf8(pair)?, 16)?))
        .collect()
}

fn produce(destination: &Path) -> Result<(), Box<dyn Error>> {
    use cdk_rsx::Principal;
    use cdk_rsx_reactor::wire::{
        Batch, Frame, Origin, Outcome, Payload, Priority, Segment, WIRE_VERSION,
    };
    use cdk_rsx_reactor::{
        SharedBatch,
        tripwire::{EnvelopePacket, MAX_ENVELOPE_BYTES, encode_envelope},
    };
    fs::create_dir(destination)?;
    let mut manifest = vec![];
    for count in [1, 8, 32, 128, 500] {
        let frames = (0..count)
            .map(|index| {
                let body = (0..if index % 7 == 0 { 2048 } else { 128 })
                    .map(|j| {
                        if j % 17 < 8 {
                            (index & 255) as u8
                        } else {
                            (j % 251) as u8
                        }
                    })
                    .collect();
                let origin = Origin {
                    caller: Principal::anonymous(),
                    issuer: Principal::from_slice(&[1]),
                    operation: (index as u64).to_le_bytes().to_vec(),
                };
                let payload = match index % 4 {
                    0 => Payload::Request {
                        origin,
                        id: index as u64,
                        route: "ledger/reserve".into(),
                        body,
                        expires_at: Some(1_800_000_000_000_000_000),
                    },
                    1 => Payload::Response {
                        id: index as u64,
                        route: "ledger/reserve".into(),
                        outcome: Outcome::Reply(body),
                    },
                    2 => Payload::Notify {
                        origin,
                        route: "rechain/committed".into(),
                        body,
                    },
                    _ => Payload::Event {
                        id: index as u64,
                        body,
                    },
                };
                Frame {
                    sequence: index as u64 + 1,
                    required_reader: 1,
                    payload,
                }
            })
            .collect();
        let batch = Batch {
            version: WIRE_VERSION,
            segments: vec![Segment {
                priority: Priority::Interactive,
                frames,
            }],
        };
        // Exercise the real current encoder and unwrap its envelope with an
        // independent registry decoder. No handwritten packed-row serializer.
        let envelope = encode_envelope(&SharedBatch::from(batch));
        let raw = EnvelopePacket::with_slice(&envelope, MAX_ENVELOPE_BYTES, |packet| {
            let data = packet.data().unwrap();
            let bytes = data.as_slice().expect("slice-backed envelope");
            if packet.codec() == 0 {
                bytes.to_vec()
            } else {
                assert_eq!(packet.codec(), 1);
                let mut raw = vec![0; packet.uncompressed_len() as usize];
                let length = block::decompress_into(bytes, &mut raw).unwrap();
                assert_eq!(length, raw.len());
                raw
            }
        })
        .unwrap();
        let name = format!("rrt-packed-{count}");
        fs::write(destination.join(format!("{name}.raw")), &raw)?;
        fs::write(destination.join(format!("{name}.lz4")), compress(&raw))?;
        manifest.push(serde_json::json!({"name":name,"frames":count,"raw":format!("{name}.raw"),
            "encoded":format!("{name}.lz4"),"rawBytes":raw.len(),"producer":"Reactor tripwire::encode_envelope(SharedBatch::from(Batch))",
            "population":"deterministic mixed real Request/Response/Notify/Event packed frames with public synthetic bodies"}));
    }
    fs::write(
        destination.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    Ok(())
}
