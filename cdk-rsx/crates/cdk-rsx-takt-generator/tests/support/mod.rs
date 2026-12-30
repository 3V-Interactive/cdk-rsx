#![allow(dead_code)]
use crate::memory::{Error, Progress};
use cdk_rsx_reactor::{
    Reactor, ReactorView, Result,
    memory::v1::{ReactorMemory, RuntimeMemory as TransportMemory},
};
use cdk_rsx_store::{Actor, ChildSlot, MemoryKey, ModuleMemory, Scope, Store};
use cdk_rsx_takt::{
    Engine, EngineView, Principal, Runtime,
    memory::v1::{RuntimeMemory, Workflow},
};
use std::rc::Rc;

struct Root;
cdk_rsx_store::module_children! { struct Children {
    runtime: ChildSlot<RuntimeMemory>,
    workflow: ChildSlot<Workflow<Progress, Error>>,
    transport: ChildSlot<TransportMemory>,
    reactor: ChildSlot<ReactorMemory>,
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
            TransportMemory::CONTRACT,
            ReactorMemory::CONTRACT,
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
    pub fn with_reactor<T>(
        &self,
        send_error: fn(cdk_rsx_reactor::wire::SendError) -> Error,
        run: impl for<'a, 's> FnOnce(
            EngineView<'a, Scope<'s>, Progress, Error>,
            ReactorView<'a, Scope<'s>>,
        ) -> Result<T>,
    ) -> Result<T> {
        let id = Principal::from_slice(&[1, 1]);
        let (transport, reactor) = self.actor.with(|scope, root| {
            let children = root.children(scope, &ROOT)?;
            children.transport.attach(
                scope,
                cdk_rsx_reactor::new_runtime_memory(scope, id, 1).unwrap(),
            )?;
            children.reactor.attach(
                scope,
                cdk_rsx_reactor::new_reactor_memory(scope, Default::default()).unwrap(),
            )?;
            Ok((
                children.transport.reference(scope)?.unwrap(),
                children.reactor.reference(scope)?.unwrap(),
            ))
        })?;
        let scheduler = self.engine.runtime_handle().scheduler().clone();
        let reactor = self.actor.read(|scope, _| {
            Ok(
                cdk_rsx_reactor::Runtime::bind(scope, transport, id, 1, scheduler)
                    .and_then(|runtime| Reactor::bind(scope, reactor, Default::default(), runtime)),
            )
        })??;
        self.engine
            .bind_coordinated(reactor.clone(), Rc::new(|_| {}), send_error)?;
        self.actor
            .with(|scope, _| Ok(run(self.engine.view(scope), reactor.view(scope))))?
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

/// Both generated fixtures select Fail on exhaustion. Preserve the typed
/// refusal if the operation ran. Only an unstarted task times out.
pub fn assert_expiry(
    engine: &EngineView<'_, Scope<'_>, Progress, Error>,
    id: u64,
    first_at: u64,
    deadline: u64,
) -> Result<()> {
    use cdk_rsx_takt::{Failure, Status};
    let saved = engine.snapshot(id)?.unwrap();
    let expected = if first_at >= deadline {
        Failure::Timeout
    } else {
        Failure::App(Error::Rejected)
    };
    assert_eq!(saved.status, Status::Failed(expected));
    assert!(saved.nodes.is_empty());
    assert_eq!(engine.pending()?, 0);
    Ok(())
}
