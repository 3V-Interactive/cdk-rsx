//! Measure the exact SDK codec helpers during actual query execution.
//! Metrics travel in the same reply because query scratch writes are discarded.
use anyhow::{Context, Result, ensure};
use candid::Principal;
use pocket_ic::{CanisterInstallMode, PocketIc};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{env, fs, path::Path, process::Command};

#[path = "../../../query_metrics.rs"]
mod query_metrics;
use query_metrics::QueryCodecReport;

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn install(
    pic: &PocketIc,
    store: Principal,
    chunks: &[Vec<u8>],
    module_hash: &[u8],
) -> Result<Principal> {
    let id = pic.create_canister();
    pic.add_cycles(id, 100_000_000_000_000);
    pic.install_chunked_canister(
        id,
        None,
        CanisterInstallMode::Install,
        store,
        chunks.to_vec(),
        module_hash.to_vec(),
        candid::encode_args(())?,
    )
    .map_err(|error| anyhow::anyhow!("install: {error:?}"))?;
    ensure!(
        pic.canister_status(id, None)
            .map_err(|error| anyhow::anyhow!("status: {error:?}"))?
            .module_hash
            .as_deref()
            == Some(module_hash),
        "installed module hash differs"
    );
    Ok(id)
}

fn remove(pic: &PocketIc, id: Principal) -> Result<()> {
    pic.stop_canister(id, None)
        .map_err(|error| anyhow::anyhow!("stop: {error:?}"))?;
    pic.delete_canister(id, None)
        .map_err(|error| anyhow::anyhow!("delete: {error:?}"))?;
    Ok(())
}

fn query_caller(ordinal: u64) -> Principal {
    // Caller is part of both the replica query-cache key and PocketIC's
    // operation identity. A unique fixed-width principal forces each sample
    // through query execution while leaving method and argument bytes fixed.
    let mut bytes = [0u8; 10];
    bytes[..2].copy_from_slice(b"QM");
    bytes[2..].copy_from_slice(&ordinal.to_be_bytes());
    Principal::from_slice(&bytes)
}

fn measure_query(
    pic: &PocketIc,
    id: Principal,
    caller: Principal,
    method: &str,
    input: &[u8],
    expected_sequence: u64,
    sample: usize,
    phase: &str,
) -> Result<Value> {
    let envelope = pic
        .query_call(id, caller, method, input.to_vec())
        .map_err(|error| anyhow::anyhow!("{method}/{phase}/{sample}: {error:?}"))?;
    let metrics: QueryCodecReport = candid::decode_one(&envelope)?;
    ensure!(
        metrics.sequence == expected_sequence,
        "unexpected query scratch sequence"
    );
    ensure!(
        metrics.reply == input,
        "{method}: original Candid echo changed bytes"
    );
    ensure!(
        metrics.argument_bytes == input.len() as u64,
        "wrong argument length"
    );
    ensure!(
        metrics.reply_bytes == metrics.reply.len() as u64,
        "wrong original reply length"
    );
    ensure!(
        metrics.decode_instructions > 0 && metrics.encode_instructions > 0,
        "empty codec interval"
    );
    Ok(json!({
        "sample": sample,
        "phase": phase,
        "caller": caller.to_text(),
        "sequence": metrics.sequence,
        "decode_instructions": metrics.decode_instructions,
        "encode_instructions": metrics.encode_instructions,
        "counter_read_instructions": metrics.counter_read_instructions,
        "argument_bytes": metrics.argument_bytes,
        "reply_bytes": metrics.reply_bytes,
        "reply_sha256": digest(&metrics.reply),
        "outer_report_reply_bytes": envelope.len(),
        "outer_report_encoding_excluded": true,
        "exact_roundtrip": true,
    }))
}

fn warming_update(pic: &PocketIc, id: Principal, method: &str, input: &[u8]) -> Result<Value> {
    let reply = pic
        .update_call(id, Principal::anonymous(), method, input.to_vec())
        .map_err(|error| anyhow::anyhow!("{method} matching update: {error:?}"))?;
    ensure!(reply == input, "matching update changed Candid echo bytes");
    let bytes = pic
        .query_call(
            id,
            Principal::anonymous(),
            "codec_metrics",
            candid::encode_args(())?,
        )
        .map_err(|error| anyhow::anyhow!("{method} metrics: {error:?}"))?;
    let (sequence, decode, encode, control, arguments, replies): (u64, u64, u64, u64, u64, u64) =
        candid::decode_args(&bytes)?;
    ensure!(
        sequence == 1,
        "fresh queries committed their scratch writes"
    );
    ensure!(
        arguments == input.len() as u64 && replies == reply.len() as u64,
        "wrong update lengths"
    );
    ensure!(decode > 0 && encode > 0, "empty update codec interval");
    Ok(json!({
        "method": method,
        "sequence": sequence,
        "decode_instructions": decode,
        "encode_instructions": encode,
        "counter_read_instructions": control,
        "argument_bytes": arguments,
        "reply_bytes": replies,
        "reply_sha256": digest(&reply),
        "exact_roundtrip": true,
    }))
}

fn wasm_extent(pic: &PocketIc, id: Principal) -> Result<u64> {
    let status = pic
        .canister_status(id, None)
        .map_err(|error| anyhow::anyhow!("residency status: {error:?}"))?;
    let bytes = u64::try_from(&status.memory_metrics.wasm_memory_size.0)
        .context("Wasm extent does not fit u64")?;
    ensure!(
        bytes % 65_536 == 0,
        "Wasm extent is not a whole 64 KiB page"
    );
    Ok(bytes)
}

fn residency_sweep(
    pic: &PocketIc,
    dir: &Path,
    store: Principal,
    chunks: &[Vec<u8>],
    module_hash: &[u8],
    sweeps: usize,
) -> Result<Value> {
    let probes: Vec<Value> = serde_json::from_slice(&fs::read(dir.join("residency-probes.json"))?)?;
    ensure!(!probes.is_empty(), "no residency update probes");
    let id = install(pic, store, chunks, module_hash)?;
    let initial = wasm_extent(pic, id)?;
    let mut observations = vec![json!({
        "completed_sweeps": 0, "committed_updates": 0,
        "wasm_memory_bytes": initial, "wasm_pages_64k": initial / 65_536,
    })];
    for sweep in 1..=sweeps {
        for probe in &probes {
            let method = probe["method"].as_str().context("residency method")?;
            let input = fs::read(dir.join(probe["input"].as_str().context("residency input")?))?;
            let reply = pic
                .update_call(id, Principal::anonymous(), method, input.clone())
                .map_err(|error| anyhow::anyhow!("residency sweep {sweep}, {method}: {error:?}"))?;
            ensure!(
                reply == input,
                "residency {method}: Candid echo changed bytes"
            );
        }
        let bytes = wasm_extent(pic, id)?;
        observations.push(json!({
            "completed_sweeps": sweep,
            "committed_updates": sweep * probes.len(),
            "wasm_memory_bytes": bytes,
            "wasm_pages_64k": bytes / 65_536,
            "growth_from_install_bytes": bytes - initial,
        }));
    }
    remove(pic, id)?;
    Ok(json!({
        "fresh_separate_canister": true,
        "module_hash_verified": true,
        "methods_per_sweep": probes.len(),
        "sweeps": sweeps,
        "all_exact_roundtrips": true,
        "observations": observations,
        "interpretation": "committed grown Wasm linear-memory extent from canister_status.memory_metrics.wasm_memory_size, in bytes and 64 KiB pages; includes codec/type state, allocator and fixture runtime; not live allocated bytes, header-cache-only bytes, OS pages or instruction costs",
    }))
}

fn measure(dir: &Path, samples: usize, residency_sweeps: usize) -> Result<Value> {
    let wasm = fs::read(dir.join("prepared.wasm"))?;
    let did = fs::read(dir.join("service.did"))?;
    cdk_rsx_wasm::check_candid(&wasm, &did)?;
    let probes: Vec<Value> = serde_json::from_slice(&fs::read(dir.join("query-probes.json"))?)?;
    ensure!(!probes.is_empty(), "no query probes to measure");
    let server = env::var_os("POCKET_IC_BIN").context("set POCKET_IC_BIN to the pinned server")?;
    let version = Command::new(&server).arg("--version").output()?;
    ensure!(version.status.success(), "PocketIC --version failed");
    let mut report = json!({
        "prepared_wasm_sha256": digest(&wasm),
        "prepared_wasm_bytes": wasm.len(),
        "service_did_sha256": digest(&did),
        "pocket_ic": {
            "version": String::from_utf8(version.stdout)?.trim(),
            "sha256": digest(&fs::read(server)?),
        },
        "instrumentation": {
            "counter": "ic0.performance_counter(0)",
            "units": "IC instruction counter delta, not host time or cycles",
            "decode_interval": "unchanged measurement::decode: immediately before cdk_rsx::decode_arguments(&bytes).unwrap() through immediately after",
            "encode_interval": "unchanged measurement::encode: immediately before cdk_rsx::encode_reply((value,)).unwrap() through immediately after; consumes the original echo value",
            "excluded": "argument copying, scratch counter writes, root access/application code, construction and encoding of the outer QueryCodecReport, and msg_reply",
            "counter_control": "adjacent performance_counter(0) delta before decode, reported without subtraction; timed intervals retain instrumentation overhead",
            "query_state_protocol": "fresh installation per method/payload; repeat queries from unchanged committed installation state; commit one matching ordinary update; repeat queries from that committed update state",
            "query_result_cache_avoidance": "unique deterministic 10-byte caller principal per query sample; same schedule across compared revisions; method and original argument bytes remain fixed",
            "scratch_state_check": "fresh queries each return sequence1; the matching update commits sequence1; subsequent queries each return sequence2",
            "original_reply_check": "the report contains normal encode_reply((value,)) bytes, checked byte-for-byte against the original request",
            "omissions": "does not measure complete query cost; no business mutation, upgrade, rollback or asynchronous calls",
        },
        "query_samples_per_phase": samples,
        "cases": [],
    });
    let pic = PocketIc::new();
    let store = pic.create_canister();
    pic.add_cycles(store, 100_000_000_000_000);
    let mut chunks = Vec::new();
    for chunk in wasm.chunks(1024 * 1024) {
        chunks.push(
            pic.upload_chunk(store, None, chunk.to_vec())
                .map_err(|error| anyhow::anyhow!("upload: {error:?}"))?,
        );
    }
    let module_hash = Sha256::digest(&wasm).to_vec();
    let mut cases = Vec::new();
    let mut caller_ordinal = 0u64;
    for probe in probes {
        let query = probe["query_method"].as_str().context("query method")?;
        let update = probe["update_method"]
            .as_str()
            .context("matching update method")?;
        let case = probe["case"].as_str().context("query case")?;
        let input = fs::read(dir.join(probe["input"].as_str().context("query input")?))?;
        ensure!(input.len() < 128 * 1024, "probe exceeds SDK envelope");
        let id = install(&pic, store, &chunks, &module_hash)?;
        let mut fresh = Vec::new();
        for sample in 0..samples {
            caller_ordinal += 1;
            fresh.push(measure_query(
                &pic,
                id,
                query_caller(caller_ordinal),
                query,
                &input,
                1,
                sample,
                "fresh_committed_state_query",
            )?);
        }
        let update_metrics = warming_update(&pic, id, update, &input)?;
        let mut after_update = Vec::new();
        for sample in 0..samples {
            caller_ordinal += 1;
            after_update.push(measure_query(
                &pic,
                id,
                query_caller(caller_ordinal),
                query,
                &input,
                2,
                sample,
                "query_after_matching_update",
            )?);
        }
        cases.push(json!({
            "query_method": query, "update_method": update, "case": case,
            "request_bytes": input.len(), "request_sha256": digest(&input),
            "fresh_install": true, "module_hash_verified": true,
            "fresh_queries": fresh, "matching_update": update_metrics,
            "queries_after_update": after_update,
        }));
        report["cases"] = json!(&cases);
        fs::write(
            dir.join("query-instructions.json"),
            serde_json::to_vec_pretty(&report)?,
        )?;
        println!(
            "{query}/{case}: {samples} fresh queries, one update, {samples} post-update queries passed"
        );
        remove(&pic, id)?;
    }
    if residency_sweeps != 0 {
        report["residency"] =
            residency_sweep(&pic, dir, store, &chunks, &module_hash, residency_sweeps)?;
    }
    Ok(report)
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    ensure!(
        (1..=3).contains(&args.len()),
        "usage: queries <measured-artifact-directory> [query-samples >= 3] [residency-sweeps >= 0]"
    );
    let samples = args
        .get(1)
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(3);
    let residency_sweeps = args
        .get(2)
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0);
    ensure!(
        samples >= 3,
        "at least three query samples per phase are required"
    );
    let dir = Path::new(&args[0]);
    let report =
        measure(dir, samples, residency_sweeps).context("PocketIC query codec measurement")?;
    fs::write(
        dir.join("query-instructions.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(())
}
