#![allow(dead_code)]
use cdk_rsx_reactor::Result;
use cdk_rsx_store::{Actor, ChildSlot, MemoryKey, ModuleMemory, Scope, Store};
use cdk_rsx_takt::{
    Engine, Runtime, RuntimeSettings, Settings,
    memory::v1::{RuntimeMemory, Workflow},
};
use std::rc::Rc;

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
}
impl Engines {
    pub fn new(settings: Settings, global: RuntimeSettings) -> Result<Self> {
        let store = Store::default();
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
        Self::bind(store, actor, settings, global)
    }
    fn bind(
        store: Store,
        actor: Actor<Root>,
        settings: Settings,
        global: RuntimeSettings,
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
        })
    }
    pub fn with<R>(&self, run: impl for<'s> FnOnce(&Scope<'s>) -> Result<R>) -> Result<R> {
        self.actor.with(|scope, _| Ok(run(scope)))?
    }
    pub fn reopen(self, settings: Settings, global: RuntimeSettings) -> Result<Self> {
        let Self {
            actor,
            store,
            first,
            second,
            runtime,
        } = self;
        drop((first, second, runtime, actor));
        let actor = store.open(&ROOT)?;
        Self::bind(store, actor, settings, global)
    }
}
