//! Focused native routing diagnostics for two physical stores in one store.
//! Counts cover requested backing bytes, including allocator and ownership access;
//! elapsed time includes instrumentation and is not an IC instruction estimate.
#[path = "../counting.rs"]
mod counting;

use cdk_rsx_store::collections::{cell::Cell, map::Map};
use cdk_rsx_store::module::Module;
use cdk_rsx_store::{
    HybridMemory, Persistent, Result, Storage, Store, StoreRead, StoreWrite, VecMemory,
};
use counting::{CountingMemory, Counts, Meter};
use std::{collections::BTreeSet, hint::black_box, path::PathBuf, time::Instant};

type BenchStore = Store<HybridMemory<CountingMemory<VecMemory>, CountingMemory<VecMemory>>>;
const SEED: u64 = 0x6879_6272_6964_2026;

#[derive(Persistent)]
struct Root {
    retained: Map<u64, u64>,
    stable: Map<u64, u64>,
    stable_children: Map<u64, Cell<u64>>,
    retained_children: Map<u64, Cell<u64>>,
}
impl cdk_rsx_store::MemoryContract for Root {
    const VERSION: u32 = 1;
}

fn value(key: u64) -> u64 {
    key * 17 + 3
}

fn setup(entries: usize) -> Result<(BenchStore, Meter, Meter)> {
    let (retained, retained_meter) = CountingMemory::new();
    let (stable, stable_meter) = CountingMemory::new();
    let mut store = Store::format(HybridMemory::new(retained, stable))?;
    let root = Module::create(&mut store, |tx| {
        let retained = Map::new(tx)?;
        let stable = tx.with_storage(Storage::Stable, Map::new)?;
        let retained_cell = Cell::new(tx, 41_u64)?;
        let stable_cell = tx.with_storage(Storage::Stable, |tx| Cell::new(tx, 42_u64))?;
        let stable_children = Map::new(tx)?;
        let retained_children = tx.with_storage(Storage::Stable, Map::new)?;
        stable_children.put(tx, 1, stable_cell)?;
        retained_children.put(tx, 2, retained_cell)?;
        Ok(Root {
            retained,
            stable,
            stable_children,
            retained_children,
        })
    })?;
    // Alternate writes between the maps; setup is not part of measurements.
    for start in (0..entries).step_by(32) {
        root.update(&mut store, |tx, root| {
            for key in start..(start + 32).min(entries) {
                root.retained.put(tx, key as u64, value(key as u64))?;
                root.stable.put(tx, key as u64, value(key as u64))?;
            }
            Ok(())
        })?;
    }
    Ok((store, retained_meter, stable_meter))
}

fn verify_cross_store_handles(store: &BenchStore, root: Module<Root>, added: u64) -> Result<()> {
    root.read(store, |read, root| {
        assert_eq!(read.storage(root.retained.id())?, Storage::Retained);
        assert_eq!(read.storage(root.stable.id())?, Storage::Stable);
        assert_eq!(read.storage(root.stable_children.id())?, Storage::Retained);
        assert_eq!(read.storage(root.retained_children.id())?, Storage::Stable);
        let stable_child = root.stable_children.get(read, &1)?.unwrap();
        assert_eq!(read.storage(stable_child.resource())?, Storage::Stable);
        assert_eq!(stable_child.get(read)?, 42 + added);
        assert_eq!(read.inbound_refs(stable_child.resource())?, 1);
        let retained_child = root.retained_children.get(read, &2)?.unwrap();
        assert_eq!(read.storage(retained_child.resource())?, Storage::Retained);
        assert_eq!(retained_child.get(read)?, 41 + added);
        assert_eq!(read.inbound_refs(retained_child.resource())?, 1);
        Ok(())
    })
}

fn keys(operations: usize, entries: usize) -> Vec<u64> {
    let mut seed = SEED;
    (0..operations)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % entries as u64
        })
        .collect()
}

fn counts_csv(counts: Counts) -> String {
    format!(
        "{},{},{},{},{},{}",
        counts.reads,
        counts.read_bytes,
        counts.writes,
        counts.write_bytes,
        counts.growths,
        counts.grown_bytes
    )
}

fn run(entries: usize, operations: usize) -> Result<(String, String)> {
    let (store, retained_meter, stable_meter) = setup(entries)?;
    // Both stores are reopened together. Identity binding reads at open and
    // root binding are deliberately outside the steady-state operation counts.
    retained_meter.reset();
    stable_meter.reset();
    let mut store = Store::open(store.into_memory())?;
    let mut open_csv = String::from(
        "stage,retained_reads,retained_read_bytes,retained_writes,retained_write_bytes,retained_growths,retained_grown_bytes,stable_reads,stable_read_bytes,stable_writes,stable_write_bytes,stable_growths,stable_grown_bytes\n",
    );
    open_csv.push_str(&format!(
        // Recorded CSV series label, independent of the Rust type name.
        "kernel_open,{},{}\n",
        counts_csv(retained_meter.snapshot()),
        counts_csv(stable_meter.snapshot())
    ));
    retained_meter.reset();
    stable_meter.reset();
    let root = Module::<Root>::open(&store)?;
    open_csv.push_str(&format!(
        "root_open,{},{}\n",
        counts_csv(retained_meter.snapshot()),
        counts_csv(stable_meter.snapshot())
    ));
    verify_cross_store_handles(&store, root, 0)?;
    // Resolve saved opposite-store handles after reopening and mutate through
    // them. The graph, rather than host-local copies, supplies these handles.
    root.update(&mut store, |tx, root| {
        root.stable_children.get(tx, &1)?.unwrap().set(tx, 142)?;
        root.retained_children.get(tx, &2)?.unwrap().set(tx, 141)?;
        Ok(())
    })?;
    let (retained, stable) = root.read(&store, |_, root| Ok((root.retained, root.stable)))?;
    let trace = keys(operations, entries);
    let touched: BTreeSet<_> = trace.iter().copied().collect();
    let mut retained_replaced = false;
    let mut stable_replaced = false;
    let mut csv = String::from(
        "workload,entries_per_map,operations,elapsed_ns,retained_reads,retained_read_bytes,retained_writes,retained_write_bytes,retained_growths,retained_grown_bytes,stable_reads,stable_read_bytes,stable_writes,stable_write_bytes,stable_growths,stable_grown_bytes,checksum\n",
    );
    for (name, map, storage, replace) in [
        ("retained_get", retained, Storage::Retained, false),
        ("stable_get", stable, Storage::Stable, false),
        ("retained_replace", retained, Storage::Retained, true),
        ("stable_replace", stable, Storage::Stable, true),
    ] {
        retained_meter.reset();
        stable_meter.reset();
        let started = Instant::now();
        let mut checksum = 0;
        for &key in &trace {
            if replace {
                store.write(root.owner(), |tx| {
                    map.put(tx, key, value(key) + 1)?;
                    Ok(())
                })?;
                checksum += value(key) + 1;
            } else {
                let actual = store.read(root.owner(), |read| map.get(read, &key))?;
                assert_eq!(actual, Some(value(key)));
                checksum += actual.unwrap();
            }
        }
        black_box(checksum);
        let elapsed_ns = started.elapsed().as_nanos();
        // Capture counters before verification; no reporting reads enter them.
        let retained_counts = retained_meter.snapshot();
        let stable_counts = stable_meter.snapshot();
        if storage == Storage::Retained {
            assert_eq!(
                stable_counts,
                Counts::default(),
                "retained operation reached stable memory"
            );
        } else {
            assert!(
                stable_counts.reads > 0,
                "stable operation omitted its payload backing"
            );
            assert!(
                retained_counts.reads > 0,
                "shared metadata must remain visible"
            );
            if replace {
                assert!(stable_counts.writes > 0);
                assert!(retained_counts.writes > 0);
            }
        }
        if !replace {
            assert_eq!(retained_counts.writes, 0);
            assert_eq!(stable_counts.writes, 0);
            assert_eq!(retained_counts.growths, 0);
            assert_eq!(stable_counts.growths, 0);
        } else {
            if storage == Storage::Retained {
                retained_replaced = true;
            } else {
                stable_replaced = true;
            }
            // Check changed keys, unchanged keys and the opposite map against
            // a separate oracle. No verification traffic enters the snapshot.
            store.read(root.owner(), |read| {
                for key in 0..entries as u64 {
                    let changed = touched.contains(&key);
                    assert_eq!(
                        retained.get(read, &key)?,
                        Some(value(key) + u64::from(changed && retained_replaced))
                    );
                    assert_eq!(
                        stable.get(read, &key)?,
                        Some(value(key) + u64::from(changed && stable_replaced))
                    );
                }
                Ok(())
            })?;
        }
        csv.push_str(&format!(
            "{name},{entries},{operations},{elapsed_ns},{},{},{checksum}\n",
            counts_csv(retained_counts),
            counts_csv(stable_counts)
        ));
    }
    // Reopen after both write workloads and re-read opposite-store references.
    let store = Store::open(store.into_memory())?;
    let root = Module::<Root>::open(&store)?;
    verify_cross_store_handles(&store, root, 100)?;
    root.read(&store, |read, root| {
        for &key in &trace {
            assert_eq!(root.retained.get(read, &key)?, Some(value(key) + 1));
            assert_eq!(root.stable.get(read, &key)?, Some(value(key) + 1));
        }
        Ok(())
    })?;
    Ok((csv, open_csv))
}

fn main() {
    let mut output = PathBuf::from("benchmarks/results/hybrid");
    let mut entries = 4096;
    let mut operations = 4096;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => output = args.next().expect("--out value").into(),
            "--entries" => entries = args.next().expect("--entries value").parse().unwrap(),
            "--operations" => {
                operations = args.next().expect("--operations value").parse().unwrap()
            }
            _ => panic!("unknown argument {arg}"),
        }
    }
    assert!(entries > 0 && operations > 0);
    let (csv, open_csv) =
        run(entries, operations).expect("hybrid benchmark and routing assertions");
    std::fs::create_dir_all(&output).unwrap();
    std::fs::write(output.join("summary.csv"), csv).unwrap();
    std::fs::write(output.join("open.csv"), open_csv).unwrap();
    println!(
        "Four hybrid workloads passed; retained-only steady-state operations made no stable calls. Cross-store handles and both maps survived reopen."
    );
}
