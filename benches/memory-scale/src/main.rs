mod probe;
use anyhow::{Result, ensure};
use ic_principal::Principal;
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::PathBuf, time::Instant};

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    let (value, remaining) = postcard::take_from_bytes(bytes)?;
    ensure!(remaining.is_empty(), "trailing bytes in raw probe reply");
    Ok(value)
}
fn call<A: Serialize>(
    pic: &PocketIc,
    cid: Principal,
    method: &str,
    args: A,
    query: bool,
) -> Vec<u8> {
    let args = postcard::to_allocvec(&args).unwrap();
    let result = if query {
        pic.query_call(cid, Principal::anonymous(), method, args)
    } else {
        pic.update_call(cid, Principal::anonymous(), method, args)
    };
    result.unwrap_or_else(|e| panic!("{method}: {e:?}"))
}
fn stats(pic: &PocketIc, cid: Principal) -> [u64; 11] {
    let bytes = call(pic, cid, "stats", (), true);
    let (a, b, c, d, e, f, g, h, i, j, k): (u64, u64, u64, u64, u64, u64, u64, u64, u64, u64, u64) =
        decode(&bytes).unwrap();
    [a, b, c, d, e, f, g, h, i, j, k]
}
fn sample(bytes: &[u8]) -> (u64, u64, u64) {
    decode(bytes).unwrap()
}
fn selected(op: u64, index: u64, words: u64) -> Vec<u64> {
    match op {
        0 => vec![],
        1 | 5 => vec![index],
        2 | 6 => vec![index; 32],
        3 | 7 => (index..index + 32).collect(),
        4 | 8 => (0..32).map(|i| i * (words - 1) / 31).collect(),
        9 => (index..index + 131072).collect(),
        _ => unreachable!(),
    }
}
fn expected(indices: &[u64], written: &BTreeSet<u64>) -> u64 {
    indices.iter().fold(0u64, |s, k| {
        s.wrapping_add(if written.contains(k) {
            2
        } else {
            probe::INITIAL
        })
    })
}
fn inspect(pic: &PocketIc, cid: Principal, index: u64, want: u64) {
    let (got, _, _) = sample(&call(pic, cid, "inspect", (1u64, index), true));
    assert_eq!(got, want, "word {index}");
}
fn memory(pic: &PocketIc, cid: Principal) -> Value {
    let s = pic.canister_status(cid, None).unwrap();
    json!({"main_bytes":s.memory_metrics.wasm_memory_size.0.to_string(),
        "stable_bytes":s.memory_metrics.stable_memory_size.0.to_string(),
        "configured_wasm_memory_limit":s.settings.wasm_memory_limit.0.to_string()})
}
fn interval(
    pic: &PocketIc,
    cid: Principal,
    words: u64,
    trial: u32,
    label: &str,
    requests: &[(u64, u64)],
    written: &mut BTreeSet<u64>,
) -> Value {
    let before = stats(pic, cid);
    let empty = call(pic, cid, "noop", (), false);
    decode::<()>(&empty).unwrap();
    let mut rows = Vec::new();
    let mut touched = BTreeSet::new();
    let mut write_indices = BTreeSet::new();
    let start = Instant::now();
    for &(op, index) in requests {
        let indices = selected(op, index, words);
        for &key in &indices {
            touched.insert((probe::PAGE + key * 8) / probe::PAGE);
        }
        if (5..=8).contains(&op) {
            written.extend(&indices);
            write_indices.extend(&indices);
        }
        let want = expected(&indices, written);
        let (got, begin, end) = sample(&call(pic, cid, "measure", (op, index), false));
        assert_eq!(got, want, "{label} opcode{op} index{index}");
        assert!(end >= begin);
        rows.push(json!({"opcode":op,"index":index,"operations":indices.len(),"checksum":got,"start":begin,"end":end,"body_instructions":end-begin}));
    }
    let elapsed = start.elapsed().as_millis();
    let after = stats(pic, cid);
    assert_eq!(before[..5], after[..5]);
    assert_eq!(after[6] - before[6], requests.len() as u64);
    assert_eq!(after[9] - before[9], 1);
    assert_eq!(after[8] - before[8], after[10]);
    if requests.len() == 1 {
        assert_eq!(after[5] - before[5], after[7]);
    }
    for key in write_indices {
        inspect(pic, cid, key, 2);
    }
    assert_eq!(
        after,
        stats(pic, cid),
        "query observer updates must be discarded"
    );
    json!({"trial":trial,"case":label,"calls":rows,"measure_count":after[6]-before[6],
        "whole_instructions_sum":after[5]-before[5],"whole_instructions_last":after[7],
        "noop_instructions":after[10],"observer_before":before,"observer_after":after,
        "payload_regions_64k_in_interval":touched.len(),"scratch_regions_per_call":1,
        "host_elapsed_ms":elapsed,"oracle":"all returned checksums exact; every distinct written word queried after interval"})
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    ensure!(
        args.len() == 3,
        "usage: ic-main-memory-scale PAYLOAD_MIB OUTPUT_DIR"
    );
    let mib = args[1].parse::<u64>()?;
    ensure!([100, 500, 2048].contains(&mib), "choose100,500,2048MiB");
    let n = mib * 1024 * 1024;
    let words = n / 8;
    let archive = PathBuf::from(&args[2]);
    fs::create_dir_all(&archive)?;
    ensure!(
        !archive.join("result.json").exists(),
        "output already completed"
    );
    let server = PathBuf::from(std::env::var_os("POCKET_IC_BIN").expect("POCKET_IC_BIN"));
    let wasm = probe::wasm();
    fs::write(archive.join("probe.wasm"), &wasm)?;
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server.clone())
        .build();
    assert!(!pic.auto_progress_enabled());
    let cid = pic.create_canister();
    pic.add_cycles(cid, 10_000_000_000_000_000u128);
    pic.install_canister(cid, wasm.clone(), postcard::to_allocvec(&())?, None);
    let initial = memory(&pic, cid);
    let started = Instant::now();
    call(&pic, cid, "configure", (n,), false);
    let configured_time = started.elapsed().as_millis();
    let configured = stats(&pic, cid);
    assert_eq!(configured[0], n);
    assert_eq!(configured[1], 0);
    assert_eq!(configured[3], 1);
    let grown = memory(&pic, cid);
    assert_eq!(grown["main_bytes"], (n + probe::PAGE).to_string());
    let mut chunks = Vec::new();
    let mut offset = 0;
    let started = Instant::now();
    while offset < n {
        let len = (n - offset).min(probe::CHUNK);
        let done: u64 = decode(&call(&pic, cid, "populate", (), false))?;
        assert_eq!(done, offset + len);
        chunks.push(json!({"payload_offset":offset,"bytes":len,"prepared_after":done}));
        offset = done;
        if chunks.len() % 16 == 0 || offset == n {
            eprintln!("{mib}MiB populated {}MiB/{}MiB", offset / 1024 / 1024, mib);
        }
    }
    let population_ms = started.elapsed().as_millis();
    let populated = stats(&pic, cid);
    assert_eq!(populated[1], n);
    assert_eq!(populated[3] - configured[3], chunks.len() as u64);
    let mut verified = BTreeSet::new();
    for chunk in &chunks {
        let from = chunk["payload_offset"].as_u64().unwrap() / 8;
        let to = (chunk["prepared_after"].as_u64().unwrap() / 8) - 1;
        for key in [from, to] {
            inspect(&pic, cid, key, probe::INITIAL);
            verified.insert(key);
        }
    }
    for key in selected(4, 0, words) {
        inspect(&pic, cid, key, probe::INITIAL);
        verified.insert(key);
    }
    assert_eq!(populated, stats(&pic, cid));
    let before_memory = memory(&pic, cid);
    assert_eq!(grown, before_memory);
    fs::write(
        archive.join("population.json"),
        serde_json::to_vec_pretty(&json!({
            "payload_bytes":n,"fill_byte":1,"fill_chunk_limit":probe::CHUNK,"chunks":chunks,
            "sampled_nonzero_words":verified,"configured":configured,"populated":populated,
            "configure_whole_instructions":configured[2],"populate_whole_instructions":populated[2]-configured[2],
            "configure_host_ms":configured_time,"populate_host_ms":population_ms,"memory":before_memory
        }))?,
    )?;
    eprintln!("{mib}MiB initialization verified; measuring");
    let mut written = BTreeSet::new();
    let mut rows = Vec::new();
    let cases = [
        ("no_payload", 0),
        ("read_one", 1),
        ("read_same32", 2),
        ("read_near32", 3),
        ("read_far32", 4),
        ("read_1MiB", 9),
        ("write_one", 5),
        ("write_same32", 6),
        ("write_near32", 7),
        ("write_far32", 8),
    ];
    for trial in 1..=3 {
        for (label, op) in cases {
            let index = if op == 9 { 0 } else { words / 2 };
            rows.push(interval(
                &pic,
                cid,
                words,
                trial,
                label,
                &[(op, index)],
                &mut written,
            ));
        }
        for (label, op) in [("read_far32_separate", 1), ("write_far32_separate", 5)] {
            let requests: Vec<_> = selected(4, 0, words)
                .into_iter()
                .map(|key| (op, key))
                .collect();
            rows.push(interval(
                &pic,
                cid,
                words,
                trial,
                label,
                &requests,
                &mut written,
            ));
        }
        eprintln!("{mib}MiB trial{trial}/3 passed");
    }
    let after_memory = memory(&pic, cid);
    assert_eq!(before_memory, after_memory);
    let result = json!({"status":"passed","payload_bytes":n,"payload_mib":mib,"initial_memory":initial,
        "memory_before":before_memory,"memory_after":after_memory,"measurements":rows,
        "wasm_bytes":wasm.len(),"wasm_sha256":sha(&wasm),"pocketic_server":server,"pocketic_server_sha256":sha(&fs::read(&server)?),
        "rust_sources_sha256":[sha(include_bytes!("main.rs")),sha(include_bytes!("probe.rs"))],
        "metric":"raw wasm64 main-memory diagnostic; body counter excludes argument/reply handling; whole counter follows reply, including tiny global observer/precharged-tail overhead; not Rust heap or normal SDK endpoint",
        "population":"memory grown once, then every payload byte set nonzero by prior committed <=16MiB fills; counts and complete nonoverlapping coverage checked; first/last of every chunk plus32spaced words verified",
        "sequence":"one untimed no-op before each interval; no query/status/snapshot between32updates; observers outsideinterval; no snapshots; three trials and persistent-write oracles",
        "regions":"predicted64KiB payload address coverage, not faulttelemetry; scratch page0 separate; no main-memory growth during measuredcalls"
    });
    fs::write(
        archive.join("result.json"),
        serde_json::to_vec_pretty(&result)?,
    )?;
    pic.stop_canister(cid, None).unwrap();
    pic.delete_canister(cid, None).unwrap();
    drop(pic);
    eprintln!("{mib}MiB complete; canister and PocketICinstance deleted");
    Ok(())
}
