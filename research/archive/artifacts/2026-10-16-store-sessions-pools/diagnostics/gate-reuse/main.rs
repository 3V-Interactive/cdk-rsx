use cdk_rsx_store::{
    HybridMemory, Memory as Backend, MemoryContract, Persistent, Result, Storage, Store, StoreId,
    VecMemory, binding::Actor, module::Module,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
#[derive(Clone)]
struct Event {
    phase: u8,
    step: u64,
    kind: char,
    storage: char,
    offset: u64,
    len: usize,
    head: Vec<u8>,
}
#[derive(Clone)]
struct Trace {
    phase: Rc<Cell<u8>>,
    step: Rc<Cell<u64>>,
    events: Rc<RefCell<Vec<Event>>>,
}
impl Trace {
    fn record(&self, kind: char, storage: char, offset: u64, bytes: &[u8]) {
        if self.phase.get() != 0 {
            self.events.borrow_mut().push(Event {
                phase: self.phase.get(),
                step: self.step.get(),
                kind,
                storage,
                offset,
                len: bytes.len(),
                head: bytes[..bytes.len().min(96)].to_vec(),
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
        self.inner.read(o, out)?;
        self.trace.record('r', self.storage, o, out);
        Ok(())
    }
    fn write(&mut self, o: u64, b: &[u8]) -> Result<()> {
        self.trace.record('w', self.storage, o, b);
        self.inner.write(o, b)
    }
    fn with_bytes<T>(
        &self,
        o: u64,
        n: usize,
        s: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.inner.with_bytes(o, n, s, |bytes| {
            self.trace.record('r', self.storage, o, bytes);
            f(bytes)
        })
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
        "order,phase,step,kind,storage,store_offset,physical_offset,bytes,region_4k_first,region_4k_last,region_64k_first,region_64k_last,first_96_bytes_hex\n",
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
            "{order},{},{},{},{},{},{physical},{},{},{},{},{},{}\n",
            e.phase,
            e.step,
            e.kind,
            e.storage,
            e.offset,
            e.len,
            physical / 4096,
            last / 4096,
            physical / 65536,
            last / 65536,
            e.head.iter().map(|b| format!("{b:02x}")).collect::<String>()
        );
    }
    std::fs::write(
        format!("{directory}/{label}-{kind}-{placement}-{size}-{operation}.csv"),
        csv,
    )
    .unwrap();
}

#[path = "../../mutation-gates/fixture/canister/src/workload/mod.rs"]
mod workload;
use rsx_mutation_gates_protocol::{Kind, Operation};
mod root {
    pub mod memory {
        pub mod v1 {
            use cdk_rsx_store::{MemoryContract, Persistent};
            #[derive(Persistent, MemoryContract)]
            pub struct Memory {
                pub(crate) workload: crate::workload::memory::v1::MemoryHandle,
            }
        }
    }
}
fn run(label: &str, directory: &str, storage: Storage) -> Result<()> {
    let placement = if storage == Storage::Retained { "retained" } else { "stable" };
    let trace = Trace {
        phase: Rc::new(Cell::new(0)),
        step: Rc::new(Cell::new(0)),
        events: Rc::new(RefCell::new(vec![])),
    };
    let retained = Memory { inner: VecMemory::new(), trace: trace.clone(), storage: 'r' };
    let stable = Memory { inner: VecMemory::new(), trace: trace.clone(), storage: 's' };
    let mut store = Store::format(HybridMemory::new(retained, stable))?;
    let root = Module::create(&mut store, |tx| Ok(root::memory::v1::Memory {
        workload: workload::memory::v1::new(tx, storage)?,
    }))?;
    let actor = Actor::bind(&store, root, |_, saved| Ok(workload::Workload::bind(saved.workload)))?;
    for start in (0..100000).step_by(512) {
        store = Store::open(store.into_memory())?;
        actor.update(&mut store, |app| app.fill(Kind::Map, start, (100000-start).min(512)))?;
    }
    store = Store::open(store.into_memory())?;
    actor.update(&mut store, |app| app.fill(Kind::QueueDeque, 0, 256))?;
    actor.read(&store, |app| {
        assert_eq!(app.len(Kind::Map)?, 100000);
        assert_eq!(app.read(Kind::QueueDeque, &(0..256).collect::<Vec<_>>())?, (0..256).map(Some).collect::<Vec<_>>());
        Ok(())
    })?;
    let populated = store.into_memory();
    for (name, drained, operation) in [
        ("first-pop", 0, Operation::Pop),
        ("chunk-boundary-pop", 15, Operation::Pop),
        ("drained-reuse", 256, Operation::Insert(256)),
    ] {
        let mut store = Store::open(populated.clone())?;
        if drained != 0 {
            actor.update(&mut store, |app| {
                assert_eq!(app.drain(drained)?, (0..drained).collect::<Vec<_>>());
                Ok(())
            })?;
        }
        let stats = store.stats()?;
        let prepared = store.into_memory();
        trace.events.borrow_mut().clear();
        trace.phase.set(1);
        let mut store = Store::open(prepared)?;
        actor.update(&mut store, |app| {
            trace.phase.set(2);
            trace.step.set(1);
            let result = app.apply(Kind::QueueDeque, operation)?;
            assert_eq!(result, match operation { Operation::Pop => vec![drained], _ => vec![] });
            trace.phase.set(3);
            Ok(())
        })?;
        trace.phase.set(0);
        let after = store.stats()?;
        actor.read(&store, |app| {
            let expected = match operation { Operation::Pop => (drained + 1..256).collect::<Vec<_>>(), _ => vec![256] };
            assert_eq!(app.len(Kind::QueueDeque)?, expected.len() as u64);
            assert_eq!(app.read(Kind::QueueDeque, &(0..expected.len() as u64).collect::<Vec<_>>())?, expected.into_iter().map(Some).collect::<Vec<_>>());
            Ok(())
        })?;
        println!("{label},deque,{placement},{},{name},{},{},{},{}", 256-drained, stats.allocated_blocks, after.allocated_blocks, stats.allocated_bytes, after.allocated_bytes);
        save(&trace, directory, label, "deque", placement, 256-drained, name);
    }
    Ok(())
}
fn main() -> Result<()> {
    let label = std::env::args().nth(1).unwrap();
    let directory = std::env::args().nth(2).unwrap();
    println!("variant,collection,storage,size,operation,before_blocks,after_blocks,before_bytes,after_bytes");
    for storage in [Storage::Retained, Storage::Stable] { run(&label, &directory, storage)?; }
    Ok(())
}
