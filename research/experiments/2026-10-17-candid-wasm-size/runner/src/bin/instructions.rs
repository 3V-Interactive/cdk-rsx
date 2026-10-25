//! Measure the SDK codec intervals on a separately instrumented real canister.
use anyhow::{Context, Result, ensure};
use candid::Principal;
use pocket_ic::{CanisterInstallMode, PocketIc};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{env, fs, path::Path, process::Command};

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn measure(dir: &Path, warmed_samples: usize) -> Result<Value> {
    let bytes = fs::read(dir.join("prepared.wasm"))?;
    let did = fs::read(dir.join("service.did"))?;
    cdk_rsx_wasm::check_candid(&bytes, &did)?;
    let probes: Vec<Value> =
        serde_json::from_slice(&fs::read(dir.join("instruction-probes.json"))?)?;
    ensure!(!probes.is_empty(), "no update endpoints to measure");
    let server = env::var_os("POCKET_IC_BIN")
        .context("set POCKET_IC_BIN to the pinned PocketIC server binary")?;
    let version = Command::new(&server).arg("--version").output()?;
    ensure!(version.status.success(), "PocketIC --version failed");
    let mut report = json!({
        "prepared_wasm_sha256": digest(&bytes),
        "prepared_wasm_bytes": bytes.len(),
        "service_did_sha256": digest(&did),
        "pocket_ic": {
            "version": String::from_utf8(version.stdout)?.trim(),
            "sha256": digest(&fs::read(server)?),
        },
        "instrumentation": {
            "counter": "ic0.performance_counter(0)",
            "units": "IC instruction counter delta, not host time or cycles",
            "decode_interval": "immediately before cdk_rsx::decode_arguments(&bytes).unwrap() through immediately after; includes configured envelope, quota, type-table and decoding work",
            "decode_excludes": "ingress byte copy, counter scratch writes, input Vec destruction, root access and application code",
            "encode_interval": "immediately before cdk_rsx::encode_reply((value,)).unwrap() through immediately after; includes Candid encoding, consumed-value destruction and the normal reply envelope check",
            "encode_excludes": "counter scratch writes and msg_reply",
            "counter_control": "raw delta between adjacent performance_counter(0) calls immediately before decode; reported without subtraction",
            "interval_counter_overhead": "raw timed intervals include counter instrumentation; adjacent control is reported independently",
            "cache_policy": "fresh installation per method and payload; first update then repeated updates with identical bytes on the same canister; codec and allocator state may persist across committed updates",
            "sample_order": "first update followed by warmed updates, each followed by an ordinary query of transient metrics",
            "omissions": "no persistent business mutation, upgrades, rollback or asynchronous calls; this does not measure complete endpoint cost",
        },
        "warmed_samples_per_case": warmed_samples,
        "cases": [],
    });
    let pic = PocketIc::new();
    let store_id = pic.create_canister();
    pic.add_cycles(store_id, 100_000_000_000_000);
    let mut chunks = Vec::new();
    for chunk in bytes.chunks(1024 * 1024) {
        chunks.push(
            pic.upload_chunk(store_id, None, chunk.to_vec())
                .map_err(|e| anyhow::anyhow!("upload: {e:?}"))?,
        );
    }
    let module_hash = Sha256::digest(&bytes).to_vec();
    let mut cases = Vec::new();
    for probe in probes {
        let method = probe["method"].as_str().context("probe method")?;
        let case = probe["case"].as_str().context("probe case")?;
        let input = fs::read(dir.join(probe["input"].as_str().context("probe input")?))?;
        ensure!(input.len() < 128 * 1024, "probe exceeds SDK envelope");
        let id = pic.create_canister();
        pic.add_cycles(id, 100_000_000_000_000);
        pic.install_chunked_canister(
            id,
            None,
            CanisterInstallMode::Install,
            store_id,
            chunks.clone(),
            module_hash.clone(),
            candid::encode_args(())?,
        )
        .map_err(|e| anyhow::anyhow!("{method}/{case} install: {e:?}"))?;
        ensure!(
            pic.canister_status(id, None)
                .map_err(|e| anyhow::anyhow!("status: {e:?}"))?
                .module_hash
                == Some(module_hash.clone()),
            "installed module hash differs"
        );
        let mut samples = Vec::new();
        for index in 0..=warmed_samples {
            let reply = pic
                .update_call(id, Principal::anonymous(), method, input.clone())
                .map_err(|e| anyhow::anyhow!("{method}/{case} update {index}: {e:?}"))?;
            ensure!(reply == input, "{method}/{case}: Candid echo changed bytes");
            let metrics = pic
                .query_call(
                    id,
                    Principal::anonymous(),
                    "codec_metrics",
                    candid::encode_args(())?,
                )
                .map_err(|e| anyhow::anyhow!("{method}/{case} metrics: {e:?}"))?;
            let (sequence, decode, encode, control, argument_bytes, reply_bytes): (
                u64,
                u64,
                u64,
                u64,
                u64,
                u64,
            ) = candid::decode_args(&metrics)?;
            ensure!(sequence == index as u64 + 1, "stale codec metrics");
            ensure!(
                argument_bytes == input.len() as u64,
                "wrong argument length"
            );
            ensure!(reply_bytes == reply.len() as u64, "wrong reply length");
            ensure!(decode > 0 && encode > 0, "empty codec interval");
            samples.push(json!({
                "sample": index,
                "phase": if index == 0 { "first_update" } else { "warmed_update" },
                "sequence": sequence,
                "decode_instructions": decode,
                "encode_instructions": encode,
                "counter_read_instructions": control,
                "argument_bytes": argument_bytes,
                "reply_bytes": reply_bytes,
                "reply_sha256": digest(&reply),
                "exact_roundtrip": true,
            }));
        }
        cases.push(json!({
            "method": method, "case": case,
            "request_bytes": input.len(), "request_sha256": digest(&input),
            "fresh_install": true, "module_hash_verified": true,
            "samples": samples,
        }));
        report["cases"] = json!(&cases);
        fs::write(
            dir.join("instructions.json"),
            serde_json::to_vec_pretty(&report)?,
        )?;
        println!("{method}/{case}: first update + {warmed_samples} warmed updates passed");
        pic.stop_canister(id, None)
            .map_err(|e| anyhow::anyhow!("stop: {e:?}"))?;
        pic.delete_canister(id, None)
            .map_err(|e| anyhow::anyhow!("delete: {e:?}"))?;
    }
    Ok(report)
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    ensure!(
        (1..=2).contains(&args.len()),
        "usage: instructions <measured-artifact-directory> [warmed-samples >= 3]"
    );
    let warmed_samples = args.get(1).map(|s| s.parse()).transpose()?.unwrap_or(3);
    ensure!(
        warmed_samples >= 3,
        "at least three warmed samples are required"
    );
    let dir = Path::new(&args[0]);
    let report = measure(dir, warmed_samples).context("PocketIC codec instruction measurement")?;
    fs::write(
        dir.join("instructions.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(())
}
