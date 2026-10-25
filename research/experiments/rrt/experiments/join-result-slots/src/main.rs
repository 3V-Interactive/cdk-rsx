//! Raw Store mechanism screen; not an application or IC throughput benchmark.
#![allow(dead_code)]
use cdk_rsx_collections::retained::{Cell, Map, NativeMap};
use cdk_rsx_store::{
    Codec, HybridMemory, MemoryContract, Native, Persistent, Result, Store, VecMemory,
    codec::BoundedBytes, module::Module, retained::ValueSlot,
};
use std::{fmt::Debug, ops::Bound::Unbounded, time::Instant};

#[derive(Clone, Debug, PartialEq, Eq, Persistent, Native)]
struct Medium {
    remaining: u64,
    words: [u64; 32],
    bytes: BoundedBytes<128>,
}
trait Payload: Native + Codec + Clone + PartialEq + Debug {
    fn input() -> Self;
}
impl Payload for u64 {
    fn input() -> Self {
        7
    }
}
impl Payload for Medium {
    fn input() -> Self {
        Self {
            remaining: 7,
            words: [0x5a; 32],
            bytes: BoundedBytes::new(vec![0x7b; 96]).unwrap(),
        }
    }
}
impl Payload for [u64; 128] {
    fn input() -> Self {
        [7; 128]
    }
}
// Match Takt's private failure/outcome shape without depending on Takt itself.
#[derive(Clone, Native)]
enum Failure<E: Native> {
    App(E),
    Unknown,
    Timeout,
    Capacity,
}
#[derive(Clone, Native)]
enum Outcome<D: Native> {
    Ok(ValueSlot<D>),
    Err(Failure<ValueSlot<u32>>),
}
mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub struct Root<D: Native + Codec> {
        pub cells: Option<Map<u32, Cell<Outcome<D>>>>,
        pub pooled: Option<NativeMap<u32, Outcome<D>>>,
    }
}

fn run<D: Payload>(case: &str, pooled: bool, count: u32, aliases: bool, trial: u32) -> Result<()> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let root = Module::create(&mut store, |_| {
        Ok(v1::Root::<D> {
            cells: None,
            pooled: None,
        })
    })?;
    let initial = store.stats()?;
    let input = D::input();
    let start = Instant::now();
    let first = root.update(&mut store, |tx, saved| {
        let value = ValueSlot::new(tx, input.clone())?;
        if pooled {
            let map = NativeMap::new(tx)?;
            map.put(tx, 0, Outcome::Ok(value))?;
            saved.pooled = Some(map);
        } else {
            let map = Map::new(tx)?;
            let cell = Cell::new(tx, Outcome::Ok(value))?;
            map.put(tx, 0, cell)?;
            saved.cells = Some(map);
        }
        Ok(value)
    })?;
    for key in 1..count {
        root.update(&mut store, |tx, saved| {
            let value = if aliases {
                first
            } else {
                ValueSlot::new(tx, input.clone())?
            };
            if pooled {
                saved.pooled.unwrap().put(tx, key, Outcome::Ok(value))?;
            } else {
                let cell = Cell::new(tx, Outcome::Ok(value))?;
                saved.cells.unwrap().put(tx, key, cell)?;
            }
            Ok(())
        })?;
    }
    root.read(&store, |tx, saved| {
        let outcomes = if pooled {
            saved
                .pooled
                .unwrap()
                .range(tx, Unbounded, Unbounded, usize::MAX)?
        } else {
            saved.cells.unwrap().with_reader(tx, |reader| {
                reader
                    .iter()
                    .map(|(key, cell)| Ok((key, cell.get(tx)?)))
                    .collect::<Result<Vec<_>>>()
            })?
        };
        assert_eq!(outcomes.len(), count as usize);
        for (index, (key, value)) in outcomes.into_iter().enumerate() {
            assert_eq!(key as usize, index);
            let Outcome::Ok(value) = value else {
                unreachable!()
            };
            assert_eq!(value.get(tx)?, input);
        }
        Ok(())
    })?;
    let work_ns = start.elapsed().as_nanos();
    let populated = store.stats()?;
    let cleanup = Instant::now();
    root.update(&mut store, |_, saved| {
        saved.cells = None;
        saved.pooled = None;
        Ok(())
    })?;
    let mut reclaimed = 0;
    let mut pending = true;
    for _ in 0..4096 {
        let progress = store.reclaim(root.owner(), 1)?;
        assert!(progress.work_units <= 1);
        reclaimed += progress.work_units;
        pending = progress.pending;
        if !pending {
            break;
        }
    }
    assert!(!pending);
    let cleanup_ns = cleanup.elapsed().as_nanos();
    let final_stats = store.stats()?;
    assert_eq!(final_stats.live_resources, initial.live_resources);
    assert_eq!(final_stats.retired_resources, 0);
    println!(
        "{case},{},{count},{aliases},{trial},{},{},{work_ns},{cleanup_ns},{},{},{},{},{},{},{},{},{},{},{reclaimed},{}",
        if pooled { "pooled" } else { "cells" },
        size_of::<<D as Native>::Slot>(),
        size_of::<<Outcome<D> as Native>::Slot>(),
        initial.live_resources,
        populated.live_resources,
        populated.allocated_blocks,
        populated.allocated_bytes,
        populated.private_slots,
        populated.private_slot_bytes,
        populated.pool_reserved_bytes,
        populated.physical_bytes,
        populated.logical_bytes,
        final_stats.allocated_bytes,
        final_stats.physical_bytes,
    );
    Ok(())
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let pooled = match args.first().map(String::as_str) {
        Some("pooled") => true,
        Some("cells") => false,
        _ => panic!("expected cells|pooled COUNT ALIASES TRIALS"),
    };
    let count = args[1].parse().unwrap();
    let aliases = args[2].parse().unwrap();
    let trials = args[3].parse().unwrap();
    assert!(count > 0 && trials > 0);
    println!(
        "case,representation,results,aliases,trial,data_slot_bytes,outcome_slot_bytes,work_ns,cleanup_ns,initial_resources,live_resources,allocated_blocks,allocated_bytes,private_slots,private_slot_bytes,pool_reserved_bytes,physical_bytes,logical_bytes,final_allocated_bytes,reclaim_work,final_physical_bytes"
    );
    for trial in 0..trials {
        run::<u64>("tiny", pooled, count, aliases, trial)?;
        run::<Medium>("medium", pooled, count, aliases, trial)?;
        run::<[u64; 128]>("fallback", pooled, count, aliases, trial)?;
    }
    Ok(())
}
