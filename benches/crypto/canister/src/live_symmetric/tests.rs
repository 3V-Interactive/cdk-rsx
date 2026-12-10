use super::*;
use cdk_rsx::wire::{self, Limits};

fn config(algorithm: u8, backend: u8, buffer_mode: u8) -> OpenConfig {
    OpenConfig {
        algorithm,
        backend,
        buffer_mode,
        control: false,
    }
}
fn records(algorithm: u8, count: usize, size: usize, shared: bool, pattern: u8) -> RecordRequest {
    let (key_len, nonce_len) = widths(algorithm).unwrap();
    let keys: Vec<u8> = (0..if shared { 1 } else { count })
        .flat_map(|i| vec![(i + 1) as u8; key_len])
        .collect();
    let mut rows = Vec::new();
    for i in 0..count {
        let key = &keys[if shared { 0 } else { i * key_len }..if shared {
            key_len
        } else {
            (i + 1) * key_len
        }];
        let mut nonce = vec![0; nonce_len];
        nonce[..8].copy_from_slice(&(i as u64).to_le_bytes());
        let aad = vec![i as u8; [0, 1, 15, 16, 17, 32, 33][i % 7]];
        let mut body = vec![(i as u8) ^ 0x83; size];
        let mut tag = match algorithm {
            0 => s::ChaCha20Poly1305::new(key.try_into().unwrap())
                .seal(nonce.as_slice().try_into().unwrap(), &aad, &mut body)
                .unwrap(),
            1 => s::XChaCha20Poly1305::new(key.try_into().unwrap())
                .seal(nonce.as_slice().try_into().unwrap(), &aad, &mut body)
                .unwrap(),
            2 => s::Aes128Gcm::new(key.try_into().unwrap())
                .seal(nonce.as_slice().try_into().unwrap(), &aad, &mut body)
                .unwrap(),
            3 => s::Aes256Gcm::new(key.try_into().unwrap())
                .seal(nonce.as_slice().try_into().unwrap(), &aad, &mut body)
                .unwrap(),
            4 => s::Aes128GcmSiv::new(key.try_into().unwrap())
                .seal(nonce.as_slice().try_into().unwrap(), &aad, &mut body)
                .unwrap(),
            5 => s::Aes256GcmSiv::new(key.try_into().unwrap())
                .seal(nonce.as_slice().try_into().unwrap(), &aad, &mut body)
                .unwrap(),
            6 => s::AsconAead128::new(key.try_into().unwrap())
                .seal(nonce.as_slice().try_into().unwrap(), &aad, &mut body)
                .unwrap(),
            _ => unreachable!(),
        };
        if pattern == 1 || pattern == 2 && i % 2 != 0 {
            tag[i % 16] ^= 1;
        }
        rows.push(OpenRecord {
            nonce: nonce.into(),
            aad: aad.into(),
            body: body.into(),
            tag: tag.to_vec().into(),
        });
    }
    RecordRequest {
        config: config(algorithm, 0, 0),
        keys: keys.into(),
        records: rows,
    }
}
fn pack(request: RecordRequest) -> PackedRequest {
    let mut p = PackedRequest {
        config: request.config,
        keys: request.keys,
        nonces: ByteBuf::new(),
        tags: ByteBuf::new(),
        aad: ByteBuf::new(),
        bodies: ByteBuf::new(),
        body_lengths: Vec::new(),
        aad_lengths: Vec::new(),
    };
    for row in request.records {
        p.body_lengths.push(row.body.len() as u32);
        p.aad_lengths.push(row.aad.len() as u32);
        p.nonces.extend(row.nonce);
        p.tags.extend(row.tag);
        p.aad.extend(row.aad);
        p.bodies.extend(row.body);
    }
    p
}
fn check(stats: &OpenStats, count: usize, shared: bool, buffer: u8, size: usize) {
    assert!(stats.ok, "{}", stats.error);
    assert_eq!(stats.logical_operations, count as u16);
    let keys = if shared { 1 } else { count };
    assert_eq!(stats.key_contexts_built, keys as u16);
    assert_eq!(stats.key_contexts_dropped, keys as u16);
    assert_eq!(stats.within_call_key_reuses, (count - keys) as u16);
    assert_eq!(
        stats.scratch_allocations,
        match buffer {
            0 => 0,
            1 => count as u16,
            _ => 1,
        }
    );
    assert_eq!(
        stats.copied_body_bytes,
        if buffer == 0 {
            0
        } else {
            2 * (count * size) as u64
        }
    );
}
#[test]
fn actual_100_record_opens_match_every_plaintext_and_failed_body() {
    for algorithm in 0..=6 {
        for size in [32, 128, 256, 512, 2048] {
            for shared in [false, true] {
                for pattern in 0..3 {
                    let source = records(algorithm, 100, size, shared, pattern);
                    for backend in 0..=1 {
                        for buffer in 0..=2 {
                            let mut r = source.clone();
                            r.config.backend = backend;
                            r.config.buffer_mode = buffer;
                            let packed = pack(r.clone());
                            let report = open_records(r);
                            check(&report.stats, 100, shared, buffer, size);
                            let packed = open_packed(packed);
                            check(&packed.stats, 100, shared, buffer, size);
                            assert_eq!(packed.authenticated.len(), 100);
                            assert_eq!(packed.plaintext.len(), 100 * size);
                            for (i, row) in report.outputs.iter().enumerate() {
                                let valid = pattern == 0 || pattern == 2 && i % 2 == 0;
                                let byte = if valid { (i as u8) ^ 0x83 } else { 0 };
                                assert_eq!(row.authenticated, valid);
                                assert!(row.body.iter().all(|b| *b == byte));
                                assert_eq!(packed.authenticated[i], valid as u8);
                                assert!(
                                    packed.plaintext[i * size..(i + 1) * size]
                                        .iter()
                                        .all(|b| *b == byte)
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
#[test]
fn malformed_carriers_reject_without_crypto_or_retained_work() {
    for mutation in 0..7 {
        let mut source = records(0, 3, 32, true, 0);
        match mutation {
            0 => source.keys.pop().map(|_| ()).unwrap(),
            1 => source.records[0].nonce.push(0),
            2 => source.records[2].tag.clear(),
            3 => source.config.backend = 255,
            4 => source.config.buffer_mode = 255,
            5 => source.records.clear(),
            _ => source.records = vec![source.records[0].clone(); 501],
        }
        let report = open_records(source);
        assert!(!report.stats.ok);
        assert_eq!(report.stats.key_contexts_built, 0);
        assert!(report.outputs.is_empty());
    }
    for mutation in 0..7 {
        let mut source = pack(records(0, 3, 32, true, 0));
        match mutation {
            0 => source.keys.push(0),
            1 => source.nonces.push(0),
            2 => source.tags.clear(),
            3 => source.body_lengths[0] += 1,
            4 => source.aad_lengths.push(0),
            5 => source.aad.push(0),
            _ => source.bodies.clear(),
        }
        let report = open_packed(source);
        assert!(!report.stats.ok);
        assert_eq!(report.stats.key_contexts_built, 0);
        assert!(report.plaintext.is_empty());
    }
}
#[test]
fn wire_admits_500_real_2048_byte_records_with_exact_node_bounds() {
    let mut source = records(1, 500, 2048, false, 2);
    for row in &mut source.records {
        row.aad = vec![255; 33].into();
    }
    // Two producer passes include the original tuple values and two
    // additional visits per pass for the sparse envelope.
    let producer = Limits {
        nodes: 2 * RECORD_REQUEST.nodes + 16,
        ..RECORD_REQUEST
    };
    let too_small = Limits {
        nodes: producer.nodes - 1,
        ..producer
    };
    assert_eq!(
        wire::encode(&(source.clone(),), too_small),
        Err(wire::Error::Limit(wire::LimitKind::Nodes))
    );
    let encoded = wire::encode(&(source.clone(),), producer).unwrap();
    assert!(encoded.len() < MAX_WIRE_BYTES);
    assert!(encoded.len() > 1_000_000);
    let (decoded,): (RecordRequest,) = wire::decode(&encoded, RECORD_REQUEST).unwrap();
    assert_eq!(decoded.records.len(), 500);
    assert_eq!(decoded.records[499].body.len(), 2048);

    #[derive(wire::upstream::Wire)]
    #[wire(crate = "::cdk_rsx::wire::upstream")]
    struct Reply(wire::evolve::Fixed<RecordReport>);

    let reply = RecordReport {
        stats: OpenStats::new(decoded.config),
        outputs: decoded
            .records
            .into_iter()
            .map(|record| OpenOutput {
                authenticated: true,
                body: record.body,
            })
            .collect(),
    };
    let encoded = wire::evolve::with_encoded_payload(
        Reply(wire::evolve::Fixed(reply)),
        OPEN_RECORD_RESPONSE,
        <[u8]>::to_vec,
    )
    .unwrap();
    let Reply(wire::evolve::Fixed(decoded)) =
        wire::evolve::decode_payload(&encoded, OPEN_RECORD_RESPONSE).unwrap();
    assert_eq!(decoded.outputs.len(), 500);
    assert_eq!(decoded.outputs[499].body.len(), 2048);

    let packed = pack(source);
    let producer = Limits {
        nodes: 2 * PACKED_REQUEST.nodes + 16,
        ..PACKED_REQUEST
    };
    assert_eq!(
        wire::encode(
            &(packed.clone(),),
            Limits {
                nodes: producer.nodes - 1,
                ..producer
            }
        ),
        Err(wire::Error::Limit(wire::LimitKind::Nodes))
    );
    let encoded = wire::encode(&(packed,), producer).unwrap();
    let (decoded,): (PackedRequest,) = wire::decode(&encoded, PACKED_REQUEST).unwrap();
    assert_eq!(decoded.body_lengths.len(), 500);
    assert_eq!(decoded.bodies.len(), 500 * 2048);
}
#[test]
fn bytes_adapter_keeps_postcard_bytes_and_reduces_traversal() {
    let bytebuf = ByteBuf::from(vec![255; 2048]);
    let ordinary = vec![255u8; 2048];
    let generous = Limits {
        nodes: 8 * (ordinary.len() + 3),
        ..RECORD_REQUEST
    };
    assert_eq!(
        wire::encode(&bytebuf, generous).unwrap(),
        wire::encode(&ordinary, generous).unwrap()
    );
    let byte_span = Limits {
        nodes: 8 * 3,
        ..RECORD_REQUEST
    };
    assert!(wire::encode(&bytebuf, byte_span).is_ok());
    assert_eq!(
        wire::encode(&ordinary, byte_span),
        Err(wire::Error::Limit(wire::LimitKind::Nodes))
    );
}

#[test]
fn live_cohort_hooks_open_uniform_and_ragged_100_records() {
    for shared in [false, true] {
        for size in [32, 128, 256, 512, 2048] {
            for pattern in 0..3 {
                for uniform in [false, true] {
                    let mut source = records(0, 100, size, shared, pattern);
                    if uniform {
                        // Re-seal the records under a fixed32-byte AAD with varying bytes,
                        // so the actual Wasm cohort can enter its uniform four-record path.
                        for (i, row) in source.records.iter_mut().enumerate() {
                            let key = &source.keys[if shared { 0 } else { i * 32 }..if shared {
                                32
                            } else {
                                (i + 1) * 32
                            }];
                            row.aad = vec![i as u8; 32].into();
                            row.body = vec![(i as u8) ^ 0x83; size].into();
                            let mut tag = s::ChaCha20Poly1305::new(key.try_into().unwrap())
                                .seal(
                                    row.nonce.as_slice().try_into().unwrap(),
                                    &row.aad,
                                    row.body.as_mut_slice(),
                                )
                                .unwrap();
                            if pattern == 1 || pattern == 2 && i % 2 != 0 {
                                tag[i % 16] ^= 1;
                            }
                            row.tag = tag.to_vec().into();
                        }
                    }
                    for backend in [2, 3] {
                        let mut source = source.clone();
                        source.config.backend = backend;
                        let packed = pack(source.clone());
                        let records = open_records(source);
                        let packed = open_packed(packed);
                        assert!(records.stats.ok);
                        assert!(packed.stats.ok);
                        assert_eq!(records.stats.cohort_calls, 1);
                        assert_eq!(packed.stats.cohort_calls, 1);
                        assert_eq!(
                            records.stats.cohort_key_inputs,
                            if shared { 1 } else { 100 }
                        );
                        assert_eq!(records.stats.key_contexts_built, 0);
                        assert_eq!(records.stats.cohort_workspace_allocations, 2);
                        assert!(records.stats.cohort_workspace_bytes > 0);
                        assert_eq!(
                            records.stats.cohort_uniform_groups,
                            if uniform { 25 } else { 0 }
                        );
                        for (i, row) in records.outputs.iter().enumerate() {
                            let valid = pattern == 0 || pattern == 2 && i % 2 == 0;
                            let byte = if valid { (i as u8) ^ 0x83 } else { 0 };
                            assert_eq!(row.authenticated, valid);
                            assert!(row.body.iter().all(|b| *b == byte));
                            assert_eq!(packed.authenticated[i], valid as u8);
                            assert!(
                                packed.plaintext[i * size..(i + 1) * size]
                                    .iter()
                                    .all(|b| *b == byte)
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn native_reflection_matches_the_host_codec_fixture() {
    let fixture: wire::serde_json::Value =
        wire::serde_json::from_str(include_str!("../../../symmetric-wire-codec.fixture.json"))
            .unwrap();
    let descriptor: wire::serde_json::Value =
        wire::serde_json::from_str(&crate::root::wire_interface().unwrap()).unwrap();

    assert_eq!(fixture["constructor"], descriptor["constructor"]);
    for (name, schema) in fixture["types"].as_object().unwrap() {
        assert_eq!(schema, &descriptor["types"][name], "{name}");
    }
    for method in fixture["methods"].as_array().unwrap() {
        let name = &method["name"];
        let current = descriptor["methods"]
            .as_array()
            .unwrap()
            .iter()
            .find(|declared| &declared["name"] == name)
            .unwrap();
        assert_eq!(method, current, "{name}");
    }
}
