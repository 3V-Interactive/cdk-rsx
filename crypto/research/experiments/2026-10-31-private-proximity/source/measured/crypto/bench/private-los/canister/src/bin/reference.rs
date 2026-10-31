//! Shared-runtime native bytes complement independent signed-integer oracles.
#[cfg(not(target_family = "wasm"))]
fn main() {
    use cdk_rsx_crypto_private_los_bench::fixture;
    use serde_json::json;
    let seed = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "1".into())
        .parse::<u64>()
        .unwrap();
    let batches = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "1,10,100".into())
        .split(',')
        .map(|s| s.parse::<u16>().unwrap())
        .collect::<Vec<_>>();
    let mut rows = Vec::new();
    for program in 0..fixture::NAMES.len() as u8 {
        for &batch in &batches {
            match fixture::Fixture::new(program, 0, batch, seed) {
                Ok(mut f) => {
                    let r = f.run(false, 0);
                    assert!(r.ok, "{}", r.error);
                    rows.push(json!({"program":fixture::NAMES[program as usize],"batch":batch,"checksums":r.checksums.iter().map(u64::to_string).collect::<Vec<_>>()}));
                }
                Err(error) => rows.push(
                    json!({"program":fixture::NAMES[program as usize],"batch":batch,"error":error}),
                ),
            }
        }
    }
    let cases = fixture::probe_cases();
    let records = cases
        .iter()
        .map(|case| {
            let r = fixture::probe(std::slice::from_ref(case), seed);
            assert!(r.ok, "{}", r.error);
            r.records.into_iter().next().unwrap()
        })
        .collect::<Vec<_>>();
    println!("{}",serde_json::to_string_pretty(&json!({"schema":"private-los-native-reference-v1","seed":seed.to_string(),
        "instrumentation":cfg!(feature="instrumentation"),"catalog":fixture::catalog(),"rows":rows,"probe":{"cases":cases,"records":records},
        "oracle_scope":"All timed-call outputs checked against separate ordinary i64 segment intersection (LOS) or signed axiswise abs <= radius (proximity) outside timers. Native full-frame and chosen-label GC differential shares runtime source; exhaustive circuit/oracle qualification belongs to crate tests."})).unwrap());
}
#[cfg(target_family = "wasm")]
fn main() {}
