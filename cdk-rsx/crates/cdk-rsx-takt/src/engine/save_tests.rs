use super::*;
use cdk_rsx_store::{Actor, ChildSlot, MemoryKey, ModuleMemory, Store};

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

fn open_engine() -> Result<(Actor<Root>, Engine<u64, u32>)> {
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
    Ok((actor, engine))
}

#[test]
fn failed_row_loans_leave_saved_and_detached_values_unchanged() -> Result<()> {
    let (actor, engine) = open_engine()?;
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

struct PendingFlow(Transport);
impl Definition for PendingFlow {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "test/dispatch-pause";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    const SIGNATURE: Option<[u8; 32]> = Some([1; 32]);
    const LOCAL_UPGRADE_SOURCE: Option<[u8; 32]> = Some([2; 32]);

    fn policy(&self, _: u32) -> TaskPolicy {
        TaskPolicy {
            safety: Safety::Idempotent,
            timeout_millis: 1,
            ..Default::default()
        }
    }

    fn retry_rule(&self, _: u32, _: &Failure<u32>) -> Option<(u8, Backoff)> {
        Some((
            0,
            Backoff {
                interval_millis: 1,
                multiplier: 1,
                max_delay_millis: 1,
                max_retries: 1,
            },
        ))
    }

    fn kind(&self, node: u32) -> NodeKind {
        if node == 0 {
            NodeKind::Remote
        } else {
            NodeKind::Control
        }
    }

    fn step(&self, node: u32, input: &u64, _: &Context) -> Step<u64, u32> {
        if node != 0 {
            return Step::Succeed(*input);
        }
        Step::Remote {
            request: Request {
                canister: Principal::from_slice(&[1]),
                caller: Principal::from_slice(&[2]),
                route: "effect".into(),
                reader_version: 1,
                args: input.to_le_bytes().to_vec().into(),
                expires_at: None,
                transport: self.0,
                priority: Priority::Interactive,
            },
            next: Some(1),
        }
    }
}

#[test]
fn pause_preserves_unattempted_requests_and_keep_refuses_attempt_debt() -> Result<()> {
    for transport in [Transport::NativeUpdate, Transport::Reactor] {
        let (actor, engine) = open_engine()?;
        let flow = PendingFlow(transport);
        let signature = engine.bind_definition::<PendingFlow>()?;
        actor.with(|scope, _| {
            Ok((|| -> Result<()> {
                let engine = engine.view(scope);
                cdk_rsx::dispatch::__set_paused(true);
                let admitted = engine.send(&flow, 19, 0, 32);
                let selected = engine.run_one(&flow, 1);
                let readiness = engine.readiness(1);
                cdk_rsx::dispatch::__set_paused(false);

                let id = admitted?.unwrap();
                assert!(matches!(selected?, Run::Idle));
                assert_eq!(readiness?.priority, None);
                assert_eq!(engine.runtime.stats()?.logical_calls, 0);
                assert_eq!(engine.runtime.stats()?.physical_calls, 0);
                let work = &engine.snapshot(id)?.unwrap().nodes[0];
                assert_eq!(work.phase, Phase::QueuedCall);
                assert_eq!(work.attempt, 0);
                assert_eq!(
                    work.request.as_ref().unwrap().args.as_ref(),
                    &19u64.to_le_bytes()
                );
                assert_eq!(engine.local_upgrade(PendingFlow::VERSION, signature)?, 1);

                let execution = engine.execution(id)?.unwrap();
                let mut node = engine.node_entry(&execution, 0)?.unwrap();
                node.task.as_mut().unwrap().attempt = 1;
                engine.save_node(&execution, &mut node)?;
                assert!(
                    engine
                        .local_upgrade(PendingFlow::VERSION, signature)
                        .is_err()
                );
                Ok(())
            })())
        })??;
    }
    Ok(())
}

#[test]
fn keep_accepts_only_known_and_physically_retired_pending_replies() -> Result<()> {
    for reply in [Reply::Ok(23), Reply::Err(9), Reply::Unknown] {
        let (actor, engine) = open_engine()?;
        let flow = PendingFlow(Transport::NativeUpdate);
        let signature = engine.bind_definition::<PendingFlow>()?;
        let known = reply != Reply::Unknown;
        actor.with(|scope, _| {
            Ok((|| -> Result<()> {
                let engine = engine.view(scope);
                let id = engine.send(&flow, 19, 0, 32)?.unwrap();
                let Run::Call(ticket) = engine.run_one(&flow, 1)? else {
                    panic!("expected a native launch");
                };
                assert!(engine.reply(&ticket, reply, 2)?);
                assert!(
                    engine
                        .local_upgrade(PendingFlow::VERSION, signature)
                        .is_err()
                );
                assert!(engine.physical_exit(&ticket)?);
                assert_eq!(
                    engine.snapshot(id)?.unwrap().nodes[0].phase,
                    Phase::Received
                );
                let admission = engine.local_upgrade(PendingFlow::VERSION, signature);
                if known {
                    assert_eq!(admission?, 1);
                } else {
                    assert!(admission.is_err());
                }
                Ok(())
            })())
        })??;
    }
    Ok(())
}

#[test]
fn keep_ignores_a_queued_retry_superseded_by_late_success() -> Result<()> {
    let (actor, engine) = open_engine()?;
    let flow = PendingFlow(Transport::NativeUpdate);
    let signature = engine.bind_definition::<PendingFlow>()?;
    actor.with(|scope, _| {
        Ok((|| -> Result<()> {
            let engine = engine.view(scope);
            let id = engine.send(&flow, 19, 0, 32)?.unwrap();
            let Run::Call(ticket) = engine.run_one(&flow, 0)? else {
                panic!("native call")
            };
            for now in [1_000_000, 1_000_000, 2_000_000, 2_000_000] {
                assert!(matches!(engine.run_one(&flow, now)?, Run::Progress));
            }
            assert_eq!(
                engine.snapshot(id)?.unwrap().nodes[0].phase,
                Phase::QueuedCall
            );
            cdk_rsx::dispatch::__set_paused(true);
            let result = (|| -> Result<()> {
                assert!(engine.reply(&ticket, Reply::Ok(23), 2_000_001)?);
                assert!(
                    engine
                        .local_upgrade(PendingFlow::VERSION, signature)
                        .is_err()
                );
                assert!(engine.physical_exit(&ticket)?);
                assert_eq!(engine.local_upgrade(PendingFlow::VERSION, signature)?, 1);
                Ok(())
            })();
            cdk_rsx::dispatch::__set_paused(false);
            result?;
            while let Run::Progress = engine.run_one(&flow, 2_000_002)? {}
            assert_eq!(engine.snapshot(id)?.unwrap().status, Status::Succeeded(23));
            Ok(())
        })())
    })??;
    Ok(())
}
