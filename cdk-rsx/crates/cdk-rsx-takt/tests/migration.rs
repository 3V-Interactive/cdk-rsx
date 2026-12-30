//! Real owner-local workflow conversion followed by target engine execution.
//! This native fixture does not admit a Wasm predecessor or relax KEEP gates.
use cdk_rsx_reactor::Result;
use cdk_rsx_store::{Actor, ChildSlot, MemoryKey, ModuleMemory, Store};
use cdk_rsx_takt::{
    memory::{
        self,
        v1::{RuntimeMemory, Workflow},
    },
    migration::{self, Node, Planner, Shape},
    *,
};

const DEADLINE: u64 = 20 * 86_400_000_000_000;
const NAMESPACE: u64 = 7;
fn old_port() -> Port<u64, u64> {
    Port {
        put: |value| value,
        get: |value| Some(value),
    }
}
fn next_port() -> Port<u128, u128> {
    Port {
        put: |value| value,
        get: |value| Some(value),
    }
}
fn old_node<F: Definition<Data = u64, Error = u32>>(id: u32, shape: Shape) -> Node<F, u64> {
    // SAFETY: the handwritten fixture definitions below declare these exact
    // stages, successors and isolated parallel scopes under their signatures.
    let node = unsafe { Node::from_compiled(id, old_port(), shape) };
    if matches!(shape, Shape::Parallel { .. }) {
        // SAFETY: Source's two branch results use the identity u64 port.
        unsafe { node.with_parallel_results(&[|_| true, |_| true]) }
    } else {
        node
    }
}
fn next_node(id: u32, shape: Shape) -> Node<Target, u128> {
    // SAFETY: exact Target declaration below, pinned in the fixture root policy.
    let node = unsafe { Node::from_compiled(id, next_port(), shape) };
    if matches!(shape, Shape::Parallel { .. }) {
        // SAFETY: Target's two branch results use the identity u128 port.
        unsafe { node.with_parallel_results(&[|_| true, |_| true]) }
    } else {
        node
    }
}
struct Source;
impl Definition for Source {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "migration/fixture";
    const VERSION: u32 = 1;
    const SIGNATURE: Option<[u8; 32]> = Some([1; 32]);
    const START: u32 = 0;
    fn step(&self, node: u32, value: &u64, _: &Context) -> Step<u64, u32> {
        match node {
            0 => Step::Next {
                node: if *value == 0 { 9 } else { 1 },
                data: *value,
            },
            1 => Step::Parallel {
                branches: vec![(2, value + 1), (3, value + 2)],
                next: Some(4),
            },
            3 => Step::Wait {
                until: DEADLINE,
                next: Some(5),
                data: *value,
            },
            _ => Step::Succeed(*value),
        }
    }
    fn join(&self, _: u32, _: &u64, branches: &[u64]) -> u64 {
        branches.iter().sum()
    }
}
struct Target;
impl Definition for Target {
    type Data = u128;
    type Error = u32;
    const ID: &'static str = Source::ID;
    const VERSION: u32 = 2;
    const SIGNATURE: Option<[u8; 32]> = Some([2; 32]);
    const START: u32 = 10;
    // Deliberately differs from the u128 generic representation.
    const DATA_BYTES: Option<fn(&u128) -> usize> =
        Some(|value| if *value >= 1_000_000 { 1024 } else { 8 });
    fn step(&self, node: u32, value: &u128, _: &Context) -> Step<u128, u32> {
        match node {
            10 => Step::Next {
                node: if *value == 0 { 19 } else { 11 },
                data: *value,
            },
            11 => Step::Parallel {
                branches: vec![(13, value + 2), (12, value + 1)],
                next: Some(14),
            },
            13 => Step::Wait {
                until: DEADLINE,
                next: Some(15),
                data: *value,
            },
            _ => Step::Succeed(*value),
        }
    }
    fn join(&self, _: u32, _: &u128, branches: &[u128]) -> u128 {
        branches[0] * 1000 + branches[1]
    }
}
fn settings() -> Settings {
    Settings {
        max_data_bytes: 8,
        ..Settings::default()
    }
}
fn plan() -> Planner<Source, Target> {
    let mut plan = Planner::new(NAMESPACE, settings(), old_port(), next_port(), |value| {
        Ok(u128::from(*value) + 100)
    })
    .unwrap();
    for (from, to, before, after) in [
        (0, 10, Shape::Plain, Shape::Plain),
        (2, 12, Shape::Plain, Shape::Plain),
        (
            3,
            13,
            Shape::Wait { next: Some(5) },
            Shape::Wait { next: Some(15) },
        ),
        (4, 14, Shape::Plain, Shape::Plain),
        (5, 15, Shape::Plain, Shape::Plain),
        (9, 19, Shape::Plain, Shape::Plain),
    ] {
        plan.move_step(old_node(from, before), next_node(to, after), |value| {
            Ok(u128::from(*value) + 100)
        })
        .unwrap();
    }
    let branches = vec![
        Planner::branch(
            old_node::<Source>(2, Shape::Plain),
            next_node(12, Shape::Plain),
            old_port(),
            next_port(),
            |value| Ok(u128::from(*value) + 100),
        ),
        Planner::branch(
            old_node::<Source>(3, Shape::Wait { next: Some(5) }),
            next_node(13, Shape::Wait { next: Some(15) }),
            old_port(),
            next_port(),
            |value| Ok(u128::from(*value) + 100),
        ),
    ];
    plan.parallel_step(
        old_node(
            1,
            Shape::Parallel {
                branches: &[2, 3],
                scopes: &[&[2], &[3, 5]],
                next: Some(4),
            },
        ),
        next_node(
            11,
            Shape::Parallel {
                branches: &[13, 12],
                scopes: &[&[13, 15], &[12]],
                next: Some(14),
            },
        ),
        |value| Ok(u128::from(*value) + 100),
        branches,
    )
    .unwrap();
    plan.result(
        old_port(),
        next_port(),
        |value| Ok(u128::from(*value) + 100),
    );
    plan
}

struct Before;
struct After;
cdk_rsx_store::module_children! { struct BeforeChildren {
    runtime: ChildSlot<RuntimeMemory>, workflow: ChildSlot<Workflow<u64, u32>>,
} }
cdk_rsx_store::module_children! { struct AfterChildren {
    runtime: ChildSlot<RuntimeMemory>, workflow: ChildSlot<Workflow<u128, u32>>,
} }
const BEFORE: MemoryKey<Before> = unsafe { MemoryKey::new() };
const AFTER: MemoryKey<After> = unsafe { MemoryKey::new() };
macro_rules! root_contract {
    ($root:ty, $children:ty, $data:ty) => {
        unsafe impl ModuleMemory for $root {
            type Data = ();
            type Children = $children;
            const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
                stringify!($root),
                &[include_str!("migration.rs")],
                &[RuntimeMemory::CONTRACT, <Workflow<$data, u32>>::CONTRACT],
            );
            fn physical_contract() -> [u8; 32] {
                const { cdk_rsx_memory_abi::physical::<cdk_rsx_store::PhysicalModule<Self>>() }
                    .digest()
            }
        }
    };
}
root_contract!(Before, BeforeChildren, u64);
root_contract!(After, AfterChildren, u128);

fn install() -> Result<(Actor<Before>, Engine<u64, u32>)> {
    let actor = Store::default().install(&BEFORE, |scope| {
        let root = scope.create(&BEFORE, ())?;
        let children = root.reference().children(scope, &BEFORE)?;
        children
            .runtime
            .attach(scope, RuntimeMemory::create(scope)?)?;
        children.workflow.attach(scope, Workflow::create(scope)?)?;
        drop(children);
        Ok(root)
    })?;
    let (workflow, runtime) = actor.read(|scope, root| {
        let children = root.children(scope, &BEFORE)?;
        Ok((
            children.workflow.reference(scope)?.unwrap(),
            children.runtime.reference(scope)?.unwrap(),
        ))
    })?;
    let runtime = Runtime::bind(
        runtime,
        RuntimeSettings::default(),
        cdk_rsx_reactor::scheduler::Scheduler::new(Default::default())?,
    )?;
    Ok((
        actor,
        Engine::bind(workflow, NAMESPACE, Settings::default(), runtime)?,
    ))
}
fn preview<F: Definition<Data = u64, Error = u32>>(
    actor: &Actor<Before>,
    plan: &Planner<F, Target>,
) -> Result<std::result::Result<migration::Report, migration::Issue>> {
    Ok(actor.read(|scope, root| {
        let child = root
            .children(scope, &BEFORE)?
            .workflow
            .reference(scope)?
            .unwrap();
        Ok(memory::check_migration(scope, child, plan))
    })?)
}

#[test]
fn cold_conversion_resumes_parallel_work_and_keeps_terminal_expiry_and_timed_deadline() -> Result<()>
{
    convert_parallel_wait(false)?;
    convert_parallel_wait(true)
}

fn convert_parallel_wait(fired: bool) -> Result<()> {
    let (actor, engine) = install()?;
    let (active, terminal, before, terminal_before) = actor.with(|scope, _| {
        let view = engine.view(scope);
        let active = view.send(&Source, 100, 0, 0).unwrap().unwrap();
        for _ in 0..12 {
            view.run_one(&Source, 0).unwrap();
        }
        let before = view.snapshot(active).unwrap().unwrap();
        let join = before
            .nodes
            .iter()
            .find(|node| node.phase == Phase::Joining)
            .unwrap();
        assert_eq!(join.remaining, 1);
        assert_eq!(
            before
                .nodes
                .iter()
                .find(|node| node.phase == Phase::Waiting)
                .unwrap()
                .wake_at,
            Some(DEADLINE)
        );
        let terminal = view.send(&Source, 0, DEADLINE - 1, 0).unwrap().unwrap();
        for _ in 0..4 {
            view.run_one(&Source, DEADLINE - 1).unwrap();
        }
        let terminal_before = view.snapshot(terminal).unwrap().unwrap();
        assert!(matches!(terminal_before.status, Status::Succeeded(0)));
        if fired {
            assert!(view.run_due(DEADLINE).unwrap());
        }
        let before = view.snapshot(active).unwrap().unwrap();
        Ok((active, terminal, before, terminal_before))
    })?;
    let plan = plan();
    let report = preview(&actor, &plan)?.unwrap();
    assert_eq!((report.running, report.results, report.nodes), (1, 1, 2));
    drop(engine); // no live engine is rebound within a message
    let actor = actor.upgrade(
        &BEFORE,
        &AFTER,
        |_, old| Ok(old),
        |upgrade, old, next| {
            next.runtime
                .attach(upgrade.scope(), old.runtime.take(upgrade.scope())?.unwrap())?;
            let workflow = old.workflow.take(upgrade.scope())?.unwrap();
            next.workflow
                .attach(upgrade.scope(), memory::evolve(upgrade, workflow, &plan)?)?;
            Ok(())
        },
    )?;
    let (workflow, runtime) = actor.read(|scope, root| {
        let children = root.children(scope, &AFTER)?;
        Ok((
            children.workflow.reference(scope)?.unwrap(),
            children.runtime.reference(scope)?.unwrap(),
        ))
    })?;
    let runtime = Runtime::bind(
        runtime,
        RuntimeSettings::default(),
        cdk_rsx_reactor::scheduler::Scheduler::new(Default::default())?,
    )?;
    let engine = Engine::bind(workflow, NAMESPACE, settings(), runtime)?;
    actor.with(|scope, _| {
        let view = engine.view(scope);
        let after = view.snapshot(active).unwrap().unwrap();
        assert_eq!(
            (after.id, after.version, after.signature),
            (active, 2, Target::SIGNATURE)
        );
        let waiting = after
            .nodes
            .iter()
            .find(|node| node.phase == Phase::Waiting)
            .unwrap();
        let old_waiting = before
            .nodes
            .iter()
            .find(|node| node.phase == Phase::Waiting)
            .unwrap();
        assert_eq!(
            (waiting.key.node, waiting.key.visit, waiting.wake_at),
            (
                old_waiting.key.node,
                old_waiting.key.visit,
                old_waiting.wake_at
            )
        );
        let joining = after
            .nodes
            .iter()
            .find(|node| node.phase == Phase::Joining)
            .unwrap();
        assert_eq!(
            joining.children,
            before
                .nodes
                .iter()
                .find(|node| node.phase == Phase::Joining)
                .unwrap()
                .children
                .iter()
                .rev()
                .copied()
                .collect::<Vec<_>>()
        );
        assert_eq!(waiting.parent.unwrap().1, 0);
        let result = view.snapshot(terminal).unwrap().unwrap();
        assert!(matches!(result.status, Status::Succeeded(100)));
        assert_eq!(
            (result.version, result.finished_at, result.expires_at),
            (
                terminal_before.version,
                terminal_before.finished_at,
                terminal_before.expires_at
            )
        );
        assert_eq!(view.history_metadata(active).unwrap().retained, 0);
        if !fired {
            assert!(!view.run_due(DEADLINE - 1).unwrap());
        }
        assert_eq!(view.run_due(DEADLINE).unwrap(), !fired);
        assert!(!view.run_due(DEADLINE).unwrap());
        for _ in 0..10 {
            view.run_one(&Target, DEADLINE).unwrap();
        }
        assert!(matches!(
            view.snapshot(active).unwrap().unwrap().status,
            Status::Succeeded(202201)
        ));
        assert_eq!(view.pending().unwrap(), 0);
        let next_id = view.send(&Target, 1, DEADLINE, 0).unwrap().unwrap();
        assert!(next_id > terminal);
        assert!(view.run_due(result.expires_at.unwrap()).unwrap());
        assert!(view.snapshot(terminal).unwrap().is_none());
        Ok(())
    })?;
    Ok(())
}

#[test]
fn rejected_payload_conversion_and_missing_rule_leave_source_live() -> Result<()> {
    let (actor, engine) = install()?;
    let id = actor.with(|scope, _| {
        Ok(engine
            .view(scope)
            .send(&Source, 100, 0, 0)
            .unwrap()
            .unwrap())
    })?;
    let bad =
        Planner::<Source, Target>::new(NAMESPACE, settings(), old_port(), next_port(), |_| {
            Ok(1_000_000)
        })
        .unwrap();
    assert!(matches!(
        preview(&actor, &bad)?,
        Err(migration::Issue::Payload { .. })
    ));
    let missing =
        Planner::<Source, Target>::new(NAMESPACE, settings(), old_port(), next_port(), |value| {
            Ok(u128::from(*value))
        })
        .unwrap();
    assert!(matches!(
        preview(&actor, &missing)?,
        Err(migration::Issue::Node { .. })
    ));
    actor.with(|scope, _| {
        let view = engine.view(scope);
        assert_eq!(
            (
                view.snapshot(id).unwrap().unwrap().version,
                view.snapshot(id).unwrap().unwrap().input
            ),
            (1, 100)
        );
        assert_eq!(view.pending().unwrap(), 1);
        assert!(matches!(view.run_one(&Source, 0).unwrap(), Run::Progress));
        Ok(())
    })?;
    Ok(())
}

struct Effect;
impl Definition for Effect {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = Source::ID;
    const VERSION: u32 = 1;
    const SIGNATURE: Option<[u8; 32]> = Some([3; 32]);
    const START: u32 = 0;
    fn kind(&self, _: u32) -> NodeKind {
        NodeKind::Remote
    }
    fn step(&self, _: u32, _: &u64, _: &Context) -> Step<u64, u32> {
        Step::Remote {
            request: Request {
                canister: Principal::from_slice(&[1]),
                caller: Principal::anonymous(),
                route: "frozen-effect".into(),
                reader_version: 1,
                args: vec![1, 7, 9].into(),
                expires_at: Some(DEADLINE),
                transport: Transport::NativeUpdate,
                priority: Priority::Interactive,
            },
            next: None,
        }
    }
}
struct EventWait;
impl Definition for EventWait {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = Source::ID;
    const VERSION: u32 = 1;
    const SIGNATURE: Option<[u8; 32]> = Some([4; 32]);
    const START: u32 = 0;
    fn kind(&self, _: u32) -> NodeKind {
        NodeKind::Await
    }
    fn step(&self, _: u32, _: &u64, _: &Context) -> Step<u64, u32> {
        Step::Await {
            producer: Principal::from_slice(&[2]),
            next: None,
        }
    }
}
#[test]
fn physical_handlers_and_saved_effects_refuse_conversion_without_rewriting_request() -> Result<()> {
    let (actor, engine) = install()?;
    let mut plan =
        Planner::<Effect, Target>::new(NAMESPACE, settings(), old_port(), next_port(), |value| {
            Ok(u128::from(*value))
        })
        .unwrap();
    plan.move_step(
        old_node(0, Shape::Remote),
        next_node(19, Shape::Plain),
        |value| Ok(u128::from(*value)),
    )
    .unwrap();
    let (id, ticket) = actor.with(|scope, _| {
        let view = engine.view(scope);
        let id = view.send(&Effect, 1, 0, 0).unwrap().unwrap();
        view.run_one(&Effect, 0).unwrap();
        let Run::Call(ticket) = view.run_one(&Effect, 0).unwrap() else {
            panic!("expected physical effect")
        };
        Ok((id, ticket))
    })?;
    assert!(matches!(
        preview(&actor, &plan)?,
        Err(migration::Issue::PhysicalCalls)
    ));
    actor.with(|scope, _| {
        let view = engine.view(scope);
        view.reply(&ticket, Reply::Unknown, 1).unwrap();
        view.physical_exit(&ticket).unwrap();
        view.run_one(&Effect, 1).unwrap();
        Ok(())
    })?;
    assert!(matches!(
        preview(&actor, &plan)?,
        Err(migration::Issue::PendingTask { .. })
    ));
    actor.read(|scope, _| {
        let saved = engine.view(scope).snapshot(id).unwrap().unwrap();
        assert_eq!(saved.nodes[0].operation_key, Some(ticket.context.key));
        let request = saved.nodes[0].request.as_ref().unwrap();
        assert_eq!(
            (request.args.as_ref(), request.expires_at),
            (&[1, 7, 9][..], Some(DEADLINE))
        );
        Ok(())
    })?;
    Ok(())
}
#[test]
fn ready_and_entered_event_waits_remain_on_the_source_definition() -> Result<()> {
    let (actor, engine) = install()?;
    let mut plan = Planner::<EventWait, Target>::new(
        NAMESPACE,
        settings(),
        old_port(),
        next_port(),
        |value| Ok(u128::from(*value)),
    )
    .unwrap();
    plan.move_step(
        old_node(0, Shape::Await),
        next_node(19, Shape::Plain),
        |value| Ok(u128::from(*value)),
    )
    .unwrap();
    actor.with(|scope, _| {
        engine
            .view(scope)
            .send(&EventWait, 1, 0, 0)
            .unwrap()
            .unwrap();
        Ok(())
    })?;
    assert!(matches!(
        preview(&actor, &plan)?,
        Err(migration::Issue::PendingAddress { .. })
    ));
    actor.with(|scope, _| {
        engine.view(scope).run_one(&EventWait, 0).unwrap();
        Ok(())
    })?;
    assert!(matches!(
        preview(&actor, &plan)?,
        Err(migration::Issue::PendingAddress { .. })
    ));
    Ok(())
}
