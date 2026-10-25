use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::args_os().nth(1).expect("output directory"));
    fs::create_dir_all(&out).unwrap();
    fs::write(
        out.join("service.did"),
        cdk_rsx_candid_size_canister::root::candid().unwrap(),
    )
    .unwrap();
    let mut probes = Vec::new();
    for (i, bytes) in cdk_rsx_candid_size_canister::probes() {
        let method = format!("endpoint_{i:03}");
        fs::write(out.join(format!("{method}.args")), bytes).unwrap();
        probes.push(serde_json::json!({"method": method, "query": i % 2 == 0}));
    }
    #[cfg(feature = "measure-codecs")]
    {
        let mut instructions = Vec::new();
        #[cfg(feature = "measure-queries")]
        let mut queries = Vec::new();
        for (i, case, bytes) in cdk_rsx_candid_size_canister::instruction_probes() {
            assert!(bytes.len() < cdk_rsx::MAX_ARGUMENT_BYTES);
            let method = format!("endpoint_{i:03}");
            let input = format!("{method}.{case}.args");
            fs::write(out.join(&input), &bytes).unwrap();
            instructions.push(serde_json::json!({
                "method": method,
                "case": case,
                "input": input,
                "bytes": bytes.len(),
            }));
            #[cfg(feature = "measure-queries")]
            queries.push(serde_json::json!({
                "query_method": format!("codec_query_{i:03}"),
                "update_method": method,
                "case": case,
                "input": input,
                "bytes": bytes.len(),
            }));
        }
        fs::write(
            out.join("codec_metrics.args"),
            candid::encode_args(()).unwrap(),
        )
        .unwrap();
        probes.push(serde_json::json!({
            "method": "codec_metrics", "query": true, "measurement": true,
        }));
        fs::write(
            out.join("instruction-probes.json"),
            serde_json::to_vec_pretty(&instructions).unwrap(),
        )
        .unwrap();
        #[cfg(feature = "measure-queries")]
        {
            fs::write(
                out.join("query-probes.json"),
                serde_json::to_vec_pretty(&queries).unwrap(),
            )
            .unwrap();
            let mut residency = Vec::new();
            for (i, bytes) in cdk_rsx_candid_size_canister::residency_probes() {
                assert!(bytes.len() < cdk_rsx::MAX_ARGUMENT_BYTES);
                let method = format!("endpoint_{i:03}");
                let input = format!("{method}.residency.args");
                fs::write(out.join(&input), &bytes).unwrap();
                residency.push(serde_json::json!({
                    "method": method, "input": input, "bytes": bytes.len(),
                }));
            }
            fs::write(
                out.join("residency-probes.json"),
                serde_json::to_vec_pretty(&residency).unwrap(),
            )
            .unwrap();
        }
    }
    fs::write(
        out.join("probes.json"),
        serde_json::to_vec_pretty(&probes).unwrap(),
    )
    .unwrap();
}
