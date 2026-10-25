#![allow(dead_code)]
use cdk_rsx_common::Result;
use cdk_rsx_platform::memory::VecMemory;
use cdk_rsx_engine_hylix::{Arena, Block, Storage};
use cdk_rsx_store::{Actor, ChildSlot, MemoryKey, ModuleMemory, Scope, Store};
use cdk_rsx_takt::{
    Engine, Runtime, RuntimeSettings, Settings,
    memory::v1::{RuntimeMemory, Workflow},
};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Allocations {
    pub live_blocks: usize,
    pub live_bytes: u64,
    pub allocated: u64,
    pub deallocated: u64,
    pub high_water: u64,
}
#[derive(Default)]
struct Ledger {
    live: BTreeMap<(u64, u64), u64>,
    counts: Allocations,
}
struct CountedArena {
    arena: Arena<VecMemory>,
    ledger: Rc<RefCell<Ledger>>,
}
impl CountedArena {
    fn allocated(&self, block: Block, len: u64) {
        if block.is_null() {
            return;
        }
        let mut ledger = self.ledger.borrow_mut();
        assert!(
            ledger
                .live
                .insert((block.offset(), block.generation()), len)
                .is_none()
        );
        ledger.counts.allocated += 1;
        ledger.counts.live_blocks += 1;
        ledger.counts.live_bytes += len;
        ledger.counts.high_water = self.arena.high_water().unwrap();
    }
    fn deallocated(&self, block: Block) {
        if block.is_null() {
            return;
        }
        let mut ledger = self.ledger.borrow_mut();
        let len = ledger
            .live
            .remove(&(block.offset(), block.generation()))
            .expect("exact live allocation retired once");
        ledger.counts.deallocated += 1;
        ledger.counts.live_blocks -= 1;
        ledger.counts.live_bytes -= len;
    }
}
impl Storage for CountedArena {
    fn frame_begin(&self, writable: bool) -> cdk_rsx_engine_hylix::Result<()> { self.arena.frame_begin(writable) }
    fn frame_finish(&mut self) -> cdk_rsx_engine_hylix::Result<()> { self.arena.frame_finish() }
    fn frame_discard(&self) { self.arena.frame_discard(); }

    fn allocate(&mut self, len: u64) -> cdk_rsx_engine_hylix::Result<Block> {
        let block = self.arena.allocate(len)?;
        self.allocated(block, len);
        Ok(block)
    }
    fn deallocate(&mut self, block: Block) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.deallocate(block)?;
        self.deallocated(block);
        Ok(())
    }
    fn resize(&mut self, block: Block, len: u64) -> cdk_rsx_engine_hylix::Result<Block> {
        let resized = self.arena.resize(block, len)?;
        if resized == block && !block.is_null() {
            let mut ledger = self.ledger.borrow_mut();
            let old = ledger
                .live
                .insert((block.offset(), block.generation()), len)
                .unwrap();
            ledger.counts.live_bytes = ledger.counts.live_bytes - old + len;
        } else {
            self.deallocated(block);
            self.allocated(resized, len);
        }
        Ok(resized)
    }
    fn len(&self, block: Block) -> cdk_rsx_engine_hylix::Result<u64> {
        self.arena.len(block)
    }
    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.read(block, at, out)
    }
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.write(block, at, bytes)
    }
}

struct Root;
cdk_rsx_store::module_children! { struct Children {
    runtime:ChildSlot<RuntimeMemory>,
    first:ChildSlot<Workflow<u64,u32>>,
    second:ChildSlot<Workflow<u64,u32>>,
} }
const ROOT: MemoryKey<Root> = unsafe { MemoryKey::new() };
const PHYSICAL: cdk_rsx_memory_abi::Physical =
    cdk_rsx_memory_abi::physical::<cdk_rsx_store::PhysicalModule<Root>>();
unsafe impl ModuleMemory for Root {
    type Data = ();
    type Children = Children;
    const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "takt/test-root/v1",
        &[include_str!("mod.rs")],
        &[RuntimeMemory::CONTRACT, <Workflow<u64, u32>>::CONTRACT],
    );
    fn physical_contract() -> [u8; 32] {
        PHYSICAL.digest()
    }
}
pub struct Engines {
    actor: Actor<Root>,
    pub store: Store,
    pub first: Engine<u64, u32>,
    pub second: Engine<u64, u32>,
    pub runtime: Rc<Runtime>,
    ledger: Rc<RefCell<Ledger>>,
}
impl Engines {
    pub fn new(settings: Settings, global: RuntimeSettings) -> Result<Self> {
        let ledger = Rc::new(RefCell::new(Ledger::default()));
        let arena = Arena::format(VecMemory::new(), [0xa9; 32]).unwrap();
        let store = Store::default().with_hylix(CountedArena {
            arena,
            ledger: ledger.clone(),
        })?;
        let actor = store.install(&ROOT, |scope| {
            let root = scope.create(&ROOT, ())?;
            let children = root.reference().children(scope, &ROOT)?;
            children
                .runtime
                .attach(scope, RuntimeMemory::create(scope)?)?;
            children.first.attach(scope, Workflow::create(scope)?)?;
            children.second.attach(scope, Workflow::create(scope)?)?;
            drop(children);
            Ok(root)
        })?;
        Self::bind(store, actor, settings, global, ledger)
    }
    fn bind(
        store: Store,
        actor: Actor<Root>,
        settings: Settings,
        global: RuntimeSettings,
        ledger: Rc<RefCell<Ledger>>,
    ) -> Result<Self> {
        let (runtime, first, second) = actor.read(|scope, root| {
            let children = root.children(scope, &ROOT)?;
            Ok((
                children.runtime.reference(scope)?.unwrap(),
                children.first.reference(scope)?.unwrap(),
                children.second.reference(scope)?.unwrap(),
            ))
        })?;
        let scheduler = cdk_rsx_reactor::scheduler::Scheduler::new(Default::default())?;
        let runtime = Runtime::bind(runtime, global, scheduler)?;
        Ok(Self {
            actor,
            store,
            first: Engine::bind(first, 1, settings, runtime.clone())?,
            second: Engine::bind(second, 2, settings, runtime.clone())?,
            runtime,
            ledger,
        })
    }
    pub fn with<R>(&self, run: impl for<'s> FnOnce(&Scope<'s>) -> Result<R>) -> Result<R> {
        self.actor.with(|scope, _| Ok(run(scope)))?
    }
    pub fn allocations(&self) -> Allocations {
        self.ledger.borrow().counts
    }
    pub fn reopen(self, settings: Settings, global: RuntimeSettings) -> Result<Self> {
        let Self {
            actor,
            store,
            first,
            second,
            runtime,
            ledger,
        } = self;
        drop((first, second, runtime, actor));
        let actor = store.open(&ROOT)?;
        Self::bind(store, actor, settings, global, ledger)
    }
}
