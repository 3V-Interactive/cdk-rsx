//! Native diagnostics for data-dependent, resumable child-module upgrades.
//!
//! Every measured copy/cleanup turn reconstructs the store and migration from
//! persisted state. Counters measure requested backing bytes, not IC pages or
//! instructions. The mapper may be replayed: exactly-once claims below concern
//! persistent replacement identity and converted values, not Rust invocations.
use super::{BenchStore, Row, fresh};
use crate::counting::{Counts, Meter};
use cdk_rsx_store::collections::map::Map;
use cdk_rsx_store::module::{
    MigrationPhase, Module, ModuleRef, UpgradeContext, UpgradePlan, WorkBudget,
};
use cdk_rsx_store::{Error, Persistent, ResourceId, Result, Storage, Store, StoreRead, StoreWrite};
use std::time::Instant;

const ITEMS_PER_CHILD: u64 = 4;
const TURN_ITEMS: u32 = 16;
const TURN_BYTES: u64 = 64 * 1024;

#[derive(Persistent)]
struct Leaf1 {
    marker: u64,
}
impl cdk_rsx_store::MemoryContract for Leaf1 {
    const VERSION: u32 = 1;
}

#[derive(Persistent)]
struct Leaf2 {
    marker: u64,
}
impl cdk_rsx_store::MemoryContract for Leaf2 {
    const VERSION: u32 = 2;
}

#[derive(Persistent)]
struct Child1 {
    marker: u64,
    values: Map<u64, u32>,
    leaf: ModuleRef<Leaf1>,
}
impl cdk_rsx_store::MemoryContract for Child1 {
    const VERSION: u32 = 1;
}

#[derive(Persistent)]
struct Child2 {
    marker: u64,
    values: Map<u64, u64>,
    leaf: ModuleRef<Leaf2>,
}
impl cdk_rsx_store::MemoryContract for Child2 {
    const VERSION: u32 = 2;
}

#[derive(Persistent)]
struct Root1 {
    children: Map<u64, ModuleRef<Child1>>,
}
impl cdk_rsx_store::MemoryContract for Root1 {
    const VERSION: u32 = 1;
}

#[derive(Persistent)]
struct Root2 {
    children: Map<u64, ModuleRef<Child2>>,
}
impl cdk_rsx_store::MemoryContract for Root2 {
    const VERSION: u32 = 2;
}

fn upgrade_child(cx: &mut UpgradeContext<'_>, old: &Child1) -> Result<Child2> {
    Ok(Child2 {
        marker: old.marker + 1,
        values: cx.rebuild_map(old.values, |value| Ok(u64::from(value) + 100))?,
        leaf: cx.upgrade_module(old.leaf, |_, leaf| {
            Ok(Leaf2 {
                marker: leaf.marker + 2,
            })
        })?,
    })
}

fn upgrade_root(cx: &mut UpgradeContext<'_>, old: &Root1) -> Result<Root2> {
    Ok(Root2 {
        children: cx.rebuild_map_with(old.children, |cx, child| {
            cx.upgrade_module(child, upgrade_child)
        })?,
    })
}

const PLAN: UpgradePlan<Root1, Root2> = UpgradePlan::new([179; 32], upgrade_root);

fn placement(index: usize) -> Storage {
    if index.is_multiple_of(2) {
        Storage::Retained
    } else {
        Storage::Stable
    }
}

fn opposite(storage: Storage) -> Storage {
    match storage {
        Storage::Retained => Storage::Stable,
        Storage::Stable => Storage::Retained,
    }
}

fn initial_value(child: usize, key: u64) -> u32 {
    u32::try_from(child as u64 * 17 + key).expect("bounded benchmark input")
}

struct Setup {
    store: BenchStore,
    retained: Meter,
    stable: Meter,
    root: Module<Root1>,
    previous: Vec<ResourceId>,
}

fn setup(children: usize) -> Result<Setup> {
    let (mut store, retained, stable) = fresh()?;
    let root = Module::create(&mut store, |tx| {
        Ok(Root1 {
            children: Map::new(tx)?,
        })
    })?;
    let mut previous = Vec::with_capacity(children * 3 + 1);
    previous.push(root.read(&store, |_, root| Ok(root.children.id()))?);
    // Separate scopes keep setup scratch usage independent of graph size.
    for index in 0..children {
        root.update(&mut store, |tx, root| {
            let child = ModuleRef::new_in(tx, placement(index), |tx| {
                let values = tx.with_storage(opposite(placement(index)), |tx| {
                    let values = Map::new(tx)?;
                    for key in 0..ITEMS_PER_CHILD {
                        values.put(tx, key, initial_value(index, key))?;
                    }
                    Ok(values)
                })?;
                previous.push(values.id());
                let leaf = ModuleRef::new_in(tx, opposite(placement(index)), |_| {
                    Ok(Leaf1 {
                        marker: index as u64 * 3,
                    })
                })?;
                previous.push(leaf.resource());
                Ok(Child1 {
                    marker: index as u64,
                    values,
                    leaf,
                })
            })?;
            previous.push(child.resource());
            root.children.put(tx, index as u64, child)?;
            // The second alias appears in a later traversal segment, typically
            // several reopen/step turns after the first one was converted.
            root.children.put(tx, (index + children) as u64, child)?;
            Ok(())
        })?;
    }
    Ok(Setup {
        store,
        retained,
        stable,
        root,
        previous,
    })
}

fn verify(store: &BenchStore, children: usize, previous: &[ResourceId]) -> Result<u64> {
    let root = Module::<Root2>::open(store)?;
    root.read(store, |read, root| {
        assert_eq!(root.children.len(read)?, (children * 2) as u64);
        let mut checksum = 0;
        for index in 0..children {
            let child = root.children.get(read, &(index as u64))?.unwrap();
            let alias = root
                .children
                .get(read, &((index + children) as u64))?
                .unwrap();
            assert_eq!(child, alias, "a shared child must have one replacement");
            assert_eq!(child.storage(read)?, placement(index));
            let value = child.get(read)?;
            assert_eq!(value.marker, index as u64 + 1);
            assert_eq!(read.storage(value.values.id())?, opposite(placement(index)));
            assert_eq!(value.values.len(read)?, ITEMS_PER_CHILD);
            assert_eq!(value.leaf.storage(read)?, opposite(placement(index)));
            let leaf = value.leaf.get(read)?;
            assert_eq!(leaf.marker, index as u64 * 3 + 2);
            checksum += value.marker;
            checksum += leaf.marker;
            for key in 0..ITEMS_PER_CHILD {
                let actual = value.values.get(read, &key)?.unwrap();
                let expected = u64::from(initial_value(index, key)) + 100;
                assert_eq!(actual, expected);
                checksum += actual;
            }
        }
        // Both the old map and every unique old child/map must be gone after
        // the migration ledger and bounded allocator reclaimer have drained.
        for &resource in previous {
            assert!(
                matches!(read.meta(resource), Err(Error::StaleHandle)),
                "source resource survived completed cleanup: {resource:?}"
            );
        }
        Ok(checksum)
    })
}

fn add_counts(total: &mut Counts, counts: Counts) {
    total.reads += counts.reads;
    total.read_bytes += counts.read_bytes;
    total.writes += counts.writes;
    total.write_bytes += counts.write_bytes;
    total.growths += counts.growths;
    total.grown_bytes += counts.grown_bytes;
}

fn copied_row(row: &Row, workload: &str) -> Row {
    Row {
        workload: workload.to_owned(),
        scale: row.scale,
        operations: row.operations,
        elapsed_ns: row.elapsed_ns,
        retained: row.retained,
        stable: row.stable,
        checksum: row.checksum,
    }
}

struct Turns {
    total: Row,
    worst_read: Option<Row>,
    worst_write: Option<Row>,
}

impl Turns {
    fn new(workload: &str, scale: usize) -> Self {
        Self {
            total: Row {
                workload: format!("{workload}_total"),
                scale,
                operations: 0,
                elapsed_ns: 0,
                retained: Counts::default(),
                stable: Counts::default(),
                checksum: 0,
            },
            worst_read: None,
            worst_write: None,
        }
    }

    fn push(&mut self, row: Row) {
        let reads = row.retained.read_bytes + row.stable.read_bytes;
        let writes = row.retained.write_bytes + row.stable.write_bytes;
        if self
            .worst_read
            .as_ref()
            .is_none_or(|old| old.retained.read_bytes + old.stable.read_bytes < reads)
        {
            self.worst_read = Some(copied_row(&row, &format!("{}_worst_read", row.workload)));
        }
        if self
            .worst_write
            .as_ref()
            .is_none_or(|old| old.retained.write_bytes + old.stable.write_bytes < writes)
        {
            self.worst_write = Some(copied_row(&row, &format!("{}_worst_write", row.workload)));
        }
        self.total.operations += row.operations;
        self.total.elapsed_ns += row.elapsed_ns;
        add_counts(&mut self.total.retained, row.retained);
        add_counts(&mut self.total.stable, row.stable);
        self.total.checksum += row.checksum;
    }

    fn finish(self, rows: &mut Vec<Row>) {
        rows.push(self.total);
        rows.extend(self.worst_read);
        rows.extend(self.worst_write);
    }
}

pub fn run(rows: &mut Vec<Row>) -> Result<()> {
    for children in [16, 128, 1024] {
        let Setup {
            mut store,
            retained,
            stable,
            root,
            previous,
        } = setup(children)?;
        let owner = root.owner();
        let baseline = store.stats()?.live_resources;
        rows.push(super::measure(
            &mut store,
            (&retained, &stable),
            "dynamic_upgrade_begin",
            children,
            1,
            |store| {
                PLAN.begin(&root, store)?;
                Ok(children as u64)
            },
        )?);
        let mut progress = PLAN.open(&store)?.progress(&store)?;
        let mut copy = Turns::new("dynamic_upgrade_copy", children);
        let mut cleanup = Turns::new("dynamic_upgrade_cleanup", children);
        let mut activation = None;
        let mut max_items: Option<Row> = None;
        let mut max_bytes: Option<Row> = None;
        for _ in 0..(children * 256 + 2048) {
            let activating = progress.phase == MigrationPhase::Ready;
            let copying = matches!(
                progress.phase,
                MigrationPhase::Copying | MigrationPhase::Validating
            );
            let previous_items = progress.items;
            let previous_bytes = progress.bytes;
            retained.reset();
            stable.reset();
            let start = Instant::now();
            store = Store::open(store.into_memory())?;
            let job = PLAN.open(&store)?;
            progress = job.step(&mut store, WorkBudget::new(TURN_ITEMS, TURN_BYTES))?;
            let elapsed_ns = start.elapsed().as_nanos();
            let retained_counts = retained.snapshot();
            let stable_counts = stable.snapshot();
            let charged_items = progress.items - previous_items;
            let charged_bytes = progress.bytes - previous_bytes;
            assert!(charged_items <= u64::from(TURN_ITEMS));
            assert!(charged_bytes <= TURN_BYTES);
            let row = Row {
                workload: if copying {
                    "dynamic_upgrade_copy"
                } else if activating {
                    "dynamic_upgrade_activate"
                } else {
                    "dynamic_upgrade_cleanup"
                }
                .to_owned(),
                scale: children,
                operations: 1,
                elapsed_ns,
                retained: retained_counts,
                stable: stable_counts,
                checksum: charged_items,
            };
            if copying {
                if max_items
                    .as_ref()
                    .is_none_or(|old| old.checksum < charged_items)
                {
                    max_items = Some(copied_row(&row, "dynamic_upgrade_max_charged_items"));
                }
                if max_bytes
                    .as_ref()
                    .is_none_or(|old| old.checksum < charged_bytes)
                {
                    let mut maximum = copied_row(&row, "dynamic_upgrade_max_charged_bytes");
                    maximum.checksum = charged_bytes;
                    max_bytes = Some(maximum);
                }
                copy.push(row);
            } else if activating {
                assert!(activation.replace(row).is_none());
            } else {
                cleanup.push(row);
            }
            if progress.phase == MigrationPhase::Complete {
                break;
            }
        }
        assert_eq!(progress.phase, MigrationPhase::Complete);
        copy.finish(rows);
        rows.extend(activation);
        cleanup.finish(rows);
        rows.extend(max_items);
        rows.extend(max_bytes);

        // Migration completion schedules retirement; drain its physical work
        // separately rather than pretending scheduling reclaimed all bytes.
        let mut reclaim = Turns::new("dynamic_upgrade_reclaim", children);
        let mut drained = false;
        for _ in 0..(children * 256 + 2048) {
            retained.reset();
            stable.reset();
            let start = Instant::now();
            store = Store::open(store.into_memory())?;
            let work = store.write(owner, |tx| tx.reclaim_step(TURN_ITEMS as usize))?;
            assert!(
                work <= TURN_ITEMS as usize,
                "reclaimer exceeded its work allowance"
            );
            reclaim.push(Row {
                workload: "dynamic_upgrade_reclaim".to_owned(),
                scale: children,
                operations: 1,
                elapsed_ns: start.elapsed().as_nanos(),
                retained: retained.snapshot(),
                stable: stable.snapshot(),
                checksum: work as u64,
            });
            if work == 0 {
                drained = true;
                break;
            }
        }
        assert!(drained, "bounded post-upgrade reclamation did not finish");
        reclaim.finish(rows);
        let checksum = verify(&store, children, &previous)?;
        let expected = (0..children)
            .map(|child| {
                child as u64
                    + 1
                    + child as u64 * 3
                    + 2
                    + (0..ITEMS_PER_CHILD)
                        .map(|key| u64::from(initial_value(child, key)) + 100)
                        .sum::<u64>()
            })
            .sum::<u64>();
        assert_eq!(checksum, expected);
        assert_eq!(store.stats()?.live_resources, baseline);
        assert_eq!(store.stats()?.retired_resources, 0);
    }
    Ok(())
}
