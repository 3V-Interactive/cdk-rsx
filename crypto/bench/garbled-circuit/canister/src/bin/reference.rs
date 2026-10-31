//! Native target differential reference; run with the portable AES backend.
#[cfg(not(target_family = "wasm"))]
fn main() {
    use cdk_rsx_crypto_gc_bench::{api::EqualityProbe, fixture, xof};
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
    println!("{}", serde_json::to_string_pretty(&json!({
        "schema":"gc-gate-only-native-reference-v1", "seed":seed.to_string(),
        "suite_id":cdk_rsx_crypto_garbled_circuit::suite::id().iter().map(|byte|format!("{byte:02x}")).collect::<String>(),
        "instrumentation":cfg!(feature="instrumentation"),
        "native_exhaustive_pairs":exhaustive,
        "aes_backend":"caller must build with --cfg aes_force_soft; record build receipt",
        "rows":rows,"xof_probe":{"cases":xof_case_json,"expected":xof_expected},"probe":{"pairs":pairs,"answers":probe.answers,
            "label_checksums":probe.label_checksums.iter().map(u64::to_string).collect::<Vec<_>>()}
    })).unwrap());
}
#[cfg(target_family = "wasm")]
fn main() {}
