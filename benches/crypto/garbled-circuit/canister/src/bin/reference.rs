//! Native target differential reference; run with the portable AES backend.
#[cfg(not(target_family = "wasm"))]
fn main() {
    use cdk_rsx_crypto_gc_bench::{
        aes32, api::EqualityProbe, fixture, game_prg, secret_batch, xof,
    };
    use serde_json::json;
    let seed: u64 = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "1".into())
        .parse()
        .expect("u64 seed");
    let mut rows = Vec::new();
    for &case_id in fixture::PRIMITIVES {
        for batch in [1, 100, 1000] {
            let report = fixture::Fixture::new(case_id, batch, 0, seed)
                .unwrap()
                .run(false, 0);
            assert!(report.ok, "{}", report.error);
            rows.push(json!({"case_id":case_id,"batch":batch,"prg_bytes":0,
                "checksum":report.checksum.to_string(),"checksums":report.checksums.iter().map(u64::to_string).collect::<Vec<_>>()}));
        }
    }
    for &prg_bytes in fixture::PRG_SIZES {
        let report = fixture::Fixture::new("prg-fill", 1, prg_bytes, seed)
            .unwrap()
            .run(false, 0);
        assert!(report.ok, "{}", report.error);
        rows.push(json!({"case_id":"prg-fill","batch":1,"prg_bytes":prg_bytes,
            "checksum":report.checksum.to_string(),"checksums":report.checksums.iter().map(u64::to_string).collect::<Vec<_>>()}));
    }
    for case_id in ["eq8-garble-gate-only", "eq8-evaluate-gate-only"] {
        for batch in [1, 10, 100, 1000] {
            let report = fixture::Fixture::new(case_id, batch, 0, seed)
                .unwrap()
                .run(false, 0);
            assert!(report.ok, "{}", report.error);
            rows.push(json!({"case_id":case_id,"batch":batch,"prg_bytes":0,
                "checksum":report.checksum.to_string(),"checksums":report.checksums.iter().map(u64::to_string).collect::<Vec<_>>()}));
        }
    }
    for &(case_id, _) in aes32::CASES {
        for batch in [1, 100, 1000] {
            let report = fixture::Fixture::new(case_id, batch, 0, seed)
                .unwrap()
                .run(false, 0);
            assert!(report.ok, "{}", report.error);
            assert_eq!(
                report.checksums,
                aes32::oracle_checksums(case_id, batch, seed).unwrap(),
                "independent AES oracle mismatch"
            );
            rows.push(json!({"case_id":case_id,"batch":batch,"prg_bytes":0,"profile_id":aes32::PROFILE_ID,
                "checksum":report.checksum.to_string(),"checksums":report.checksums.iter().map(u64::to_string).collect::<Vec<_>>()}));
        }
    }
    for profile in game_prg::PROFILES {
        for (suffix, batch, prg_bytes) in [1, 100, 1000]
            .into_iter()
            .map(|batch| ("secret32", batch, 0))
            .chain(fixture::PRG_SIZES.iter().map(|&bytes| ("fill", 1, bytes)))
        {
            let case_id = format!("{}.{suffix}", profile.id());
            let report = fixture::Fixture::new(&case_id, batch, prg_bytes, seed)
                .unwrap()
                .run(false, 0);
            assert!(report.ok, "{}", report.error);
            assert_eq!(
                report.checksums,
                game_prg::oracle_checksums(&case_id, batch, prg_bytes, seed).unwrap(),
                "independent ChaCha oracle mismatch"
            );
            rows.push(json!({"case_id":case_id,"batch":batch,"prg_bytes":prg_bytes,"profile_id":profile.id(),"key_context":profile.key_context(),
                "checksum":report.checksum.to_string(),"checksums":report.checksums.iter().map(u64::to_string).collect::<Vec<_>>()}));
        }
    }
    // Append new populations only; preserve every previous row and its order.
    for profile in game_prg::PROFILES {
        for batch in [1, 100, 1000] {
            let case_id = format!("{}.batch-secret32", profile.id());
            let report = fixture::Fixture::new(&case_id, batch, 0, seed)
                .unwrap()
                .run(false, 0);
            assert!(report.ok, "{}", report.error);
            assert_eq!(
                report.checksums,
                secret_batch::oracle_checksums(&case_id, batch, seed).unwrap(),
                "independent batch-secret32 ChaCha oracle mismatch"
            );
            let checksums = report
                .checksums
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>();
            let stream_id = format!("{}.secret32", profile.id());
            let old = rows
                .iter()
                .find(|row| row["case_id"] == stream_id && row["batch"] == batch)
                .unwrap();
            assert_eq!(old["checksum"], report.checksum.to_string());
            assert_eq!(old["checksums"], json!(checksums));
            rows.push(json!({"case_id":case_id,"batch":batch,"prg_bytes":0,"profile_id":profile.id(),"key_context":profile.key_context(),
                "checksum":report.checksum.to_string(),"checksums":checksums}));
        }
    }
    assert_eq!(rows.len(), 88);
    for batch in [1, 100, 1000] {
        let report = fixture::Fixture::new("prg-batch-secret32", batch, 0, seed)
            .unwrap()
            .run(false, 0);
        assert!(report.ok, "{}", report.error);
        // Fixture's full-byte expectation uses cold Prg::new independently for
        // each query. Require the old stream-loop transcript to match as well.
        let checksums = report
            .checksums
            .iter()
            .map(u64::to_string)
            .collect::<Vec<_>>();
        let old = rows
            .iter()
            .find(|row| row["case_id"] == "prg-secret32" && row["batch"] == batch)
            .unwrap();
        assert_eq!(old["checksum"], report.checksum.to_string());
        assert_eq!(old["checksums"], json!(checksums));
        rows.push(
            json!({"case_id":"prg-batch-secret32","batch":batch,"prg_bytes":0,
            "checksum":report.checksum.to_string(),"checksums":checksums}),
        );
    }
    let pairs = fixture::bounded_probe_pairs();
    let probe = fixture::probe_equality(&pairs, seed);
    assert!(probe.ok);
    assert!(
        probe
            .answers
            .iter()
            .zip(&pairs)
            .all(|(&answer, pair)| answer == (pair.alice == pair.bob))
    );
    // Exhaust every possible pair on the native portable function core. A
    // fresh typed query state is consumed for each decode; no secret cloning.
    let mut exhaustive = 0;
    for alice in 0..256u16 {
        let cases = (0..256u16)
            .map(|bob| EqualityProbe {
                alice: alice as u8,
                bob: bob as u8,
            })
            .collect::<Vec<_>>();
        let result = fixture::probe_equality(&cases, seed);
        assert!(result.ok);
        for (answer, case) in result.answers.iter().zip(cases) {
            assert_eq!(*answer, case.alice == case.bob);
            exhaustive += 1;
        }
    }
    let xof_cases = xof::reference_cases();
    let xof_expected=xof_cases.iter().map(|case| {
        let mut reply=xof::probe(std::slice::from_ref(case),seed);
        assert!(reply.ok,"{}",reply.error);let record=reply.records.remove(0);
        assert!(record.canaries_ok);
        assert_eq!(record.end_position,case.position+case.output_len as u64);
        let mut once=*case;once.chunk=0;
        let reference=xof::probe(&[once],seed);
        assert!(reference.ok);
        assert_eq!(record.output.iter().copied().collect::<Vec<_>>(),reference.records[0].output.iter().copied().collect::<Vec<_>>(),"XOF chunking mismatch");
        json!({"output":record.output.iter().copied().collect::<Vec<_>>(),"end_position":record.end_position.to_string()})
    }).collect::<Vec<_>>();
    let xof_case_json=xof_cases.iter().map(|case|json!({"mode":case.mode,"message_len":case.message_len,
        "output_len":case.output_len,"position":case.position.to_string(),"output_offset":case.output_offset,"chunk":case.chunk})).collect::<Vec<_>>();
    let game_cases = game_prg::reference_cases();
    let game_expected=game_cases.iter().map(|case| {
        let accepted=case.position+case.output_len as u64<=cdk_rsx_crypto_prg::MAX_BYTES;
        let output=if accepted {game_prg::oracle(game_prg::PROFILES[case.profile as usize],case.query,case.purpose,case.position,case.output_len as usize,seed)}
            else {vec![0xa5;case.output_len as usize]};
        let probe=game_prg::probe(std::slice::from_ref(case),seed);assert!(probe.ok);
        assert_eq!(probe.records[0].output.iter().copied().collect::<Vec<_>>(),output,"independent game PRG bytes mismatch");
        assert_eq!(probe.records[0].accepted,accepted);assert!(probe.records[0].canaries_ok);
        json!({"output":output,"accepted":accepted,"end_position":(case.position+if accepted {case.output_len as u64} else {0}).to_string()})
    }).collect::<Vec<_>>();
    let game_case_json=game_cases.iter().map(|case|json!({"profile":case.profile,"query":case.query.to_string(),"purpose":case.purpose,
        "position":case.position.to_string(),"output_len":case.output_len,"output_offset":case.output_offset,"chunk":case.chunk})).collect::<Vec<_>>();
    let secret_batch_cases = secret_batch::reference_cases();
    let secret_batch_expected = secret_batch_cases
        .iter()
        .map(|case| {
            let accepted = case.count == 0
                || case
                    .first_query
                    .checked_add(case.count as u64 - 1)
                    .is_some();
            // GC expectations use cold ordinary Prg::new for each query;
            // standalone profiles use their independent upstream core oracle.
            // Neither expected path calls any prepared/batch query helper.
            let output = if accepted {
                (0..case.count)
                    .flat_map(|index| {
                        if case.profile == 3 {
                            use cdk_rsx_crypto_garbled_circuit::{Prg, Purpose};
                            let query_seed = fixture::fixture_bytes(seed ^ 0x53454544, 0);
                            let session = fixture::fixture_bytes(seed ^ 0x47435f42454e4348, 0);
                            let purpose =
                                [Purpose::Garbling, Purpose::BaseOt, Purpose::OtExtension]
                                    [case.purpose as usize];
                            let mut secret = [0; 32];
                            Prg::new(
                                query_seed,
                                &session,
                                case.first_query + index as u64,
                                purpose,
                            )
                            .fill(&mut secret)
                            .expect("cold frozen-BLAKE3 probe oracle");
                            secret.to_vec()
                        } else {
                            game_prg::oracle(
                                game_prg::PROFILES[case.profile as usize],
                                case.first_query + index as u64,
                                case.purpose,
                                0,
                                32,
                                seed,
                            )
                        }
                    })
                    .collect::<Vec<_>>()
            } else {
                vec![0xa5; case.count as usize * 32]
            };
            let actual = secret_batch::probe(std::slice::from_ref(case), seed);
            assert!(actual.ok, "{}", actual.error);
            assert_eq!(actual.records[0].accepted, accepted);
            assert!(actual.records[0].canaries_ok);
            assert_eq!(
                actual.records[0].output.iter().copied().collect::<Vec<_>>(),
                output,
                "independent batch-secret32 full-byte mismatch"
            );
            json!({"accepted":accepted,"output":output})
        })
        .collect::<Vec<_>>();
    let secret_batch_case_json = secret_batch_cases
        .iter()
        .map(|case| {
            json!({
        "profile":case.profile,"first_query":case.first_query.to_string(),"purpose":case.purpose,
        "count":case.count,"output_offset":case.output_offset})
        })
        .collect::<Vec<_>>();
    let aes_cases = aes32::reference_cases(seed);
    let aes_expected = aes_cases
        .iter()
        .map(|case| aes32::oracle(&case.key, &case.input[..case.blocks as usize]))
        .collect::<Vec<_>>();
    assert_eq!(
        aes_expected[0],
        [
            0x69, 0xc4, 0xe0, 0xd8, 0x6a, 0x7b, 0x04, 0x30, 0xd8, 0xcd, 0xb7, 0x80, 0x70, 0xb4,
            0xc5, 0x5a
        ]
    );
    let aes_actual = aes32::probe(&aes_cases);
    assert!(aes_actual.ok);
    for (actual, expected) in aes_actual.outputs.iter().zip(&aes_expected) {
        assert_eq!(actual.iter().copied().collect::<Vec<_>>(), *expected)
    }
    println!("{}", serde_json::to_string_pretty(&json!({
        "schema":"gc-gate-only-native-reference-v1", "seed":seed.to_string(),
        "suite_id":cdk_rsx_crypto_garbled_circuit::suite::id().iter().map(|byte|format!("{byte:02x}")).collect::<String>(),
        "instrumentation":cfg!(feature="instrumentation"),
        "native_exhaustive_pairs":exhaustive,
        "aes_backend":"caller must build with --cfg aes_force_soft; record build receipt",
        "standalone_profiles":game_prg::PROFILES.iter().map(|profile|json!({"profile_id":profile.id(),"key_context":profile.key_context(),"gc_suite_compatible":false})).collect::<Vec<_>>(),
        "aes32_profile":aes32::PROFILE_ID,
        "game_prg_probe":{"cases":game_case_json,"expected":game_expected,"oracle":"RustCrypto chacha20 0.10.2 independent core blocks + standard BLAKE3 derive-key"},
        "aes32_probe":{"cases":aes_cases,"expected":aes_expected,"oracle":"RustCrypto aes 0.8.4 portable software backend; FIPS197 vector plus general keys"},
        "secret_batch_probe":{"cases":secret_batch_case_json,"expected":secret_batch_expected,
            "oracle":"Profiles 0..2: RustCrypto chacha20 0.10.2 independent core blocks; profile 3: cold ordinary GC Prg::new for each query under the frozen standard BLAKE3 derive-key context"},
        "rows":rows,"xof_probe":{"cases":xof_case_json,"expected":xof_expected},"probe":{"pairs":pairs,"answers":probe.answers,
            "label_checksums":probe.label_checksums.iter().map(u64::to_string).collect::<Vec<_>>()}
    })).unwrap());
}
#[cfg(target_family = "wasm")]
fn main() {}
