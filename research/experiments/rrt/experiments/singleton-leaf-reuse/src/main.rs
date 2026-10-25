//! Small matched host screen; no IC performance inference.
use cdk_rsx_store::retained::cell::Cell;
use cdk_rsx_store::{Native, OwnerId, Persistent, Result, Store, StoreRead, StoreWrite, VecMemory};
use std::{hint::black_box, time::Instant};

const OWNER: OwnerId = OwnerId(191_019);

#[derive(Clone, Debug, PartialEq, Eq, Persistent, Native)]
struct Payload {
    child: Cell<u64>,
    alias: Option<Cell<u64>>,
    other: Option<Cell<u64>>,
    scalar: u64,
}

fn run(case: &str, count: usize, steps: usize, trial: usize) -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let (leaves, cells) = store.write(OWNER, |write| {
        let leaves = [
            Cell::new(write, 11_u64)?,
            Cell::new(write, 22_u64)?,
            Cell::new(write, 33_u64)?,
        ];
        let mut cells = Vec::new();
        for _ in 0..count {
            cells.push(Cell::new(write, payload(case, leaves, 0))?);
        }
        Ok((leaves, cells))
    })?;
    let started = Instant::now();
    for step in 1..=steps {
        for cell in &cells {
            let value = black_box(payload(case, leaves, step));
            store.write(OWNER, |write| cell.set(write, value))?;
        }
    }
    let work_ns = started.elapsed().as_nanos();
    store.read(OWNER, |read| {
        let expected = payload(case, leaves, steps);
        for cell in &cells {
            assert_eq!(cell.get(read)?, expected);
        }
        let count = count as u64;
        for (index, leaf) in leaves.iter().enumerate() {
            let expected_count = if index == steps % 2 {
                count * (1 + u64::from(expected.alias.is_some()))
            } else if index == 2 && expected.other.is_some() {
                count
            } else {
                0
            };
            assert_eq!(read.inbound_refs(leaf.id())?, expected_count);
        }
        Ok(())
    })?;
    let saved = store.stats()?;
    store.write(OWNER, |write| {
        for cell in &cells {
            write.dispose(cell.id())?;
        }
        for leaf in leaves {
            write.dispose(leaf.id())?;
        }
        Ok(())
    })?;
    while store.reclaim(OWNER, 8192)?.pending {}
    let end = store.stats()?;
    assert_eq!(end.live_resources, 0);
    assert_eq!(end.retired_resources, 0);
    println!(
        "{case},{trial},{count},{steps},{work_ns},{},{},{},{}",
        saved.live_resources, saved.allocated_blocks, saved.allocated_bytes, saved.physical_bytes
    );
    Ok(())
}

fn payload(case: &str, leaves: [Cell<u64>; 3], step: usize) -> Payload {
    let child = leaves[step % 2];
    Payload {
        child,
        alias: if case == "aliases2" || (case == "varying" && step % 2 == 0) {
            Some(child)
        } else {
            None
        },
        other: (case == "multi").then_some(leaves[2]),
        scalar: step as u64,
    }
}

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let count = args.first().map_or(16, |x| x.parse().unwrap());
    let steps = args.get(1).map_or(8, |x| x.parse().unwrap());
    let trials = args.get(2).map_or(9, |x| x.parse().unwrap());
    assert!(count > 0 && steps > 0 && trials > 0);
    println!(
        "case,trial,sources,replacements,work_ns,resources,blocks,allocated_bytes,physical_bytes"
    );
    for trial in 0..trials {
        for case in if trial % 2 == 0 {
            ["single", "aliases2", "varying", "multi"]
        } else {
            ["multi", "varying", "aliases2", "single"]
        } {
            run(case, count, steps, trial)?;
        }
    }
    Ok(())
}
