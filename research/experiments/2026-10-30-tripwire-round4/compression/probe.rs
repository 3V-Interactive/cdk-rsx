//! Native byte-ratio exploration. Timings are diagnostics, not IC instruction evidence.
use cdk_rsx_reactor::{SharedBatch, tripwire, wire::{Batch, Frame, Origin, Payload, Priority, Segment}};
use cdk_rsx::Principal;
use std::{hint::black_box, time::Instant};

// A 16-byte group has one little-endian mask and its nonzero bytes. The mask
// corresponds directly to wasm SIMD i8x16_eq + i8x16_bitmask. This scalar probe
// deliberately does not add a second production codec or use unsafe code.
fn pack16(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len() + input.len().div_ceil(16) * 2);
    for word in input.chunks(16) {
        let mut mask = 0u16;
        for (i, &byte) in word.iter().enumerate() { mask |= u16::from(byte != 0) << i; }
        out.extend_from_slice(&mask.to_le_bytes());
        out.extend(word.iter().copied().filter(|&byte| byte != 0));
    }
    out
}
fn unpack16(input: &[u8], length: usize) -> Option<Vec<u8>> {
    if length > 2_000_000 { return None; }
    let mut out = vec![0; length];
    let mut at = 0;
    for word in out.chunks_mut(16) {
        let header = input.get(at..at + 2)?;
        let mask = u16::from_le_bytes(header.try_into().ok()?);
        at += 2;
        if word.len() < 16 && mask >> word.len() != 0 { return None; }
        for (i, byte) in word.iter_mut().enumerate() {
            if mask & (1 << i) != 0 { *byte = *input.get(at)?; at += 1; }
        }
    }
    (at == input.len()).then_some(out)
}
fn lz4(input: &[u8]) -> Vec<u8> {
    let mut out = vec![0; lz4_flex::block::get_maximum_output_size(input.len())];
    let n = lz4_flex::block::compress_into(input, &mut out).unwrap();
    out.truncate(n);
    out
}
fn elapsed(mut f: impl FnMut()) -> u128 {
    let start = Instant::now();
    for _ in 0..30 { f(); }
    start.elapsed().as_nanos() / 30
}
fn hex(input: &str) -> Vec<u8> {
    input.as_bytes().chunks_exact(2).map(|pair| {
        u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()
    }).collect()
}
fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let cases: Vec<(String, String)> = serde_json::from_str(&std::fs::read_to_string(&args[1]).unwrap()).unwrap();
    let mut report = Vec::new();
    for length in [0, 1, 15, 16, 17, 255, 256, 4096, 65536, 2_000_000] {
        let input = (0..length).map(|i| ((i * 87 + i / 5) % 256) as u8).collect::<Vec<_>>();
        assert_eq!(unpack16(&pack16(&input), length).unwrap(), input);
    }
    for (name, body) in cases {
        let body = hex(&body);
        for count in [1, 32] {
            let frames = (1..=count).map(|sequence| Frame {
                sequence, required_reader: 1,
                payload: Payload::Request {
                    origin: Origin { caller: Principal::from_slice(&[1, 2]), issuer: Principal::from_slice(&[3, 4]), operation: body[..body.len().min(12)].to_vec() },
                    id: sequence, route: "fourcans.dispatch".into(), body: body.clone(), expires_at: Some(1_800_000_000_000_000_000),
                },
            }).collect();
            let batch = SharedBatch::from(Batch { version: 1, segments: vec![Segment { priority: Priority::Interactive, frames }] });
            let envelope = tripwire::encode_envelope(&batch);
            let raw = tripwire::EnvelopePacket::with_slice(&envelope, tripwire::MAX_ENVELOPE_BYTES, |packet| {
                let data = packet.data().unwrap();
                let bytes = data.as_slice().unwrap();
                if packet.codec() == 0 { bytes.to_vec() }
                else {
                    let mut output = vec![0; packet.uncompressed_len() as usize];
                    assert_eq!(lz4_flex::block::decompress_into(bytes, &mut output).unwrap(), output.len());
                    output
                }
            }).unwrap();
            let compressed = lz4(&raw);
            let packed = pack16(&raw);
            let mut decoded = vec![0; raw.len()];
            assert_eq!(lz4_flex::block::decompress_into(&compressed, &mut decoded).unwrap(), raw.len());
            assert_eq!(decoded, raw);
            assert_eq!(unpack16(&packed, raw.len()).unwrap(), raw);
            let envelope_ns = elapsed(|| { black_box(tripwire::encode_envelope(black_box(&batch))); });
            let lz4_ns = elapsed(|| { black_box(lz4(black_box(&raw))); });
            let pack16_ns = elapsed(|| { black_box(pack16(black_box(&raw))); });
            let decode_lz4_ns = elapsed(|| { lz4_flex::block::decompress_into(black_box(&compressed), black_box(&mut decoded)).unwrap(); });
            let decode_pack16_ns = elapsed(|| { black_box(unpack16(black_box(&packed), raw.len()).unwrap()); });
            report.push(serde_json::json!({"case":name,"frames":count,"inner_bytes":raw.len(),"lz4_bytes":compressed.len(),"pack16_bytes":packed.len(),"envelope_encode_native_ns":envelope_ns,"lz4_native_ns":lz4_ns,"pack16_native_ns":pack16_ns,"lz4_decode_native_ns":decode_lz4_ns,"pack16_decode_native_ns":decode_pack16_ns}));
        }
    }
    std::fs::write(&args[2], serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    println!("{} exact application corpus roundtrips", report.len());
}
