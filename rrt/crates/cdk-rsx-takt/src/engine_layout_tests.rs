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

const NAMESPACE: u64 = 17;
fn engine() -> Result<(Actor<Root>, Engine<u64, u32>)> {
    let store = Store::default();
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
    let engine = Engine::bind(workflow, NAMESPACE, Default::default(), runtime)?;
    Ok((actor, engine))
}

struct TestDefinition<const CUSTOM: bool, const LOCAL: u8>;
impl<const CUSTOM: bool, const LOCAL: u8> Definition for TestDefinition<CUSTOM, LOCAL> {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "tests.optional-definition";
    const VERSION: u32 = 1;
    const SIGNATURE: Option<[u8; 32]> = Some([7; 32]);
    const START: u32 = 0;
    const DATA_BYTES: Option<fn(&u64) -> usize> = if CUSTOM { Some(|_| 32) } else { None };
    const ERROR_BYTES: Option<fn(&u32) -> usize> = if CUSTOM { Some(|_| 16) } else { None };
    const LOCAL_UPGRADE_SOURCE: Option<[u8; 32]> = if LOCAL == 0 { None } else { Some([LOCAL; 32]) };
    fn step(&self, _: u32, value: &u64, _: &Context) -> Step<u64, u32> {
        Step::Succeed(*value)
    }
}

#[test]
fn optional_definition_is_pointer_sized_and_allocated_only_for_opt_in() -> Result<()> {
    type OptionalState = std::cell::OnceCell<Box<DefinitionState<u64, u32>>>;
    assert_eq!(size_of::<OptionalState>(), size_of::<usize>());
    eprintln!("RRT Engine={}, inline optional definition={}, boxed definition={}, pointer={}",
        size_of::<Engine<u64, u32>>(), size_of::<OptionalState>(),
        size_of::<DefinitionState<u64, u32>>(), size_of::<usize>());
    {
        let (_actor, engine) = engine()?;
        for _ in 0..4 {
            assert_eq!(engine.bind_definition::<TestDefinition<false, 0>>()?, Some([7; 32]));
            assert!(engine.definition.get().is_none(), "default binding must not allocate optional state");
        }
    }
    {
        let (_actor, engine) = engine()?;
        engine.bind_definition::<TestDefinition<true, 0>>()?;
        let state = engine.definition.get().unwrap().as_ref();
        let pointer = std::ptr::from_ref(state);
        assert_eq!(state.data.map(|size| size(&1)), Some(32));
        assert_eq!(state.error.map(|size| size(&1)), Some(16));
        assert!(state.local.get().is_none());
        engine.bind_definition::<TestDefinition<true, 0>>()?;
        assert!(std::ptr::eq(pointer, engine.definition.get().unwrap().as_ref()));
    }
    {
        let (_actor, engine) = engine()?;
        type Local = TestDefinition<false, 1>;
        let expected = crate::migration::signature::<Local>(NAMESPACE);
        assert_eq!(engine.bind_definition::<Local>()?, expected);
        let pointer = std::ptr::from_ref(engine.definition.get().unwrap().as_ref());
        assert_ne!(expected, crate::migration::signature::<Local>(NAMESPACE + 1));
        assert!(matches!(engine.bind_definition::<TestDefinition<false, 2>>(),
            Err(Error::InvalidInput("bound local-work definition differs"))));
        assert_eq!(engine.bind_definition::<Local>()?, expected);
        assert!(std::ptr::eq(pointer, engine.definition.get().unwrap().as_ref()));
    }
    Ok(())
}
