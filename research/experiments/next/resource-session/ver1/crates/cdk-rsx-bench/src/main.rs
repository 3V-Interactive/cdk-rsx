//! Reproducible native diagnostics. This binary does not emulate IC metering.
mod counting;

use cdk_rsx_store::collections::{
    blob::Blob,
    cell::Cell,
    map::Map,
    sequence::{Deque, HistoryRing},
    spatial::{RTree, Rect},
};
use cdk_rsx_store::storage::Stats;
use cdk_rsx_store::{OwnerId, Result, Store, StoreWrite, VecMemory};
use counting::{CountingMemory, Counts, Meter};
use std::{
    collections::BTreeMap,
    hint::black_box,
    io::Write,
    path::PathBuf,
    time::{Duration, Instant},
};

const OWNER: OwnerId = OwnerId(1);
const SEED: u64 = 0x1c_5eed_2026_1015;
type BenchStore = Store<CountingMemory<VecMemory>>;

#[derive(Clone, Copy, Debug)]
enum Backend {
    Store,
    Std,
}
impl Backend {
    fn label(self) -> &'static str {
        match self {
            // Measurement-series label; keep historical samples comparable.
            Self::Store => "kernel_vec_instrumented",
            Self::Std => "std_btreemap_nonpersistent",
        }
    }
}
#[derive(Clone, Copy, Debug)]
enum Workload {
    MapGet {
        entries: usize,
        maps: usize,
        batch: bool,
    },
    MapInsert {
        entries: usize,
        batch: bool,
    },
    MapReplace {
        entries: usize,
    },
    MapDelete {
        entries: usize,
    },
    HotControl {
        payload_bytes: usize,
    },
    DequeRoundTrip,
    RingPush,
    SpatialQuery,
    RetireChurn,
}
#[derive(Clone, Debug)]
struct Case {
    name: String,
    backend: Backend,
    workload: Workload,
    ops: usize,
}
#[derive(Debug)]
struct Sample {
    elapsed: Duration,
    counts: Counts,
    stats: Stats,
    checksum: u64,
}

fn fresh() -> (BenchStore, Meter) {
    let (memory, meter) = CountingMemory::new();
    (Store::format(memory).unwrap(), meter)
}
fn measured(
    store: &mut BenchStore,
    meter: &Meter,
    f: impl FnOnce(&mut BenchStore) -> Result<u64>,
) -> Sample {
    meter.reset();
    let started = Instant::now();
    let checksum = black_box(f(store).expect("measured workload must succeed"));
    let elapsed = started.elapsed();
    // Snapshot BEFORE stats, so reporting reads are outside operation counters.
    let counts = meter.snapshot();
    let stats = store.stats().expect("statistics must decode");
    Sample {
        elapsed,
        counts,
        stats,
        checksum,
    }
}
fn next_random(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}
fn keys(count: usize, bound: usize) -> Vec<u64> {
    let mut random = SEED;
    (0..count)
        .map(|_| next_random(&mut random) % bound as u64)
        .collect()
}
fn value(key: u64) -> u64 {
    key.wrapping_mul(17).wrapping_add(3)
}
fn populated_map(store: &mut BenchStore, entries: usize) -> Map<u64, u64> {
    let map = store.write(OWNER, |tx| Map::<u64, u64>::new(tx)).unwrap();
    // Bounded setup transactions are excluded from the measured operation.
    for start in (0..entries).step_by(128) {
        store
            .write(OWNER, |tx| {
                for key in start..(start + 128).min(entries) {
                    map.put(tx, key as u64, value(key as u64))?;
                }
                Ok(())
            })
            .unwrap();
    }
    map
}

fn churn_once(store: &mut BenchStore) -> Result<()> {
    let map = store.write(OWNER, |tx| {
        let map = Map::<u64, u64>::new(tx)?;
        for key in 0..8 {
            map.put(tx, key, value(key))?;
        }
        Ok(map)
    })?;
    store.write(OWNER, |tx| tx.retire(map.id()))?;
    loop {
        if store.write(OWNER, |tx| tx.reclaim_step(16))? == 0 {
            break;
        }
    }
    Ok(())
}

fn spatial_ids(store: &BenchStore, tree: RTree, query: Rect) -> Result<(Vec<u64>, usize)> {
    let mut cursor = None;
    let mut ids = Vec::new();
    let mut pages = 0;
    loop {
        let page = store.read(OWNER, |read| {
            tree.search_page(read, query, 4, 64, cursor.take())
        })?;
        ids.extend(page.entries.into_iter().map(|entry| entry.value));
        pages += 1;
        cursor = page.next;
        if cursor.is_none() {
            break;
        }
    }
    ids.sort_unstable();
    Ok((ids, pages))
}

fn store_run(case: &Case) -> Sample {
    let (mut store, meter) = fresh();
    match case.workload {
        Workload::MapGet {
            entries,
            maps,
            batch,
        } => {
            let total = entries * maps;
            let mut roots = Vec::with_capacity(maps);
            for index in 0..maps {
                let root = store.write(OWNER, |tx| Map::<u64, u64>::new(tx)).unwrap();
                for start in (0..entries).step_by(128) {
                    store
                        .write(OWNER, |tx| {
                            for local in start..(start + 128).min(entries) {
                                let global = (index * entries + local) as u64;
                                root.put(tx, local as u64, value(global))?;
                            }
                            Ok(())
                        })
                        .unwrap();
                }
                roots.push(root);
            }
            let trace = keys(case.ops, total.max(1));
            let expected = if total == 0 {
                0
            } else {
                trace.iter().map(|&key| value(key)).sum::<u64>()
            };
            let sample = measured(&mut store, &meter, |store| {
                let mut sum = 0;
                if batch {
                    sum = store.read(OWNER, |read| {
                        let mut sum = 0;
                        for &key in &trace {
                            let root = roots[(key as usize).checked_div(entries).unwrap_or(0)];
                            let local = if entries == 0 {
                                key
                            } else {
                                key % entries as u64
                            };
                            let found = root.get(read, &local)?;
                            if entries == 0 {
                                assert_eq!(found, None);
                            }
                            sum += found.unwrap_or(0);
                        }
                        Ok(sum)
                    })?;
                } else {
                    for &key in &trace {
                        let root = roots[(key as usize).checked_div(entries).unwrap_or(0)];
                        let local = if entries == 0 {
                            key
                        } else {
                            key % entries as u64
                        };
                        let found = store.read(OWNER, |read| root.get(read, &local))?;
                        if entries == 0 {
                            assert_eq!(found, None);
                        }
                        sum += found.unwrap_or(0);
                    }
                }
                Ok(sum)
            });
            assert_eq!(sample.checksum, expected);
            assert_eq!(sample.counts.writes, 0, "reads must not mutate backing");
            sample
        }
        Workload::MapInsert { entries, batch } => {
            let map = store.write(OWNER, |tx| Map::<u64, u64>::new(tx)).unwrap();
            let sample = measured(&mut store, &meter, |store| {
                if batch {
                    for start in (0..entries).step_by(128) {
                        store.write(OWNER, |tx| {
                            for key in start..(start + 128).min(entries) {
                                map.put(tx, key as u64, value(key as u64))?;
                            }
                            Ok(())
                        })?;
                    }
                } else {
                    for key in 0..entries {
                        store.write(OWNER, |tx| map.put(tx, key as u64, value(key as u64)))?;
                    }
                }
                Ok(entries as u64)
            });
            assert_eq!(store.read(OWNER, |r| map.len(r)).unwrap(), entries as u64);
            for key in keys(32, entries) {
                assert_eq!(
                    store.read(OWNER, |r| map.get(r, &key)).unwrap(),
                    Some(value(key))
                );
            }
            sample
        }
        Workload::MapReplace { entries } => {
            let map = populated_map(&mut store, entries);
            let trace = keys(case.ops, entries);
            let sample = measured(&mut store, &meter, |store| {
                for (i, key) in trace.iter().enumerate() {
                    store.write(OWNER, |tx| map.put(tx, *key, i as u64))?;
                }
                Ok(case.ops as u64)
            });
            let mut expected = BTreeMap::new();
            for (i, key) in trace.iter().enumerate() {
                expected.insert(*key, i as u64);
            }
            for (key, expected) in expected {
                assert_eq!(
                    store.read(OWNER, |r| map.get(r, &key)).unwrap(),
                    Some(expected)
                );
            }
            assert_eq!(store.read(OWNER, |r| map.len(r)).unwrap(), entries as u64);
            sample
        }
        Workload::MapDelete { entries } => {
            let map = populated_map(&mut store, entries);
            let sample = measured(&mut store, &meter, |store| {
                let mut removed = 0;
                for key in 0..entries {
                    let old = store.write(OWNER, |tx| map.remove(tx, &(key as u64)))?;
                    assert!(old);
                    removed += value(key as u64);
                }
                Ok(removed)
            });
            assert_eq!(store.read(OWNER, |r| map.len(r)).unwrap(), 0);
            sample
        }
        Workload::HotControl { payload_bytes } => {
            let payload = vec![0xa5; payload_bytes];
            let root = store
                .write(OWNER, |tx| {
                    let blob = Blob::from_bytes(tx, &payload, 16_384)?;
                    let control = Cell::new(tx, 0_u64)?;
                    let root = Map::<u64, (Cell<u64>, Blob)>::new(tx)?;
                    root.put(tx, 7, (control, blob))?;
                    Ok(root)
                })
                .unwrap();
            let sample = measured(&mut store, &meter, |store| {
                let mut sum = 0;
                for index in 1..=case.ops {
                    store.write(OWNER, |tx| {
                        let (control, _) = root.get(tx, &7)?.expect("nested handles");
                        control.set(tx, index as u64)
                    })?;
                    sum += index as u64;
                }
                Ok(sum)
            });
            store
                .read(OWNER, |read| {
                    let (control, blob) = root.get(read, &7)?.unwrap();
                    assert_eq!(control.get(read)?, case.ops as u64);
                    assert_eq!(blob.len(read)?, payload_bytes as u64);
                    let mut tail = [0; 16];
                    assert_eq!(
                        blob.read_range(read, (payload_bytes - 16) as u64, &mut tail)?,
                        16
                    );
                    assert_eq!(tail, [0xa5; 16]);
                    Ok(())
                })
                .unwrap();
            sample
        }
        Workload::DequeRoundTrip => {
            let queue = store.write(OWNER, |tx| Deque::<u64>::new(tx)).unwrap();
            let items = case.ops / 2;
            let sample = measured(&mut store, &meter, |store| {
                for item in 0..items {
                    store.write(OWNER, |tx| queue.push_back(tx, item as u64))?;
                }
                let mut sum = 0;
                for item in 0..items {
                    let got = store
                        .write(OWNER, |tx| queue.pop_front(tx))?
                        .expect("queued value");
                    assert_eq!(got, item as u64);
                    sum += got;
                }
                Ok(sum)
            });
            assert_eq!(store.read(OWNER, |r| queue.len(r)).unwrap(), 0);
            sample
        }
        Workload::RingPush => {
            let ring = store
                .write(OWNER, |tx| HistoryRing::<u64>::new(tx, 128))
                .unwrap();
            let sample = measured(&mut store, &meter, |store| {
                let mut sum = 0;
                for item in 0..case.ops {
                    sum += store.write(OWNER, |tx| ring.push(tx, item as u64))?;
                }
                Ok(sum)
            });
            store
                .read(OWNER, |read| {
                    assert_eq!(ring.len(read)?, 128);
                    assert_eq!(ring.get(read, 0)?, None);
                    assert_eq!(
                        ring.get(read, case.ops as u64 - 1)?,
                        Some(case.ops as u64 - 1)
                    );
                    Ok(())
                })
                .unwrap();
            sample
        }
        Workload::SpatialQuery => {
            let tree = store.write(OWNER, |tx| RTree::create(tx)).unwrap();
            let rectangles: Vec<_> = (0..1_024).map(|i| Rect::point(i % 32, i / 32)).collect();
            for (value, rect) in rectangles.iter().enumerate() {
                store
                    .write(OWNER, |tx| tree.insert(tx, *rect, value as u64))
                    .unwrap();
            }
            let trace: Vec<_> = keys(case.ops, 28)
                .into_iter()
                .map(|v| Rect::new(v as i64, v as i64, v as i64 + 3, v as i64 + 3).unwrap())
                .collect();
            let expected = trace
                .iter()
                .map(|query| {
                    rectangles
                        .iter()
                        .enumerate()
                        .filter(|(_, rect)| rect.intersects(*query))
                        .map(|(i, _)| i as u64 + 1)
                        .sum::<u64>()
                })
                .sum::<u64>();
            let sample = measured(&mut store, &meter, |store| {
                let mut sum = 0;
                for query in &trace {
                    let mut cursor = None;
                    loop {
                        let page = store.read(OWNER, |read| {
                            tree.search_page(read, *query, 4, 64, cursor.take())
                        })?;
                        for entry in page.entries {
                            sum += entry.value + 1;
                        }
                        cursor = page.next;
                        if cursor.is_none() {
                            break;
                        }
                    }
                }
                Ok(sum)
            });
            assert_eq!(sample.checksum, expected);
            assert_eq!(sample.counts.writes, 0);
            // Verify exact per-query membership outside timing; an aggregate sum
            // alone could hide equal-sum omissions and duplicates.
            for query in &trace {
                let (actual, pages) = spatial_ids(&store, tree, *query).unwrap();
                let expected: Vec<_> = rectangles
                    .iter()
                    .enumerate()
                    .filter(|(_, rect)| rect.intersects(*query))
                    .map(|(index, _)| index as u64)
                    .collect();
                assert_eq!(actual, expected);
                assert!(pages > 1, "result budget must exercise cursor continuation");
            }
            sample
        }
        Workload::RetireChurn => {
            churn_once(&mut store).unwrap();
            let baseline = store.stats().unwrap();
            let sample = measured(&mut store, &meter, |store| {
                for _ in 0..case.ops {
                    churn_once(store)?;
                }
                Ok(case.ops as u64)
            });
            assert_eq!(sample.stats.live_resources, 0);
            assert_eq!(sample.stats.retired_resources, 0);
            assert_eq!(
                sample.stats.descriptor_pages, 1,
                "bounded live churn must reuse descriptors"
            );
            assert_eq!(sample.stats.allocated_blocks, baseline.allocated_blocks);
            assert_eq!(sample.stats.allocated_bytes, baseline.allocated_bytes);
            assert_eq!(sample.stats.allocation_groups, baseline.allocation_groups);
            assert_eq!(
                sample.stats.group_reserved_bytes,
                baseline.group_reserved_bytes
            );
            assert_eq!(sample.stats.logical_bytes, baseline.logical_bytes);
            assert_eq!(sample.stats.physical_bytes, baseline.physical_bytes);
            assert_eq!(sample.counts.growths, 0, "warmed churn must reuse storage");
            sample
        }
    }
}

fn std_run(case: &Case) -> Sample {
    let mut map: BTreeMap<u64, u64> = BTreeMap::new();
    match case.workload {
        Workload::MapGet { entries, maps, .. } => {
            assert_eq!(maps, 1);
            for key in 0..entries as u64 {
                map.insert(key, value(key));
            }
        }
        Workload::MapReplace { entries } | Workload::MapDelete { entries } => {
            for key in 0..entries as u64 {
                map.insert(key, value(key));
            }
        }
        Workload::MapInsert { .. } => {}
        _ => unreachable!("only map operations have a std baseline"),
    }
    let trace = match case.workload {
        Workload::MapGet {
            entries, maps: 1, ..
        }
        | Workload::MapReplace { entries } => keys(case.ops, entries.max(1)),
        _ => Vec::new(),
    };
    let started = Instant::now();
    let checksum = match case.workload {
        Workload::MapGet { .. } => trace
            .iter()
            .map(|key| *black_box(map.get(black_box(key))).unwrap_or(&0))
            .sum(),
        Workload::MapInsert { entries, .. } => {
            for key in 0..entries as u64 {
                black_box(map.insert(key, value(key)));
            }
            entries as u64
        }
        Workload::MapReplace { .. } => {
            for (i, key) in trace.iter().enumerate() {
                black_box(map.insert(*key, i as u64));
            }
            case.ops as u64
        }
        Workload::MapDelete { entries } => {
            let mut sum = 0;
            for key in 0..entries as u64 {
                sum += black_box(map.remove(&key)).unwrap();
            }
            sum
        }
        _ => unreachable!(),
    };
    let elapsed = started.elapsed();
    black_box(&map);
    Sample {
        elapsed,
        counts: Counts::default(),
        stats: Stats::default(),
        checksum: black_box(checksum),
    }
}
fn run(case: &Case) -> Sample {
    match case.backend {
        Backend::Store => store_run(case),
        Backend::Std => std_run(case),
    }
}

fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    for entries in [0, 1, 4, 16, 32, 1_024, 10_000] {
        for backend in [Backend::Store, Backend::Std] {
            cases.push(Case {
                name: format!("map_get_{entries}"),
                backend,
                workload: Workload::MapGet {
                    entries,
                    maps: 1,
                    batch: false,
                },
                ops: 20_000,
            });
        }
    }
    for backend in [Backend::Store, Backend::Std] {
        for batch in [false, true] {
            if batch && matches!(backend, Backend::Std) {
                continue;
            }
            cases.push(Case {
                name: format!(
                    "map_insert_1024_{}",
                    if batch { "batch128" } else { "per_tx" }
                ),
                backend,
                workload: Workload::MapInsert {
                    entries: 1_024,
                    batch,
                },
                ops: 1_024,
            });
        }
        cases.push(Case {
            name: "map_replace_1024".into(),
            backend,
            workload: Workload::MapReplace { entries: 1_024 },
            ops: 1_024,
        });
        cases.push(Case {
            name: "map_delete_1024".into(),
            backend,
            workload: Workload::MapDelete { entries: 1_024 },
            ops: 1_024,
        });
    }
    for maps in [100, 1_000] {
        cases.push(Case {
            name: format!("many_maps_get_{maps}x8"),
            backend: Backend::Store,
            workload: Workload::MapGet {
                entries: 8,
                maps,
                batch: false,
            },
            ops: 20_000,
        });
        cases.push(Case {
            name: format!("one_map_get_{}", maps * 8),
            backend: Backend::Store,
            workload: Workload::MapGet {
                entries: maps * 8,
                maps: 1,
                batch: false,
            },
            ops: 20_000,
        });
    }
    cases.push(Case {
        name: "map_get_1024_same_view".into(),
        backend: Backend::Store,
        workload: Workload::MapGet {
            entries: 1_024,
            maps: 1,
            batch: true,
        },
        ops: 20_000,
    });
    for payload_bytes in [1_024, 1_048_576] {
        cases.push(Case {
            name: format!("nested_control_blob_{payload_bytes}"),
            backend: Backend::Store,
            workload: Workload::HotControl { payload_bytes },
            ops: 512,
        });
    }
    cases.extend([
        Case {
            name: "deque_push_pop_1024".into(),
            backend: Backend::Store,
            workload: Workload::DequeRoundTrip,
            ops: 2_048,
        },
        Case {
            name: "ring_push_1024_capacity128".into(),
            backend: Backend::Store,
            workload: Workload::RingPush,
            ops: 1_024,
        },
        Case {
            name: "rtree_query_1024_points".into(),
            backend: Backend::Store,
            workload: Workload::SpatialQuery,
            ops: 256,
        },
        Case {
            name: "map_create_retire_reclaim_256".into(),
            backend: Backend::Store,
            workload: Workload::RetireChurn,
            ops: 256,
        },
    ]);
    cases
}
fn dimensions(case: &Case) -> (usize, usize) {
    match case.workload {
        Workload::MapGet { entries, maps, .. } => (entries, maps),
        Workload::MapInsert { entries, .. }
        | Workload::MapReplace { entries }
        | Workload::MapDelete { entries } => (entries, 1),
        Workload::HotControl { .. } => (1, 1),
        _ => (0, 0),
    }
}
fn write_sample(
    file: &mut impl Write,
    case: &Case,
    index: usize,
    sample: &Sample,
) -> std::io::Result<()> {
    let (entries, maps) = dimensions(case);
    writeln!(
        file,
        "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        case.name,
        case.backend.label(),
        entries,
        maps,
        case.ops,
        index,
        sample.elapsed.as_nanos(),
        sample.counts.reads,
        sample.counts.read_bytes,
        sample.counts.writes,
        sample.counts.write_bytes,
        sample.counts.growths,
        sample.counts.grown_bytes,
        sample.stats.logical_bytes,
        sample.stats.physical_bytes,
        sample.stats.allocated_bytes,
        sample.stats.allocated_blocks,
        sample.stats.descriptor_pages,
        sample.stats.live_resources,
        sample.checksum,
        sample.stats.allocation_groups,
        sample.stats.group_reserved_bytes
    )
}
fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let center = values.len() / 2;
    if values.len().is_multiple_of(2) {
        (values[center - 1] + values[center]) / 2.0
    } else {
        values[center]
    }
}
fn command_output(command: &str, args: &[&str]) -> String {
    std::process::Command::new(command)
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_else(|_| "unavailable".into())
}
fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut samples = 5;
    let mut warmups = 1;
    let mut filter = String::new();
    let mut output = PathBuf::from("benchmarks/results/native");
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--samples" => {
                samples = args
                    .next()
                    .ok_or("missing --samples value")?
                    .parse::<usize>()?
            }
            "--warmups" => {
                warmups = args
                    .next()
                    .ok_or("missing --warmups value")?
                    .parse::<usize>()?
            }
            "--filter" => filter = args.next().ok_or("missing --filter value")?,
            "--out" => output = PathBuf::from(args.next().ok_or("missing --out value")?),
            "--help" => {
                println!(
                    "cdk-rsx-bench [--samples 5] [--warmups 1] [--filter substring] [--out benchmarks/results/native]"
                );
                return Ok(());
            }
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }
    if samples == 0 {
        return Err("--samples must be positive".into());
    }
    let cases: Vec<_> = cases()
        .into_iter()
        .filter(|case| case.name.contains(&filter))
        .collect();
    if cases.is_empty() {
        return Err("filter matched no workloads".into());
    }
    std::fs::create_dir_all(&output)?;
    let mut raw = std::io::BufWriter::new(std::fs::File::create(output.join("samples.csv"))?);
    writeln!(
        raw,
        "workload,backend,entries_per_map,map_count,operations,sample,total_ns,read_calls,read_bytes,write_calls,write_bytes,growth_calls,grown_bytes,logical_bytes,physical_bytes,allocated_bytes,allocated_blocks,descriptor_pages,live_resources,checksum,allocation_groups,group_reserved_bytes"
    )?;
    let mut summary = std::io::BufWriter::new(std::fs::File::create(output.join("summary.csv"))?);
    writeln!(
        summary,
        "workload,backend,operations,samples,median_ns_per_op,min_ns_per_op,max_ns_per_op,median_read_calls_per_op,median_read_bytes_per_op,median_write_calls_per_op,median_write_bytes_per_op,logical_bytes,physical_bytes,allocated_bytes,descriptor_pages,checksum,allocation_groups,group_reserved_bytes"
    )?;
    let timestamp = command_output("date", &["-u", "+%Y-%m-%dT%H:%M:%SZ"]);
    let compiler = command_output("rustc", &["-Vv"]);
    let host = command_output("uname", &["-srm"]);
    let cpu = std::fs::read_to_string("/proc/cpuinfo")
        .unwrap_or_default()
        .lines()
        .find(|line| line.starts_with("model name"))
        .unwrap_or("unavailable")
        .to_owned();
    let build_environment: String = [
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "RUSTC",
        "RUSTC_WRAPPER",
        "RUSTC_WORKSPACE_WRAPPER",
        "CARGO_BUILD_TARGET",
        "CARGO_PROFILE_RELEASE_OPT_LEVEL",
        "CARGO_PROFILE_RELEASE_LTO",
        "CARGO_PROFILE_RELEASE_CODEGEN_UNITS",
    ]
    .iter()
    .map(|key| format!("- {key}: {:?}\n", std::env::var_os(key)))
    .collect();
    let executable = std::env::current_exe()?;
    let executable_hash = command_output(
        "sha256sum",
        &[executable.to_str().ok_or("non UTF-8 executable path")?],
    );
    let assertions = cfg!(debug_assertions);
    let metadata = format!(
        "# Native benchmark environment\n\n- Started UTC: {timestamp}\n- Host: {host}\n- CPU: {cpu}\n- Requested profile: release; workspace LTO thin, codegen-units 1\n- Actual binary debug assertions: {assertions}\n- Executable SHA-256: `{executable_hash}`\n- Instrumentation: CountingMemory<VecMemory>; successful backing reads/writes/growth\n- Seed: {SEED:#x}\n- Warmups per workload: {warmups}\n- Measured fresh-state samples per workload: {samples}\n- Filter: `{filter}`\n- IC replica: none; these are native diagnostic measurements\n- Timing includes byte-operation counters and scoped storage operations\n- Setup, verification and stats reporting are outside timed ranges\n- Checksums/assertions inside selected loops are included in their timing\n\n```text\n{compiler}\n```\n\n## Build environment\n\n{build_environment}"
    );
    std::fs::write(output.join("environment.md"), metadata)?;
    for case in cases {
        eprintln!("{} [{}]", case.name, case.backend.label());
        for _ in 0..warmups {
            black_box(run(&case));
        }
        let mut results = Vec::with_capacity(samples);
        for index in 0..samples {
            let sample = run(&case);
            if let Some(first) = results.first() {
                let first: &Sample = first;
                assert_eq!(
                    sample.checksum, first.checksum,
                    "repeated samples must produce the same logical result"
                );
                assert_eq!(
                    sample.counts, first.counts,
                    "identical traces must have reproducible byte access counts"
                );
            }
            write_sample(&mut raw, &case, index, &sample)?;
            raw.flush()?;
            results.push(sample);
        }
        let per_op = |f: fn(&Sample) -> f64| {
            median(results.iter().map(|s| f(s) / case.ops as f64).collect())
        };
        let times: Vec<f64> = results
            .iter()
            .map(|s| s.elapsed.as_nanos() as f64 / case.ops as f64)
            .collect();
        let last = results.last().unwrap();
        writeln!(
            summary,
            "{},{},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{},{},{},{},{},{},{}",
            case.name,
            case.backend.label(),
            case.ops,
            samples,
            median(times.clone()),
            times.iter().copied().fold(f64::INFINITY, f64::min),
            times.iter().copied().fold(0.0, f64::max),
            per_op(|s| s.counts.reads as f64),
            per_op(|s| s.counts.read_bytes as f64),
            per_op(|s| s.counts.writes as f64),
            per_op(|s| s.counts.write_bytes as f64),
            last.stats.logical_bytes,
            last.stats.physical_bytes,
            last.stats.allocated_bytes,
            last.stats.descriptor_pages,
            last.checksum,
            last.stats.allocation_groups,
            last.stats.group_reserved_bytes
        )?;
        summary.flush()?;
    }
    println!("Wrote {}", output.display());
    Ok(())
}
