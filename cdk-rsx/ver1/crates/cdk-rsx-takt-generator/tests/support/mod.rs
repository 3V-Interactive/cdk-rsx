#![allow(dead_code)]
use crate::memory::{Error, Progress};
use cdk_rsx_reactor::Result;
use cdk_rsx_store::{Actor, ChildSlot, MemoryKey, ModuleMemory, Scope, Store};
use cdk_rsx_takt::{
    Engine, EngineView, Runtime,
    memory::v1::{RuntimeMemory, Workflow},
};
use std::rc::Rc;

struct Root;
cdk_rsx_store::module_children! { struct Children {
    runtime: ChildSlot<RuntimeMemory>,
    workflow: ChildSlot<Workflow<Progress, Error>>,
} }
const ROOT: MemoryKey<Root> = unsafe { MemoryKey::new() };
const PHYSICAL: cdk_rsx_memory_abi::Physical =
    cdk_rsx_memory_abi::physical::<cdk_rsx_store::PhysicalModule<Root>>();
unsafe impl ModuleMemory for Root {
    type Data = ();
    type Children = Children;
    const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "takt/generated-deadline-test/v1",
        &[include_str!("mod.rs")],
        &[
            RuntimeMemory::CONTRACT,
            <Workflow<Progress, Error>>::CONTRACT,
        ],
    );
    fn physical_contract() -> [u8; 32] {
        PHYSICAL.digest()
    }
}
pub struct Harness {
    actor: Actor<Root>,
    engine: Engine<Progress, Error>,
}
impl Harness {
    pub fn new() -> Result<Self> {
        let store = Store::default();
        let actor = store.install(&ROOT, |scope| {
            let root = scope.create(&ROOT, ())?;
            let children = root.reference().children(scope, &ROOT)?;
            children
                .runtime
                .attach(scope, RuntimeMemory::create(scope)?)?;
            children.workflow.attach(scope, Workflow::create(scope)?)?;
            drop(children);
            Ok(root)
        })?;
        let (runtime, workflow) = actor.read(|scope, root| {
            let children = root.children(scope, &ROOT)?;
            Ok((
                children.runtime.reference(scope)?.unwrap(),
                children.workflow.reference(scope)?.unwrap(),
            ))
        })?;
        let scheduler = cdk_rsx_reactor::scheduler::Scheduler::new(Default::default())?;
        let runtime = Runtime::bind(runtime, Default::default(), scheduler)?;
        let engine = Engine::bind(workflow, 1, Default::default(), Rc::clone(&runtime))?;
        Ok(Self { actor, engine })
    }
    pub fn with<T>(
        &self,
        run: impl for<'a, 's> FnOnce(EngineView<'a, Scope<'s>, Progress, Error>) -> Result<T>,
    ) -> Result<T> {
        self.actor
            .with(|scope, _| Ok(run(self.engine.view(scope))))?
    }
}
pub fn pump(
    engine: &EngineView<'_, Scope<'_>, Progress, Error>,
    definition: &impl cdk_rsx_takt::Definition<Data = Progress, Error = Error>,
    now: u64,
) -> Result<()> {
    for _ in 0..64 {
        match engine.run_one(definition, now)? {
            cdk_rsx_takt::Run::Idle => return Ok(()),
            cdk_rsx_takt::Run::Progress => {}
            _ => panic!("deadline test unexpectedly launched a remote operation"),
        }
    }
    panic!("deadline test did not become idle")
}
