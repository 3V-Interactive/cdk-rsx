use cdk_rsx_store::{
    HybridMemory, Memory as Backend, MemoryContract, Persistent, Result, Storage, Store, StoreId,
    VecMemory,
    binding::Actor,
    collections::{
        log::AppendLog,
        sequence::{Deque, HistoryRing},
    },
    module::Module,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
#[derive(Clone, Copy)]
struct Event {
    phase: u8,
    kind: char,
    storage: char,
    offset: u64,
    len: usize,
}
#[derive(Clone)]
struct Trace {
    phase: Rc<Cell<u8>>,
    events: Rc<RefCell<Vec<Event>>>,
}
impl Trace {
    fn record(&self, kind: char, storage: char, offset: u64, len: usize) {
        if self.phase.get() != 0 {
            self.events.borrow_mut().push(Event {
                phase: self.phase.get(),
                kind,
                storage,
                offset,
                len,
            })
        }
    }
}
#[derive(Clone)]
struct Memory {
    inner: VecMemory,
    trace: Trace,
    storage: char,
}
impl Backend for Memory {
    fn fresh_store_id(&self) -> Result<StoreId> {
        Ok(StoreId::from_bytes(*b"icrm.canister.01"))
    }
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, n: u64) -> Result<()> {
        self.inner.grow_to(n)
    }
    fn read(&self, o: u64, out: &mut [u8]) -> Result<()> {
        self.trace.record('r', self.storage, o, out.len());
        self.inner.read(o, out)
    }
    fn write(&mut self, o: u64, b: &[u8]) -> Result<()> {
        self.trace.record('w', self.storage, o, b.len());
        self.inner.write(o, b)
    }
    fn with_bytes<T>(
        &self,
        o: u64,
        n: usize,
        s: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.trace.record('r', self.storage, o, n);
        self.inner.with_bytes(o, n, s, f)
    }
}
fn save(
    trace: &Trace,
    directory: &str,
    label: &str,
    kind: &str,
    placement: &str,
    size: u64,
    operation: &str,
) {
    let mut csv = String::from(
        "order,phase,kind,storage,store_offset,physical_offset,bytes,region_4k_first,region_4k_last,region_64k_first,region_64k_last\n",
    );
    for (order, e) in trace.events.borrow().iter().enumerate() {
        let physical = e.offset
            + if e.storage == 'r' {
                16 * 1024 * 1024 + 64
            } else {
                0
            };
        let last = physical + (e.len as u64).saturating_sub(1);
        csv += &format!(
            "{order},{},{},{},{},{physical},{},{},{},{},{}\n",
            e.phase,
            e.kind,
            e.storage,
            e.offset,
            e.len,
            physical / 4096,
            last / 4096,
            physical / 65536,
            last / 65536
        );
    }
    std::fs::write(
        format!("{directory}/{label}-{kind}-{placement}-{size}-{operation}.csv"),
        csv,
    )
    .unwrap();
}
mod deque {
    use super::*;
    pub mod v1 {
        use super::*;
        #[derive(Persistent, MemoryContract)]
        pub struct Memory {
            pub data: Deque<u64>,
        }
    }
}
fn run_deque(label: &str, directory: &str, storage: Storage, size: u64) -> Result<()> {
    let placement = if storage == Storage::Retained {
        "retained"
    } else {
        "stable"
    };
    let trace = Trace {
        phase: Rc::new(Cell::new(0)),
        events: Rc::new(RefCell::new(vec![])),
    };
    let retained = Memory {
        inner: VecMemory::new(),
        trace: trace.clone(),
        storage: 'r',
    };
    let stable = Memory {
        inner: VecMemory::new(),
        trace: trace.clone(),
        storage: 's',
    };
    let mut store = Store::format(HybridMemory::new(retained, stable))?;
    let root = Module::create(&mut store, |tx| {
        Ok(deque::v1::Memory {
            data: cdk_rsx_store::storage::with_storage(tx, storage, |tx| Ok(Deque::new(tx)?))?,
        })
    })?;
    let actor = Actor::bind(&store, root, |_, saved| Ok(saved.data))?;
    for start in (0..size).step_by(512) {
        store = Store::open(store.into_memory())?;
        actor.update(&mut store, |data| {
            for value in start..(start + 512).min(size) {
                data.push_back(value)?;
            }
            Ok(())
        })?;
    }
    let stats = store.stats()?;
    let snapshot = store.into_memory();
    for operation in ["read-single", "remove32"] {
        trace.events.borrow_mut().clear();
        trace.phase.set(1);
        let mut store = Store::open(snapshot.clone())?;
        if operation == "read-single" {
            actor.read(&store, |data| {
                trace.phase.set(2);
                assert_eq!(data.get(size / 2)?, Some(size / 2));
                trace.phase.set(3);
                Ok(())
            })?;
        } else {
            actor.update(&mut store, |data| {
                trace.phase.set(2);
                for value in 0..32 {
                    assert_eq!(data.pop_front()?, Some(value));
                }
                trace.phase.set(3);
                Ok(())
            })?;
        }
        trace.phase.set(0);
        let after = store.stats()?;
        println!(
            "{label},deque,{placement},{size},{operation},{},{},{},{}",
            stats.allocated_blocks,
            after.allocated_blocks,
            stats.allocated_bytes,
            after.allocated_bytes
        );
        save(
            &trace, directory, label, "deque", placement, size, operation,
        );
    }
    Ok(())
}
mod log {
    use super::*;
    pub mod v1 {
        use super::*;
        #[derive(Persistent, MemoryContract)]
        pub struct Memory {
            pub data: AppendLog<u64>,
        }
    }
}
fn run_log(label: &str, directory: &str, storage: Storage, size: u64) -> Result<()> {
    let placement = if storage == Storage::Retained {
        "retained"
    } else {
        "stable"
    };
    let trace = Trace {
        phase: Rc::new(Cell::new(0)),
        events: Rc::new(RefCell::new(vec![])),
    };
    let retained = Memory {
        inner: VecMemory::new(),
        trace: trace.clone(),
        storage: 'r',
    };
    let stable = Memory {
        inner: VecMemory::new(),
        trace: trace.clone(),
        storage: 's',
    };
    let mut store = Store::format(HybridMemory::new(retained, stable))?;
    let root = Module::create(&mut store, |tx| {
        Ok(log::v1::Memory {
            data: cdk_rsx_store::storage::with_storage(tx, storage, |tx| Ok(AppendLog::new(tx)?))?,
        })
    })?;
    let actor = Actor::bind(&store, root, |_, saved| Ok(saved.data))?;
    for start in (0..size).step_by(512) {
        store = Store::open(store.into_memory())?;
        actor.update(&mut store, |data| {
            for value in start..(start + 512).min(size) {
                assert_eq!(data.append(value)?, value);
            }
            Ok(())
        })?;
    }
    let stats = store.stats()?;
    let snapshot = store.into_memory();
    for operation in ["read-single", "remove32"] {
        trace.events.borrow_mut().clear();
        trace.phase.set(1);
        let mut store = Store::open(snapshot.clone())?;
        if operation == "read-single" {
            actor.read(&store, |data| {
                trace.phase.set(2);
                assert_eq!(data.get(size / 2)?, Some(size / 2));
                trace.phase.set(3);
                Ok(())
            })?;
        } else {
            actor.update(&mut store, |data| {
                trace.phase.set(2);
                assert_eq!(data.prune_before(32, 32)?.removed, 32);
                trace.phase.set(3);
                Ok(())
            })?;
        }
        trace.phase.set(0);
        let after = store.stats()?;
        println!(
            "{label},log,{placement},{size},{operation},{},{},{},{}",
            stats.allocated_blocks,
            after.allocated_blocks,
            stats.allocated_bytes,
            after.allocated_bytes
        );
        save(&trace, directory, label, "log", placement, size, operation);
    }
    Ok(())
}
mod ring {
    use super::*;
    pub mod v1 {
        use super::*;
        #[derive(Persistent, MemoryContract)]
        pub struct Memory {
            pub data: HistoryRing<u64>,
        }
    }
}
fn run_ring(label: &str, directory: &str, storage: Storage, size: u64) -> Result<()> {
    let placement = if storage == Storage::Retained {
        "retained"
    } else {
        "stable"
    };
    let trace = Trace {
        phase: Rc::new(Cell::new(0)),
        events: Rc::new(RefCell::new(vec![])),
    };
    let retained = Memory {
        inner: VecMemory::new(),
        trace: trace.clone(),
        storage: 'r',
    };
    let stable = Memory {
        inner: VecMemory::new(),
        trace: trace.clone(),
        storage: 's',
    };
    let mut store = Store::format(HybridMemory::new(retained, stable))?;
    let root = Module::create(&mut store, |tx| {
        Ok(ring::v1::Memory {
            data: cdk_rsx_store::storage::with_storage(tx, storage, |tx| {
                Ok(HistoryRing::new(tx, size)?)
            })?,
        })
    })?;
    let actor = Actor::bind(&store, root, |_, saved| Ok(saved.data))?;
    for start in (0..size).step_by(512) {
        store = Store::open(store.into_memory())?;
        actor.update(&mut store, |data| {
            for value in start..(start + 512).min(size) {
                assert_eq!(data.push(value)?, value);
            }
            Ok(())
        })?;
    }
    let stats = store.stats()?;
    let snapshot = store.into_memory();
    for operation in ["read-single"] {
        trace.events.borrow_mut().clear();
        trace.phase.set(1);
        let mut store = Store::open(snapshot.clone())?;
        if operation == "read-single" {
            actor.read(&store, |data| {
                trace.phase.set(2);
                assert_eq!(data.get(size / 2)?, Some(size / 2));
                trace.phase.set(3);
                Ok(())
            })?;
        } else {
            actor.update(&mut store, |data| {
                trace.phase.set(2);
                trace.phase.set(3);
                Ok(())
            })?;
        }
        trace.phase.set(0);
        let after = store.stats()?;
        println!(
            "{label},ring,{placement},{size},{operation},{},{},{},{}",
            stats.allocated_blocks,
            after.allocated_blocks,
            stats.allocated_bytes,
            after.allocated_bytes
        );
        save(&trace, directory, label, "ring", placement, size, operation);
    }
    Ok(())
}
fn main() -> Result<()> {
    let label = std::env::args().nth(1).unwrap();
    let directory = std::env::args().nth(2).unwrap();
    println!(
        "variant,collection,storage,size,operation,before_blocks,after_blocks,before_bytes,after_bytes"
    );
    for storage in [Storage::Retained, Storage::Stable] {
        for size in [10000, 100000] {
            run_deque(&label, &directory, storage, size)?;
            run_log(&label, &directory, storage, size)?;
            run_ring(&label, &directory, storage, size)?;
        }
    }
    Ok(())
}
