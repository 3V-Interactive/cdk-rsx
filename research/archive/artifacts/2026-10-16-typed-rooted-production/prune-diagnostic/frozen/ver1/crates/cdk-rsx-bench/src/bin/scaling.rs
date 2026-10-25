//! Counted native scalability regressions. These counts are requested backing
//! operations, including allocator metadata, not IC instructions or page faults.
#[path = "../counting.rs"]
mod counting;
#[path = "../scaling_dynamic.rs"]
mod scaling_dynamic;

use cdk_rsx_store::collections::{cell::Cell, map::Map};
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::{
    Error, HybridMemory, OwnerId, Persistent, Result, Storage, Store, StoreRead, StoreWrite,
    VecMemory,
};
use counting::{CountingMemory, Counts, Meter};
use std::{path::PathBuf, time::Instant};

pub type BenchStore = Store<HybridMemory<CountingMemory<VecMemory>, CountingMemory<VecMemory>>>;
const OWNER: OwnerId = OwnerId(1);

pub struct Row {
    pub workload: String,
    pub scale: usize,
    pub operations: usize,
    pub elapsed_ns: u128,
    pub retained: Counts,
    pub stable: Counts,
    pub checksum: u64,
}

pub fn fresh() -> Result<(BenchStore, Meter, Meter)> {
    let (retained, retained_meter) = CountingMemory::new();
    let (stable, stable_meter) = CountingMemory::new();
    Ok((
        Store::format(HybridMemory::new(retained, stable))?,
        retained_meter,
        stable_meter,
    ))
}

pub fn measure(
    store: &mut BenchStore,
    meters: (&Meter, &Meter),
    workload: &str,
    scale: usize,
    operations: usize,
    f: impl FnOnce(&mut BenchStore) -> Result<u64>,
) -> Result<Row> {
    meters.0.reset();
    meters.1.reset();
    let start = Instant::now();
    let checksum = f(store)?;
    Ok(Row {
        workload: workload.to_owned(),
        scale,
        operations,
        elapsed_ns: start.elapsed().as_nanos(),
        retained: meters.0.snapshot(),
        stable: meters.1.snapshot(),
        checksum,
    })
}

#[derive(Persistent)]
struct ScalarRoot {
    counter: u64,
}
impl cdk_rsx_store::MemoryContract for ScalarRoot {
    const VERSION: u32 = 1;
}

fn startup(rows: &mut Vec<Row>) -> Result<()> {
    let mut open_baseline = None;
    let mut lookup_baseline = None;
    let mut lookup_bytes_baseline = None;
    for (retired, many_owners) in [(false, false), (true, false), (true, true)] {
        // 70,000 descriptors crosses the abandoned prototype's 65,536 cap.
        for count in [0, 64, 1024, 8192, 70_000] {
            let (mut store, retained, stable) = fresh()?;
            let batch = if many_owners { 1 } else { 64 };
            for start in (0..count).step_by(batch) {
                let owner = if many_owners {
                    OwnerId(start as u64 + 100)
                } else {
                    OWNER
                };
                store.write(owner, |tx| {
                    for _ in start..(start + batch).min(count) {
                        let id = tx.create(71, 1)?;
                        if retired {
                            tx.retire(id)?;
                        }
                    }
                    Ok(())
                })?;
            }
            // Catalog comes after every filler descriptor: discovery may not
            // depend on a favorable initialization order.
            Module::create(&mut store, |_| Ok(ScalarRoot { counter: 19 }))?;
            retained.reset();
            stable.reset();
            let start = Instant::now();
            store = Store::open(store.into_memory())?;
            let row = Row {
                workload: if many_owners {
                    "open_retired_many_owners"
                } else if retired {
                    "open_retired"
                } else {
                    "open_live"
                }
                .into(),
                scale: count,
                operations: 1,
                elapsed_ns: start.elapsed().as_nanos(),
                retained: retained.snapshot(),
                stable: stable.snapshot(),
                checksum: count as u64,
            };
            let actual = (row.retained, row.stable);
            assert_eq!(
                *open_baseline.get_or_insert(actual),
                actual,
                "open scanned state"
            );
            rows.push(row);
            let row = measure(
                &mut store,
                (&retained, &stable),
                if many_owners {
                    "root_open_retired_many_owners"
                } else if retired {
                    "root_open_retired"
                } else {
                    "root_open_live"
                },
                count,
                1,
                |store| {
                    let root = Module::<ScalarRoot>::open(store)?;
                    root.read(store, |_, root| {
                        assert_eq!(root.counter, 19);
                        Ok(root.counter)
                    })
                },
            )?;
            // Sparse descriptor depth can change as the address space grows;
            // lookup must remain bounded independently of occupied slots.
            let baseline = *lookup_baseline.get_or_insert(row.retained.reads);
            assert!(
                row.retained.reads <= baseline + 128,
                "root discovery scanned resources"
            );
            let baseline_bytes = *lookup_bytes_baseline.get_or_insert(row.retained.read_bytes);
            assert!(
                row.retained.read_bytes <= baseline_bytes + 8192,
                "root discovery requested state-sized metadata"
            );
            assert_eq!(row.stable, Counts::default());
            assert_eq!(row.retained.writes, 0);
            rows.push(row);
        }
    }
    Ok(())
}

fn graph_attachment(rows: &mut Vec<Row>) -> Result<()> {
    let mut baseline = None;
    let mut byte_baseline = None;
    for count in [0, 64, 1024, 8192] {
        let (mut store, retained, stable) = fresh()?;
        let (anchor, parent, child) = store.write(OWNER, |tx| {
            let anchor = tx.create(72, 1)?;
            let parent = tx.create(72, 1)?;
            let child = tx.create(72, 1)?;
            tx.retain(anchor, parent)?;
            Ok((anchor, parent, child))
        })?;
        for start in (0..count).step_by(32) {
            store.write(OWNER, |tx| {
                for _ in start..(start + 32).min(count) {
                    let leaf = tx.create(73, 1)?;
                    tx.retain(child, leaf)?;
                }
                Ok(())
            })?;
        }
        let row = measure(
            &mut store,
            (&retained, &stable),
            "attach_populated_child",
            count,
            1,
            |store| {
                store.write(OWNER, |tx| tx.retain(parent, child))?;
                Ok(count as u64)
            },
        )?;
        let first = *baseline.get_or_insert(row.retained.reads);
        assert!(
            row.retained.reads <= first + 128,
            "attachment scanned child graph"
        );
        let first_bytes =
            *byte_baseline.get_or_insert((row.retained.read_bytes, row.retained.write_bytes));
        assert!(row.retained.read_bytes <= first_bytes.0 + 16384);
        assert!(row.retained.write_bytes <= first_bytes.1 + 8192);
        assert_eq!(row.stable, Counts::default());
        rows.push(row);
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            assert_eq!(read.inbound_refs(anchor)?, 0);
            assert_eq!(read.inbound_refs(parent)?, 1);
            assert_eq!(read.inbound_refs(child)?, 1);
            Ok(())
        })?;
        // The cheap successful path must not weaken real cycle rejection.
        assert_eq!(
            store.write(OWNER, |tx| tx.retain(child, anchor)),
            Err(Error::InvalidInput("retention cycle"))
        );
        store.read(OWNER, |read| {
            assert_eq!(read.inbound_refs(anchor)?, 0);
            Ok(())
        })?;
    }
    Ok(())
}

#[derive(Persistent)]
struct Child {
    records: Map<u64, Cell<u64>>,
}
impl cdk_rsx_store::MemoryContract for Child {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct Parent {
    counter: u64,
    child: ModuleRef<Child>,
}
impl cdk_rsx_store::MemoryContract for Parent {
    const VERSION: u32 = 1;
}

#[derive(Persistent)]
struct ModuleParent {
    children: Map<u64, ModuleRef<Child>>,
}
impl cdk_rsx_store::MemoryContract for ModuleParent {
    const VERSION: u32 = 1;
}

fn typed_attachment(rows: &mut Vec<Row>) -> Result<()> {
    let mut baseline = None;
    let mut byte_baseline = None;
    for count in [0, 64, 1024, 8192] {
        let (mut store, retained, stable) = fresh()?;
        let root = Module::create(&mut store, |tx| {
            Ok(ModuleParent {
                children: Map::new(tx)?,
            })
        })?;
        let child = store.write(root.owner(), |tx| {
            ModuleRef::new_in(tx, Storage::Stable, |tx| {
                Ok(Child {
                    records: Map::new(tx)?,
                })
            })
        })?;
        for start in (0..count).step_by(16) {
            store.write(root.owner(), |tx| {
                child.update(tx, |tx, child| {
                    for key in start..(start + 16).min(count) {
                        let value = Cell::new(tx, key as u64 * 17)?;
                        child.records.put(tx, key as u64, value)?;
                    }
                    Ok(())
                })
            })?;
        }
        let row = measure(
            &mut store,
            (&retained, &stable),
            "typed_attach_module",
            count,
            1,
            |store| {
                root.update(store, |tx, root| root.children.put(tx, 7, child))?;
                Ok(count as u64)
            },
        )?;
        let first = *baseline.get_or_insert(row.retained.reads);
        assert!(
            row.retained.reads <= first + 128,
            "typed attachment scanned descendants"
        );
        let first_bytes =
            *byte_baseline.get_or_insert((row.retained.read_bytes, row.retained.write_bytes));
        assert!(row.retained.read_bytes <= first_bytes.0 + 16384);
        assert!(row.retained.write_bytes <= first_bytes.1 + 8192);
        assert_eq!(
            row.stable,
            Counts::default(),
            "typed attachment touched child payload"
        );
        rows.push(row);
        store = Store::open(store.into_memory())?;
        Module::<ModuleParent>::open(&store)?.read(&store, |read, root| {
            let saved = root.children.get(read, &7)?.unwrap();
            assert_eq!(saved, child);
            assert_eq!(read.inbound_refs(saved.resource())?, 1);
            assert_eq!(saved.storage(read)?, Storage::Stable);
            assert_eq!(saved.get(read)?.records.len(read)?, count as u64);
            Ok(())
        })?;
    }
    Ok(())
}

fn scalar_update(rows: &mut Vec<Row>) -> Result<()> {
    let mut baseline = None;
    for count in [0, 64, 1024, 8192] {
        let (mut store, retained, stable) = fresh()?;
        let root = Module::create(&mut store, |tx| {
            Ok(Parent {
                counter: 0,
                child: ModuleRef::new_in(tx, Storage::Stable, |tx| {
                    Ok(Child {
                        records: Map::new(tx)?,
                    })
                })?,
            })
        })?;
        for start in (0..count).step_by(16) {
            root.update(&mut store, |tx, parent| {
                parent.child.update(tx, |tx, child| {
                    for key in start..(start + 16).min(count) {
                        let value = Cell::new(tx, key as u64 * 17)?;
                        child.records.put(tx, key as u64, value)?;
                    }
                    Ok(())
                })
            })?;
        }
        let row = measure(
            &mut store,
            (&retained, &stable),
            "scalar_with_unchanged_child",
            count,
            64,
            |store| {
                for _ in 0..64 {
                    root.update(store, |_, parent| {
                        parent.counter += 1;
                        Ok(())
                    })?;
                }
                Ok(64)
            },
        )?;
        let first = *baseline.get_or_insert(row.retained);
        assert_eq!(
            row.retained, first,
            "scalar update traffic depends on descendants"
        );
        assert_eq!(
            row.stable,
            Counts::default(),
            "scalar edit touched child payload"
        );
        rows.push(row);
        store = Store::open(store.into_memory())?;
        let root = Module::<Parent>::open(&store)?;
        root.read(&store, |read, parent| {
            assert_eq!(parent.counter, 64);
            assert_eq!(read.inbound_refs(parent.child.resource())?, 1);
            let child = parent.child.get(read)?;
            assert_eq!(child.records.len(read)?, count as u64);
            if count > 0 {
                let key = count as u64 - 1;
                assert_eq!(child.records.get(read, &key)?.unwrap().get(read)?, key * 17);
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[derive(Persistent)]
struct PointRoot {
    values: Map<u64, Cell<u64>>,
}
impl cdk_rsx_store::MemoryContract for PointRoot {
    const VERSION: u32 = 1;
}

fn fresh_and_batched_lookup(rows: &mut Vec<Row>) -> Result<()> {
    let operations = 256;
    let mut smallest_reads = None;
    for count in [1024, 8192, 70_000] {
        let (mut store, retained, stable) = fresh()?;
        let root = Module::create(&mut store, |tx| {
            Ok(PointRoot {
                values: Map::new(tx)?,
            })
        })?;
        let values = root.read(&store, |_, root| Ok(root.values))?;
        for start in (0..count).step_by(16) {
            store.write(root.owner(), |tx| {
                for key in start..(start + 16).min(count) {
                    let tier = if key % 2 == 0 {
                        Storage::Retained
                    } else {
                        Storage::Stable
                    };
                    let value = tx.with_storage(tier, |tx| Cell::new(tx, key as u64 * 17))?;
                    values.put(tx, key as u64, value)?;
                }
                Ok(())
            })?;
        }
        let keys: Vec<_> = (0..operations)
            .map(|index| ((index * 7919 + 37) % count) as u64)
            .collect();
        retained.reset();
        stable.reset();
        let start = Instant::now();
        let mut checksum = 0;
        for &key in &keys {
            store = Store::open(store.into_memory())?;
            let root = Module::<PointRoot>::open(&store)?;
            checksum += root.read(&store, |read, root| {
                let actual = root.values.get(read, &key)?.unwrap().get(read)?;
                assert_eq!(actual, key * 17);
                Ok(actual)
            })?;
        }
        let fresh = Row {
            workload: "fresh_view_lookup".into(),
            scale: count,
            operations,
            elapsed_ns: start.elapsed().as_nanos(),
            retained: retained.snapshot(),
            stable: stable.snapshot(),
            checksum,
        };
        assert_eq!(fresh.retained.writes + fresh.stable.writes, 0);
        assert!(
            (fresh.retained.read_bytes + fresh.stable.read_bytes) / (operations as u64) < 65536,
            "point lookup requested more than 64KiB on average"
        );
        let first = *smallest_reads.get_or_insert(fresh.retained.reads);
        assert!(
            fresh.retained.reads < first * 3,
            "point lookup scaled with live descriptor count"
        );
        // This row includes one fresh store and root binding, then a shared
        // read view for all keys. It measures useful within-message reuse.
        retained.reset();
        stable.reset();
        let start = Instant::now();
        store = Store::open(store.into_memory())?;
        let root = Module::<PointRoot>::open(&store)?;
        let checksum = root.read(&store, |read, root| {
            let mut checksum = 0;
            for &key in &keys {
                let actual = root.values.get(read, &key)?.unwrap().get(read)?;
                assert_eq!(actual, key * 17);
                checksum += actual;
            }
            Ok(checksum)
        })?;
        let batch = Row {
            workload: "batched_view_lookup".into(),
            scale: count,
            operations,
            elapsed_ns: start.elapsed().as_nanos(),
            retained: retained.snapshot(),
            stable: stable.snapshot(),
            checksum,
        };
        assert_eq!(batch.checksum, fresh.checksum);
        assert_eq!(batch.retained.writes + batch.stable.writes, 0);
        assert!(batch.retained.reads < fresh.retained.reads);
        rows.push(fresh);
        rows.push(batch);
    }
    Ok(())
}

#[derive(Persistent)]
struct ManyMaps {
    maps: [Map<u64, u64>; 16],
}
impl cdk_rsx_store::MemoryContract for ManyMaps {
    const VERSION: u32 = 1;
}

fn mixed_maps(rows: &mut Vec<Row>) -> Result<()> {
    let entries = 1024;
    let operations = 4096;
    let (mut store, retained, stable) = fresh()?;
    let root = Module::create(&mut store, |tx| {
        let mut maps = Vec::new();
        for index in 0..16 {
            let tier = if index % 2 == 0 {
                Storage::Retained
            } else {
                Storage::Stable
            };
            maps.push(tx.with_storage(tier, Map::new)?);
        }
        Ok(ManyMaps {
            maps: maps.try_into().unwrap(),
        })
    })?;
    let maps = root.read(&store, |_, root| Ok(root.maps))?;
    for key in 0..entries {
        store.write(root.owner(), |tx| {
            for (index, map) in maps.iter().enumerate() {
                map.put(tx, key as u64, ((index as u64) << 32) | key as u64)?;
            }
            Ok(())
        })?;
    }
    for (name, stable_keys) in [
        ("sixteen_maps_retained_get", false),
        ("sixteen_maps_stable_get", true),
    ] {
        let row = measure(
            &mut store,
            (&retained, &stable),
            name,
            entries * 16,
            operations,
            |store| {
                let mut checksum = 0;
                for operation in 0..operations {
                    let index = (operation % 8) * 2 + usize::from(stable_keys);
                    // Keep key coverage independent from the map selector:
                    // 512 distinct keys per map rather than 128 repeated keys.
                    let key = (((operation / 8) * 997 + index * 131) % entries) as u64;
                    let actual = store.read(root.owner(), |read| maps[index].get(read, &key))?;
                    let expected = ((index as u64) << 32) | key;
                    assert_eq!(actual, Some(expected));
                    checksum += expected;
                }
                Ok(checksum)
            },
        )?;
        assert_eq!(row.retained.writes, 0);
        assert_eq!(row.stable.writes, 0);
        if stable_keys {
            assert!(row.stable.reads > 0);
        } else {
            assert_eq!(row.stable, Counts::default());
        }
        rows.push(row);
    }
    Ok(())
}

fn add_counts(total: &mut Counts, next: Counts) {
    total.reads += next.reads;
    total.read_bytes += next.read_bytes;
    total.writes += next.writes;
    total.write_bytes += next.write_bytes;
    total.growths += next.growths;
    total.grown_bytes += next.grown_bytes;
}

fn disposal(rows: &mut Vec<Row>) -> Result<()> {
    let budget = 8;
    for count in [0, 64, 1024, 8192] {
        let (mut store, retained, stable) = fresh()?;
        let (parent, external, shared) = store.write(OWNER, |tx| {
            let parent = tx.create(74, 1)?;
            let external = tx.create(74, 1)?;
            let shared = tx.with_storage(Storage::Stable, |tx| Cell::new(tx, 123_u64))?;
            tx.retain(parent, shared.resource())?;
            tx.retain(external, shared.resource())?;
            Ok((parent, external, shared))
        })?;
        for start in (0..count).step_by(16) {
            store.write(OWNER, |tx| {
                for index in start..(start + 16).min(count) {
                    let tier = if index % 2 == 0 {
                        Storage::Retained
                    } else {
                        Storage::Stable
                    };
                    let child = tx.with_storage(tier, |tx| Cell::new(tx, index as u64))?;
                    tx.retain(parent, child.resource())?;
                }
                Ok(())
            })?;
        }
        rows.push(measure(
            &mut store,
            (&retained, &stable),
            "dispose_request",
            count,
            1,
            |store| {
                store.write(OWNER, |tx| tx.dispose(parent))?;
                Ok(count as u64)
            },
        )?);
        let mut total = Row {
            workload: "dispose_reclaim_total".into(),
            scale: count,
            operations: 0,
            elapsed_ns: 0,
            retained: Counts::default(),
            stable: Counts::default(),
            checksum: 0,
        };
        let mut worst: Option<Row> = None;
        loop {
            // Include the same fresh open used by a real host on every turn.
            retained.reset();
            stable.reset();
            let start = Instant::now();
            store = Store::open(store.into_memory())?;
            let used = store.write(OWNER, |tx| tx.reclaim_step(budget))?;
            let row = Row {
                workload: "dispose_reclaim_worst_read".into(),
                scale: count,
                operations: 1,
                elapsed_ns: start.elapsed().as_nanos(),
                retained: retained.snapshot(),
                stable: stable.snapshot(),
                checksum: used as u64,
            };
            assert!(used <= budget, "reclaimer exceeded supplied work allowance");
            total.operations += 1;
            total.elapsed_ns += row.elapsed_ns;
            total.checksum += row.checksum;
            add_counts(&mut total.retained, row.retained);
            add_counts(&mut total.stable, row.stable);
            if worst.as_ref().is_none_or(|worst| {
                row.retained.read_bytes + row.stable.read_bytes
                    > worst.retained.read_bytes + worst.stable.read_bytes
            }) {
                worst = Some(row);
            }
            assert!(
                total.operations < (count + 8) * 64,
                "disposal failed to make progress"
            );
            if used == 0 {
                break;
            }
        }
        rows.push(total);
        rows.push(worst.unwrap());
        assert_eq!(store.stats()?.live_resources, 2);
        assert_eq!(store.stats()?.retired_resources, 0);
        store.read(OWNER, |read| {
            assert_eq!(read.inbound_refs(shared.resource())?, 1);
            assert_eq!(shared.get(read)?, 123);
            Ok(())
        })?;
        // An external alias postpones destruction. Removing its last pin must
        // finish the already requested child disposal without a graph scan.
        store.write(OWNER, |tx| tx.dispose(external))?;
        let mut turns = 0;
        while store.write(OWNER, |tx| tx.reclaim_step(budget))? != 0 {
            turns += 1;
            assert!(turns < 100);
        }
        assert_eq!(store.stats()?.live_resources, 0);
        assert_eq!(store.stats()?.retired_resources, 0);
        assert!(store.read(OWNER, |read| shared.get(read)).is_err());
    }
    Ok(())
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

fn main() -> Result<()> {
    let mut output = PathBuf::from("benchmarks/results/scaling");
    let mut selected = String::from("all");
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => output = args.next().expect("--out value").into(),
            "--case" => selected = args.next().expect("--case value"),
            _ => panic!("unknown argument {arg}"),
        }
    }
    let mut rows = Vec::new();
    assert!(
        [
            "all",
            "startup",
            "attachment",
            "scalar",
            "maps",
            "disposal",
            "dynamic",
            "lookup"
        ]
        .contains(&selected.as_str())
    );
    if selected == "all" || selected == "startup" {
        startup(&mut rows)?;
    }
    if selected == "all" || selected == "attachment" {
        graph_attachment(&mut rows)?;
        typed_attachment(&mut rows)?;
    }
    if selected == "all" || selected == "scalar" {
        scalar_update(&mut rows)?;
    }
    if selected == "all" || selected == "lookup" {
        fresh_and_batched_lookup(&mut rows)?;
    }
    if selected == "all" || selected == "maps" {
        mixed_maps(&mut rows)?;
    }
    if selected == "all" || selected == "disposal" {
        disposal(&mut rows)?;
    }
    if selected == "all" || selected == "dynamic" {
        scaling_dynamic::run(&mut rows)?;
    }
    let mut csv = String::from(
        "workload,scale,operations,elapsed_ns,retained_reads,retained_read_bytes,retained_writes,retained_write_bytes,retained_growths,retained_grown_bytes,stable_reads,stable_read_bytes,stable_writes,stable_write_bytes,stable_growths,stable_grown_bytes,checksum\n",
    );
    for row in &rows {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            row.workload,
            row.scale,
            row.operations,
            row.elapsed_ns,
            counts_csv(row.retained),
            counts_csv(row.stable),
            row.checksum
        ));
    }
    std::fs::create_dir_all(&output).unwrap();
    std::fs::write(output.join("summary.csv"), csv).unwrap();
    println!(
        "{} native scaling measurement rows recorded; all workload invariants passed.",
        rows.len()
    );
    Ok(())
}
