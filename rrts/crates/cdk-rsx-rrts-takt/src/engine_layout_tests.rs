//! Transient service layout and optional definition binding, without executing a graph.
use super::*;
use cdk_rsx_store::{Actor, ChildSlot, MemoryKey, ModuleMemory, Store};
use std::mem::size_of;

struct Root;
cdk_rsx_store::module_children! { struct Children {
    runtime: ChildSlot<Mem::RuntimeMemory>,
    workflow: ChildSlot<Mem::Workflow<u64, u32>>,
} }
const ROOT: MemoryKey<Root> = unsafe { MemoryKey::new() };
const PHYSICAL: cdk_rsx_memory_abi::Physical =
    cdk_rsx_memory_abi::physical::<cdk_rsx_store::PhysicalModule<Root>>();
unsafe impl ModuleMemory for Root {
    type Data = ();
    type Children = Children;
    const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "takt/optional-definition-layout-test/v1",
        &[include_str!("engine_layout_tests.rs")],
        &[Mem::RuntimeMemory::CONTRACT, <Mem::Workflow<u64, u32>>::CONTRACT],
    );
    fn physical_contract() -> [u8; 32] { PHYSICAL.digest() }
}

fn engine() -> Result<(Actor<Root>, Engine<u64, u32>)> {
    let store = cdk_rsx_common::hylix::initialize(Store::default(), [0x4d; 32])?;
    let actor = store.install(&ROOT, |scope| {
        let root = scope.create(&ROOT, ())?;
        let children = root.reference().children(scope, &ROOT)?;
        children.runtime.attach(scope, Mem::RuntimeMemory::create(scope)?)?;
        children.workflow.attach(scope, Mem::Workflow::create(scope)?)?;
        drop(children);
        Ok(root)
    })?;
    let (runtime, workflow) = actor.read(|scope, root| {
        let children = root.children(scope, &ROOT)?;
        Ok((children.runtime.reference(scope)?.unwrap(), children.workflow.reference(scope)?.unwrap()))
    })?;
    let scheduler = cdk_rsx_reactor::scheduler::Scheduler::new(Default::default())?;
    let runtime = Runtime::bind(runtime, Default::default(), scheduler)?;
    let engine = Engine::bind(workflow, 17, Default::default(), runtime)?;
    Ok((actor, engine))
}

struct TestDefinition<const CUSTOM: bool>;
impl<const CUSTOM: bool> Definition for TestDefinition<CUSTOM> {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "tests.optional-definition";
    const VERSION: u32 = 1;
    const SIGNATURE: Option<[u8; 32]> = Some([7; 32]);
    const START: u32 = 0;
    const DATA_BYTES: Option<fn(&u64) -> usize> = if CUSTOM { Some(|_| 32) } else { None };
    const ERROR_BYTES: Option<fn(&u32) -> usize> = if CUSTOM { Some(|_| 16) } else { None };
    fn step(&self, _: u32, value: &u64, _: &Context) -> Step<u64, u32> {
        Step::Succeed(*value)
    }
}

#[test]
fn optional_definition_is_pointer_sized_and_allocated_only_for_opt_in() -> Result<()> {
    type OptionalState = std::cell::OnceCell<Box<PayloadSizing<u64, u32>>>;
    assert_eq!(size_of::<OptionalState>(), size_of::<usize>());
    eprintln!("RRts Engine={}, inline optional definition={}, boxed bounds={}, pointer={}",
        size_of::<Engine<u64, u32>>(), size_of::<OptionalState>(),
        size_of::<PayloadSizing<u64, u32>>(), size_of::<usize>());
    let (_actor, engine) = engine()?;
    for _ in 0..4 {
        assert_eq!(engine.bind_definition::<TestDefinition<false>>()?, Some([7; 32]));
        assert!(engine.payload_sizing.get().is_none(), "default binding must not allocate optional state");
    }
    engine.bind_definition::<TestDefinition<true>>()?;
    let state = engine.payload_sizing.get().unwrap().as_ref();
    let pointer = std::ptr::from_ref(state);
    assert_eq!(state.data.map(|size| size(&1)), Some(32));
    assert_eq!(state.error.map(|size| size(&1)), Some(16));
    engine.bind_definition::<TestDefinition<true>>()?;
    assert!(std::ptr::eq(pointer, engine.payload_sizing.get().unwrap().as_ref()));
    Ok(())
}
