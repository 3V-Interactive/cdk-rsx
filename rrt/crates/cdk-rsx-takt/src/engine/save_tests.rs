use super::*;
use cdk_rsx_store::{ChildSlot, MemoryKey, ModuleMemory, Store};

struct Root;
cdk_rsx_store::module_children! { struct Children {
    runtime: ChildSlot<Mem::RuntimeMemory>,
    workflow: ChildSlot<Mem::Workflow<u64, u32>>,
} }
const KEY: MemoryKey<Root> = unsafe { MemoryKey::new() };
const PHYSICAL: cdk_rsx_memory_abi::Physical =
    cdk_rsx_memory_abi::physical::<cdk_rsx_store::PhysicalModule<Root>>();
unsafe impl ModuleMemory for Root {
    type Data = ();
    type Children = Children;
    const CONTRACT: [u8; 32] =
        cdk_rsx_memory_abi::semantic_source("test/takt-detached-save-root", &[]);
    fn physical_contract() -> [u8; 32] {
        PHYSICAL.digest()
    }
}

struct Flow;
impl Definition for Flow {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "test/detached-save";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    fn kind(&self, _: u32) -> NodeKind {
        NodeKind::Control
    }
    fn step(&self, _: u32, input: &u64, _: &Context) -> Step<u64, u32> {
        Step::Succeed(*input)
    }
}

#[test]
fn failed_row_loans_leave_saved_and_detached_values_unchanged() -> Result<()> {
    let store = Store::default();
    let actor = store.install(&KEY, |scope| {
        let root = scope.create(&KEY, ())?;
        let children = root.reference().children(scope, &KEY)?;
        children
            .runtime
            .attach(scope, Mem::RuntimeMemory::create(scope)?)?;
        children
            .workflow
            .attach(scope, Mem::Workflow::create(scope)?)?;
        drop(children);
        Ok(root)
    })?;
    let (runtime, workflow) = actor.read(|scope, root| {
        let children = root.children(scope, &KEY)?;
        Ok((
            children.runtime.reference(scope)?.unwrap(),
            children.workflow.reference(scope)?.unwrap(),
        ))
    })?;
    let runtime = Runtime::bind(
        runtime,
        Default::default(),
        cdk_rsx_reactor::scheduler::Scheduler::new(Default::default())?,
    )?;
    let engine = Engine::bind(workflow, 1, Default::default(), runtime)?;
    actor.with(|scope, _| {
        Ok((|| -> Result<()> {
            let engine = engine.view(scope);
            let id = engine.send(&Flow, 11, 0, 0)?.unwrap();
            let mut execution = engine.execution(id)?.unwrap();
            let mut node = engine.node_entry(&execution, 0)?.unwrap();
            node.data = SavedRc::new(22);
            node.step = 7;
            let nodes = execution.nodes.clone();
            let held = nodes.read(scope)?;
            assert!(matches!(
                engine.save_node(&execution, &mut node),
                Err(Error::Memory(cdk_rsx_store::Error::Borrowed))
            ));
            assert_eq!(*held.get(&0).unwrap().data, 11);
            assert_eq!(held.get(&0).unwrap().step, 0);
            assert_eq!(*node.data, 22);
            assert_eq!(node.step, 7);
            drop(held);
            engine.save_node(&execution, &mut node)?;
            assert_eq!(*node.data, 11, "old owner leaves through detached row");
            assert_eq!(*nodes.read(scope)?.get(&0).unwrap().data, 22);
            drop(node);

            execution.version = 2;
            execution.input = SavedRc::new(33);
            let held = engine.read_state()?;
            assert!(matches!(
                engine.save_execution(&mut execution),
                Err(Error::Memory(cdk_rsx_store::Error::Borrowed))
            ));
            assert_eq!(held.executions.get(&id).unwrap().version, 1);
            assert_eq!(*held.executions.get(&id).unwrap().input, 11);
            assert_eq!(execution.version, 2);
            assert_eq!(*execution.input, 33);
            drop(held);
            engine.save_execution(&mut execution)?;
            assert_eq!(*execution.input, 11);
            assert_eq!(engine.read_state()?.executions.get(&id).unwrap().version, 2);
            assert_eq!(*engine.read_state()?.executions.get(&id).unwrap().input, 33);
            drop(execution);

            // A callback can remove a row before detached publication. The
            // original insertion behavior still restores that exact row.
            let mut execution = engine.execution(id)?.unwrap();
            let mut node = engine.node_entry(&execution, 0)?.unwrap();
            let removed = nodes.write(scope)?.remove(&0).unwrap();
            drop(removed);
            engine.save_node(&execution, &mut node)?;
            assert_eq!(*nodes.read(scope)?.get(&0).unwrap().data, 22);
            drop(node);
            let removed = engine.write_state()?.executions.remove(&id).unwrap();
            drop(removed);
            engine.save_execution(&mut execution)?;
            assert_eq!(engine.read_state()?.executions.get(&id).unwrap().version, 2);
            assert_eq!(*engine.read_state()?.executions.get(&id).unwrap().input, 33);
            drop(execution);
            Ok(())
        })())
    })??;
    Ok(())
}
